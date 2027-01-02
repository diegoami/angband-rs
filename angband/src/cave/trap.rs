#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_off, flag_on};
use crate::base::rand::randcalc;
use crate::base::util::Log;
use crate::cave::cave_new;
use crate::cave::map::{square_light_spot, square_note_spot};
use crate::cave::square::{
    feat_is_floor, feat_is_trap_holding, square, square_in_bounds, square_iscloseddoor,
    square_isplayertrap, square_isseen, square_istrap, square_istrappable, square_isvisibletrap,
    square_object, square_trap,
};
use crate::game::message::msg;
use crate::game::paths::Paths;
use crate::list::object_flags::{OF_MAX, OF_TRAP_IMMUNE};
use crate::list::options::OPT_BIRTH_LEVELS_PERSIST;
use crate::list::square_flags::SQUARE_TRAP;
use crate::list::trap_flags::TRF_VISIBLE;
use crate::list::trap_flags::{TRF_DELAY, TRF_ONETIME, TRF_PIT, TRF_SAVE_ARMOR, TRF_SAVE_THROW};
use crate::list::trap_flags::{TRF_DOWN, TRF_FLOOR, TRF_TRAP};
use crate::mon::attack::check_hit;
use crate::mon::types::Monster;
use crate::mon::util::monster_swap;
use crate::obj::knowledge::equip_learn_flag;
use crate::obj::source::source_trap;
use crate::obj::types::Object;
use crate::player::quest::is_quest;
use crate::player::timed::{PlayerTimedContext, PlayerTimedHooks};
use crate::player::types::SKILL_SAVE;
use crate::player::types::{ChunkId, Player, SKILL_SEARCH};
use crate::player::util::{
    disturb, dungeon_change_level, dungeon_get_next_level, player_handle_post_move,
    player_is_trapsafe, player_of_has,
};
use crate::rules::effects::{effect_do, EffectChainSource, EffectInvocation, EffectRuntime};
use crate::types::cave::{Chunk, SQUARE_SIZE};
use crate::types::misc::{Aspect, Loc, TrapKindId, TRF_SIZE};
use crate::types::misc::{MonsterId, OF_SIZE};
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng, VariadicArg};
use crate::types::state::{Stores, Ui};
use crate::types::target::Target;
use crate::types::trap::{Trap, TrapKind};

/// Find a trap kind based on its short description
/// Port of `src/trap.c:lookup_trap:41-63`.
pub fn lookup_trap<'a>(
    game_data: &'a GameData,
    desc: Option<&std::ffi::CStr>,
) -> Option<&'a TrapKind> {
    let description = desc?;
    let count = usize::from(game_data.constants.trap_max);
    let mut closest = None;
    for (index, trap) in game_data.traps.records[..count].iter().enumerate().skip(1) {
        if trap.name.is_none() {
            continue;
        }
        let Some(candidate) = trap.desc.as_deref() else {
            continue;
        };
        if description == candidate {
            closest = Some(index);
            break;
        }
        if closest.is_none() && crate::base::util::my_stristr(candidate, description).is_some() {
            closest = Some(index);
        }
    }
    closest.map(|index| &game_data.traps.records[index])
}

/// A chunk the C dereferences unconditionally.
fn level(game_state: &GameState, c: ChunkId) -> &Chunk<Object, Monster> {
    game_state.chunk(c).expect("a chunk of the game")
}

/// A chunk the C changes.
fn level_mut(game_state: &mut GameState, c: ChunkId) -> &mut Chunk<Object, Monster> {
    game_state.chunk_mut(c).expect("a chunk of the game")
}

/// `sqinfo_on(square(c, grid)->info, flag)`.
fn sqinfo_on(c: &mut Chunk<Object, Monster>, grid: Loc, flag: i32) {
    flag_on(
        &mut c.squares[grid.y as usize][grid.x as usize].info,
        SQUARE_SIZE,
        flag,
    );
}

