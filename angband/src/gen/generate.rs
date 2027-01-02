#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_off, flag_on};
use crate::base::types::loc;
use crate::base::util::{quit, Log, Quit};
use crate::cave::map::{cave_illuminate, cave_known, wiz_light};
use crate::cave::square::square_in_bounds_fully;
use crate::cave::square::square_isarrivable;
use crate::cave::square::square_isempty;
use crate::cave::square::square_isvault;
use crate::cave::square::{square_allowsfeel, square_isfeel, square_isstairs, square_set_mon};
use crate::cave::{cave_free, cave_monster_max, cave_new};
use crate::data::datafile::{
    run_parser, run_parser_with_contextual_finish, FileParseError, FileParser, FileParserContext,
};
use crate::data::dungeon_profile::{
    cleanup_profile, finish_parse_profile, init_parse_profile, run_parse_profile,
};
use crate::data::room_template::{
    cleanup_room, finish_parse_room, init_parse_room, run_parse_room,
};
use crate::data::vault::{cleanup_vault, finish_parse_vault, init_parse_vault, run_parse_vault};
use crate::game::event::{event_signal_flag, event_signal_message, event_signal_string};
use crate::game::input::{check_break, get_string};
use crate::game::message::msg;
use crate::game::score::NOSCORE_JUMPING;
use crate::game::world::{is_daytime, level_by_depth};
use crate::gen::cave::{arena_gen, town_gen};
use crate::gen::chunk::{chunk_find_name, chunk_validate_objects};
use crate::gen::util::uncreate_artifacts;
use crate::list::options::{
    OPT_BIRTH_FORCE_DESCEND, OPT_BIRTH_LEVELS_PERSIST, OPT_BIRTH_LOSE_ARTS, OPT_CHEAT_ROOM,
};
use crate::list::square_flags::{
    SQUARE_FEEL, SQUARE_MON_RESTRICT, SQUARE_WALL_INNER, SQUARE_WALL_OUTER, SQUARE_WALL_SOLID,
};
use crate::list::terrain::{FEAT_LESS, FEAT_MORE};
use crate::mon::make::{compact_monsters, wipe_mon_list};
use crate::mon::types::Monster;
use crate::obj::types::Object;
use crate::player::quest::is_quest;
use crate::player::types::{ChunkId, Player};
use crate::types::cave::{Chunk, Connector, SQUARE_SIZE};
use crate::types::event::GameEventType;
use crate::types::misc::{AngbandConstants, CaveBuilder, ConnectorId, DunData, Loc};
use crate::types::slots;
use crate::types::state::{
    ChunkList, CommandQueue, EventBus, GameData, GameState, Messages, Paths, Rng, Ui, VariadicArg,
};
use crate::types::target::Target;
use std::ffi::CStr;

/// Owned data from the three template parsers in `src/generate.c:641-659`.
pub struct TemplateTables {
    pub profiles: Vec<crate::types::misc::CaveProfile>,
    pub rooms: crate::data::room_template::RoomTemplates,
    pub vaults: crate::data::vault::Vaults,
}

/// Port of `src/generate.c:run_template_parser:641-659`.
pub fn run_template_parser(
    constants: &mut AngbandConstants,
    event_bus: &mut EventBus,
    context: &mut FileParserContext<'_>,
) -> Result<TemplateTables, Quit> {
    event_signal_message(
        event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Initializing arrays... (dungeon profiles)"),
    );
    let profiles = run_parser_with_contextual_finish(
        c"dungeon_profile",
        init_parse_profile,
        run_parse_profile,
        context,
        |p, _| finish_parse_profile(p, constants),
    );
    let profiles = finish_template_load(profiles, context, c"Cannot initialize dungeon profiles")?;

    event_signal_message(
        event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Initializing arrays... (room templates)"),
    );
    let room_parser = FileParser {
        name: c"room_template",
        init: init_parse_room,
        run: run_parse_room,
        finish: finish_parse_room,
        cleanup: cleanup_room,
    };
    let rooms = run_parser(&room_parser, context);
    let rooms = finish_template_load(rooms, context, c"Cannot initialize room templates")?;

    event_signal_message(
        event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Initializing arrays... (vaults)"),
    );
    let vaults = run_parser_with_contextual_finish(
        c"vault",
        || init_parse_vault(constants),
        run_parse_vault,
        context,
        |p, _| finish_parse_vault(p),
    );
    let vaults = finish_template_load(vaults, context, c"Cannot initialize vaults")?;
    Ok(TemplateTables {
        profiles,
        rooms,
        vaults,
    })
}

fn finish_template_load<T>(
    result: Result<T, FileParseError>,
    context: &mut FileParserContext<'_>,
    error: &CStr,
) -> Result<T, Quit> {
    match result {
        Ok(data) => Ok(data),
        Err(FileParseError::Parse(_)) => Err(quit(context.log, Some(error))),
        Err(FileParseError::Quit(request)) => Err(request),
    }
}

/// Port of `src/generate.c:cleanup_template_parser:665-670`.
pub fn cleanup_template_parser(data: &mut TemplateTables) {
    cleanup_profile(&mut data.profiles);
    cleanup_room(&mut data.rooms);
    cleanup_vault(&mut data.vaults);
}

/// Locate the first matching profile in the loaded table.
/// Port of `src/generate.c:find_cave_profile:768-781`.
fn find_cave_profile(game_data: &crate::types::state::GameData, name: &CStr) -> Option<usize> {
    game_data
        .cave_profiles
        .iter()
        .take(usize::from(game_data.constants.profile_max))
        .position(|profile| profile.name.as_deref() == Some(name))
}

/// Return the index for a profile name or -1 if the name is absent.
/// Port of `src/generate.c:get_level_profile_index_from_name:1683-1688`.
pub fn get_level_profile_index_from_name(
    game_data: &mut crate::types::state::GameData,
    name: Option<&CStr>,
) -> i32 {
    name.and_then(|name| find_cave_profile(game_data, name))
        .map_or(-1, |index| index as i32)
}

/// Return the name at a valid index in the loaded catalogue.
/// Port of `src/generate.c:get_level_profile_name_from_index:1695-1699`.
pub fn get_level_profile_name_from_index(
    game_data: &crate::types::state::GameData,
    i: i32,
) -> Option<&CStr> {
    let index = usize::try_from(i).ok()?;
    if index >= usize::from(game_data.constants.profile_max) {
        return None;
    }
    game_data.cave_profiles.get(index)?.name.as_deref()
}

/// Release the owned scratch data for a level generation attempt.
/// Port of `src/generate.c:cleanup_dun_data:1054-1076`.
fn cleanup_dun_data(workspace: crate::types::misc::DunData, connectors: &mut [Option<Connector>]) {
    for head in [
        workspace.join,
        workspace.one_off_above,
        workspace.one_off_below,
    ] {
        crate::cave::cave_connectors_free(connectors, head);
    }
}

#[test]
fn dungeon_generation_cleanup_matches_pinned_c() {
    use crate::types::misc::DunData;
    use std::fmt::Write;

    let mut output = String::new();
    for scenario in 0..3 {
        let mut connectors: Vec<_> = (0..8)
            .map(|index| {
                Some(Connector {
                    grid: loc(index, index + 1),
                    feat: 0,
                    info: [0; SQUARE_SIZE],
                    next: None,
                })
            })
            .collect();
        let mut workspace = DunData::default();
        if scenario >= 1 {
            workspace.join = Some(ConnectorId(0));
            connectors[0].as_mut().unwrap().next = Some(ConnectorId(3));
            workspace.cent = vec![loc(1, 2)];
            workspace.ent_n = vec![1, 0, 0];
            workspace.ent = vec![vec![loc(2, 1)], Vec::new(), Vec::new()];
        }
        if scenario == 2 {
            workspace.one_off_above = Some(ConnectorId(2));
            workspace.one_off_below = Some(ConnectorId(5));
            connectors[5].as_mut().unwrap().next = Some(ConnectorId(6));
            workspace.ent2room = vec![vec![0, 1], vec![1, 0]];
            workspace.door = vec![loc(2, 2)];
            workspace.wall = vec![loc(3, 3)];
            workspace.tunn = vec![loc(4, 4)];
        }
        cleanup_dun_data(workspace, &mut connectors);
        write!(output, "{scenario}").unwrap();
        for entry in connectors {
            let grid = entry.map_or(-1, |connector| connector.grid.y);
            write!(output, "\t{grid}").unwrap();
        }
        writeln!(output).unwrap();
    }
    let pinned = include_str!("../../../parity/tests/fixtures/generation-workspace-cleanup.tsv");
    assert_eq!(output, pinned);
}

