#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::queue::{
    q_len, q_new, q_pop_int, q_push_int, q_resize, q_size, qp_len, qp_new, qp_pop_int, qp_push_int,
    qp_pushpop_int, qp_resize, qp_size,
};
use crate::base::types::loc_sum;
use crate::base::util::{my_rational_construct, my_rational_to_uint};
use crate::cave::count_neighbors;
use crate::cave::square::{
    square, square_in_bounds, square_in_bounds_fully, square_iscloseddoor, square_isdamaging,
    square_isinteresting, square_islockeddoor, square_ispassable, square_isrubble,
    square_isvisibletrap, square_iswebbed, square_monster, square_object, square_seemslikewall,
};
use crate::cave::{DDD, DDGRID, DDGRID_DDD};
use crate::game::cmd::core::{cmd_set_arg, cmdq_push_copy, CommandArgumentValue, QueuedCommand};
use crate::gen::util::{grid_to_i, i_to_grid};
use crate::list::player_flags::PF_UNLIGHT;
use crate::list::stats::{STAT_DEX, STAT_STR};
use crate::list::terrain::FEAT_NONE;
use crate::mon::predicate::{monster_is_obvious, monster_is_visible};
use crate::mon::types::Monster;
use crate::obj::gear::equipped_item_by_slot_name;
use crate::obj::ignore::ignore_item_ok;
use crate::obj::pile::object_copy;
use crate::obj::types::Object;
use crate::obj::util::obj_can_takeoff;
use crate::player::calcs::{calc_bonuses, calc_digging_chances, calc_unlocking_chance};
use crate::player::types::{Player, PF_SIZE};
use crate::player::util::{disturb, energy_per_move, player_best_digger, player_is_trapsafe};
use crate::types::cave::{Chunk, DIR_NONE};
use crate::types::cmd::CmdCode;
use crate::types::misc::Loc;
use crate::types::state::{CommandQueue, EventBus, GameData, GameState, Log, Messages, Rng};

/// Owned row-major movement distances from one starting square.
/// `src/player-path.c:45-58` stores the same cells with C row pointers.
pub struct PfDistances {
    buffer: Vec<i32>,
    start: Loc,
    height: i32,
    width: i32,
}

/// Direction and corridor state of the current run (`src/player-path.c:1545-1549`).
#[derive(Default)]
pub struct RunState {
    cur_dir: i32,
    old_dir: i32,
    open_area: bool,
    break_right: bool,
    break_left: bool,
}

/// The live state available to running and its movement callback.
pub struct RunContext<'a> {
    pub game_data: &'a mut GameData,
    pub game_state: &'a mut GameState,
    pub player: &'a mut Player,
    pub rng: &'a mut Rng,
    pub messages: &'a mut Messages,
    pub command_queue: &'a mut CommandQueue,
    pub event_bus: &'a mut EventBus,
}

const PF_SCL: i32 = 16;
const UNREACHED: i32 = i32::MAX;
const UNREACHABLE: i32 = -1;
const NO_GRID: Loc = Loc { x: -1, y: -1 };

/// Terrain knowledge is stored in the remembered chunk (`src/cave-square.c:397-401`).
fn known_at(known: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square(known, grid).is_some_and(|square| i32::from(square.feat) != FEAT_NONE)
}

/// Check only remembered features and traps (`src/player-path.c:is_valid_pf:80-118`).
fn is_valid_pf(
    data: &GameData,
    known: &Chunk<Object, Monster>,
    grid: Loc,
    only_known: bool,
    forbid_traps: bool,
    trap_safe: bool,
) -> bool {
    if !known_at(known, grid) {
        return !only_known;
    }
    !square_isdamaging(data, known, grid)
        && (!forbid_traps || trap_safe || !square_isvisibletrap(known, grid))
        && (square_ispassable(data, known, grid)
            || square_iscloseddoor(data, known, grid)
            || square_isrubble(data, known, grid))
}

fn rounded_ratio(numerator: u32, denominator: u32, scale: u32) -> i32 {
    let factor = my_rational_construct(numerator, denominator);
    let mut remainder = 0;
    let adjusted = my_rational_to_uint(&factor, scale, Some(&mut remainder));
    let adjusted = i32::try_from(adjusted).unwrap_or(i32::MAX);
    adjusted.saturating_add(i32::from(remainder >= factor.d.div_ceil(2)))
}