/// `sqinfo_off(square(c, grid)->info, flag)`.
fn sqinfo_off(c: &mut Chunk<Object, Monster>, grid: Loc, flag: i32) {
    flag_off(
        &mut c.squares[grid.y as usize][grid.x as usize].info,
        SQUARE_SIZE,
        flag,
    );
}

/// The trap at `index` steps into the grid's list.
fn trap_at(c: &Chunk<Object, Monster>, grid: Loc, index: usize) -> Option<&Trap> {
    let mut trap = square_trap(c, grid);
    for _ in 0..index {
        trap = trap?.next.as_deref();
    }
    trap
}

/// The trap at `index` steps into the grid's list, for change.
fn trap_at_mut(c: &mut Chunk<Object, Monster>, grid: Loc, index: usize) -> Option<&mut Trap> {
    let mut trap = c.squares[grid.y as usize][grid.x as usize]
        .trap
        .as_deref_mut();
    for _ in 0..index {
        trap = trap?.next.as_deref_mut();
    }
    trap
}

/// Is there a specific kind of trap in this square?
/// Port of `src/trap.c:square_trap_specific:68-86`.
pub fn square_trap_specific(c: &Chunk<Object, Monster>, grid: Loc, t_idx: i32) -> bool {
    /* First, check the trap marker */
    if !square_istrap(c, grid) {
        return false;
    }

    /* Scan the square trap list */
    let mut trap = square_trap(c, grid);
    while let Some(current) = trap {
        /* We found a trap of the right kind */
        if i32::from(current.t_idx) == t_idx {
            return true;
        }
        trap = current.next.as_deref();
    }

    /* Report failure */
    false
}

/// Is there a trap with a given flag in this square?
/// Port of `src/trap.c:square_trap_flag:91-109`.
pub fn square_trap_flag(c: &Chunk<Object, Monster>, grid: Loc, flag: i32) -> bool {
    /* First, check the trap marker */
    if !square_istrap(c, grid) {
        return false;
    }

    /* Scan the square trap list */
    let mut trap = square_trap(c, grid);
    while let Some(current) = trap {
        /* We found a trap with the right flag */
        if flag_has(&current.flags, TRF_SIZE, flag) {
            return true;
        }
        trap = current.next.as_deref();
    }

    /* Report failure */
    false
}

/// Remove all traps from a grid.
///
/// Return true if traps were removed.
/// Port of `src/trap.c:square_remove_all_traps:179-200`.
pub fn square_remove_all_traps(
    game_state: &mut GameState,
    player: &mut Player,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
) -> bool {
    let were_there_traps = square(level(game_state, c), grid)
        .expect("a stored square")
        .trap
        .is_some();

    /* The list is freed node by node: it drops with the head. */
    let chunk = level_mut(game_state, c);
    chunk.squares[grid.y as usize][grid.x as usize].trap = None;
    sqinfo_off(chunk, grid, SQUARE_TRAP);

    /* Refresh grids that the character can see */
    if square_isseen(level(game_state, c), grid) {
        square_memorize_traps(game_state, player, event_bus, c, grid);
        square_light_spot(game_state, player, event_bus, c, grid);
    }

    were_there_traps
}

/// Remove all traps with the given index.
///
/// Return true if traps were removed.
/// Port of `src/trap.c:square_remove_all_traps_of_type:207-246`.
pub fn square_remove_all_traps_of_type(
    game_state: &mut GameState,
    player: &mut Player,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    t_idx_remove: i32,
) -> bool {
    let mut removed = false;

    /* Look at the traps in this grid */
    let chunk = level_mut(game_state, c);
    let mut remaining: Vec<Box<Trap>> = Vec::new();
    let mut trap = chunk.squares[grid.y as usize][grid.x as usize].trap.take();
    while let Some(mut current) = trap {
        /* The next trap of the list (may be NULL) */
        let next_trap = current.next.take();
        if i32::from(current.t_idx) == t_idx_remove {
            /* The trap is freed */
            removed = true;
        } else {
            remaining.push(current);
        }
        trap = next_trap;
    }
    /* Link what remains, in its order, back under the head */
    let head = remaining.into_iter().rev().reduce(|next, mut current| {
        current.next = Some(next);
        current
    });
    let head_is_none = head.is_none();
    chunk.squares[grid.y as usize][grid.x as usize].trap = head;
    if removed && head_is_none {
        /* There are no more traps here. */
        sqinfo_off(chunk, grid, SQUARE_TRAP);
    }

    /* Refresh grids that the character can see */
    if removed && square_isseen(level(game_state, c), grid) {
        square_memorize_traps(game_state, player, event_bus, c, grid);
        square_light_spot(game_state, player, event_bus, c, grid);
    }

    removed
}

