#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::rand::rand_normal;
use crate::base::util::string_append;
use crate::data::history::HistoryTable;
use crate::list::mon_race_flags::RF_UNIQUE;
use crate::list::player_timed::{TMD_COUNT, TMD_FOOD};
use crate::mon::lore::get_lore;
use crate::mon::types::RF_SIZE;
use crate::obj::types::{CurseData, Object};
use crate::obj::util::{mark_artifact_created, mark_artifact_seen};
use crate::player::player_cleanup_members;
use crate::player::quest::player_quests_reset;
use crate::player::types::{HistoryChartId, Player, PlayerClassId, PlayerRaceId, PlayerShapeId};
use crate::player::util::lookup_player_shape;
use crate::types::misc::MonsterRaceId;
use crate::types::state::{EventBus, GameData, GameState, Rng};

/// Choose one entry per chart and concatenate the selected history phrases.
/// Rust ownership signature.
/// Port of `src/player-birth.c:get_history:330-347`.
pub fn get_history(
    histories: &HistoryTable,
    rng: &mut Rng,
    mut chart: Option<HistoryChartId>,
) -> Option<String> {
    let mut result = None;
    while let Some(id) = chart {
        let roll = rng.randint1(100);
        let mut next = histories.charts[id.0 as usize].entries;
        let selected = loop {
            let id = next.expect("a history entry covers the roll");
            let entry = &histories.entries[id.0];
            if roll <= entry.roll {
                break entry;
            }
            next = entry.next;
        };
        result = string_append(result, selected.text.as_deref());
        chart = selected.succ;
    }
    result.map(|text| {
        text.into_string()
            .unwrap_or_else(|error| error.into_cstring().to_string_lossy().into_owned())
    })
}