/// Convert a penalty to movement turns (`src/player-path.c:convert_turn_penalty:125-155`).
fn movement_penalty(standard: i32, moving_energy: i32, penalty: i32) -> i32 {
    if moving_energy == standard {
        penalty
    } else if moving_energy > 0 {
        rounded_ratio(standard as u32, moving_energy as u32, penalty as u32)
    } else {
        UNREACHED
    }
}

fn action_penalty(chance: i32, denominator: i32) -> i32 {
    match chance {
        ..=0 => UNREACHED,
        chance if chance >= denominator => PF_SCL,
        _ => rounded_ratio(denominator as u32, chance as u32, PF_SCL as u32),
    }
}

pub(crate) enum DiggingTool {
    Hands,
    Weapon,
    SwapDigger,
}

/// Evaluate the single best digger without replacing the equipped object.
/// `src/player-path.c:compute_rubble_penalty:219-289`.
pub(crate) fn digging_preview(
    data: &GameData,
    state: &GameState,
    p: &mut Player,
) -> ([i32; 5], DiggingTool) {
    let equipped = equipped_item_by_slot_name(&data.bodies.slots, p, c"weapon");
    let best = player_best_digger(data, state, Some(p), false);
    let mut chances = [0; 5];
    if best == equipped || equipped.is_some_and(|id| !obj_can_takeoff(data, p.gear_object(id))) {
        calc_digging_chances(&p.state, &mut chances);
        let tool = if equipped.is_some() {
            DiggingTool::Weapon
        } else {
            DiggingTool::Hands
        };
        (chances, tool)
    } else {
        // A zero-value replacement contributes nothing when C removes the weapon slot.
        let mut weapon = Object::default();
        let mut known_weapon = Object::default();
        let known = best.and_then(|id| {
            let item = p.gear_object(id).expect("digger in gear");
            object_copy(&mut weapon, item);
            weapon.number = 1;
            let known = p
                .known_gear_slots
                .get(usize::from(item.known?.0))?
                .as_ref()?;
            object_copy(&mut known_weapon, known);
            Some(&known_weapon)
        });
        let mut preview = p.state.clone();
        preview.stat_ind[STAT_STR as usize] = 0;
        preview.stat_ind[STAT_DEX as usize] = 0;
        calc_bonuses(
            data,
            state,
            Some((&weapon, known)),
            p,
            &mut preview,
            false,
            false,
        );
        calc_digging_chances(&preview, &mut chances);
        (chances, DiggingTool::SwapDigger)
    }
}

struct TerrainPenalties {
    unlocked: i32,
    locked: i32,
    rubble: i32,
}

impl TerrainPenalties {
    /// Door and rubble penalties (`src/player-path.c:compute_unlocked_penalty:161-165`,
    /// `compute_locked_penalty:177-207`, and `compute_rubble_penalty:219-289`).
    fn for_player(data: &GameData, state: &GameState, p: &mut Player) -> Self {
        let standard = i32::from(data.constants.move_energy);
        let moving = energy_per_move(data, Some(p));
        let dark = p.state.cur_light < 1 && !flag_has(&p.state.pflags, PF_SIZE, PF_UNLIGHT);
        let lock_chance = calc_unlocking_chance(Some(p), 7, dark);
        let (chances, _) = digging_preview(data, state, p);
        let rubble_chance = chances[0];
        Self {
            unlocked: movement_penalty(standard, moving, PF_SCL),
            locked: movement_penalty(standard, moving, action_penalty(lock_chance, 100)),
            rubble: movement_penalty(standard, moving, action_penalty(rubble_chance, 1600)),
        }
    }

    fn at(&self, data: &GameData, known: &Chunk<Object, Monster>, grid: Loc) -> i32 {
        if !known_at(known, grid) || square_ispassable(data, known, grid) {
            0
        } else if square_iscloseddoor(data, known, grid) {
            if square_islockeddoor(data, known, grid) {
                self.locked
            } else {
                self.unlocked
            }
        } else if square_isrubble(data, known, grid) {
            self.rubble
        } else {
            UNREACHED
        }
    }
}

impl PfDistances {
    fn index(&self, grid: Loc) -> Option<usize> {
        (grid.x >= 0 && grid.x < self.width && grid.y >= 0 && grid.y < self.height)
            .then(|| grid_to_i(grid, self.width) as usize)
    }

    fn get(&self, grid: Loc) -> Option<i32> {
        Some(self.buffer[self.index(grid)?])
    }
}

