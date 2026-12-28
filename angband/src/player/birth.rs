#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_on};
use crate::base::rand::{rand_normal, rand_range};
use crate::base::util::string_append;
use crate::data::history::HistoryTable;
use crate::list::mon_race_flags::RF_UNIQUE;
use crate::list::object_flags::OF_MAX;
use crate::list::options::OPT_BIRTH_START_KIT;
use crate::list::origins::ORIGIN_BIRTH;
use crate::list::player_timed::{TMD_COUNT, TMD_FOOD};
use crate::mon::lore::get_lore;
use crate::mon::types::RF_SIZE;
use crate::obj::gear::{gear_insert_end, inven_carry, wield_slot};
use crate::obj::knowledge::{
    object_flavor_aware, object_learn_on_wield, object_set_base_known,
    update_player_object_knowledge,
};
use crate::obj::make::object_prep;
use crate::obj::pile::object_split;
use crate::obj::power::object_value_real;
use crate::obj::properties::lookup_obj_property;
use crate::obj::tval::{tval_is_food_k, tval_is_light_k};
use crate::obj::types::{
    CurseData, DetachedObject, Object, ObjectLocation, OBJ_NOTICE_ASSESSED, OBJ_PROPERTY_FLAG,
    OFT_CURSE_ONLY, OFT_DIG, OFT_LIGHT, OFT_THROW, OF_SIZE,
};
use crate::obj::util::{lookup_kind, mark_artifact_created, mark_artifact_seen};
use crate::player::calcs::{update_stuff, PlayerDisplay};
use crate::player::player_cleanup_members;
use crate::player::quest::player_quests_reset;
use crate::player::types::{HistoryChartId, Player, PlayerClassId, PlayerRaceId, PlayerShapeId};
use crate::player::util::lookup_player_shape;
use crate::types::misc::{Aspect, MonsterRaceId, ObjectContainer, ObjectRef};
use crate::types::slots::LinkCursor;
use crate::types::state::{CommandQueue, EventBus, GameData, GameState, Messages, Rng};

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

/// Buy the selected class's starting gear and equip it before play.
/// Port of `src/player-birth.c:player_outfit:584-670`.
pub fn player_outfit(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    commands: &mut CommandQueue,
    events: &mut EventBus,
    player: &mut Player,
) {
    player.upkeep.total_weight = 0;
    let learned = player.obj_k.as_mut().expect("starting object knowledge");
    learned.dd = 1;
    learned.ds = 1;
    learned.ac = 1;
    for flag in 1..OF_MAX {
        let property = lookup_obj_property(game_data, OBJ_PROPERTY_FLAG as i32, flag)
            .expect("an object property for every flag");
        if [OFT_LIGHT, OFT_DIG, OFT_THROW, OFT_CURSE_ONLY]
            .iter()
            .any(|&subtype| subtype as i32 == property.subtype)
        {
            flag_on(&mut learned.flags, OF_SIZE, flag);
        }
    }

    let class = player.r#class.expect("the selected class");
    let mut next = game_data.classes.records[class.0 as usize].start_items;
    let display = PlayerDisplay {
        character_generated: false,
        map_is_visible: &|| false,
    };
    while let Some(id) = next {
        let start = &game_data.classes.start_items[id.0];
        next = start.next;
        let mut count = rand_range(rng, start.min, start.max);
        let kind = lookup_kind(
            &game_data.object_kinds.records,
            messages,
            events,
            start.tval,
            start.sval,
        )
        .expect("a starting object kind");
        if !player.opts.opt[OPT_BIRTH_START_KIT as usize] {
            if !tval_is_food_k(Some(kind)) && !tval_is_light_k(Some(kind)) {
                continue;
            }
            count = 1;
        }
        if !start
            .eopts
            .iter()
            .take_while(|&&option| option != 0)
            .all(|&option| player.opts.opt[option.unsigned_abs() as usize] == (option < 0))
        {
            continue;
        }

        let mut real = Object::default();
        object_prep(game_data, rng, &mut real, kind, 0, Aspect::MINIMISE);
        real.number = count as u8;
        real.origin = ORIGIN_BIRTH as u8;
        let kind = real.kind.expect("the prepared starting kind");
        let mut known = Object::default();
        object_set_base_known(
            game_data,
            player.obj_k.as_deref().expect("starting object knowledge"),
            &real,
            &mut known,
        );
        let mut object = Some(DetachedObject {
            real,
            known: Some(known),
        });
        object_flavor_aware(
            game_data,
            game_state,
            events,
            player,
            ObjectLocation::Detached(&mut object),
        );
        let item = object.as_mut().expect("the prepared starting item");
        let known = item.known.as_mut().expect("the remembered starting item");
        known.pval = item.real.pval;
        known.effect = item.real.effect;
        known.notice |= OBJ_NOTICE_ASSESSED as u8;

        player.au -= object_value_real(game_data, player, &item.real, count);
        inven_carry(
            game_data,
            game_state,
            messages,
            events,
            player,
            &mut object,
            true,
            false,
        )
        .expect("room for the starting item");
        update_stuff(
            game_data, game_state, rng, messages, commands, events, &display, player,
        );
        game_data.object_kinds.records[kind.0 as usize].everseen = true;
    }

    player.au = player.au.max(0);
    equip_starting_gear(game_data, game_state, messages, events, player);
    update_player_object_knowledge(game_data, game_state, messages, events, player);
}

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
    if let Some(player) = p {
        equip_starting_gear(game_data, game_state, messages, event_bus, player);
    }
}

fn equip_starting_gear(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    events: &mut EventBus,
    player: &mut Player,
) {
    let Some(body_start) = player.body.slots else {
        return;
    };
    let mut gear = LinkCursor::new(player.gear);
    let mut split_stacks = Vec::new();
    while let Some(item) = gear.advance(|id| player.gear_object(id), |obj| obj.next) {
        let (id, object) = item.expect("linked starting gear");
        let slot = wield_slot(game_data, player, Some(object));
        if !(0..i32::from(player.body.count)).contains(&slot) {
            continue;
        }
        let slot = body_start.0 + slot as usize;
        if game_data.bodies.slots[slot].obj.is_some() {
            continue;
        }
        if object.number > 1 {
            let (real, known) = player.gear_object_and_known_mut(id).expect("paired gear");
            let count = i32::from(real.number) - 1;
            split_stacks.push(object_split(game_data, real, known, count));
        }
        game_data.bodies.slots[slot].obj = Some(id);
        object_learn_on_wield(
            game_data,
            game_state,
            messages,
            events,
            player,
            ObjectLocation::Listed(ObjectRef {
                container: ObjectContainer::Gear,
                id,
            }),
        );
        player.upkeep.equip_cnt += 1;
    }
    // The pinned routine prepends each remainder to a temporary pile.
    for remainder in split_stacks.into_iter().rev() {
        gear_insert_end(player, &mut Some(remainder)).expect("room for the split starting gear");
    }
}

// BEGIN GENERATED SIGNATURE STUBS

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