/// Store a live level or a terrain-only copy under its world name.
/// Port of `src/generate.c:cave_store:1018-1035`.
fn cave_store(
    game_data: &GameData,
    game_state: &mut GameState,
    chunk_list: &mut ChunkList,
    source: ChunkId,
    known: bool,
    keep_all: bool,
) -> Option<ChunkId> {
    use crate::game::world::level_by_depth;
    use crate::gen::chunk::{chunk_list_add, chunk_write};

    let depth = game_state.chunk(source)?.depth;
    let level = level_by_depth(game_data, depth)?;
    let mut name = level.name.to_str().ok()?.to_owned();
    if known {
        name.push_str(" known");
    }
    chunk_list.ids.try_reserve(1).ok()?;
    let stored = if keep_all {
        source
    } else {
        chunk_write(game_data, game_state, source)?
    };
    let turn = game_state.turn;
    let chunk = game_state
        .chunk_mut(stored)
        .expect("the stored level exists");
    chunk.name = Some(name);
    chunk.turn = turn;
    chunk_list_add(chunk_list, stored);
    Some(stored)
}

#[test]
fn saved_level_registration_matches_pinned_c() {
    use crate::base::bitflag::{flag_has, flag_on};
    use crate::data::world::WorldLevel;
    use crate::gen::chunk::{chunk_find_name, chunk_list_add};
    use crate::list::square_flags::SQUARE_GLOW;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_PERM};
    use std::fmt::Write;

    fn write_chunk(output: &mut String, tag: &str, chunk: &Chunk<Object, Monster>) {
        writeln!(
            output,
            "{tag}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            chunk.name.as_deref().unwrap(),
            chunk.height,
            chunk.width,
            chunk.depth,
            chunk.turn,
            chunk.mon_cnt,
            chunk.obj_rating,
        )
        .unwrap();
        for (y, row) in chunk.squares.iter().enumerate() {
            for (x, sq) in row.iter().enumerate() {
                let glow = flag_has(&sq.info, SQUARE_SIZE, SQUARE_GLOW);
                writeln!(
                    output,
                    "S\t{x}\t{y}\t{}\t{}\t{}",
                    sq.feat,
                    sq.mon,
                    u8::from(glow)
                )
                .unwrap();
            }
        }
    }

    let mut actual = String::new();
    let mut data = GameData::default();
    data.constants.level_monster_max = 8;
    data.world.push(WorldLevel {
        depth: 8,
        name: c"lower hall".to_owned(),
        up: None,
        down: None,
    });
    for (known, keep_all) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut game = GameState {
            turn: 100,
            ..GameState::default()
        };
        let mut list = ChunkList::default();
        let first = cave_new(&data, &mut game, 1, 1).unwrap();
        game.chunk_mut(first).unwrap().name = Some("staging".to_owned());
        chunk_list_add(&mut list, first);
        let source = cave_new(&data, &mut game, 3, 4).unwrap();
        let original = game.chunk_mut(source).unwrap();
        original.name = Some("old name".to_owned());
        original.depth = 8;
        original.mon_cnt = 1;
        original.obj_rating = 900;
        for (y, row) in original.squares.iter_mut().enumerate() {
            for (x, sq) in row.iter_mut().enumerate() {
                sq.feat = if (x + y) % 2 == 0 {
                    FEAT_PERM
                } else {
                    FEAT_FLOOR
                } as u8;
                if x == y {
                    flag_on(&mut sq.info, SQUARE_SIZE, SQUARE_GLOW);
                }
            }
        }
        original.squares[1][2].mon = 3;
        game.turn = 682;
        let stored = cave_store(&data, &mut game, &mut list, source, known, keep_all).unwrap();
        let name = if known {
            c"lower hall known"
        } else {
            c"lower hall"
        };
        assert_eq!(chunk_find_name(&list, &game, Some(name)), Some(stored));
        writeln!(
            actual,
            "C\t{}\t{}\t{}\t{}\t{}\t{}",
            u8::from(known),
            u8::from(keep_all),
            list.ids.len(),
            u8::from(stored == source),
            u8::from(list.ids[0] == first),
            u8::from(list.ids[1] == stored),
        )
        .unwrap();
        write_chunk(&mut actual, "stored", game.chunk(stored).unwrap());
        write_chunk(&mut actual, "source", game.chunk(source).unwrap());
    }
    let expected = include_str!("../../../parity/tests/fixtures/saved-level-registration.tsv");
    assert_eq!(actual, expected);
}

/// Move the player to a usable grid after a level change.
///
/// As in C, the scan after the random attempts never ends when its start lies on
/// the last row or column and no floor outside a vault exists (defect 8 of
/// docs/DEFECTS.md).
/// Rust ownership signature.
/// Port of `src/generate.c:sanitize_player_loc:1267-1341`.
pub fn sanitize_player_loc(
    game_data: &GameData,
    c: &Chunk<Object, Monster>,
    player: &mut Player,
    rng: &mut Rng,
) {
    // Direct transfer if the target location is teleportable.
    if square_in_bounds_fully(c, player.grid)
        && square_isarrivable(game_data, c, player.grid)
        && !square_isvault(c, player.grid)
    {
        return;
    }

    // A bunch of random locations.
    for _ in 0..1000 {
        let tx = rng.randint0(c.width - 1) + 1;
        let ty = rng.randint0(c.height - 1) + 1;
        if square_isempty(game_data, c, loc(tx, ty)) && !square_isvault(c, loc(tx, ty)) {
            player.grid = loc(tx, ty);
            return;
        }
    }

    // Scan every grid from a random start, remembering a vault grid.
    let (mut vx, mut vy) = (1, 1);
    let ix = rng.randint0(c.width - 1) + 1;
    let iy = rng.randint0(c.height - 1) + 1;
    let next = |mut tx: i32, mut ty: i32| {
        tx += 1;
        if tx >= c.width - 1 {
            tx = 1;
            ty += 1;
            if ty >= c.height - 1 {
                ty = 1;
            }
        }
        (tx, ty)
    };
    let (mut tx, mut ty) = next(ix, iy);
    loop {
        if square_isempty(game_data, c, loc(tx, ty)) {
            if !square_isvault(c, loc(tx, ty)) {
                player.grid = loc(tx, ty);
                return;
            }
            (vx, vy) = (tx, ty);
        }
        if tx == ix && ty == iy {
            break;
        }
        (tx, ty) = next(tx, ty);
    }
    player.grid = loc(vx, vy);
}

#[cfg(test)]
#[test]
fn relocation_fallback_matches_the_pinned_c_where_it_returns() {
    use crate::base::bitflag::flag_on;
    use crate::list::square_flags::SQUARE_VAULT;
    use crate::list::terrain::FEAT_FLOOR;
    use crate::list::terrain_flags::{TF_FLOOR, TF_PASSABLE};
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::trap::TrapKind;

    let mut game_data = GameData {
        features: vec![Feature::default(); crate::list::terrain::FEAT_COUNT],
        ..GameData::default()
    };
    let floor = &mut game_data.features[FEAT_FLOOR as usize];
    for flag in [TF_FLOOR, TF_PASSABLE] {
        flag_on(&mut floor.flags, TF_SIZE, flag);
    }
    game_data.constants.level_monster_max = 4;
    game_data.traps.records = vec![
        TrapKind::default(),
        TrapKind {
            name: Some(c"web".into()),
            desc: Some(c"web".into()),
            tidx: 1,
            ..TrapKind::default()
        },
    ];
    game_data.constants.trap_max = 2;

    let mut actual = String::new();
    for seed in [0, 1] {
        // The probe's chunk: one floor grid in the middle, in a vault unless
        // the seed is zero.
        let mut game_state = GameState::default();
        let ChunkId(id) = cave_new(&game_data, &mut game_state, 5, 5).expect("a chunk");
        let chunk = game_state.chunk_mut(ChunkId(id)).expect("the new chunk");
        chunk.squares[2][2].feat = FEAT_FLOOR as u8;
        let mut player = Player::default();
        let mut rng = Rng::default();
        let (mut x, mut y) = (0, 0);
        if seed == 0 {
            player.grid = loc(2, 2);
        } else {
            flag_on(&mut chunk.squares[2][2].info, SQUARE_SIZE, SQUARE_VAULT);
            rng.rand_quick = true;
            rng.rand_value = seed;
            for _ in 0..2000 {
                rng.randint0(4);
            }
            x = rng.randint0(4) + 1;
            y = rng.randint0(4) + 1;
            rng.rand_value = seed;
        }
        sanitize_player_loc(&game_data, chunk, &mut player, &mut rng);
        actual.push_str(&format!(
            "{seed}\t{x}\t{y}\treturned\t{}\t{}\n",
            player.grid.x, player.grid.y
        ));
    }
    let expected: String =
        include_str!("../../../parity/tests/fixtures/relocation-fallback-defect.tsv")
            .lines()
            .filter(|line| line.contains("returned"))
            .map(|line| format!("{line}\n"))
            .collect();
    assert_eq!(actual, expected);
}