/// Compute movement distances through the remembered cave from an interior grid.
/// Port of `src/player-path.c:prepare_pfdistances:307-468`.
pub fn prepare_pfdistances(
    game_data: &GameData,
    game_state: &GameState,
    log: &mut dyn Log,
    p: &mut Player,
    start: Loc,
    only_known: bool,
    forbid_traps: bool,
) -> Option<PfDistances> {
    let known = game_state.chunk(p.cave?)?;
    if !square_in_bounds_fully(known, start) {
        return None;
    }
    let trap_safe = player_is_trapsafe(Some(p));
    let (height, width) = (known.height, known.width);
    let mut buffer = vec![UNREACHABLE; (height * width) as usize];
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let grid = Loc { x, y };
            if is_valid_pf(game_data, known, grid, only_known, forbid_traps, trap_safe) {
                buffer[grid_to_i(grid, width) as usize] = UNREACHED;
            }
        }
    }
    let start_index = grid_to_i(start, width);
    buffer[start_index as usize] = 0;
    let penalties = TerrainPenalties::for_player(game_data, game_state, p);
    let mut pending = q_new(log, (2 * (width + height - 2)) as usize).ok()?;
    q_push_int(&mut pending, start_index);

    while q_len(&pending) > 0 {
        let index = q_pop_int(&mut pending);
        let mut grid = NO_GRID;
        i_to_grid(index, width, Some(&mut grid));
        let distance = buffer[index as usize];
        if distance >= UNREACHED - PF_SCL {
            continue;
        }
        let base = distance + PF_SCL;
        for offset in &DDGRID_DDD[..8] {
            let next = loc_sum(grid, *offset);
            let next_index = grid_to_i(next, width);
            let stored = &mut buffer[next_index as usize];
            if *stored <= base {
                continue;
            }
            let penalty = penalties.at(game_data, known, next);
            if base >= UNREACHED - penalty || *stored <= base + penalty {
                continue;
            }
            *stored = base + penalty;
            let capacity = q_size(&pending);
            if q_len(&pending) == capacity
                && capacity
                    .checked_mul(2)
                    .is_none_or(|size| q_resize(&mut pending, size))
            {
                continue;
            }
            q_push_int(&mut pending, next_index);
        }
    }
    Some(PfDistances {
        buffer,
        start,
        height,
        width,
    })
}

/// Return the rounded movement turns to a reachable grid.
/// Port of `src/player-path.c:pfdistances_to_turncount:479-489`.
pub fn pfdistances_to_turncount(a: &PfDistances, grid: Loc) -> Option<i32> {
    let distance = a.get(grid)?;
    (0..UNREACHED)
        .contains(&distance)
        .then(|| distance / PF_SCL + i32::from(distance % PF_SCL >= (PF_SCL + 1) / 2))
}

/// Trace the strictly descending distances in the pinned neighbor order.
/// `src/player-path.c:pfdistances_to_path:532-581` and `patched_distances_to_path:757-804`.
fn reverse_path(
    start: Loc,
    mut dest: Loc,
    mut distance: i32,
    distance_at: impl Fn(Loc) -> Option<i32>,
    mut step_dirs: Option<&mut Vec<i16>>,
) -> i32 {
    if let Some(steps) = step_dirs.as_deref_mut() {
        steps.clear();
    }
    let mut length = 0;
    while dest != start {
        let mut best = None;
        for (index, offset) in DDGRID_DDD[..8].iter().enumerate() {
            let neighbor = loc_sum(dest, *offset);
            if let Some(next) = distance_at(neighbor).filter(|next| *next >= 0 && *next < distance)
            {
                distance = next;
                best = Some((index, neighbor));
            }
        }
        let Some((index, neighbor)) = best else {
            if let Some(steps) = step_dirs {
                steps.clear();
            }
            return -1;
        };
        if let Some(steps) = step_dirs.as_deref_mut() {
            steps.push(10 - DDD[index]);
        }
        dest = neighbor;
        length += 1;
    }
    length
}

/// Return the steps from a computed distance map, with the first move last.
/// Port of `src/player-path.c:pfdistances_to_path:506-590`.
pub fn pfdistances_to_path(a: &PfDistances, grid: Loc, step_dirs: Option<&mut Vec<i16>>) -> i32 {
    let Some(distance) = a.get(grid).filter(|value| *value >= 0) else {
        if let Some(steps) = step_dirs {
            steps.clear();
        }
        return -1;
    };
    reverse_path(a.start, grid, distance, |at| a.get(at), step_dirs)
}

