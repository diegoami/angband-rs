#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_off;
use crate::base::types::loc;
use crate::base::util::{quit, Log, Quit};
use crate::cave::map::{cave_illuminate, cave_known};
use crate::cave::square::square_isstairs;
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
use crate::game::input::check_break;
use crate::game::message::msg;
use crate::game::world::is_daytime;
use crate::gen::cave::town_gen;
use crate::gen::chunk::chunk_validate_objects;
use crate::list::options::{OPT_BIRTH_LEVELS_PERSIST, OPT_BIRTH_LOSE_ARTS, OPT_CHEAT_ROOM};
use crate::list::square_flags::{
    SQUARE_MON_RESTRICT, SQUARE_WALL_INNER, SQUARE_WALL_OUTER, SQUARE_WALL_SOLID,
};
use crate::mon::make::wipe_mon_list;
use crate::mon::types::Monster;
use crate::obj::types::Object;
use crate::player::types::{ChunkId, Player};
use crate::types::cave::{Chunk, Connector, SQUARE_SIZE};
use crate::types::event::GameEventType;
use crate::types::misc::{AngbandConstants, ConnectorId, Loc};
use crate::types::slots;
use crate::types::state::{
    ChunkList, CommandQueue, EventBus, GameData, GameState, Messages, Paths, Rng, Ui,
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

/// Prepare the first town on the ordinary level-entry route.
/// Port of the initial town path in `src/generate.c:prepare_next_level:1390-1639`.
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
    if game_state.character_dungeon || player.depth != 0 || player.upkeep.arena_level {
        return Err(quit(
            log,
            Some(c"Only initial town preparation is available."),
        ));
    }
    let profile = find_cave_profile(game_data, c"town")
        .map(|index| game_data.cave_profiles[index].str.clone())
        .ok_or_else(|| quit(log, Some(c"Cannot find the town generation profile.")))?;

    for _ in 0..100 {
        check_break(ui, false, 0);
        event_signal_string(
            event_bus,
            GameEventType::EVENT_GEN_LEVEL_START,
            Some("town"),
        );
        let mut reason = None;
        let Some(town) = town_gen(
            paths,
            game_data,
            game_state,
            player,
            &profile,
            chunk_list,
            rng,
            messages,
            command_queue,
            event_bus,
            log,
            0,
            0,
            Some(&mut reason),
            seasonal_allowed,
        )?
        else {
            event_signal_flag(event_bus, GameEventType::EVENT_GEN_LEVEL_END, false);
            continue;
        };
        if let Err(request) = finish_town_terrain(game_data, game_state, town, log) {
            cave_clear(game_data, game_state, target, player, town);
            return Err(request);
        }
        if cave_monster_max(game_state.chunk(town).expect("the generated town"))
            >= i32::from(game_data.constants.level_monster_max)
        {
            if player.opts.opt[OPT_CHEAT_ROOM as usize] {
                msg(
                    messages,
                    event_bus,
                    Some(c"Generation restarted: too many monsters."),
                    &[],
                );
            }
            cave_clear(game_data, game_state, target, player, town);
            event_signal_flag(event_bus, GameEventType::EVENT_GEN_LEVEL_END, false);
            continue;
        }

        let actual = game_state.chunk_mut(town).expect("the generated town");
        actual.feeling = calc_obj_feeling(actual, player) + calc_mon_feeling(actual);
        chunk_validate_objects(actual);
        let (height, width, depth, obj_max) =
            (actual.height, actual.width, actual.depth, actual.obj_max);
        let Some(known) = cave_new(game_data, game_state, height, width) else {
            cave_clear(game_data, game_state, target, player, town);
            return Err(quit(log, Some(c"Out of memory!")));
        };
        let memory = game_state
            .chunk_mut(known)
            .expect("the new remembered town");
        let slots = usize::from(obj_max) + 1;
        if memory
            .objects
            .try_reserve(slots.saturating_sub(memory.objects.len()))
            .is_err()
        {
            cave_free(game_state, Some(player), known);
            cave_clear(game_data, game_state, target, player, town);
            return Err(quit(log, Some(c"Out of memory!")));
        }
        memory.depth = depth;
        memory.obj_max = obj_max;
        memory.objects.resize_with(slots, || None);
        game_state.cave = Some(town);
        player.cave = Some(known);
        event_signal_flag(event_bus, GameEventType::EVENT_GEN_LEVEL_END, true);
        cave_known(game_data, game_state, player);
        if player.opts.opt[OPT_BIRTH_LEVELS_PERSIST as usize] {
            let daytime = is_daytime(game_data, game_state);
            cave_illuminate(game_data, game_state, player, town, daytime);
        }
        player.noise_grid = Loc::default();
        game_state.character_dungeon = true;
        return Ok(());
    }
    Err(quit(log, Some(c"cave_generate() failed 100 times!")))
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