/// Prepare the next town or a new arena on the ordinary level-entry route.
/// Port of the town and new arena paths in `src/generate.c:prepare_next_level:1390-1639`.
pub fn prepare_next_level(
    paths: &Paths,
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    chunk_list: &mut ChunkList,
    target: &mut Target,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    seasonal_allowed: bool,
) -> Result<(), Quit> {
    let arena = player.upkeep.arena_level;
    let persist = arena || player.opts.opt[OPT_BIRTH_LEVELS_PERSIST as usize];
    let active = game_state
        .character_dungeon
        .then(|| game_state.cave.expect("the active level"));
    if active
        .and_then(|id| game_state.chunk(id))
        .and_then(|level| level.name.as_deref())
        == Some("arena")
    {
        return Err(quit(
            log,
            Some(c"Returning from an arena requires saved-level relocation."),
        ));
    }
    if !arena && player.depth != 0 {
        return Err(quit(
            log,
            Some(c"Only town and new arena preparation is available."),
        ));
    }
    let depth = i32::from(player.depth);
    if persist {
        let saved = level_by_depth(game_data, depth)
            .and_then(|level| chunk_find_name(chunk_list, game_state, Some(&level.name)));
        if saved.is_some() && saved != game_state.cave {
            return Err(quit(
                log,
                Some(c"Restoring a persistent level requires player relocation."),
            ));
        }
    }
    if let Some(old) = active {
        let known = player.cave.expect("the remembered level");
        let previous = game_state.chunk(old).expect("the active level");
        if persist {
            chunk_list
                .ids
                .try_reserve(2)
                .map_err(|_| quit(log, Some(c"Out of memory!")))?;
            compact_monsters(
                paths,
                game_data,
                player,
                rng,
                messages,
                command_queue,
                event_bus,
                target,
                game_state,
                ui,
                log,
                old,
                0,
            );
            if !arena {
                let old = game_state.chunk_mut(old).expect("the active level");
                square_set_mon(old, player.grid, 0);
            }
            cave_store(game_data, game_state, chunk_list, old, false, true)
                .and_then(|_| cave_store(game_data, game_state, chunk_list, known, true, true))
                .ok_or_else(|| quit(log, Some(c"Could not store the previous level.")))?;
        } else {
            if previous.depth == 0
                && chunk_find_name(chunk_list, game_state, Some(c"Town")).is_none()
            {
                cave_store(game_data, game_state, chunk_list, old, false, false)
                    .ok_or_else(|| quit(log, Some(c"Could not store the town.")))?;
            }
            forget_cave(
                game_data, game_state, player, rng, messages, event_bus, target,
            );
        }
    }

    let (mut height, mut width) = if arena { (6, 6) } else { (0, 0) };
    if persist && !arena {
        for (offset, above) in [(-1, true), (1, false)] {
            if let Some(neighbor) = level_by_depth(game_data, depth + offset)
                .and_then(|level| chunk_find_name(chunk_list, game_state, Some(&level.name)))
                .and_then(|id| game_state.chunk(id))
            {
                get_min_level_size(
                    &game_state.connectors,
                    neighbor,
                    &mut height,
                    &mut width,
                    above,
                );
            }
        }
    }
    let generated = cave_generate(
        paths,
        game_data,
        game_state,
        player,
        chunk_list,
        target,
        rng,
        messages,
        command_queue,
        event_bus,
        ui,
        log,
        height,
        width,
        seasonal_allowed,
    )?;
    game_state.cave = Some(generated);
    event_signal_flag(event_bus, GameEventType::EVENT_GEN_LEVEL_END, true);
    if player.depth == 0 {
        cave_known(game_data, game_state, player);
        if persist {
            let daytime = is_daytime(game_data, game_state);
            cave_illuminate(game_data, game_state, player, generated, daytime);
        }
    }
    player.noise_grid = Loc::default();
    game_state.character_dungeon = true;
    Ok(())
}

/// Allocate an empty remembered level with room for its actual level's objects.
fn allocate_known_cave(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &mut Player,
    actual: ChunkId,
    log: &mut dyn Log,
) -> Result<(), Quit> {
    let chunk = game_state.chunk(actual).expect("the generated level");
    let (height, width, depth, obj_max) = (chunk.height, chunk.width, chunk.depth, chunk.obj_max);
    let known = cave_new(game_data, game_state, height, width)
        .ok_or_else(|| quit(log, Some(c"Out of memory!")))?;
    let memory = game_state
        .chunk_mut(known)
        .expect("the new remembered level");
    let slots = usize::from(obj_max) + 1;
    if memory
        .objects
        .try_reserve(slots.saturating_sub(memory.objects.len()))
        .is_err()
    {
        cave_free(game_state, Some(player), known);
        return Err(quit(log, Some(c"Out of memory!")));
    }
    memory.depth = depth;
    memory.obj_max = obj_max;
    memory.objects.resize_with(slots, || None);
    player.cave = Some(known);
    Ok(())
}

/// Run generation for the M6 builders and return the new actual level.
/// Port of the town and arena paths in `src/generate.c:cave_generate:1088-1265`.
fn cave_generate(
    paths: &Paths,
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    chunk_list: &mut ChunkList,
    target: &mut Target,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    height: i32,
    width: i32,
    seasonal_allowed: bool,
) -> Result<ChunkId, Quit> {
    if player.upkeep.arena_level {
        event_signal_string(
            event_bus,
            GameEventType::EVENT_GEN_LEVEL_START,
            Some("arena"),
        );
        let arena = arena_gen(
            game_data,
            game_state,
            player,
            rng,
            messages,
            command_queue,
            event_bus,
            height,
            width,
        )
        .ok_or_else(|| quit(log, Some(c"Could not generate the arena.")))?;
        if let Err(request) = allocate_known_cave(game_data, game_state, player, arena, log) {
            cave_free(game_state, Some(player), arena);
            return Err(request);
        }
        // The old level stays active until the caller installs the arena.
        wiz_light(
            game_data, game_state, rng, messages, event_bus, arena, player, false,
        );
        game_state.chunk_mut(arena).expect("the new arena").turn = game_state.turn;
        return Ok(arena);
    }

    for _ in 0..100 {
        check_break(ui, false, 0);
        game_state.character_dungeon = false;
        let depth = i32::from(player.depth);
        let mut workspace = DunData {
            quest: is_quest(game_data, Some(player), depth),
            persist: player.opts.opt[OPT_BIRTH_LEVELS_PERSIST as usize],
            forced_descent: player.opts.opt[OPT_BIRTH_FORCE_DESCEND as usize],
            ..DunData::default()
        };
        let attempt = (|| {
            if workspace.persist {
                get_join_info(
                    game_data,
                    game_state,
                    chunk_list,
                    log,
                    depth,
                    &mut workspace,
                )?;
            }
            let index = choose_profile(game_data, player, rng, ui, log)?;
            let profile = &game_data.cave_profiles[index];
            event_signal_string(
                event_bus,
                GameEventType::EVENT_GEN_LEVEL_START,
                profile.name.as_deref().and_then(|name| name.to_str().ok()),
            );
            if profile.builder != Some(CaveBuilder::Town) {
                return Err(quit(
                    log,
                    Some(c"Only the town generation builder is available."),
                ));
            }
            let streamers = profile.str.clone();
            let mut reason = None;
            let town = town_gen(
                paths,
                game_data,
                game_state,
                player,
                &streamers,
                chunk_list,
                rng,
                messages,
                command_queue,
                event_bus,
                log,
                height,
                width,
                Some(&mut reason),
                seasonal_allowed,
            )?;
            let failure = if let Some(town) = town {
                if let Err(request) = finish_town_terrain(game_data, game_state, town, log) {
                    cave_clear(game_data, game_state, target, player, town);
                    return Err(request);
                }
                let actual = game_state.chunk(town).expect("the generated town");
                (cave_monster_max(actual) >= i32::from(game_data.constants.level_monster_max))
                    .then_some(c"too many monsters")
            } else {
                Some(reason.unwrap_or(c"unspecified level builder failure"))
            };
            if let Some(reason) = failure {
                if player.opts.opt[OPT_CHEAT_ROOM as usize] {
                    msg(
                        messages,
                        event_bus,
                        Some(c"Generation restarted: %s."),
                        &[VariadicArg::Text(reason.to_owned())],
                    );
                }
                if let Some(town) = town {
                    let chunk = game_state.chunks[town.0]
                        .as_ref()
                        .expect("the generated town");
                    uncreate_artifacts(game_data, &mut game_state.artifact_upkeep, chunk);
                    cave_clear(game_data, game_state, target, player, town);
                }
                event_signal_flag(event_bus, GameEventType::EVENT_GEN_LEVEL_END, false);
                return Ok(None);
            }
            Ok(town)
        })();
        cleanup_dun_data(workspace, &mut game_state.connectors);
        let Some(town) = attempt? else { continue };

        let actual = game_state.chunk_mut(town).expect("the generated town");
        actual.feeling = calc_obj_feeling(actual, player) + calc_mon_feeling(actual);
        chunk_validate_objects(actual);
        if let Err(request) = allocate_known_cave(game_data, game_state, player, town, log) {
            cave_clear(game_data, game_state, target, player, town);
            return Err(request);
        }
        if player.upkeep.light_level {
            wiz_light(
                game_data, game_state, rng, messages, event_bus, town, player, false,
            );
            player.upkeep.light_level = false;
        }
        game_state.chunk_mut(town).expect("the generated town").turn = game_state.turn;
        return Ok(town);
    }
    Err(quit(log, Some(c"cave_generate() failed 100 times!")))
}