/// Drop an owned distance map.
/// Port of `src/player-path.c:release_pfdistances:595-602`.
pub fn release_pfdistances(a: Option<PfDistances>) {
    drop(a);
}

/// Row-major nearest selection with the pinned sequence of trap and knowledge policies.
/// `src/player-path.c:path_nearest_known:834-909` and `path_nearest_unknown:932-1044`.
fn nearest_path(
    data: &GameData,
    state: &GameState,
    log: &mut dyn Log,
    p: &mut Player,
    start: Loc,
    candidate: impl Fn(&Chunk<Object, Monster>, Loc) -> Option<Loc>,
) -> Option<(PfDistances, Loc)> {
    let known = state.chunk(p.cave?)?;
    let trap_safe = player_is_trapsafe(Some(p));
    for only_known in [true, false] {
        for forbid_traps in [true, false] {
            if !forbid_traps && trap_safe {
                continue;
            }
            let mut distances = None;
            let mut best = NO_GRID;
            let mut minimum = UNREACHED;
            for y in 0..known.height {
                for x in 0..known.width {
                    let grid = Loc { x, y };
                    if grid == start || !known_at(known, grid) {
                        continue;
                    }
                    let Some(dest) = candidate(known, grid) else {
                        continue;
                    };
                    if distances.is_none() {
                        distances = prepare_pfdistances(
                            data,
                            state,
                            log,
                            p,
                            start,
                            only_known,
                            forbid_traps,
                        );
                    }
                    if let Some(turns) = distances
                        .as_ref()
                        .and_then(|a| pfdistances_to_turncount(a, dest))
                    {
                        if turns > 0 && turns < minimum {
                            minimum = turns;
                            best = dest;
                        }
                    }
                }
            }
            if minimum != UNREACHED {
                return Some((distances.expect("reachable destination"), best));
            }
        }
    }
    None
}

fn write_nearest(
    found: Option<(PfDistances, Loc)>,
    dest_grid: Option<&mut Loc>,
    step_dirs: Option<&mut Vec<i16>>,
) -> i32 {
    if let Some((distances, dest)) = found {
        if let Some(grid) = dest_grid {
            *grid = dest;
        }
        return pfdistances_to_path(&distances, dest, step_dirs);
    }
    if let Some(grid) = dest_grid {
        *grid = NO_GRID;
    }
    if let Some(steps) = step_dirs {
        steps.clear();
    }
    -1
}

/// Find a reachable remembered destination satisfying the predicate.
/// Port of `src/player-path.c:path_nearest_known:834-909`.
pub fn path_nearest_known(
    game_data: &GameData,
    game_state: &GameState,
    log: &mut dyn Log,
    p: &mut Player,
    start: Loc,
    pred: &dyn Fn(&Chunk<Object, Monster>, Loc) -> bool,
    dest_grid: Option<&mut Loc>,
    step_dirs: Option<&mut Vec<i16>>,
) -> i32 {
    let found = nearest_path(game_data, game_state, log, p, start, |known, grid| {
        pred(known, grid).then_some(grid)
    });
    write_nearest(found, dest_grid, step_dirs)
}

/// Find a remembered approach to an unknown area.
/// Port of `src/player-path.c:path_nearest_unknown:932-1044`.
pub fn path_nearest_unknown(
    game_data: &GameData,
    game_state: &GameState,
    log: &mut dyn Log,
    p: &mut Player,
    start: Loc,
    dest_grid: Option<&mut Loc>,
    step_dirs: Option<&mut Vec<i16>>,
) -> i32 {
    let found = nearest_path(game_data, game_state, log, p, start, |known, grid| {
        (square_ispassable(game_data, known, grid)
            && count_neighbors(None, known, grid, &known_at, false) != 8)
            .then_some(grid)
    })
    .or_else(|| {
        nearest_path(game_data, game_state, log, p, start, |known, grid| {
            if !(square_iscloseddoor(game_data, known, grid)
                || square_isrubble(game_data, known, grid))
                || count_neighbors(None, known, grid, &known_at, false) == 8
            {
                return None;
            }
            let mut neighbor = NO_GRID;
            let count = count_neighbors(
                Some(&mut neighbor),
                known,
                grid,
                &|known, next| known_at(known, next) && square_ispassable(game_data, known, next),
                false,
            );
            (count > 0 && neighbor != start).then_some(neighbor)
        })
    });
    write_nearest(found, dest_grid, step_dirs)
}