/// Initialize the profile from the selected race and class.
///
/// Missing selections use the player's current catalogue IDs.
/// Rust ownership signature.
/// Port of `src/player-birth.c:player_generate:979-1028`.
pub fn player_generate(
    game_data: &GameData,
    rng: &mut Rng,
    player: &mut Player,
    race: Option<PlayerRaceId>,
    class: Option<PlayerClassId>,
    old_history: bool,
) {
    player.race = race.or(player.race);
    player.r#class = class.or(player.r#class);
    let race = &game_data.player_races[player.race.expect("selected race").0 as usize];
    let class = &game_data.classes.records[player.r#class.expect("selected class").0 as usize];

    player.lev = 1;
    player.max_lev = player.lev;
    player.expfact = (race.r_exp + class.c_exp) as u8;
    player.hitdie = (race.r_mhp + class.c_mhp) as u8;
    player.player_hp[0] = i16::from(player.hitdie);
    player.mhp = player.player_hp[0];

    // src/player-birth.c:get_ahw:353-361.
    player.age = (race.b_age + rng.randint1(race.m_age)) as i16;
    player.ht = rand_normal(rng, race.base_hgt, race.mod_hgt);
    player.ht_birth = player.ht;
    player.wt = rand_normal(rng, race.base_wgt, race.mod_wgt);
    player.wt_birth = player.wt;
    player.timed[TMD_FOOD as usize] = (game_data.timed_effects.food.full - 1) as i16;

    if !old_history {
        player.history = get_history(&game_data.histories, rng, race.history);
    }
}

#[test]
fn history_follows_the_pinned_thresholds_and_successors() {
    use crate::base::rand::{rand_div, rand_state_init};
    use crate::player::types::{HistoryChart, HistoryEntry, HistoryEntryId};

    let histories = HistoryTable {
        charts: [0, 2, 3]
            .into_iter()
            .map(|index| HistoryChart {
                entries: Some(HistoryEntryId(index)),
                ..HistoryChart::default()
            })
            .collect(),
        entries: vec![
            HistoryEntry {
                roll: 65,
                text: Some(c"alpha".to_owned()),
                next: Some(HistoryEntryId(1)),
                ..HistoryEntry::default()
            },
            HistoryEntry {
                roll: 100,
                text: Some(c"beta ".to_owned()),
                succ: Some(HistoryChartId(1)),
                ..HistoryEntry::default()
            },
            HistoryEntry {
                roll: 100,
                text: Some(c"gamma".to_owned()),
                ..HistoryEntry::default()
            },
            HistoryEntry {
                roll: 100,
                text: Some(c"".to_owned()),
                ..HistoryEntry::default()
            },
        ],
        ..HistoryTable::default()
    };

    // Pinned C history selection with synthetic charts, including the next draw.
    for (seed, chart, history, index, next) in [
        (1, None, None, 0, 634),
        (1, Some(0), Some("alpha"), 31, 803),
        (1, Some(2), Some(""), 31, 803),
        (4, Some(0), Some("beta gamma"), 30, 762),
        (17, Some(0), Some("alpha"), 31, 17),
        (101, Some(0), Some("beta gamma"), 30, 278),
    ] {
        let mut rng = Rng::default();
        rand_state_init(&mut rng, seed);
        rng.rand_quick = false;
        assert_eq!(
            get_history(&histories, &mut rng, chart.map(HistoryChartId)).as_deref(),
            history
        );
        assert_eq!(rng.state_i, index);
        assert_eq!(rand_div(&mut rng, 1000), next);
    }
}

#[test]
fn generation_reuses_current_selections_and_can_replace_history() {
    use crate::list::player_timed::TMD_COUNT;
    use crate::player::types::{
        HistoryChart, HistoryEntry, HistoryEntryId, PlayerClass, PlayerRace,
    };

    let mut data = GameData::default();
    data.timed_effects.food.full = 10_000;
    data.player_races.push(PlayerRace {
        history: Some(HistoryChartId(0)),
        ..PlayerRace::default()
    });
    data.classes.records.push(PlayerClass::default());
    data.histories.charts.push(HistoryChart {
        entries: Some(HistoryEntryId(0)),
        ..HistoryChart::default()
    });
    data.histories.entries.push(HistoryEntry {
        roll: 100,
        text: Some(c"new profile".to_owned()),
        ..HistoryEntry::default()
    });
    let race = Some(PlayerRaceId(0));
    let class_id = Some(PlayerClassId(0));
    let mut player = Player {
        race,
        r#class: class_id,
        history: Some("previous profile".to_owned()),
        timed: vec![0; TMD_COUNT],
        ..Player::default()
    };
    player_generate(&data, &mut Rng::default(), &mut player, None, None, false);
    assert_eq!((player.race, player.r#class), (race, class_id));
    assert_eq!(player.history.as_deref(), Some("new profile"));

    data.player_races[0].history = None;
    player_generate(&data, &mut Rng::default(), &mut player, None, None, false);
    assert_eq!(player.history, None);
}

/// Reset the character and the game state that belongs to a single life.
/// Rust ownership signature.
/// Port of `src/player-birth.c:player_init:395-457`.
pub fn player_init(
    game_data: &mut GameData,
    game_state: &mut GameState,
    events: &mut EventBus,
    player: &mut Player,
) {
    let opts = std::mem::take(&mut player.opts);
    player_cleanup_members(game_state, player);
    *player = Player {
        opts,
        ..Player::default()
    };

    for artifact in &game_data.artifacts.records {
        mark_artifact_created(&mut game_state.artifact_upkeep, Some(artifact), false);
        mark_artifact_seen(&mut game_state.artifact_upkeep, Some(artifact), false);
    }
    player_quests_reset(game_data, player);
    for kind in game_data.object_kinds.records.iter_mut().skip(1) {
        kind.tried = false;
        kind.aware = false;
    }
    for race in game_data.monsters.records.iter_mut().skip(1) {
        race.cur_num = 0;
        race.max_num = if flag_has(&race.flags, RF_SIZE, RF_UNIQUE) {
            1
        } else {
            100
        };
        if let Some(lore) = get_lore(&mut game_state.lore, MonsterRaceId(race.ridx)) {
            lore.pkills = 0;
            lore.thefts = 0;
        }
    }

    let constants = &game_data.constants;
    player.upkeep.inven = vec![None; usize::from(constants.pack_size) + 1];
    player.upkeep.quiver = vec![None; usize::from(constants.quiver_size)];
    player.timed = vec![0; TMD_COUNT];
    player.obj_k = Some(Box::new(Object {
        brands: vec![false; usize::from(constants.brand_max)],
        slays: vec![false; usize::from(constants.slay_max)],
        curses: vec![CurseData::default(); usize::from(constants.curse_max)],
        ..Object::default()
    }));

    game_state.turn = 1;
    player.race = game_data.player_races.first().map(|_| PlayerRaceId(0));
    player.r#class = game_data.classes.records.first().map(|_| PlayerClassId(0));
    let shapes = &game_data.shapes.records;
    let normal = lookup_player_shape(shapes, &mut game_state.messages, events, Some(c"normal"));
    player.shape = normal.and_then(|selected| {
        shapes
            .iter()
            .position(|shape| std::ptr::eq(shape, selected))
            .map(|index| PlayerShapeId(index as i32))
    });
}

// BEGIN GENERATED SIGNATURE STUBS

/// Try to wield everything wieldable in the inventory.
/// Port of `src/player-birth.c:wield_all:462-507`.
pub fn wield_all(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Initialize the global player as if the full birth process happened.
/// \param nrace Is the name of the race to use.  It may be NULL to use *races.
/// \param nclass Is the name of the class to use.  It may be NULL to use
/// *classes.
/// \param nplayer Is the name to use for the player.  It may be NULL.
/// \return The return value will be true if the full birth process will be
/// successful.  It will be false if the process failed.  One reason for that
/// would be that the requested race or class could not be found.
/// Requires a prior call to init_angband().  Intended for use by test cases
/// or stub front ends that need a fully initialized player.
/// Port of `src/player-birth.c:player_make_simple:522-576`.
pub fn player_make_simple(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    nrace: Option<&std::ffi::CStr>,
    nclass: Option<&std::ffi::CStr>,
    nplayer: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_birth_init:1049-1084`.
pub fn do_cmd_birth_init(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_birth_reset:1086-1092`.
pub fn do_cmd_birth_reset(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_choose_race:1094-1103`.
pub fn do_cmd_choose_race(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_choose_class:1105-1114`.
pub fn do_cmd_choose_class(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_buy_stat:1116-1125`.
pub fn do_cmd_buy_stat(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_sell_stat:1127-1136`.
pub fn do_cmd_sell_stat(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_reset_stats:1138-1150`.
pub fn do_cmd_reset_stats(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_refresh_stats:1152-1157`.
pub fn do_cmd_refresh_stats(
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_roll_stats:1159-1193`.
pub fn do_cmd_roll_stats(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_prev_stats:1195-1208`.
pub fn do_cmd_prev_stats(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_choose_name:1210-1217`.
pub fn do_cmd_choose_name(
    player: &crate::player::types::Player,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_choose_history:1219-1230`.
pub fn do_cmd_choose_history(
    player: &mut crate::player::types::Player,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_accept_character:1232-1319`.
pub fn do_cmd_accept_character(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Find the start of a possible Roman numerals suffix by going back from the
/// end of the string to a space, then checking that all the remaining chars
/// are valid Roman numerals.
///
/// Return the start position, or NULL if there isn't a valid suffix.
/// Port of `src/player-birth.c:find_roman_suffix_start:1336-1354`.
pub fn find_roman_suffix_start(buf: Option<&std::ffi::CStr>) -> Option<&mut std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