/// Determine if a cave grid is allowed to have player traps in it.
/// Port of `src/trap.c:square_player_trap_allowed:301-316`.
pub fn square_player_trap_allowed(
    game_data: &GameData,
    c: &Chunk<Object, Monster>,
    grid: Loc,
) -> bool {
    /* We currently forbid multiple traps in a grid under normal conditions.
     * If this changes, various bits of code elsewhere will have to change too. */
    if square_istrap(c, grid) {
        return false;
    }

    /* We currently forbid traps in a grid with objects. */
    if square_object(c, grid).is_some() {
        return false;
    }

    /* Check it's a trappable square */
    square_istrappable(game_data, c, grid)
}

/// Reveal some of the player traps in a square
/// Port of `src/trap.c:square_reveal_trap:445-497`.
pub fn square_reveal_trap(
    game_state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    always: bool,
    domsg: bool,
) -> bool {
    let mut found_trap = 0;

    /* Check there is a player trap */
    if !square_isplayertrap(level(game_state, c), grid) {
        return false;
    }

    /* Scan the grid: by position, since each reveal looks at the known chunk */
    let mut index = 0;
    while let Some(trap) = trap_at(level(game_state, c), grid, index) {
        /* Skip non-player traps */
        let player_trap = flag_has(&trap.flags, TRF_SIZE, TRF_TRAP);
        /* Skip traps the player doesn't notice */
        let noticed = always || player.state.skills[SKILL_SEARCH] >= i32::from(trap.power);
        /* Trap is invisible */
        let invisible = !flag_has(&trap.flags, TRF_SIZE, TRF_VISIBLE);
        if player_trap && noticed && invisible {
            /* See the trap (actually, see all the traps) */
            flag_on(
                &mut trap_at_mut(level_mut(game_state, c), grid, index)
                    .expect("the trap is still there")
                    .flags,
                TRF_SIZE,
                TRF_VISIBLE,
            );
            square_memorize_traps(game_state, player, event_bus, c, grid);

            /* We found a trap */
            found_trap += 1;
        }
        index += 1;
    }

    /* We found at least one trap */
    if found_trap != 0 {
        /* We want to talk about it */
        if domsg {
            if found_trap == 1 {
                msg(messages, event_bus, Some(c"You have found a trap."), &[]);
            } else {
                msg(
                    messages,
                    event_bus,
                    Some(c"You have found %d traps."),
                    &[crate::types::state::VariadicArg::Signed(i64::from(
                        found_trap,
                    ))],
                );
            }
        }

        /* Redraw */
        square_light_spot(game_state, player, event_bus, c, grid);
    }

    /* Return true if we found any traps */
    found_trap != 0
}

/// Memorize all the visible traps on a square
/// Port of `src/trap.c:square_memorize_traps:502-532`.
pub fn square_memorize_traps(
    game_state: &mut GameState,
    player: &mut Player,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
) {
    if Some(c) != game_state.cave {
        return;
    }
    let known = player.cave.expect("the player's chunk");

    /* Clear current knowledge */
    square_remove_all_traps(game_state, player, event_bus, known, grid);
    sqinfo_off(level_mut(game_state, known), grid, SQUARE_TRAP);

    /* Copy all visible traps to the known cave */
    let mut copied: Vec<Box<Trap>> = Vec::new();
    let mut trap = square_trap(level(game_state, c), grid);
    while let Some(current) = trap {
        let next = current.next.as_deref();
        if square_isvisibletrap(level(game_state, c), grid) {
            copied.push(Box::new(Trap {
                next: None,
                ..current.clone()
            }));
        }
        trap = next;
    }
    let known_chunk = level_mut(game_state, known);
    known_chunk.squares[grid.y as usize][grid.x as usize].trap =
        copied.into_iter().rev().reduce(|next, mut current| {
            current.next = Some(next);
            current
        });
    if known_chunk.squares[grid.y as usize][grid.x as usize]
        .trap
        .is_some()
    {
        sqinfo_on(known_chunk, grid, SQUARE_TRAP);
    }
}