/// Lazily initialized square blocks (`src/player-path.c:604-748`).
/// Only initialized cells are considered when reconstructing an A* path.
struct PatchedDistances {
    patches: Vec<Option<Box<[i32; PATCH_AREA]>>>,
    width_in_patches: usize,
}

const PATCH_SIDE: usize = 16;
const PATCH_AREA: usize = PATCH_SIDE * PATCH_SIDE;

impl PatchedDistances {
    fn new(height: i32, width: i32) -> Self {
        let width_in_patches = (width as usize).div_ceil(PATCH_SIDE);
        let height_in_patches = (height as usize).div_ceil(PATCH_SIDE);
        Self {
            patches: (0..width_in_patches * height_in_patches)
                .map(|_| None)
                .collect(),
            width_in_patches,
        }
    }

    fn indices(&self, grid: Loc) -> (usize, usize) {
        let (x, y) = (grid.x as usize, grid.y as usize);
        (
            y / PATCH_SIDE * self.width_in_patches + x / PATCH_SIDE,
            y % PATCH_SIDE * PATCH_SIDE + x % PATCH_SIDE,
        )
    }

    fn at_mut(&mut self, grid: Loc, init: impl Fn(Loc) -> i32) -> &mut i32 {
        let (patch, cell) = self.indices(grid);
        let block = self.patches[patch].get_or_insert_with(|| {
            let x = grid.x as usize / PATCH_SIDE * PATCH_SIDE;
            let y = grid.y as usize / PATCH_SIDE * PATCH_SIDE;
            Box::new(std::array::from_fn(|index| {
                init(Loc {
                    x: (x + index % PATCH_SIDE) as i32,
                    y: (y + index / PATCH_SIDE) as i32,
                })
            }))
        });
        &mut block[cell]
    }

    fn get(&self, grid: Loc) -> Option<i32> {
        let (patch, cell) = self.indices(grid);
        Some(self.patches.get(patch)?.as_ref()?[cell])
    }
}

fn chebyshev(from: Loc, to: Loc) -> i32 {
    (from.x - to.x).abs().max((from.y - to.y).abs())
}

/// Find a path with the pinned A* queue ordering and fallback policies.
/// Port of `src/player-path.c:find_path:1069-1340`.
pub fn find_path(
    game_data: &GameData,
    game_state: &GameState,
    log: &mut dyn Log,
    p: &mut Player,
    start: Loc,
    dest: Loc,
    mut step_dirs: Option<&mut Vec<i16>>,
) -> i32 {
    if let Some(steps) = step_dirs.as_deref_mut() {
        steps.clear();
    }
    let Some(known) = p.cave.and_then(|id| game_state.chunk(id)) else {
        return -1;
    };
    if !square_in_bounds(known, start) || !square_in_bounds(known, dest) {
        return -1;
    }
    if start == dest {
        return 0;
    }
    let trap_safe = player_is_trapsafe(Some(p));
    let mut only_known = known_at(known, start) && known_at(known, dest);
    let valid = |grid, only_known, forbid_traps| {
        is_valid_pf(game_data, known, grid, only_known, forbid_traps, trap_safe)
    };
    if !valid(dest, only_known, false) {
        return -1;
    }
    let mut forbid_traps = valid(dest, only_known, true);
    let penalties = TerrainPenalties::for_player(game_data, game_state, p);
    let Ok(mut pending) = qp_new(log, 4 * (2 + chebyshev(start, dest) as usize)) else {
        return -1;
    };

    loop {
        let mut distances = PatchedDistances::new(known.height, known.width);
        let init = |grid| {
            if square_in_bounds_fully(known, grid) && valid(grid, only_known, forbid_traps) {
                UNREACHED
            } else {
                UNREACHABLE
            }
        };
        *distances.at_mut(start, init) = 0;
        let mut grid = start;
        let mut hit_trap = false;

        loop {
            let mut queued = None;
            let base = distances
                .get(grid)
                .expect("queued grid")
                .saturating_add(PF_SCL);
            for offset in &DDGRID_DDD[..8] {
                let next = loc_sum(grid, *offset);
                if next == dest {
                    return reverse_path(
                        start,
                        dest,
                        UNREACHED,
                        |grid| {
                            square_in_bounds(known, grid)
                                .then(|| distances.get(grid))
                                .flatten()
                        },
                        step_dirs,
                    );
                }
                if !square_in_bounds(known, next) {
                    continue;
                }
                let stored = *distances.at_mut(next, init);
                if stored <= base {
                    if forbid_traps && known_at(known, next) && square_isvisibletrap(known, next) {
                        hit_trap = true;
                    }
                    continue;
                }
                let path_cost = i64::from(base) + i64::from(penalties.at(game_data, known, next));
                let priority = path_cost + i64::from(PF_SCL) * i64::from(chebyshev(next, dest));
                if path_cost >= i64::from(stored) || priority >= i64::from(UNREACHED) {
                    continue;
                }
                if let Some((previous_priority, previous_grid)) = queued {
                    let capacity = qp_size(&pending);
                    if qp_len(&pending) == capacity
                        && capacity
                            .checked_mul(2)
                            .is_none_or(|size| qp_resize(&mut pending, size, None))
                    {
                        return -1;
                    }
                    qp_push_int(&mut pending, previous_priority, previous_grid);
                }
                queued = Some((priority as i32, grid_to_i(next, known.width)));
                *distances.at_mut(next, init) = path_cost as i32;
            }

            // In the C the last viable candidate uses pushpop, which gives it
            // precedence over an equal-priority existing root.
            let index = if let Some((priority, next)) = queued {
                qp_pushpop_int(&mut pending, priority, next)
            } else if qp_len(&pending) > 0 {
                qp_pop_int(&mut pending)
            } else {
                break;
            };
            i_to_grid(index, known.width, Some(&mut grid));
        }

        if forbid_traps && !trap_safe && hit_trap {
            forbid_traps = false;
        } else if only_known {
            only_known = false;
            forbid_traps = valid(dest, false, true);
        } else {
            return -1;
        }
    }
}