/// Mark the hidden squares that reveal the feeling of a new level.
/// Port of `src/generate.c:place_feeling:677-704`.
fn place_feeling(game_data: &GameData, rng: &mut Rng, chunk: &mut Chunk<Object, Monster>) {
    for _ in 0..game_data.constants.feeling_total {
        for _ in 0..500 {
            // Evaluate loc's arguments in the pinned C compiler's order.
            let y = rng.randint0(chunk.height);
            let x = rng.randint0(chunk.width);
            let grid = loc(x, y);
            if square_allowsfeel(game_data, chunk, grid) && !square_isfeel(chunk, grid) {
                flag_on(
                    &mut chunk.squares[y as usize][x as usize].info,
                    SQUARE_SIZE,
                    SQUARE_FEEL,
                );
                break;
            }
        }
    }
    chunk.feeling_squares = 0;
}

/// Test whether the depth and the next random draw allow a labyrinth.
/// Port of `src/generate.c:labyrinth_check:788-808`.
fn labyrinth_check(rng: &mut Rng, depth: i32) -> bool {
    if depth < 13 {
        return false;
    }
    let bonuses = [3, 5, 7, 11, 13]
        .iter()
        .filter(|&&divisor| depth % divisor == 0)
        .count();
    rng.randint0(100) < 2 + bonuses as i32
}

/// Choose the catalogue profile and leave the generator at its next C draw.
/// Port of `src/generate.c:choose_profile:814-889`.
fn choose_profile(
    game_data: &GameData,
    player: &mut Player,
    rng: &mut Rng,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
) -> Result<usize, Quit> {
    let moria = find_cave_profile(game_data, c"moria");
    let labyrinth = find_cave_profile(game_data, c"labyrinth");
    let special_allowed = |index: Option<usize>| {
        index.is_some_and(|index| {
            let allocation = game_data.cave_profiles[index].alloc;
            allocation > 0 || allocation == -1
        })
    };

    if player.noscore & NOSCORE_JUMPING != 0 {
        player.noscore &= !NOSCORE_JUMPING;
        let mut name = [0; 30];
        let length = name.len();
        if get_string(ui, Some(c"Profile name (eg classic): "), &mut name, length) {
            if let Some(index) = CStr::from_bytes_until_nul(&name)
                .ok()
                .and_then(|name| find_cave_profile(game_data, name))
            {
                return Ok(index);
            }
        }
    }

    let depth = i32::from(player.depth);
    let profile = if depth == 0 {
        find_cave_profile(game_data, c"town")
    } else if is_quest(game_data, Some(player), depth) {
        find_cave_profile(game_data, c"classic")
    } else if labyrinth_check(rng, depth) && special_allowed(labyrinth) {
        labyrinth
    } else if (10..40).contains(&depth) && rng.one_in_(40) && special_allowed(moria) {
        moria
    } else {
        let mut selected = None;
        let mut total = 0;
        for (index, candidate) in game_data
            .cave_profiles
            .iter()
            .take(usize::from(game_data.constants.profile_max))
            .enumerate()
        {
            if candidate.alloc <= 0 || depth < candidate.min_level {
                continue;
            }
            total += candidate.alloc;
            if rng.randint0(total) < candidate.alloc {
                selected = Some(index);
            }
        }
        selected.or_else(|| find_cave_profile(game_data, c"classic"))
    };
    profile.ok_or_else(|| quit(log, Some(c"Failed to find cave profile!")))
}

