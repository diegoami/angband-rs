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