/// Aim diagonally only when neither axis is at least twice as long as the other.
/// Port of `src/player-path.c:pathfind_direction_to:1347-1377`.
pub fn pathfind_direction_to(from: Loc, to: Loc) -> i32 {
    let x = i64::from(to.x) - i64::from(from.x);
    let y = i64::from(to.y) - i64::from(from.y);
    let (dx, dy) = (x.abs(), y.abs());
    match (x.signum(), y.signum()) {
        (0, 0) => DIR_NONE,
        (x, y) if dx < dy * 2 && dy < dx * 2 => (5 + x - 3 * y) as i32,
        (x, _) if dx > dy => (5 + x) as i32,
        (_, y) => (5 - 3 * y) as i32,
    }
}

const RUN_CYCLE: [i32; 17] = [1, 2, 3, 6, 9, 8, 7, 4, 1, 2, 3, 6, 9, 8, 7, 4, 1];
const RUN_HOME: [i32; 10] = [0, 8, 9, 10, 7, 0, 11, 6, 5, 4];
const PU_TORCH: u32 = 0x0000_0002;

fn offset(grid: Loc, dir: i32) -> Loc {
    loc_sum(grid, DDGRID[dir as usize])
}

fn cycle(dir: i32, shift: i32) -> i32 {
    RUN_CYCLE[(RUN_HOME[dir as usize] + shift) as usize]
}

/// Webs and remembered walls affect corridor running (see_wall).
fn see_wall(
    data: &GameData,
    actual: &Chunk<Object, Monster>,
    known: &Chunk<Object, Monster>,
    dir: i32,
    grid: Loc,
) -> bool {
    let next = offset(grid, dir);
    square_in_bounds(actual, next)
        && (square_iswebbed(data, actual, next)
            || (square_seemslikewall(data, actual, next) && known_at(known, next)))
}