#[test]
fn generation_profile_choice_matches_pinned_c() {
    use crate::game::score::NOSCORE_DEBUG;
    use crate::player::types::Quest;
    use crate::types::misc::CaveProfile;

    struct ProfilePrompt {
        mode: i32,
        calls: usize,
    }

    impl Ui for ProfilePrompt {
        fn get_string(&mut self, prompt: Option<&CStr>, buf: &mut [u8], len: usize) -> bool {
            assert_eq!(prompt, Some(c"Profile name (eg classic): "));
            assert_eq!(len, 30);
            assert_eq!(buf, &[0; 30]);
            self.calls += 1;
            match self.mode {
                1 | 3 => buf[..5].copy_from_slice(b"deep\0"),
                2 => buf[..5].copy_from_slice(b"Deep\0"),
                _ => {}
            }
            self.mode != 3
        }
    }

    struct DefaultUi;
    impl Ui for DefaultUi {}

    #[derive(Default)]
    struct QuitLog(Option<std::ffi::CString>);
    impl Log for QuitLog {
        fn quit_aux(&mut self, text: Option<&CStr>) {
            self.0 = text.map(CStr::to_owned);
        }

        fn plog_aux(&mut self, _text: &CStr) -> bool {
            true
        }
    }

    let catalogue = [
        (c"town", 0, 0),
        (c"classic", 2, 1),
        (c"moria", -1, 10),
        (c"labyrinth", -1, 13),
        (c"alternate", 5, 8),
        (c"deep", 11, 22),
        (c"deep", 6, 15_000),
    ];
    let mut rng = Rng::default();
    let mut log = QuitLog::default();
    for row in include_str!("../../../parity/tests/fixtures/generation-profiles.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        match fields.as_slice() {
            [scenario @ ("missing-town" | "missing-classic"), expected] => {
                let depth = if *scenario == "missing-town" { 0 } else { 13 };
                let mut player = Player {
                    depth,
                    quests: vec![Quest {
                        level: depth as u8,
                        ..Quest::default()
                    }],
                    ..Player::default()
                };
                let result = choose_profile(
                    &GameData::default(),
                    &mut player,
                    &mut rng,
                    &mut DefaultUi,
                    &mut log,
                );
                let expected = std::ffi::CString::new(*expected).unwrap();
                assert_eq!(result, Err(Quit::Fatal(expected.clone())), "{row}");
                assert_eq!(log.0.take(), Some(expected), "{row}");
            }
            [method @ ("hook" | "no-hook"), accepted, expected] => {
                struct DirectInput;
                impl Ui for DirectInput {
                    fn get_string(
                        &mut self,
                        prompt: Option<&CStr>,
                        buf: &mut [u8],
                        len: usize,
                    ) -> bool {
                        assert!(prompt.is_none());
                        assert_eq!(len, 9);
                        assert_eq!(CStr::from_bytes_until_nul(buf).unwrap(), c"default");
                        buf[..8].copy_from_slice(b"entered\0");
                        true
                    }
                }
                let mut buf = *b"default\0\0";
                let result = if *method == "hook" {
                    get_string(&mut DirectInput, None, &mut buf, 9)
                } else {
                    get_string(&mut DefaultUi, Some(c"Ignored"), &mut buf, 9)
                };
                assert_eq!(u8::from(result).to_string(), *accepted, "{row}");
                assert_eq!(
                    CStr::from_bytes_until_nul(&buf).unwrap().to_bytes(),
                    expected.as_bytes(),
                    "{row}"
                );
            }
            [seed, depth, catalog, quest, prompt, index, flags, calls, next] => {
                let mut data = GameData {
                    cave_profiles: catalogue
                        .iter()
                        .map(|(name, alloc, min_level)| CaveProfile {
                            name: Some((*name).to_owned()),
                            alloc: *alloc,
                            min_level: *min_level,
                            ..CaveProfile::default()
                        })
                        .collect(),
                    ..GameData::default()
                };
                data.constants.profile_max = catalogue.len() as u16;
                match *catalog {
                    "0" => {}
                    "1" => {
                        data.cave_profiles[2].alloc = 0;
                        data.cave_profiles[3].alloc = 0;
                    }
                    "2" => {
                        data.cave_profiles[2].alloc = 7;
                        data.cave_profiles[3].alloc = 3;
                    }
                    "3" => data
                        .cave_profiles
                        .iter_mut()
                        .for_each(|profile| profile.alloc = 0),
                    "4" => data.constants.profile_max = 2,
                    _ => panic!("Invalid catalogue in {row}"),
                }
                let depth: i16 = depth.parse().unwrap();
                let mode: i32 = prompt.parse().unwrap();
                let mut player = Player {
                    depth,
                    quests: vec![Quest {
                        level: if *quest == "1" { depth as u8 } else { 0 },
                        ..Quest::default()
                    }],
                    noscore: NOSCORE_DEBUG | if mode > 0 { NOSCORE_JUMPING } else { 0 },
                    ..Player::default()
                };
                rng.rand_value = seed.parse().unwrap();
                let mut default_ui = DefaultUi;
                let mut frontend = ProfilePrompt { mode, calls: 0 };
                let ui: &mut dyn Ui = if mode == 5 {
                    &mut default_ui
                } else {
                    &mut frontend
                };
                let actual = choose_profile(&data, &mut player, &mut rng, ui, &mut log).unwrap();
                assert_eq!(actual, index.parse::<usize>().unwrap(), "{row}");
                assert_eq!(player.noscore, flags.parse::<u16>().unwrap(), "{row}");
                assert_eq!(frontend.calls, calls.parse::<usize>().unwrap(), "{row}");
                assert_eq!(rng.randint0(100_000), next.parse::<i32>().unwrap(), "{row}");
            }
            _ => panic!("Invalid fixture row {row}"),
        }
    }
}

#[test]
fn generation_random_decisions_match_pinned_c() {
    use crate::list::terrain::{FEAT_FLOOR, FEAT_LAVA, FEAT_MAX, FEAT_PERM};
    use crate::list::terrain_flags::{TF_FIERY, TF_PASSABLE};
    use crate::types::cave::{Feature, TF_SIZE};
    use std::fmt::Write;

    let mut actual = String::new();
    let mut rng = Rng::default();
    for seed in [0, 1, 2, 3, 4, 17, 47, 12345] {
        for depth in [0, 12, 13, 14, 15, 20, 22, 101, 105, 15015] {
            rng.rand_value = seed;
            let allowed = labyrinth_check(&mut rng, depth);
            let next = rng.randint0(100_000);
            writeln!(actual, "L\t{seed}\t{depth}\t{}\t{next}", u8::from(allowed)).unwrap();
        }
    }

    let mut data = GameData {
        features: vec![Feature::default(); FEAT_MAX as usize],
        ..GameData::default()
    };
    data.constants.level_monster_max = 4;
    flag_on(
        &mut data.features[FEAT_FLOOR as usize].flags,
        TF_SIZE,
        TF_PASSABLE,
    );
    flag_on(
        &mut data.features[FEAT_LAVA as usize].flags,
        TF_SIZE,
        TF_PASSABLE,
    );
    flag_on(
        &mut data.features[FEAT_LAVA as usize].flags,
        TF_SIZE,
        TF_FIERY,
    );
    let mut game = GameState::default();
    let cases = [
        (3, 3, 0),
        (7, 1, 5),
        (17, 1, 12),
        (23, 0, 2),
        (37, 2, 4),
        (139, 3, 18),
    ];
    for (seed, mode, count) in cases {
        let chunk = cave_new(&data, &mut game, 5, 7).unwrap();
        let chunk = game.chunk_mut(chunk).unwrap();
        data.constants.feeling_total = count;
        chunk.feeling_squares = 4;
        rng.rand_value = seed;
        for (y, row) in chunk.squares.iter_mut().enumerate() {
            for (x, sq) in row.iter_mut().enumerate() {
                sq.feat = match mode {
                    3 => FEAT_FLOOR,
                    2 if (x, y) == (2, 3) => FEAT_FLOOR,
                    1 if (x + y) % 4 == 0 => FEAT_LAVA,
                    1 if (x + y) % 3 == 0 => FEAT_FLOOR,
                    _ => FEAT_PERM,
                } as u8;
            }
        }
        if mode == 1 {
            flag_on(&mut chunk.squares[3][3].info, SQUARE_SIZE, SQUARE_FEEL);
        }
        place_feeling(&data, &mut rng, chunk);
        let next = rng.randint0(100_000);
        write!(
            actual,
            "F\t{seed}\t{mode}\t{count}\t{}\t{next}\t",
            chunk.feeling_squares
        )
        .unwrap();
        for row in &chunk.squares {
            for square in row {
                actual.push(
                    if crate::base::bitflag::flag_has(&square.info, SQUARE_SIZE, SQUARE_FEEL) {
                        '1'
                    } else {
                        '0'
                    },
                );
            }
        }
        actual.push('\n');
    }
    let expected = include_str!("../../../parity/tests/fixtures/generation-random-decisions.tsv");
    assert_eq!(actual, expected);
}

/// Calculate the rating for objects on a newly generated level.
/// Port of `src/generate.c:calc_obj_feeling:712-737`.
fn calc_obj_feeling(chunk: &Chunk<Object, Monster>, player: &Player) -> u8 {
    if chunk.depth == 0 {
        return 0;
    }
    if chunk.good_item && player.opts.opt[OPT_BIRTH_LOSE_ARTS as usize] {
        return 10;
    }

    let rating = chunk.obj_rating / chunk.depth as u32;
    if chunk.good_item && rating <= 640 {
        return 60;
    }
    match rating {
        0..=10 => 100,
        11..=40 => 90,
        41..=160 => 80,
        161..=640 => 70,
        641..=2_500 => 60,
        2_501..=10_000 => 50,
        10_001..=40_000 => 40,
        40_001..=160_000 => 30,
        _ => 20,
    }
}

/// Calculate the rating for monsters on a newly generated level.
/// Port of `src/generate.c:calc_mon_feeling:743-762`.
fn calc_mon_feeling(chunk: &Chunk<Object, Monster>) -> u8 {
    if chunk.depth == 0 {
        return 0;
    }
    match chunk.mon_rating / chunk.depth as u32 {
        0..=50 => 9,
        51..=150 => 8,
        151..=400 => 7,
        401..=800 => 6,
        801..=1_500 => 5,
        1_501..=2_500 => 4,
        2_501..=4_500 => 3,
        4_501..=7_000 => 2,
        _ => 1,
    }
}