/// Give the remaining time for a trap to be disabled; note it chooses the first
/// appropriate trap on the grid
/// Port of `src/trap.c:square_trap_timeout:717-740`.
pub fn square_trap_timeout(c: &Chunk<Object, Monster>, grid: Loc, t_idx: i32) -> i32 {
    let mut trap = square_trap(c, grid);
    while let Some(current_trap) = trap {
        /* Get the next trap (may be NULL) */
        let next_trap = current_trap.next.as_deref();

        /* If called with a specific index, skip others */
        if t_idx >= 0 && t_idx != i32::from(current_trap.t_idx) {
            if next_trap.is_none() {
                break;
            }
            trap = next_trap;
            continue;
        }

        /* If the timer is set, return the value */
        if current_trap.timeout != 0 {
            return i32::from(current_trap.timeout);
        }

        /* Replace with the next trap */
        trap = next_trap;
    }

    0
}

/// Return the power of the lock on a door
/// Port of `src/trap.c:square_door_power:774-796`.
pub fn square_door_power(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> i32 {
    let lock = lookup_trap(game_data, Some(c"door lock")).expect("a door lock kind");

    /* Verify it's a closed door */
    if !square_iscloseddoor(game_data, c, grid) {
        return 0;
    }

    /* Is there a lock there? */
    if !square_trap_specific(c, grid, lock.tidx) {
        return 0;
    }

    /* Get the power and return it */
    let mut trap = square_trap(c, grid);
    while let Some(current) = trap {
        if current.kind == Some(TrapKindId(lock.tidx as u16)) {
            return i32::from(current.power);
        }
        trap = current.next.as_deref();
    }

    0
}

/// Release a grid's trap chain one node at a time.
/// Port of `src/trap.c:square_free_trap:114-123`.
pub fn square_free_trap(c: &mut Chunk<Object, Monster>, grid: Loc) {
    let mut trap = c.squares[grid.y as usize][grid.x as usize].trap.take();
    while let Some(mut current) = trap {
        trap = current.next.take();
    }
}

/// Pick a random player trap from its depth and terrain weighted catalogue.
/// Port of `src/trap.c:pick_trap:321-392`.
fn pick_trap(
    game_data: &GameData,
    player: &mut Player,
    rng: &mut Rng,
    c: &Chunk<Object, Monster>,
    feat: i32,
    trap_level: i32,
) -> Option<usize> {
    if c.depth == 0 || !feat_is_trap_holding(game_data, feat) {
        return None;
    }
    let depth = i32::from(player.depth);
    let allow_trapdoors = depth < i32::from(game_data.constants.max_depth) - 1
        && !player.opts.opt[OPT_BIRTH_LEVELS_PERSIST as usize]
        && !is_quest(game_data, Some(player), depth);
    let floor = feat_is_floor(game_data, feat);
    let mut cumulative = Vec::new();
    let mut total = 0;
    for (index, kind) in game_data
        .traps
        .records
        .iter()
        .take(usize::from(game_data.constants.trap_max))
        .enumerate()
    {
        if kind.name.is_none()
            || kind.rarity == 0
            || !flag_has(&kind.flags, TRF_SIZE, TRF_TRAP)
            || kind.min_depth > trap_level
            || (floor && !flag_has(&kind.flags, TRF_SIZE, TRF_FLOOR))
            || (!allow_trapdoors && flag_has(&kind.flags, TRF_SIZE, TRF_DOWN))
        {
            continue;
        }
        total += 100 / kind.rarity;
        cumulative.push((index, total));
    }
    if total == 0 {
        return None;
    }
    let pick = rng.randint0(total);
    cumulative
        .into_iter()
        .find(|&(_, bound)| pick < bound)
        .map(|(index, _)| index)
}

/// Place the requested trap or pick a valid player trap for the square.
/// Port of `src/trap.c:place_trap:402-440`.
pub fn place_trap(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
    t_idx: i32,
    trap_level: i32,
) {
    let cave = level(game_state, c);
    let index = if (1..i32::from(game_data.constants.trap_max)).contains(&t_idx) {
        t_idx as usize
    } else {
        if !square_player_trap_allowed(game_data, cave, grid) {
            return;
        }
        let feat = i32::from(square(cave, grid).expect("an eligible grid").feat);
        let Some(index) = pick_trap(game_data, player, rng, cave, feat, trap_level) else {
            return;
        };
        index
    };
    let kind = &game_data.traps.records[index];
    if player.upkeep.arena_level && flag_has(&kind.flags, TRF_SIZE, TRF_DOWN) {
        return;
    }
    let cave = level_mut(game_state, c);
    let tile = &mut cave.squares[grid.y as usize][grid.x as usize];
    tile.trap = Some(Box::new(Trap {
        t_idx: index as u8,
        kind: Some(TrapKindId(index as u16)),
        next: tile.trap.take(),
        grid,
        power: randcalc(rng, kind.power, trap_level, Aspect::RANDOMISE) as u8,
        timeout: 0,
        flags: kind.flags,
    }));
    sqinfo_on(cave, grid, SQUARE_TRAP);
    square_note_spot(
        game_data, game_state, player, rng, messages, event_bus, c, grid,
    );
    square_light_spot(game_state, player, event_bus, c, grid);
}

/// Add a lock if needed and set the power of every lock on this closed door.
/// Port of `src/trap.c:square_set_door_lock:749-769`.
pub fn square_set_door_lock(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
    power: i32,
) {
    let cave = level(game_state, c);
    if !square_iscloseddoor(game_data, cave, grid) {
        return;
    }
    let lock = lookup_trap(game_data, Some(c"door lock"))
        .expect("a door lock kind")
        .tidx;
    if !square_trap_specific(cave, grid, lock) {
        place_trap(
            game_data, player, rng, messages, event_bus, game_state, c, grid, lock, 0,
        );
    }
    let cave = level_mut(game_state, c);
    let mut trap = cave.squares[grid.y as usize][grid.x as usize]
        .trap
        .as_deref_mut();
    while let Some(current) = trap {
        if current.kind == Some(TrapKindId(lock as u16)) {
            current.power = power as u8;
        }
        trap = current.next.as_deref_mut();
    }
}

/// Set the timeout of every trap on the grid, or only those with the given nonnegative index.
/// Return whether any traps matched.
/// Port of `src/trap.c:square_set_trap_timeout:668-711`.
pub fn square_set_trap_timeout(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    domsg: bool,
    t_idx: i32,
    time: i32,
) -> bool {
    let chunk = level_mut(game_state, c);
    assert!(square_in_bounds(chunk, grid));
    let mut trap = chunk.squares[grid.y as usize][grid.x as usize]
        .trap
        .as_deref_mut();
    let mut disabled = false;
    while let Some(current) = trap {
        if t_idx < 0 || t_idx == i32::from(current.t_idx) {
            current.timeout = time as u8;
            disabled = true;
            if domsg {
                let kind = current.kind.expect("a trap on the grid has a kind");
                let name = game_data.traps.records[usize::from(kind.0)]
                    .name
                    .as_ref()
                    .expect("a trap kind has a name");
                msg(
                    messages,
                    event_bus,
                    Some(c"You have disabled the %s."),
                    &[VariadicArg::Text(name.clone())],
                );
            }
        }
        trap = current.next.as_deref_mut();
    }

    if square_isseen(chunk, grid) {
        square_memorize_traps(game_state, player, event_bus, c, grid);
        square_light_spot(game_state, player, event_bus, c, grid);
    }
    disabled
}

/// Remove the trap at a position of the grid's list.
///
/// Return true if the trap was removed. `memorize` updates the player's memory
/// of a seen grid.
///
/// The C advances by the sought trap's link instead of the cursor's
/// (docs/DEFECTS.md 7): only the first trap is ever removed, the last of several
/// returns false, and any other never returns. This keeps all three.
/// Rust ownership signature.
/// Port of `src/trap.c:square_remove_trap:136-172`.
pub fn square_remove_trap(
    game_state: &mut GameState,
    player: &mut Player,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    trap_index: usize,
    memorize: bool,
) -> bool {
    let chunk = level_mut(game_state, c);
    let head = &mut chunk.squares[grid.y as usize][grid.x as usize].trap;
    if head.is_none() {
        return false;
    }
    if trap_index != 0 {
        let mut trap = head.as_deref();
        for _ in 0..trap_index {
            trap = trap.expect("a trap of this grid").next.as_deref();
        }
        if trap.expect("a trap of this grid").next.is_some() {
            // The cursor stays on the sought trap's successor for ever.
            loop {
                std::hint::spin_loop();
            }
        }
        return false;
    }
    let removed = head.take().expect("the first trap");
    debug_assert!(removed.grid == grid);
    *head = removed.next;
    if head.is_none() {
        /* There are no more traps here. */
        sqinfo_off(chunk, grid, SQUARE_TRAP);
    }

    /* Refresh grids that the character can see */
    if let Some(cave) = game_state.cave {
        if memorize && square_isseen(level(game_state, cave), grid) {
            square_memorize_traps(game_state, player, event_bus, cave, grid);
            square_light_spot(game_state, player, event_bus, cave, grid);
        }
    }
    true
}

#[cfg(test)]
#[test]
fn single_trap_removal_matches_pinned_c() {
    use std::fmt::Write;

    let rows = include_str!("../../../parity/tests/fixtures/square-remove-trap-defect.tsv");
    for row in rows.lines().skip(1) {
        let mode: usize = row.split('\t').next().unwrap().parse().unwrap();
        // The list from its head, and the position of the trap the C is given.
        let (indices, target): (&[u8], usize) = match mode {
            0 => (&[], 0),
            1 => (&[1], 0),
            2 => (&[1, 3], 0),
            3 => (&[1, 3], 1),
            // The C never returns for the middle trap, and neither does this.
            _ => {
                assert_eq!(row, "4\ttimeout");
                continue;
            }
        };
        let grid = Loc { x: 1, y: 1 };
        let mut state = GameState::default();
        let c = crate::cave::cave_new(&GameData::default(), &mut state, 3, 3).unwrap();
        let chunk = level_mut(&mut state, c);
        chunk.squares[1][1].trap = indices.iter().rev().fold(None, |next, &t_idx| {
            Some(Box::new(Trap {
                t_idx,
                kind: None,
                next,
                grid,
                power: 0,
                timeout: 0,
                flags: [0; TRF_SIZE],
            }))
        });
        if !indices.is_empty() {
            sqinfo_on(chunk, grid, SQUARE_TRAP);
        }
        let removed = square_remove_trap(
            &mut state,
            &mut Player::default(),
            &mut EventBus::default(),
            c,
            grid,
            target,
            false,
        );
        let chunk = level(&state, c);
        let marked = flag_has(&chunk.squares[1][1].info, SQUARE_SIZE, SQUARE_TRAP);
        let mut remaining = String::new();
        let mut trap = chunk.squares[1][1].trap.as_deref();
        while let Some(current) = trap {
            write!(remaining, "{},", current.t_idx).unwrap();
            trap = current.next.as_deref();
        }
        let remaining = match remaining.trim_end_matches(',') {
            "" => "-",
            list => list,
        };
        let actual = format!(
            "{mode}\t{}\t{}\t{remaining}",
            u8::from(removed),
            u8::from(marked)
        );
        assert_eq!(actual, row);
    }
}

/// Set off the traps of a grid.
///
/// `delayed` selects delayed (1) or immediate (0) traps, or all of them (-1).
/// The C asks the display which grids are on the panel; every grid counts as on
/// it here, as the C does without a hook.
/// Rust ownership signature.
/// Port of `src/trap.c:hit_trap:537-654`.
pub fn hit_trap(
    paths: &Paths,
    context: &mut PlayerTimedContext<'_>,
    messages: &mut Messages,
    target: &mut Target,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    timed_hooks: &mut dyn PlayerTimedHooks,
    grid: Loc,
    delayed: i32,
) {
    let cave_id = context.state.cave.expect("the active dungeon");

    // Look at the traps in this grid, by position: the list changes under us
    let mut index = 0;
    while let Some(trap) = copy_trap(context.state, cave_id, grid, index) {
        let kind_id = trap.kind.expect("a trap of a kind").0 as usize;
        let kind = context.data.traps.records[kind_id].clone();
        let has = |flag| flag_has(&kind.flags, TRF_SIZE, flag);

        // Require that the trap be capable of affecting the character
        if !has(TRF_TRAP)
            || trap.timeout != 0
            || (delayed != i32::from(has(TRF_DELAY)) && delayed != -1)
        {
            index += 1;
            continue;
        }

        if player_is_trapsafe(Some(context.player)) {
            // Trap immune player learns the rune
            if player_of_has(Some(context.player), OF_TRAP_IMMUNE) {
                equip_learn_flag(
                    context.data,
                    context.state,
                    messages,
                    context.events,
                    context.player,
                    OF_TRAP_IMMUNE,
                );
            }
            // Trap becomes visible
            reveal_trap(context.state, cave_id, grid, index);
            index += 1;
            continue;
        }

        // Disturb the player
        disturb(
            context.commands,
            context.events,
            context.state,
            Some(context.player),
        );

        // Give a message
        trap_message(messages, context.events, kind.msg.as_deref());

        // Test for save due to flag
        let mut saved = false;
        for flag in (1..OF_MAX).filter(|&flag| flag_has(&kind.save_flags, OF_SIZE, flag)) {
            if player_of_has(Some(context.player), flag) {
                saved = true;
                equip_learn_flag(
                    context.data,
                    context.state,
                    messages,
                    context.events,
                    context.player,
                    flag,
                );
            }
        }

        // Test for save due to armor
        if has(TRF_SAVE_ARMOR) && !trap_check_hit(context, messages, 125) {
            saved = true;
        }

        // Test for save due to saving throw
        if has(TRF_SAVE_THROW)
            && context.rng.randint0(100) < context.player.state.skills[SKILL_SAVE]
        {
            saved = true;
        }

        // Save, or fire off the trap
        if saved {
            trap_message(messages, context.events, kind.msg_good.as_deref());
        } else {
            trap_message(messages, context.events, kind.msg_bad.as_deref());
            let mut ident = false;
            let mut run = |context: &mut PlayerTimedContext<'_>,
                           text: Option<&std::ffi::CStr>,
                           effect,
                           ident: &mut bool| {
                trap_message(messages, context.events, text);
                let panel_contains = |_| true;
                let mut relocate =
                    |_: &mut GameData,
                     _: &mut Player,
                     _: &mut Rng,
                     _: &mut EventBus,
                     _: &mut GameState,
                     _: ChunkId,
                     _: MonsterId,
                     _: Loc| { panic!("a trap relocated a monster") };
                effect_do(
                    &mut EffectRuntime {
                        paths,
                        context,
                        messages,
                        target,
                        ui,
                        log,
                        timed_hooks,
                        panel_contains: &panel_contains,
                        relocate: &mut relocate,
                    },
                    EffectChainSource::Loaded(|data| &data.traps.effects),
                    effect,
                    &mut EffectInvocation {
                        origin: source_trap(Some(&trap)),
                        object: None,
                        aware: false,
                        direction: 0,
                        beam: 0,
                        boost: 0,
                    },
                    ident,
                    None,
                );
            };
            run(context, None, kind.effect, &mut ident);

            // The trap may have gone or the player may be dead
            if gone(context, cave_id, grid) {
                break;
            }

            // Do any extra effects
            if kind.effect_xtra.is_some() && context.rng.one_in_(2) {
                run(
                    context,
                    kind.msg_xtra.as_deref(),
                    kind.effect_xtra,
                    &mut ident,
                );

                if gone(context, cave_id, grid) {
                    break;
                }
            }
        }

        // Some traps drop you a dungeon level
        if has(TRF_DOWN) {
            let depth = i32::from(context.player.depth);
            let next = dungeon_get_next_level(context.data, Some(context.player), depth, 1);
            let mut daycount = context.state.daycount;
            dungeon_change_level(
                context.data,
                context.state,
                context.player,
                context.rng,
                messages,
                context.events,
                log,
                &mut daycount,
                next,
            )
            .expect("store maintenance");
            context.state.daycount = daycount;
        }

        // Some traps drop you onto them
        if has(TRF_PIT) && context.player.grid != trap.grid {
            let from = context.player.grid;
            monster_swap(
                paths,
                context,
                messages,
                target,
                ui,
                log,
                timed_hooks,
                from,
                trap.grid,
            );
            // Don't retrigger the trap, but handle the other side effects of an
            // involuntary move
            player_handle_post_move(
                paths,
                context,
                messages,
                target,
                ui,
                log,
                timed_hooks,
                false,
                true,
            );
        }

        // Some traps disappear after activating, all have a chance to
        if has(TRF_ONETIME) || context.rng.one_in_(3) {
            // The C asserts success, which its release build does not check
            if !square_remove_trap(
                context.state,
                context.player,
                context.events,
                cave_id,
                grid,
                index,
                false,
            ) {
                index += 1;
            }
        } else {
            // Trap becomes visible
            reveal_trap(context.state, cave_id, grid, index);
            index += 1;
        }
    }

    // Update the player's view
    square_memorize_traps(context.state, context.player, context.events, cave_id, grid);
    if square_isseen(level(context.state, cave_id), grid) {
        square_light_spot(context.state, context.player, context.events, cave_id, grid);
    }
}

/// A copy of the trap at a position of the grid's list, without the rest of it.
fn copy_trap(state: &GameState, c: ChunkId, grid: Loc, index: usize) -> Option<Trap> {
    trap_at(level(state, c), grid, index).map(|trap| Trap {
        next: None,
        ..trap.clone()
    })
}

fn reveal_trap(state: &mut GameState, c: ChunkId, grid: Loc, index: usize) {
    let trap = trap_at_mut(level_mut(state, c), grid, index).expect("the trap being handled");
    flag_on(&mut trap.flags, TRF_SIZE, TRF_VISIBLE);
}

fn gone(context: &PlayerTimedContext<'_>, c: ChunkId, grid: Loc) -> bool {
    context.player.is_dead || square_trap(level(context.state, c), grid).is_none()
}

fn trap_message(messages: &mut Messages, events: &mut EventBus, text: Option<&std::ffi::CStr>) {
    if let Some(text) = text {
        msg(
            messages,
            events,
            Some(c"%s"),
            &[VariadicArg::Text(text.to_owned())],
        );
    }
}

/// `check_hit` for the player. It takes a chunk it does not read.
fn trap_check_hit(
    context: &mut PlayerTimedContext<'_>,
    messages: &mut Messages,
    to_hit: i32,
) -> bool {
    let mut scratch = GameState::default();
    let unused = cave_new(context.data, &mut scratch, 1, 1).expect("a scratch chunk");
    check_hit(
        context.data,
        level(&scratch, unused),
        &mut Stores,
        context.rng,
        messages,
        context.events,
        context.state,
        Some(context.player),
        to_hit,
    )
}

// BEGIN GENERATED SIGNATURE STUBS

/// Remove all traps with the given flag.
///
/// Return true if traps were removed.
/// Port of `src/trap.c:square_remove_all_traps_with_flag:253-292`.
pub fn square_remove_all_traps_with_flag(
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    flag: i32,
) -> bool {
    todo!()
}
/// Port of `src/trap.h:wipe_trap_list:106-106`.
pub fn wipe_trap_list(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