/// Initialize corridor detection, including angled or blunt entrances (run_init).
fn run_init(context: &mut RunContext<'_>, run: &mut RunState, dir: i32) {
    let p = &mut context.player;
    let actual = context
        .game_state
        .chunk(context.game_state.cave.unwrap())
        .unwrap();
    let known = context.game_state.chunk(p.cave.unwrap()).unwrap();
    let wall = |dir, grid| see_wall(context.game_data, actual, known, dir, grid);
    let next = offset(p.grid, dir);
    let left = cycle(dir, 1);
    let right = cycle(dir, -1);
    let short_left = wall(left, p.grid);
    let short_right = wall(right, p.grid);
    let deep_left = !short_left && wall(left, next);
    let deep_right = !short_right && wall(right, next);

    p.upkeep.running_firststep = true;
    *run = RunState {
        cur_dir: dir,
        old_dir: dir,
        open_area: true,
        break_right: short_right || deep_right,
        break_left: short_left || deep_left,
    };
    if run.break_left && run.break_right {
        run.open_area = false;
        if dir & 1 != 0 {
            if deep_left && !deep_right {
                run.old_dir = right;
            } else if deep_right && !deep_left {
                run.old_dir = left;
            }
        } else if wall(dir, p.grid) {
            if short_left && !short_right {
                run.old_dir = cycle(dir, -2);
            } else if short_right && !short_left {
                run.old_dir = cycle(dir, 2);
            }
        }
    }
}

fn visible_object(
    context: &RunContext<'_>,
    pile: &Chunk<Object, Monster>,
    known: &Chunk<Object, Monster>,
    grid: Loc,
) -> bool {
    let mut next = square_object(pile, grid);
    while let Some(obj) = next.and_then(|id| pile.object(id)) {
        if obj.known.is_some_and(|known_obj| {
            !ignore_item_ok(
                context.game_data,
                context.game_state,
                Some(context.player),
                Some(obj),
                known.object(known_obj),
            )
        }) {
            return true;
        }
        next = obj.next;
    }
    false
}

/// Advance the corridor choice or stop due to a wall, branch, or notable grid (run_test).
fn run_test(context: &RunContext<'_>, run: &mut RunState) -> bool {
    let data = &context.game_data;
    let p = &context.player;
    let state = &context.game_state;
    let actual = state.chunk(state.cave.unwrap()).unwrap();
    let known = state.chunk(p.cave.unwrap()).unwrap();
    let prev = run.old_dir;
    let range = (prev & 1) + 1;
    let mut option = 0;
    let mut option2 = 0;

    for shift in -range..=range {
        let next_dir = cycle(prev, shift);
        let grid = offset(p.grid, next_dir);
        let remembered = known_at(known, grid);
        if monster_is_visible(square_monster(actual, grid))
            || (square_isvisibletrap(actual, grid) && !player_is_trapsafe(Some(p)))
            || visible_object(context, actual, known, grid)
            || (remembered && square_isinteresting(data, known, grid))
        {
            return true;
        }

        if !remembered || square_ispassable(data, actual, grid) {
            if run.open_area {
                continue;
            }
            if option == 0 {
                option = next_dir;
            } else if option2 != 0 || option != cycle(prev, shift - 1) {
                return true;
            } else if next_dir & 1 != 0 {
                option2 = next_dir;
            } else {
                option2 = option;
                option = next_dir;
            }
        } else if run.open_area {
            run.break_right |= shift < 0;
            run.break_left |= shift > 0;
        }
    }

    let next = offset(p.grid, prev);
    for shift in -range..=range {
        let grid = offset(next, cycle(prev, shift));
        if square_in_bounds(actual, grid) && monster_is_obvious(square_monster(actual, grid)) {
            return true;
        }
    }

    if run.open_area {
        for (shifts, own_break, other_break) in [
            (-range..0, run.break_right, run.break_left),
            (1..range + 1, run.break_left, run.break_right),
        ] {
            for shift in shifts {
                let grid = offset(p.grid, cycle(prev, shift));
                let open = !known_at(known, grid) || square_ispassable(data, actual, grid);
                if (open && own_break) || (!open && other_break) {
                    return true;
                }
            }
        }
    } else {
        if option == 0 {
            return true;
        }
        run.cur_dir = option;
        run.old_dir = if option2 == 0 { option } else { option2 };
    }

    see_wall(data, actual, known, run.cur_dir, p.grid)
}

enum PathRunStep {
    Stop,
    ClearTerrain(CmdCode),
    BeginRun,
    FollowPath,
}