#[test]
fn generated_level_feelings_match_pinned_thresholds() {
    let rows = include_str!("../../../parity/tests/fixtures/generation-feelings.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), 1_020);
    let mut game_state = GameState::default();
    let cave = cave_new(&GameData::default(), &mut game_state, 1, 1).unwrap();
    let chunk = game_state.chunk_mut(cave).unwrap();
    let mut player = Player::default();
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [depth, rating, artifact, lose_arts, object, monster, combined] = fields.as_slice()
        else {
            panic!("invalid feeling oracle row {row}");
        };
        chunk.depth = depth.parse().unwrap();
        chunk.good_item = *artifact == "1";
        chunk.obj_rating = rating.parse().unwrap();
        chunk.mon_rating = chunk.obj_rating;
        player.opts.opt[OPT_BIRTH_LOSE_ARTS as usize] = *lose_arts == "1";
        let object_feeling = calc_obj_feeling(chunk, &player);
        let monster_feeling = calc_mon_feeling(chunk);
        assert_eq!(
            object_feeling,
            object.parse().unwrap(),
            "object feeling for {row}"
        );
        assert_eq!(
            monster_feeling,
            monster.parse().unwrap(),
            "monster feeling for {row}"
        );
        assert_eq!(
            object_feeling + monster_feeling,
            combined.parse().unwrap(),
            "combined feeling for {row}"
        );
    }
}

/// Copy incoming stairs from a saved neighbor and record distant conflicts
/// when the immediate neighbor has not been generated yet.
/// Port of `src/generate.c:get_join_info:895-993`.
fn get_join_info(
    game_data: &GameData,
    game_state: &mut GameState,
    chunk_list: &ChunkList,
    log: &mut dyn Log,
    depth: i32,
    generation: &mut DunData,
) -> Result<(), Quit> {
    #[derive(Clone, Copy)]
    enum Destination {
        Join,
        Above,
        Below,
    }

    let saved_level = |depth| {
        let level = level_by_depth(game_data, depth)?;
        let chunk = chunk_find_name(chunk_list, game_state, Some(&level.name))?;
        game_state.chunk(chunk)
    };
    let mut pending = Vec::new();
    let directions = [
        (-1, FEAT_MORE, FEAT_LESS, Destination::Above),
        (1, FEAT_LESS, FEAT_MORE, Destination::Below),
    ];
    for (offset, source_feature, reversed, distant) in directions {
        let (source, feature, destination) = match saved_level(depth + offset) {
            Some(nearby) => (Some(nearby), reversed, Destination::Join),
            None => (saved_level(depth + 2 * offset), source_feature, distant),
        };
        if let Some(source) = source {
            for connector in stair_connectors(&game_state.connectors, source.join) {
                if i32::from(connector.feat) == source_feature {
                    pending
                        .try_reserve(1)
                        .map_err(|_| quit(log, Some(c"Out of memory!")))?;
                    pending.push((connector.grid, feature as u8, destination));
                }
            }
        }
    }

    // Reserve room for every new entry before publishing any list links.
    game_state
        .connectors
        .try_reserve(pending.len())
        .map_err(|_| quit(log, Some(c"Out of memory!")))?;
    for (grid, feat, destination) in pending {
        let head = match destination {
            Destination::Join => &mut generation.join,
            Destination::Above => &mut generation.one_off_above,
            Destination::Below => &mut generation.one_off_below,
        };
        let connector = Connector {
            grid,
            feat,
            info: [0; SQUARE_SIZE],
            next: *head,
        };
        let id = slots::try_insert(&mut game_state.connectors, connector)
            .expect("space was reserved for every pending connector");
        *head = Some(ConnectorId(u32::try_from(id).expect("a connector ID")));
    }
    Ok(())
}

/// Expand the destination bounds to fit stairs from one adjacent level.
/// Port of `src/generate.c:get_min_level_size:999-1012`.
fn get_min_level_size(
    connectors: &[Option<Connector>],
    chunk: &Chunk<Object, Monster>,
    min_height: &mut i32,
    min_width: &mut i32,
    above: bool,
) {
    let feature = if above { FEAT_MORE } else { FEAT_LESS };
    for connector in stair_connectors(connectors, chunk.join) {
        if i32::from(connector.feat) == feature {
            *min_height = (*min_height).max(connector.grid.y + 2);
            *min_width = (*min_width).max(connector.grid.x + 2);
        }
    }
}

fn stair_connectors(
    connectors: &[Option<Connector>],
    head: Option<ConnectorId>,
) -> impl Iterator<Item = &Connector> {
    std::iter::successors(
        head.and_then(|id| slots::get(connectors, id.0 as usize)),
        |connector| {
            connector
                .next
                .and_then(|id| slots::get(connectors, id.0 as usize))
        },
    )
}

#[test]
fn saved_stair_links_match_the_pinned_generator() {
    use crate::base::bitflag::{flag_has, flag_on};
    use crate::data::world::WorldLevel;
    use crate::gen::chunk::chunk_list_add;
    use crate::list::square_flags::SQUARE_GLOW;
    use std::fmt::Write;

    struct ProbeLog;
    impl Log for ProbeLog {}

    let mut actual = String::new();
    let names = [c"far above", c"above", c"below", c"far below"];
    let depths = [18, 19, 21, 22];
    for mask in [0, 15, 9, 3, 5, 23, 45] {
        let mut data = GameData::default();
        let mut game = GameState::default();
        let mut saved = ChunkList::default();
        let mut sources = Vec::new();
        for (index, (&name, depth)) in names.iter().zip(depths).enumerate() {
            if index != 2 || mask & 32 == 0 {
                data.world.push(WorldLevel {
                    depth,
                    name: name.to_owned(),
                    up: None,
                    down: None,
                });
            }
            let id = cave_new(&data, &mut game, 3, 3).unwrap();
            let mut cursor = None;
            if index != 1 || mask & 16 == 0 {
                let (outward, inward) = if index < 2 {
                    (FEAT_MORE, FEAT_LESS)
                } else {
                    (FEAT_LESS, FEAT_MORE)
                };
                for (grid, feat, glow) in [
                    (loc(8 + index as i32, 3), outward, true),
                    (loc(11, 12), inward, false),
                    (loc(2 + index as i32, 9), outward, false),
                ] {
                    let mut connector = Connector {
                        grid,
                        feat: feat as u8,
                        info: [0; SQUARE_SIZE],
                        next: cursor,
                    };
                    if glow {
                        flag_on(&mut connector.info, SQUARE_SIZE, SQUARE_GLOW);
                    }
                    let slot = slots::try_insert(&mut game.connectors, connector).unwrap();
                    cursor = Some(ConnectorId(slot as u32));
                }
            }
            let source = game.chunk_mut(id).unwrap();
            source.name = Some(name.to_str().unwrap().to_owned());
            source.depth = depth;
            source.join = cursor;
            sources.push(id);
            if mask & (1 << index) != 0 {
                chunk_list_add(&mut saved, id);
            }
        }
        let existing = slots::try_insert(
            &mut game.connectors,
            Connector {
                grid: loc(1, 1),
                feat: FEAT_LESS as u8,
                info: [0; SQUARE_SIZE],
                next: None,
            },
        )
        .unwrap();
        let mut generation = DunData {
            join: Some(ConnectorId(existing as u32)),
            ..DunData::default()
        };
        let old_connectors = game.connectors.clone();
        get_join_info(&data, &mut game, &saved, &mut ProbeLog, 20, &mut generation).unwrap();
        assert_eq!(&game.connectors[..old_connectors.len()], &old_connectors);

        writeln!(actual, "C\t{mask}").unwrap();
        for (category, head) in [
            ('J', generation.join),
            ('A', generation.one_off_above),
            ('B', generation.one_off_below),
        ] {
            actual.push(category);
            for connector in stair_connectors(&game.connectors, head) {
                let glow = flag_has(&connector.info, SQUARE_SIZE, SQUARE_GLOW);
                write!(
                    actual,
                    "\t{},{},{},{}",
                    connector.grid.x,
                    connector.grid.y,
                    connector.feat,
                    u8::from(glow)
                )
                .unwrap();
            }
            actual.push('\n');
        }
        for (index, id) in sources.into_iter().enumerate() {
            let source = game.chunk(id).unwrap();
            for above in [false, true] {
                let (mut height, mut width) = (7, 8);
                get_min_level_size(&game.connectors, source, &mut height, &mut width, above);
                writeln!(actual, "D\t{index}\t{}\t{height}\t{width}", u8::from(above)).unwrap();
            }
        }
    }
    let expected = include_str!("../../../parity/tests/fixtures/saved-stair-links.tsv");
    assert_eq!(actual, expected);
}

/// Release the monsters and arena storage for a discarded level.
/// Port of `src/generate.c:cave_clear:1041-1048`.
fn cave_clear(
    game_data: &mut GameData,
    game_state: &mut GameState,
    target: &mut Target,
    player: &mut Player,
    cave: ChunkId,
) {
    wipe_mon_list(game_data, target, game_state, cave, Some(player));
    cave_free(game_state, Some(player), cave);
}

/// Forget the active level and account for its abandoned artifacts.
/// Port of `src/generate.c:forget_cave:1346-1382`.
fn forget_cave(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    events: &mut EventBus,
    target: &mut Target,
) {
    use crate::obj::knowledge::object_is_known_artifact;
    use crate::obj::util::mark_artifact_created;
    use crate::player::history::history_lose_artifact;

    let active = game_state.cave;
    if let Some(remembered) = player.cave {
        let mut abandoned = Vec::new();
        if let Some(old_level) = active.and_then(|id| game_state.chunk(id)) {
            let known_level = game_state.chunk(remembered);
            for square in old_level.squares.iter().flatten() {
                let mut next = square.obj;
                while let Some(object) = next.and_then(|id| old_level.object(id)) {
                    if let Some(artifact) = object.artifact {
                        let known = object.known.and_then(|id| known_level?.object(id));
                        let lost = player.opts.opt[OPT_BIRTH_LOSE_ARTS as usize]
                            || object_is_known_artifact(object, known);
                        abandoned.push((artifact, lost));
                    }
                    next = object.next;
                }
            }
        }
        for (id, lost) in abandoned {
            let Some(artifact) = game_data.artifacts.records.get(id.0 as usize).cloned() else {
                continue;
            };
            if lost {
                history_lose_artifact(
                    game_data,
                    rng,
                    messages,
                    events,
                    game_state,
                    Some(player),
                    Some(&artifact),
                );
            }
            mark_artifact_created(&mut game_state.artifact_upkeep, Some(&artifact), lost);
        }
        cave_free(game_state, Some(player), remembered);
        player.cave = None;
    }
    if let Some(active) = active {
        cave_clear(game_data, game_state, target, player, active);
        game_state.cave = None;
    }
}

#[test]
fn old_level_cleanup_matches_pinned_c_artifact_history() {
    use crate::base::bitflag::{flag_has, flag_on};
    use crate::list::history_types::{
        HIST_ARTIFACT_KNOWN, HIST_ARTIFACT_LOST, HIST_ARTIFACT_UNKNOWN,
    };
    use crate::obj::types::{Artifact, ArtifactId, ArtifactUpkeep};
    use crate::player::history::history_add_full;
    use crate::player::types::HIST_SIZE;
    use crate::types::misc::{ObjectContainer, ObjectId, ObjectRef};
    use std::fmt::Write;

    let mut actual = String::new();
    let mut data = GameData::default();
    data.constants.level_monster_max = 4;
    data.artifacts.records = (0..3)
        .map(|aidx| Artifact {
            aidx,
            ..Artifact::default()
        })
        .collect();
    for (scenario, (remember, lose)) in [(true, false), (true, true), (false, false), (false, true)]
        .into_iter()
        .enumerate()
    {
        let mut game = GameState {
            artifact_upkeep: (0..3)
                .map(|aidx| ArtifactUpkeep {
                    aidx,
                    created: aidx > 0,
                    ..ArtifactUpkeep::default()
                })
                .collect(),
            ..GameState::default()
        };
        let mut player = Player::default();
        player.opts.opt[OPT_BIRTH_LOSE_ARTS as usize] = lose;
        let active = cave_new(&data, &mut game, 4, 4).unwrap();
        let remembered = remember.then(|| cave_new(&data, &mut game, 4, 4).unwrap());
        game.cave = Some(active);
        player.cave = remembered;
        let grid = loc(1, 2);
        let first = Object {
            artifact: Some(ArtifactId(1)),
            grid,
            oidx: 1,
            number: 1,
            next: Some(ObjectId(2)),
            known: remember.then_some(ObjectId(1)),
            ..Object::default()
        };
        let second = Object {
            artifact: Some(ArtifactId(2)),
            grid,
            oidx: 2,
            number: 1,
            prev: Some(ObjectId(1)),
            ..Object::default()
        };
        let chunk = game.chunk_mut(active).unwrap();
        chunk.objects[1] = Some(first);
        chunk.objects[2] = Some(second);
        chunk.squares[2][1].obj = Some(ObjectId(1));
        if let Some(remembered) = remembered {
            let known = game.chunk_mut(remembered).unwrap();
            known.objects[1] = Some(Object {
                artifact: Some(ArtifactId(1)),
                grid,
                oidx: 1,
                number: 1,
                ..Object::default()
            });
            known.squares[2][1].obj = Some(ObjectId(1));
        }
        player.upkeep.object = Some(ObjectRef {
            container: ObjectContainer::Chunk,
            id: ObjectId(1),
        });
        for (index, kind, message) in [
            (1, HIST_ARTIFACT_KNOWN, c"known artifact"),
            (2, HIST_ARTIFACT_UNKNOWN, c"unidentified artifact"),
        ] {
            let mut flags = [0; HIST_SIZE];
            flag_on(&mut flags, HIST_SIZE, kind);
            assert!(history_add_full(
                Some(&mut player),
                &mut flags,
                index,
                1,
                1,
                2 + index,
                Some(message)
            ));
        }
        forget_cave(
            &mut data,
            &mut game,
            &mut player,
            &mut Rng::default(),
            &mut Messages::default(),
            &mut EventBus::default(),
            &mut Target::default(),
        );
        assert!(game.chunk(active).is_none());
        if let Some(remembered) = remembered {
            assert!(game.chunk(remembered).is_none());
        }
        writeln!(
            actual,
            "C\t{scenario}\t{}\t{}\t{}\t{}",
            u8::from(game.cave.is_some()),
            u8::from(player.cave.is_some()),
            u8::from(player.upkeep.object.is_some()),
            player.hist.next
        )
        .unwrap();
        for i in 1..3 {
            let lost = flag_has(
                &player.hist.entries[i - 1].r#type,
                HIST_SIZE,
                HIST_ARTIFACT_LOST,
            );
            writeln!(
                actual,
                "A\t{i}\t{}\t{}",
                u8::from(game.artifact_upkeep[i].created),
                u8::from(lost)
            )
            .unwrap();
        }
    }
    let expected = include_str!("../../../parity/tests/fixtures/forget-old-level.tsv");
    assert_eq!(actual, expected);
}

/// Clear generation markers and preserve the stair connectors for the new town.
fn finish_town_terrain(
    game_data: &GameData,
    game_state: &mut GameState,
    town: ChunkId,
    log: &mut dyn Log,
) -> Result<(), Quit> {
    let chunk = game_state.chunks[town.0]
        .as_mut()
        .expect("the generated town");
    for y in 0..chunk.height {
        for x in 0..chunk.width {
            let grid = loc(x, y);
            let stairs = square_isstairs(game_data, chunk, grid);
            let tile = &mut chunk.squares[y as usize][x as usize];
            for flag in [
                SQUARE_WALL_INNER,
                SQUARE_WALL_OUTER,
                SQUARE_WALL_SOLID,
                SQUARE_MON_RESTRICT,
            ] {
                flag_off(&mut tile.info, SQUARE_SIZE, flag);
            }
            if stairs {
                let connector = Connector {
                    grid,
                    feat: tile.feat,
                    info: tile.info,
                    next: chunk.join,
                };
                let id = slots::try_insert(&mut game_state.connectors, connector)
                    .map_err(|_| quit(log, Some(c"Out of memory!")))?;
                chunk.join = Some(ConnectorId(u32::try_from(id).expect("a connector ID")));
            }
        }
    }
    Ok(())
}