fn path_run_step(context: &RunContext<'_>, dir: i32, then: Option<i32>) -> PathRunStep {
    let data = &context.game_data;
    let p = &context.player;
    let state = &context.game_state;
    let actual = state.chunk(state.cave.unwrap()).unwrap();
    let known = state.chunk(p.cave.unwrap()).unwrap();
    let fully_known =
        |grid| count_neighbors(None, actual, grid, &|_, grid| known_at(known, grid), true) == 9;
    let next = offset(p.grid, dir);
    let passable = square_ispassable(data, known, next);

    let terrain_action = if square_iscloseddoor(data, known, next) {
        Some(CmdCode::CMD_OPEN)
    } else if !passable && square_isrubble(data, known, next) {
        Some(CmdCode::CMD_TUNNEL)
    } else {
        None
    };
    if let Some(command) = terrain_action.filter(|_| fully_known(next)) {
        return PathRunStep::ClearTerrain(command);
    }
    if (known_at(known, next) && !passable)
        || monster_is_visible(square_monster(actual, next))
        || visible_object(context, known, known, next)
    {
        return PathRunStep::Stop;
    }

    if let Some(then) = then {
        let grid = offset(next, then);
        if known_at(known, grid)
            && !square_ispassable(data, known, grid)
            && ((!square_iscloseddoor(data, known, grid) && !square_isrubble(data, known, grid))
                || !fully_known(grid))
        {
            return PathRunStep::BeginRun;
        }
    }
    PathRunStep::FollowPath
}

fn disturb_run(context: &mut RunContext<'_>) {
    disturb(
        context.command_queue,
        context.event_bus,
        context.game_state,
        Some(context.player),
    );
}

fn queue_run_command(
    queue: &mut CommandQueue,
    code: CmdCode,
    background_command: i32,
    name: &std::ffi::CStr,
    value: CommandArgumentValue,
) {
    let mut command = QueuedCommand {
        code,
        background_command,
        ..QueuedCommand::default()
    };
    cmd_set_arg(&mut command, name, value);
    cmdq_push_copy(queue, command);
}

/// Advance ordinary corridor running or consume a path from the end of the step
/// array. The caller supplies movement and any side effects that may cancel the run.
/// Port of `src/player-path.c:run_step:1878-2068`.
pub fn run_step(
    context: &mut RunContext<'_>,
    run: &mut RunState,
    dir: i32,
    move_player: &mut dyn FnMut(&mut RunContext<'_>, i32, bool),
) {
    let disarm = dir != 0 && !player_is_trapsafe(Some(context.player));
    if dir != 0 {
        run_init(context, run, dir);
        if context.player.upkeep.running == 0 {
            context.player.upkeep.running = 9999;
        }
        context.player.upkeep.update |= PU_TORCH;
    } else if context.player.upkeep.steps.is_empty() {
        if run_test(context, run) {
            disturb_run(context);
            return;
        }
    } else {
        let upkeep = &context.player.upkeep;
        let count = upkeep.step_count;
        let Some(index) = count
            .checked_sub(1)
            .and_then(|index| usize::try_from(index).ok())
            .filter(|&index| index < upkeep.steps.len())
        else {
            disturb_run(context);
            return;
        };
        let next_dir = i32::from(upkeep.steps[index]);
        let then = (index > 0).then(|| i32::from(upkeep.steps[index - 1]));
        match path_run_step(context, next_dir, then) {
            PathRunStep::Stop => {
                disturb_run(context);
                return;
            }
            PathRunStep::ClearTerrain(code) => {
                let dest = context.player.upkeep.path_dest;
                disturb_run(context);
                queue_run_command(
                    context.command_queue,
                    code,
                    1,
                    c"direction",
                    CommandArgumentValue::Direction(next_dir),
                );
                queue_run_command(
                    context.command_queue,
                    CmdCode::CMD_PATHFIND,
                    0,
                    c"point",
                    CommandArgumentValue::Point(dest),
                );
                return;
            }
            PathRunStep::BeginRun => {
                context.player.upkeep.steps = Vec::new();
                run_init(context, run, next_dir);
            }
            PathRunStep::FollowPath => {
                run.cur_dir = next_dir;
                context.player.upkeep.step_count -= 1;
            }
        }
    }

    context.player.upkeep.energy_use = energy_per_move(context.game_data, Some(context.player));
    move_player(context, run.cur_dir, disarm);
    let upkeep = &mut context.player.upkeep;
    if upkeep.running != 0 {
        upkeep.running -= 1;
    }
    if upkeep.running != 0 {
        queue_run_command(
            context.command_queue,
            CmdCode::CMD_RUN,
            i32::from(!upkeep.steps.is_empty()),
            c"direction",
            CommandArgumentValue::Direction(0),
        );
    } else if !upkeep.steps.is_empty() {
        upkeep.steps = Vec::new();
    }
}