#[test]
fn normal_town_and_arena_generation_matches_pinned_c() {
    use crate::base::rand::rand_state_init;
    use crate::data::gamedata::GameSeeds;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_count, messages_init, messages_num};
    use crate::list::mon_timed::MON_TMD_SLEEP;
    use crate::list::terrain::FEAT_FLOOR;
    use crate::mon::group::monster_group_start;
    use crate::mon::types::MonsterGroupType::PRIMARY_GROUP;
    use crate::types::event::GameEventData;
    use crate::types::misc::{HostDataId, MonsterId, MonsterRaceId};
    use std::cell::RefCell;
    use std::ffi::CString;
    use std::fmt::Write;
    use std::path::Path;

    thread_local! {
        static TRACE: RefCell<String> = const { RefCell::new(String::new()) };
    }

    struct Probe;
    impl Log for Probe {
        fn plog_aux(&mut self, _: &CStr) -> bool {
            true
        }
    }

    impl Ui for Probe {
        fn check_break(&mut self, user_event: bool, messaging: i32) -> bool {
            assert!(!user_event && messaging == 0);
            TRACE.with_borrow_mut(|trace| trace.push('b'));
            false
        }
    }

    fn record_event(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
        let code = match (event, data) {
            (GameEventType::EVENT_GEN_LEVEL_START, Some(GameEventData::String(Some(profile)))) => {
                match profile.as_str() {
                    "town" => 'T',
                    "arena" => 'A',
                    _ => panic!("unexpected profile {profile}"),
                }
            }
            (GameEventType::EVENT_GEN_LEVEL_END, Some(GameEventData::Flag(success))) => {
                if *success {
                    '+'
                } else {
                    '-'
                }
            }
            (GameEventType::EVENT_MESSAGE, Some(GameEventData::Message(message)))
                if message.msg.as_deref() == Some("Generation restarted: too many monsters.") =>
            {
                'r'
            }
            (GameEventType::EVENT_MESSAGE, _) => return,
            _ => panic!("unexpected generation event {event:?}"),
        };
        TRACE.with_borrow_mut(|trace| trace.push(code));
    }

    fn write_chunk(output: &mut String, state: &GameState, id: Option<ChunkId>, kind: &str) {
        let Some(chunk) = id.and_then(|id| state.chunk(id)) else {
            return;
        };
        writeln!(
            output,
            "chunk\t{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            chunk.name.as_deref().unwrap_or("-"),
            chunk.width,
            chunk.height,
            chunk.depth,
            chunk.turn,
            chunk.obj_max,
            chunk
                .objects
                .iter()
                .take(usize::from(chunk.obj_max))
                .flatten()
                .count(),
            chunk.mon_max,
            chunk.mon_cnt,
            chunk.feeling,
        )
        .unwrap();
        for join in stair_connectors(&state.connectors, chunk.join) {
            write!(
                output,
                "join\t{kind}\t{}\t{}\t{}\t",
                join.grid.x, join.grid.y, join.feat
            )
            .unwrap();
            for byte in join.info {
                write!(output, "{byte:02x}").unwrap();
            }
            output.push('\n');
        }
        write!(output, "tiles\t{kind}").unwrap();
        let mut tiles = chunk.squares.iter().flatten().peekable();
        while let Some(tile) = tiles.next() {
            let mut count = 1;
            while tiles
                .next_if(|next| {
                    (next.feat, next.mon, next.light, next.info)
                        == (tile.feat, tile.mon, tile.light, tile.info)
                })
                .is_some()
            {
                count += 1;
            }
            write!(
                output,
                "\t{count}:{}:{}:{}:",
                tile.feat, tile.mon, tile.light
            )
            .unwrap();
            for byte in tile.info {
                write!(output, "{byte:02x}").unwrap();
            }
        }
        output.push('\n');
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let user = std::env::temp_dir().join(format!("angband-generation-m6-{}", std::process::id()));
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let mut output = String::new();
    for case in [
        "town-return",
        "persistent-night",
        "arena",
        "exhausted-retries",
    ] {
        TRACE.with_borrow_mut(String::clear);
        let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
        let mut rng = Rng::default();
        rand_state_init(&mut rng, 17);
        rng.rand_quick = false;
        let mut player = Player::default();
        let mut list = ChunkList::default();
        let mut target = Target::default();
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut commands = CommandQueue::default();
        let mut events = EventBus::default();
        for event in [
            GameEventType::EVENT_GEN_LEVEL_START,
            GameEventType::EVENT_GEN_LEVEL_END,
            GameEventType::EVENT_MESSAGE,
        ] {
            event_add_handler(&mut events, event, record_event, None);
        }
        state.turn = 1;
        if case == "arena" {
            player.depth = 7;
            player.grid = loc(2, 2);
            let old = cave_new(&data, &mut state, 7, 8).unwrap();
            let known = cave_new(&data, &mut state, 7, 8).unwrap();
            state.chunk_mut(known).unwrap().depth = 7;
            state.chunk_mut(known).unwrap().squares[2][2].feat = FEAT_FLOOR as u8;
            let previous = state.chunk_mut(old).unwrap();
            previous.depth = 7;
            square_set_mon(previous, player.grid, -1);
            let opponent = Monster {
                race: Some(MonsterRaceId(1)),
                midx: 5,
                grid: loc(4, 3),
                hp: 25,
                maxhp: 33,
                mspeed: 117,
                energy: 19,
                ..Monster::default()
            };
            square_set_mon(previous, opponent.grid, opponent.midx);
            previous.mon_max = 6;
            previous.mon_cnt = 1;
            previous.monsters[5] = Some(opponent);
            previous.monsters[5].as_mut().unwrap().m_timed[MON_TMD_SLEEP as usize] = 4;
            monster_group_start(&data, previous, MonsterId(5), PRIMARY_GROUP);
            state.cave = Some(old);
            player.cave = Some(known);
            player.upkeep.health_who = Some(MonsterId(5));
            player.upkeep.arena_level = true;
            player.upkeep.light_level = true;
            state.character_dungeon = true;
            state.turn = 348;
        } else if case == "persistent-night" {
            state.turn = i32::from(data.constants.day_length) * 5 + 1;
            player.opts.opt[OPT_BIRTH_LEVELS_PERSIST as usize] = true;
            player.upkeep.light_level = true;
        } else if case == "exhausted-retries" {
            data.constants.level_monster_max = 1;
            data.constants.town_monsters_day = 0;
            player.opts.opt[OPT_CHEAT_ROOM as usize] = true;
        }
        let mut result = Ok(());
        for pass in 0..=usize::from(case == "town-return") {
            if pass != 0 {
                state.turn = 348;
            }
            player.noise_grid = loc(8, 9);
            result = prepare_next_level(
                &paths,
                &mut data,
                &mut state,
                &mut player,
                &mut list,
                &mut target,
                &mut rng,
                &mut messages,
                &mut commands,
                &mut events,
                &mut Probe,
                &mut Probe,
                false,
            );
            if result.is_err() {
                break;
            }
        }
        let failure = match result {
            Ok(()) => "-".to_owned(),
            Err(Quit::Fatal(message)) => message.into_string().unwrap(),
            Err(Quit::Clean) => panic!("unexpected clean quit in {case}"),
        };
        let trace = TRACE.with_borrow(Clone::clone);
        writeln!(output, "case\t{case}").unwrap();
        writeln!(
            output,
            "flow\t{trace}\t{failure}\t{}\t{}",
            messages_num(&messages),
            message_count(&messages, 0)
        )
        .unwrap();
        writeln!(
            output,
            "player\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            player.grid.x,
            player.grid.y,
            player.depth,
            u8::from(state.character_dungeon),
            player.noise_grid.x,
            player.noise_grid.y,
            u8::from(player.upkeep.light_level),
            player.upkeep.update,
            player.upkeep.redraw,
            player.upkeep.health_who.map_or(0, |id| id.0),
            rng.randint0(100_000),
        )
        .unwrap();
        write_chunk(&mut output, &state, state.cave, "actual");
        write_chunk(&mut output, &state, player.cave, "known");
        for &id in &list.ids {
            write_chunk(&mut output, &state, Some(id), "stored");
        }
    }
    let expected = include_str!("../../../parity/tests/fixtures/generate-town-and-arena.tsv");
    assert_eq!(output.lines().count(), expected.lines().count());
    for (index, (actual, expected)) in output.lines().zip(expected.lines()).enumerate() {
        assert_eq!(actual, expected, "generation fixture row {}", index + 1);
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Return the number of room builders available.
/// Port of `src/generate.c:get_room_builder_count:1644-1647`.
pub fn get_room_builder_count() -> i32 {
    todo!()
}
/// Convert the name of a room builder into its index.  Return -1 if the
/// name does not match any of the room builders.
/// Port of `src/generate.c:get_room_builder_index_from_name:1653-1666`.
pub fn get_room_builder_index_from_name(name: Option<&std::ffi::CStr>) -> i32 {
    todo!()
}
/// Get the name of a room builder given its index.  Return NULL if the index
/// is out of bounds (less than one or greater than or equal to
/// get_room_builder_count()).
/// Port of `src/generate.c:get_room_builder_name_from_index:1673-1677`.
pub fn get_room_builder_name_from_index<'a>(i: i32) -> Option<&'a std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
