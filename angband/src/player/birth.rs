#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CStr;

use crate::base::bitflag::{flag_has, flag_on};
use crate::base::color::Colors;
use crate::base::file::StdHost;
use crate::base::rand::{rand_normal, rand_range};
use crate::base::util::{my_strcpy, string_append, Log, Quit, TextHooks};
use crate::data::artifact::{load_artifacts, ArtifactLookups};
use crate::data::datafile::{FileParseError, FileParserContext};
use crate::data::history::HistoryTable;
use crate::data::option::options_init_cheat;
use crate::data::parser::get_parser_error_limit;
use crate::game::cmd::core::{cmd_disable_repeat, cmd_get_arg_string, QueuedCommand};
use crate::game::event::{event_signal, event_signal_birthpoints, event_signal_flag};
use crate::game::message::{message_add, msg};
use crate::list::history_types::HIST_PLAYER_BIRTH;
use crate::list::message::MSG_GENERIC;
use crate::list::mon_race_flags::RF_UNIQUE;
use crate::list::object_flags::OF_MAX;
use crate::list::options::{
    OPT_BIRTH_KNOW_FLAVORS, OPT_BIRTH_KNOW_RUNES, OPT_BIRTH_RANDARTS, OPT_BIRTH_START_KIT,
};
use crate::list::origins::ORIGIN_BIRTH;
use crate::list::player_timed::{TMD_COUNT, TMD_FOOD};
use crate::list::stats::{STAT_CON, STAT_DEX, STAT_INT, STAT_STR, STAT_WIS};
use crate::mon::lore::get_lore;
use crate::mon::types::RF_SIZE;
use crate::obj::gear::{gear_insert_end, inven_carry, wield_slot};
use crate::obj::ignore::ignore_birth_init;
use crate::obj::knowledge::{
    learn_all_runes, learn_innate_runes, object_flavor_aware, object_learn_on_wield,
    object_set_base_known, update_player_object_knowledge,
};
use crate::obj::make::object_prep;
use crate::obj::pile::object_split;
use crate::obj::power::object_value_real;
use crate::obj::properties::lookup_obj_property;
use crate::obj::randart::generate_random_artifacts;
use crate::obj::tval::{tval_is_food_k, tval_is_light_k};
use crate::obj::types::{
    CurseData, DetachedObject, Object, ObjectLocation, OBJ_NOTICE_ASSESSED, OBJ_PROPERTY_FLAG,
    OFT_CURSE_ONLY, OFT_DIG, OFT_LIGHT, OFT_THROW, OF_SIZE,
};
use crate::obj::util::{
    flavor_init, flavor_set_all_aware, lookup_kind, mark_artifact_created, mark_artifact_seen,
};
use crate::player::calcs::{update_stuff, PlayerDisplay};
use crate::player::history::history_add;
use crate::player::player_cleanup_members;
use crate::player::quest::player_quests_reset;
use crate::player::types::{
    HistoryChartId, Player, PlayerClassId, PlayerRace, PlayerRaceId, PlayerShapeId, PY_MAX_LEVEL,
    STAT_MAX,
};
use crate::player::util::{lookup_player_shape, modify_stat_value};
use crate::types::event::GameEventType::{
    EVENT_AC, EVENT_ENTER_BIRTH, EVENT_GOLD, EVENT_HP, EVENT_LEAVE_BIRTH, EVENT_STATS,
};
use crate::types::misc::{Aspect, MonsterRaceId, ObjectContainer, ObjectRef, StrBuf};
use crate::types::option::PLAYER_NAME_LEN;
use crate::types::slots::LinkCursor;
use crate::types::state::{CommandQueue, EventBus, GameData, GameState, Messages, Paths, Rng};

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

    roll_dimensions(rng, player, race);
    player.timed[TMD_FOOD as usize] = (game_data.timed_effects.food.full - 1) as i16;

    if !old_history {
        player.history = get_history(&game_data.histories, rng, race.history);
    }
}

/// Port of `src/player-birth.c:get_ahw:353-361`.
fn roll_dimensions(rng: &mut Rng, player: &mut Player, race: &PlayerRace) {
    player.age = (race.b_age + rng.randint1(race.m_age)) as i16;
    player.ht = rand_normal(rng, race.base_hgt, race.mod_hgt);
    player.ht_birth = player.ht;
    player.wt = rand_normal(rng, race.base_wgt, race.mod_wgt);
    player.wt_birth = player.wt;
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

#[test]
fn generate0_selects_the_requested_level_one_race_and_class() {
    use crate::player::types::{PlayerClass, PlayerRace, PlayerShape};

    // src/tests/player/birth.c:test_generate0:38-47.
    let mut data = GameData {
        player_races: vec![PlayerRace::default(), PlayerRace::default()],
        ..GameData::default()
    };
    data.classes.records = vec![PlayerClass::default(), PlayerClass::default()];
    data.shapes.records.push(PlayerShape {
        name: Some(c"normal".to_owned()),
        ..PlayerShape::default()
    });
    let mut player = Player::default();
    player_init(
        &mut data,
        &mut GameState::default(),
        &mut EventBus::default(),
        &mut player,
    );
    let race = Some(PlayerRaceId(1));
    let class = Some(PlayerClassId(1));
    player_generate(&data, &mut Rng::default(), &mut player, race, class, false);
    assert_eq!((player.lev, player.race, player.r#class), (1, race, class));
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

/// The game-owned inputs needed by the birth rules and their event handlers.
/// Initialize the player with [`player_init`] before starting a birth session.
pub struct BirthContext<'a> {
    pub data: &'a mut GameData,
    pub state: &'a mut GameState,
    pub player: &'a mut Player,
    pub rng: &'a mut Rng,
    pub messages: &'a mut Messages,
    pub commands: &'a mut CommandQueue,
    pub events: &'a mut EventBus,
}

/// A named selection or a data operation prevented completing birth.
#[derive(Debug)]
pub enum BirthError {
    UnknownRace,
    UnknownClass,
    StoreReset(Quit),
    ArtifactTable(FileParseError),
    Randarts,
}

// src/player-birth.c:676-679 and src/player-calcs.h:37-40.
const STAT_COSTS: [i32; 19] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 2, 4];
const BIRTH_POINTS: i32 = 20;
const PU_BONUS: u32 = 0x0000_0001;
const PU_HP: u32 = 0x0000_0004;

struct RolledPlayer {
    race: Option<PlayerRaceId>,
    class: Option<PlayerClassId>,
    age: i16,
    weight: i16,
    height: i16,
    gold: i32,
    stats: [i16; STAT_MAX],
    history: Option<String>,
    name: StrBuf<PLAYER_NAME_LEN>,
}

impl RolledPlayer {
    /// Port of `src/player-birth.c:save_roller_data:146-168`.
    fn save(player: &mut Player) -> Self {
        Self {
            race: player.race,
            class: player.r#class,
            age: player.age,
            weight: player.wt_birth,
            height: player.ht_birth,
            gold: player.au_birth,
            stats: player.stat_birth,
            history: player.history.take(),
            name: player.full_name,
        }
    }

    /// Port of `src/player-birth.c:load_roller_data:179-223`.
    fn restore(&self, player: &mut Player, starting_gold: u16) {
        player.race = self.race;
        player.r#class = self.class;
        player.age = self.age;
        player.wt = self.weight;
        player.wt_birth = self.weight;
        player.ht = self.height;
        player.ht_birth = self.height;
        player.au_birth = self.gold;
        player.au = i32::from(starting_gold);
        apply_stats(player, self.stats);
        player.history.clone_from(&self.history);
        player.full_name = self.name;
    }
}

struct BirthPoints {
    stats: [i16; STAT_MAX],
    spent: [i32; STAT_MAX],
    next_cost: [i32; STAT_MAX],
    remaining: i32,
}

impl Default for BirthPoints {
    /// Port of `src/player-birth.c:reset_stats:705-730`.
    fn default() -> Self {
        Self {
            stats: [10; STAT_MAX],
            spent: [0; STAT_MAX],
            next_cost: [STAT_COSTS[11]; STAT_MAX],
            remaining: BIRTH_POINTS,
        }
    }
}

impl BirthPoints {
    /// Port of `src/player-birth.c:buy_stat:732-767`.
    fn buy(&mut self, stat: usize) -> bool {
        let Some(&value) = self.stats.get(stat) else {
            return false;
        };
        let cost = self.next_cost[stat];
        if value == 18 || self.remaining < cost {
            return false;
        }
        let value = value + 1;
        self.stats[stat] = value;
        self.spent[stat] += cost;
        self.remaining -= cost;
        self.next_cost[stat] = STAT_COSTS.get(value as usize + 1).copied().unwrap_or(0);
        true
    }

    /// Port of `src/player-birth.c:sell_stat:770-799`.
    fn sell(&mut self, stat: usize) -> bool {
        let Some(&value) = self.stats.get(stat) else {
            return false;
        };
        if value == 10 {
            return false;
        }
        let credit = STAT_COSTS[value as usize];
        self.stats[stat] -= 1;
        self.spent[stat] -= credit;
        self.remaining += credit;
        self.next_cost[stat] = credit;
        true
    }

    fn announce(&self, events: &mut EventBus) {
        event_signal_birthpoints(events, &self.spent, &self.next_cost, self.remaining);
    }

    /// Port of `src/player-birth.c:recalculate_stats:681-703`.
    fn apply(&self, ctx: &mut BirthContext<'_>) {
        apply_stats(ctx.player, self.stats);
        ctx.player.au_birth = i32::from(ctx.data.constants.start_gold) + 50 * self.remaining;
        birth_bonuses(ctx);
        announce_stats(ctx.events);
    }

    /// Port of `src/player-birth.c:generate_stats:816-973`.
    fn generate(&mut self, ctx: &mut BirthContext<'_>) {
        let class =
            &ctx.data.classes.records[ctx.player.r#class.expect("selected class").0 as usize];
        let spell_stat = if class.magic.total_spells == 0 {
            STAT_STR as usize
        } else {
            let realm = class.magic.books[0].realm.expect("the first spell realm");
            ctx.data.realms[realm.0].stat as usize
        };
        let caster = class.max_attacks < 5;
        let warrior = class.max_attacks > 5;
        let str_stat = STAT_STR as usize;
        let dex_stat = STAT_DEX as usize;
        let con_stat = STAT_CON as usize;

        while self.stats[str_stat] < 17 && self.buy(str_stat) {}

        let mut dex_exhausted = false;
        if !caster {
            let mut blows = 10;
            let mut dex_break = 10;
            while self.remaining > 0 && self.stats[dex_stat] < 17 {
                if self.buy(dex_stat) {
                    self.announce(ctx.events);
                    self.apply(ctx);
                } else {
                    dex_exhausted = true;
                }
                let current_blows = ctx.player.state.num_blows / 10;
                if current_blows > blows {
                    blows = current_blows;
                    dex_break = self.stats[dex_stat];
                }
                if dex_exhausted {
                    break;
                }
            }
            if self.remaining > 0 {
                while self.stats[dex_stat] > dex_break {
                    self.sell(dex_stat);
                    dex_exhausted = false;
                }
            }
        }

        let trigger = if warrior {
            self.remaining
        } else {
            self.remaining / 2
        };
        if !warrior {
            self.buy_until(spell_stat, 18, trigger);
        }
        self.buy_until(con_stat, 16, trigger);

        for stat in [dex_stat, STAT_INT as usize, STAT_WIS as usize] {
            if stat == dex_stat && dex_exhausted || stat != dex_stat && stat == spell_stat {
                continue;
            }
            while self.buy(stat) {}
        }
        self.announce(ctx.events);
        self.apply(ctx);
    }

    fn buy_until(&mut self, stat: usize, upper: i16, budget: i32) {
        while self.stats[stat] < upper && self.spent[stat] < budget && self.buy(stat) {
            if self.spent[stat] > budget {
                self.sell(stat);
                break;
            }
        }
    }
}

/// State of the point-buy and roll-view controls in `src/player-birth.c:118-138`.
#[derive(Default)]
pub struct PlayerBirth {
    points: BirthPoints,
    previous: Option<RolledPlayer>,
    quickstart: Option<RolledPlayer>,
    rolled_stats: bool,
}

impl PlayerBirth {
    /// Start a fresh or quickstart birth.
    /// Port of `src/player-birth.c:do_cmd_birth_init:1049-1084`.
    pub fn begin(&mut self, ctx: &mut BirthContext<'_>) -> Result<(), BirthError> {
        if ctx.player.ht_birth != 0 {
            ctx.state.character_dungeon = false;
            advance_roman_suffix(ctx.player, ctx.messages, ctx.events);
            self.quickstart = Some(RolledPlayer::save(ctx.player));
        } else {
            let race = race_id(ctx.data, 0).ok_or(BirthError::UnknownRace)?;
            let class = class_id(ctx.data, 0).ok_or(BirthError::UnknownClass)?;
            ctx.state.character_dungeon = false;
            player_generate(
                ctx.data,
                ctx.rng,
                ctx.player,
                Some(race),
                Some(class),
                false,
            );
            self.quickstart = None;
        }
        event_signal_flag(ctx.events, EVENT_ENTER_BIRTH, self.quickstart.is_some());
        Ok(())
    }

    /// Restore initial statistics and optionally the prior character's choices.
    /// Port of `src/player-birth.c:do_birth_reset:1034-1047` and
    /// `src/player-birth.c:do_cmd_birth_reset:1086-1092`.
    pub fn reset(&mut self, ctx: &mut BirthContext<'_>) {
        clear_body_slots(ctx.data, ctx.player);
        player_init(ctx.data, ctx.state, ctx.events, ctx.player);
        self.points = BirthPoints::default();
        if let Some(quickstart) = &self.quickstart {
            quickstart.restore(ctx.player, ctx.data.constants.start_gold);
        }
        player_generate(
            ctx.data,
            ctx.rng,
            ctx.player,
            None,
            None,
            self.quickstart.is_some(),
        );
        ctx.player.depth = 0;
        birth_bonuses(ctx);
        self.rolled_stats = false;
    }

    /// Set a catalogue race by GUID, then regenerate the profile and point buy.
    /// Port of `src/player-birth.c:do_cmd_choose_race:1094-1103`.
    pub fn choose_race(&mut self, ctx: &mut BirthContext<'_>, guid: u32) -> bool {
        let Some(race) = race_id(ctx.data, guid) else {
            return false;
        };
        self.select(ctx, Some(race), None);
        true
    }

    /// Set a catalogue class by GUID, then regenerate the profile and point buy.
    /// Port of `src/player-birth.c:do_cmd_choose_class:1105-1114`.
    pub fn choose_class(&mut self, ctx: &mut BirthContext<'_>, guid: u32) -> bool {
        let Some(class) = class_id(ctx.data, guid) else {
            return false;
        };
        self.select(ctx, None, Some(class));
        true
    }

    fn select(
        &mut self,
        ctx: &mut BirthContext<'_>,
        race: Option<PlayerRaceId>,
        class: Option<PlayerClassId>,
    ) {
        player_generate(ctx.data, ctx.rng, ctx.player, race, class, false);
        self.points = BirthPoints::default();
        self.points.generate(ctx);
        self.rolled_stats = false;
    }

    /// Port of `src/player-birth.c:do_cmd_buy_stat:1116-1125`.
    pub fn buy_stat(&mut self, ctx: &mut BirthContext<'_>, stat: usize) -> bool {
        if self.rolled_stats || !self.points.buy(stat) {
            return false;
        }
        self.points.announce(ctx.events);
        self.points.apply(ctx);
        true
    }

    /// Port of `src/player-birth.c:do_cmd_sell_stat:1127-1136`.
    pub fn sell_stat(&mut self, ctx: &mut BirthContext<'_>, stat: usize) -> bool {
        if self.rolled_stats || !self.points.sell(stat) {
            return false;
        }
        self.points.announce(ctx.events);
        self.points.apply(ctx);
        true
    }

    /// Port of `src/player-birth.c:do_cmd_reset_stats:1138-1150`.
    pub fn reset_stats(&mut self, ctx: &mut BirthContext<'_>, generate: bool) {
        self.points = BirthPoints::default();
        self.points.apply(ctx);
        self.points.announce(ctx.events);
        if generate {
            self.points.generate(ctx);
        }
        self.rolled_stats = false;
    }

    /// Port of `src/player-birth.c:do_cmd_refresh_stats:1152-1157`.
    pub fn refresh_stats(&self, events: &mut EventBus) {
        if !self.rolled_stats {
            self.points.announce(events);
        }
    }

    /// Roll a new profile and retain the prior one for toggling.
    /// Port of `src/player-birth.c:do_cmd_roll_stats:1159-1193`.
    pub fn roll_stats(&mut self, ctx: &mut BirthContext<'_>) {
        self.previous = Some(RolledPlayer::save(ctx.player));
        let race = &ctx.data.player_races[ctx.player.race.expect("selected race").0 as usize];
        let class =
            &ctx.data.classes.records[ctx.player.r#class.expect("selected class").0 as usize];
        roll_base_stats(ctx.rng, ctx.player);
        for stat in 0..STAT_MAX {
            self.points.stats[stat] = modify_stat_value(
                ctx.player.stat_max[stat].into(),
                race.r_adj[stat] + class.c_adj[stat],
            );
        }
        birth_bonuses(ctx);
        let race = &ctx.data.player_races[ctx.player.race.expect("selected race").0 as usize];
        roll_dimensions(ctx.rng, ctx.player, race);
        ctx.player.history = get_history(&ctx.data.histories, ctx.rng, race.history);
        announce_stats(ctx.events);

        self.points.remaining = 0;
        self.points.spent = [0; STAT_MAX];
        self.points.next_cost = [0; STAT_MAX];
        self.points.announce(ctx.events);
        self.rolled_stats = true;
    }

    /// Swap the displayed rolled profile with the previously saved one.
    /// Port of `src/player-birth.c:do_cmd_prev_stats:1195-1208`.
    pub fn previous_stats(&mut self, ctx: &mut BirthContext<'_>) {
        if let Some(previous) = &mut self.previous {
            if previous.age != 0 {
                let current = RolledPlayer::save(ctx.player);
                previous.restore(ctx.player, ctx.data.constants.start_gold);
                *previous = current;
                birth_bonuses(ctx);
            }
        }
        announce_stats(ctx.events);
    }

    /// Port of `src/player-birth.c:do_cmd_choose_name:1210-1217`.
    pub fn choose_name(player: &mut Player, name: &CStr) {
        my_strcpy(&mut player.full_name.0, name, PLAYER_NAME_LEN);
    }

    /// Port of `src/player-birth.c:do_cmd_choose_history:1219-1230`.
    pub fn choose_history(player: &mut Player, history: &CStr) {
        player.history = Some(history.to_string_lossy().into_owned());
    }

    /// Complete birth with an infallible store reset.
    pub fn accept(
        &mut self,
        ctx: &mut BirthContext<'_>,
        paths: &Paths,
        log: &mut dyn Log,
        reset_stores: impl FnOnce(&mut BirthContext<'_>),
    ) -> Result<(), BirthError> {
        self.try_accept(ctx, paths, log, |ctx, _| {
            reset_stores(ctx);
            Ok(())
        })
    }

    /// Complete birth with store reset at its original place in the draw sequence.
    /// A reset failure returns its quit outcome before birth finalization.
    /// Port of `src/player-birth.c:do_cmd_accept_character:1232-1319`.
    pub fn try_accept(
        &mut self,
        ctx: &mut BirthContext<'_>,
        paths: &Paths,
        log: &mut dyn Log,
        reset_stores: impl FnOnce(&mut BirthContext<'_>, &mut dyn Log) -> Result<(), Quit>,
    ) -> Result<(), BirthError> {
        options_init_cheat(ctx.player);
        roll_hitpoints(ctx.player, ctx.rng);
        ignore_birth_init(ctx.data, ctx.state);

        ctx.player.hist = Default::default();
        history_add(
            Some(ctx.player),
            Some(c"Began the quest to destroy Morgoth."),
            HIST_PLAYER_BIRTH,
        );
        for line in [c" ", c"  ", c"====================", c"  ", c" "] {
            message_add(ctx.messages, line, MSG_GENERIC as u16);
        }

        embody(ctx.data, ctx.player);
        ctx.player.au = i32::from(ctx.data.constants.start_gold);
        ctx.player.au_birth = ctx.player.au;
        let class =
            &ctx.data.classes.records[ctx.player.r#class.expect("selected class").0 as usize];
        let spell_count = class.magic.total_spells as usize;
        ctx.player.spell_flags = vec![0; spell_count];
        ctx.player.spell_order = vec![99; spell_count];

        if ctx.player.opts.opt[OPT_BIRTH_KNOW_RUNES as usize] {
            learn_all_runes(ctx.data, ctx.state, ctx.messages, ctx.events, ctx.player);
        }
        let knowledge = ctx
            .player
            .obj_k
            .as_mut()
            .expect("starting object knowledge");
        knowledge.to_a = 1;
        knowledge.to_h = 1;
        knowledge.to_d = 1;

        reset_stores(ctx, log).map_err(BirthError::StoreReset)?;
        for (index, chunk) in ctx.state.chunks.iter_mut().enumerate() {
            if ![ctx.state.cave, ctx.player.cave]
                .into_iter()
                .flatten()
                .any(|id| id.0 == index)
            {
                *chunk = None;
            }
        }
        learn_innate_runes(ctx.data, ctx.state, ctx.messages, ctx.events, ctx.player);
        restore_artifacts(ctx, paths, log).map_err(BirthError::ArtifactTable)?;
        if ctx.player.opts.opt[OPT_BIRTH_RANDARTS as usize] {
            ctx.state.seed_randart = ctx.rng.randint0(0x1000_0000) as u32;
            generate_random_artifacts(
                ctx.data,
                ctx.player,
                ctx.rng,
                ctx.messages,
                ctx.events,
                ctx.state.seed_randart,
            )
            .ok_or(BirthError::Randarts)?;
        }
        ctx.state.seed_flavor = ctx.rng.randint0(0x1000_0000) as u32;
        flavor_init(paths, ctx.data, ctx.player, ctx.rng, ctx.state, log);
        if ctx.player.opts.opt[OPT_BIRTH_KNOW_FLAVORS as usize] {
            flavor_set_all_aware(ctx.data);
        }
        player_outfit(
            ctx.data,
            ctx.state,
            ctx.rng,
            ctx.messages,
            ctx.commands,
            ctx.events,
            ctx.player,
        );

        ctx.player.is_dead = false;
        ctx.player.upkeep.playing = true;
        cmd_disable_repeat(ctx.commands);
        if let Some(previous) = &mut self.previous {
            previous.history = None;
        }
        if let Some(quickstart) = &mut self.quickstart {
            quickstart.history = None;
        }
        event_signal(ctx.events, EVENT_LEAVE_BIRTH);
        Ok(())
    }
}

/// Apply the name stored in the queued birth command.
/// Port of `src/player-birth.c:do_cmd_choose_name:1210-1217`.
pub fn do_cmd_choose_name(player: &mut Player, cmd: &QueuedCommand) {
    let mut name = None;
    cmd_get_arg_string(cmd, c"name", &mut name);
    if let Some(name) = name {
        PlayerBirth::choose_name(player, name);
    }
}

/// Replace the history with the text stored in the queued birth command.
/// Port of `src/player-birth.c:do_cmd_choose_history:1219-1230`.
pub fn do_cmd_choose_history(player: &mut Player, cmd: &QueuedCommand) {
    let mut history = None;
    if cmd_get_arg_string(cmd, c"history", &mut history) != 0 {
        return;
    }

    if let Some(history) = history {
        PlayerBirth::choose_history(player, history);
    } else {
        player.history = None;
    }
}

#[test]
fn queued_birth_text_matches_pinned_c() {
    use crate::game::cmd::core::{cmd_set_arg_choice, cmd_set_arg_string, cmdq_peek, cmdq_push};
    use crate::types::cmd::CmdCode;
    use std::ffi::CString;

    fn decode_hex(hex: &str) -> Vec<u8> {
        if hex == "=" {
            return Vec::new();
        }
        (0..hex.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
            .collect()
    }

    fn initial_player() -> Player {
        let mut player = Player {
            full_name: StrBuf([0xa5; PLAYER_NAME_LEN]),
            history: Some("Previous history".to_owned()),
            ..Player::default()
        };
        PlayerBirth::choose_name(&mut player, c"Original");
        player
    }

    let mut rows =
        include_str!("../../../parity/tests/fixtures/queued-birth-text-choices.tsv").lines();
    assert_eq!(rows.next(), Some("case\tcommand\tinput\tname\thistory"));
    for row in rows {
        let fields: Vec<&str> = row.split('\t').collect();
        let [name, code, input, out_name, out_history] = fields.as_slice() else {
            panic!("invalid birth text fixture row {row}");
        };
        let input = (*input != "-").then(|| CString::new(decode_hex(input)).unwrap());
        let mut player = initial_player();
        let mut queue = CommandQueue::default();
        match *code {
            "name" => {
                assert_eq!(cmdq_push(&mut queue, CmdCode::CMD_NAME_CHOICE), 0);
                let command = cmdq_peek(&mut queue);
                cmd_set_arg_string(command, c"name", input.as_deref());
                do_cmd_choose_name(&mut player, command);
            }
            "history" => {
                assert_eq!(cmdq_push(&mut queue, CmdCode::CMD_HISTORY_CHOICE), 0);
                let command = cmdq_peek(&mut queue);
                cmd_set_arg_string(command, c"history", input.as_deref());
                do_cmd_choose_history(&mut player, command);
            }
            _ => panic!("unknown birth command {code}"),
        }
        drop(queue);
        assert_eq!(
            player.full_name.0.as_slice(),
            decode_hex(out_name),
            "{name}"
        );
        let history = (*out_history != "-").then(|| decode_hex(out_history));
        assert_eq!(
            player.history.as_deref().map(str::as_bytes),
            history.as_deref(),
            "{name}"
        );
    }

    let old = initial_player();
    let mut player = initial_player();
    let mut command = QueuedCommand::default();
    do_cmd_choose_name(&mut player, &command);
    do_cmd_choose_history(&mut player, &command);
    cmd_set_arg_choice(&mut command, c"name", 0);
    cmd_set_arg_choice(&mut command, c"history", 0);
    do_cmd_choose_name(&mut player, &command);
    do_cmd_choose_history(&mut player, &command);
    assert_eq!(player.full_name, old.full_name);
    assert_eq!(player.history, old.history);
}

/// Set up a character with an infallible store reset.
pub fn make_simple_player(
    ctx: &mut BirthContext<'_>,
    paths: &Paths,
    log: &mut dyn Log,
    race: Option<&CStr>,
    class: Option<&CStr>,
    name: Option<&CStr>,
    reset_stores: impl FnOnce(&mut BirthContext<'_>),
) -> Result<(), BirthError> {
    try_make_simple_player(ctx, paths, log, race, class, name, |ctx, _| {
        reset_stores(ctx);
        Ok(())
    })
}

/// Set up a character by catalogue names, propagating any store reset failure.
/// Port of `src/player-birth.c:player_make_simple:522-576` for direct callers.
pub fn try_make_simple_player(
    ctx: &mut BirthContext<'_>,
    paths: &Paths,
    log: &mut dyn Log,
    race: Option<&CStr>,
    class: Option<&CStr>,
    name: Option<&CStr>,
    reset_stores: impl FnOnce(&mut BirthContext<'_>, &mut dyn Log) -> Result<(), Quit>,
) -> Result<(), BirthError> {
    let race = match race {
        None => race_id(ctx.data, 0).and_then(|id| ctx.data.player_races.get(id.0 as usize)),
        Some(name) => ctx
            .data
            .player_races
            .iter()
            .find(|race| race.name.as_deref() == Some(name)),
    }
    .ok_or(BirthError::UnknownRace)?
    .ridx;
    let class = match class {
        None => class_id(ctx.data, 0).and_then(|id| ctx.data.classes.records.get(id.0 as usize)),
        Some(name) => ctx
            .data
            .classes
            .records
            .iter()
            .find(|class| class.name.as_deref() == Some(name)),
    }
    .ok_or(BirthError::UnknownClass)?
    .cidx;

    let mut birth = PlayerBirth::default();
    birth.begin(ctx)?;
    birth.reset(ctx);
    birth.choose_race(ctx, race);
    birth.choose_class(ctx, class);
    PlayerBirth::choose_name(ctx.player, name.unwrap_or(c"Simple"));
    birth.try_accept(ctx, paths, log, reset_stores)
}

fn race_id(data: &GameData, guid: u32) -> Option<PlayerRaceId> {
    data.player_races
        .iter()
        .position(|race| race.ridx == guid)
        .map(|id| PlayerRaceId(id as u32))
}

fn class_id(data: &GameData, guid: u32) -> Option<PlayerClassId> {
    data.classes
        .records
        .iter()
        .position(|class| class.cidx == guid)
        .map(|id| PlayerClassId(id as u32))
}

fn apply_stats(player: &mut Player, stats: [i16; STAT_MAX]) {
    player.stat_cur = stats;
    player.stat_max = stats;
    player.stat_birth = stats;
    player.stat_map = std::array::from_fn(|stat| stat as i16);
}

fn announce_stats(events: &mut EventBus) {
    for event in [EVENT_GOLD, EVENT_AC, EVENT_HP, EVENT_STATS] {
        event_signal(events, event);
    }
}

/// Port of `src/player-birth.c:get_bonuses:311-324`.
fn birth_bonuses(ctx: &mut BirthContext<'_>) {
    ctx.player.upkeep.update |= PU_BONUS | PU_HP;
    let display = PlayerDisplay {
        character_generated: false,
        map_is_visible: &|| false,
    };
    update_stuff(
        ctx.data,
        ctx.state,
        ctx.rng,
        ctx.messages,
        ctx.commands,
        ctx.events,
        &display,
        ctx.player,
    );
    ctx.player.chp = ctx.player.mhp;
    ctx.player.csp = ctx.player.msp;
}

/// Port of `src/player-birth.c:get_stats:231-276`.
fn roll_base_stats(rng: &mut Rng, player: &mut Player) {
    let dice = loop {
        let dice: [i32; 3 * STAT_MAX] = std::array::from_fn(|i| rng.randint1(3 + (i % 3) as i32));
        let total: i32 = dice.iter().sum();
        if ((7 * STAT_MAX) as i32 + 1..(9 * STAT_MAX) as i32).contains(&total) {
            break dice;
        }
    };
    let stats =
        std::array::from_fn(|i| (5 + dice[3 * i] + dice[3 * i + 1] + dice[3 * i + 2]) as i16);
    apply_stats(player, stats);
}

/// Port of `src/player-birth.c:roll_hp:279-308`.
fn roll_hitpoints(player: &mut Player, rng: &mut Rng) {
    let hitdie = i32::from(player.hitdie);
    let levels = PY_MAX_LEVEL as i32;
    let min = levels + levels * (hitdie - 1) * 3 / 8;
    let max = levels + levels * (hitdie - 1) * 5 / 8;
    loop {
        for level in 1..PY_MAX_LEVEL {
            player.player_hp[level] = player.player_hp[level - 1] + rng.randint1(hitdie) as i16;
        }
        if (min..=max).contains(&i32::from(player.player_hp[PY_MAX_LEVEL - 1])) {
            break;
        }
    }
}

fn clear_body_slots(data: &mut GameData, player: &Player) {
    if let Some(start) = player.body.slots {
        for slot in &mut data.bodies.slots[start.0..start.0 + usize::from(player.body.count)] {
            slot.obj = None;
        }
    }
}

/// Port of `src/player-birth.c:player_embody:369-385`.
fn embody(data: &mut GameData, player: &mut Player) {
    let race = &data.player_races[player.race.expect("selected race").0 as usize];
    player.body = data.bodies.bodies[race.body as usize].clone();
    clear_body_slots(data, player);
}

/// Reload the standard records before possibly generating random replacements.
/// `src/player-birth.c:do_cmd_accept_character:1276-1288`.
fn restore_artifacts(
    ctx: &mut BirthContext<'_>,
    paths: &Paths,
    log: &mut dyn Log,
) -> Result<(), FileParseError> {
    let error_limit = std::env::var_os("PARSE_ERROR_LIMIT")
        .and_then(|value| std::ffi::CString::new(value.as_encoded_bytes()).ok());
    let mut parser = FileParserContext {
        user_dir: &paths.user,
        gamedata_dir: &paths.gamedata,
        text: &TextHooks::default(),
        host: &mut StdHost,
        log,
        error_limit: get_parser_error_limit(error_limit.as_deref()),
    };
    ctx.data.artifacts = load_artifacts(
        ArtifactLookups {
            constants: &mut ctx.data.constants,
            object_bases: &mut ctx.data.object_bases,
            object_kinds: &mut ctx.data.object_kinds.records,
            activations: &ctx.data.activations.records,
            brands: &ctx.data.brands,
            slays: &ctx.data.slays,
            curses: &mut ctx.data.curses,
            colors: &Colors::default(),
            messages: ctx.messages,
            event_bus: ctx.events,
        },
        &mut parser,
    )?;
    ctx.state.artifact_upkeep = std::mem::take(&mut ctx.data.artifacts.upkeep);
    Ok(())
}

const ROMAN_NUMERALS: [(&[u8], i32); 13] = [
    (b"M", 1000),
    (b"CM", 900),
    (b"D", 500),
    (b"CD", 400),
    (b"C", 100),
    (b"XC", 90),
    (b"L", 50),
    (b"XL", 40),
    (b"X", 10),
    (b"IX", 9),
    (b"V", 5),
    (b"IV", 4),
    (b"I", 1),
];

/// Byte offset of the final Roman-numeral suffix, when present.
/// `src/player-birth.c:find_roman_suffix_start:1336-1354`.
pub(super) fn roman_suffix_offset(name: &[u8]) -> Option<usize> {
    let offset = name.iter().rposition(|&byte| byte == b' ')? + 1;
    name[offset..]
        .iter()
        .all(|symbol| b"IVXLCDM".contains(symbol))
        .then_some(offset)
}

/// Find the start of a possible Roman numerals suffix by going back from the
/// end of the string to a space, then checking that all the remaining chars
/// are valid Roman numerals.
///
/// Return the start position, or NULL if there isn't a valid suffix.
/// Port of `src/player-birth.c:find_roman_suffix_start:1336-1354`.
pub fn find_roman_suffix_start(buf: Option<&CStr>) -> Option<&CStr> {
    let buf = buf?;
    let offset = roman_suffix_offset(buf.to_bytes())?;
    CStr::from_bytes_with_nul(&buf.to_bytes_with_nul()[offset..]).ok()
}

/// `src/player-birth.c:int_to_roman:1368-1414` and `src/player-birth.c:roman_to_int:1428-1479`.
fn advance_roman_suffix(player: &mut Player, messages: &mut Messages, events: &mut EventBus) {
    let name = CStr::from_bytes_until_nul(&player.full_name.0).expect("terminated player name");
    let Some(suffix) = find_roman_suffix_start(Some(name)) else {
        return;
    };
    let mut suffix = suffix.to_bytes();
    let offset = name.to_bytes().len() - suffix.len();
    let mut value = i32::from(!suffix.is_empty());
    while !suffix.is_empty() {
        let (token, amount) = ROMAN_NUMERALS
            .iter()
            .filter(|(token, _)| suffix.starts_with(token))
            .max_by_key(|(token, _)| token.len())
            .expect("uppercase roman token");
        value += amount;
        suffix = &suffix[token.len()..];
    }
    let mut start = offset;
    for (symbol, amount) in ROMAN_NUMERALS {
        while value >= amount && start + symbol.len() < PLAYER_NAME_LEN {
            player.full_name.0[start..start + symbol.len()].copy_from_slice(symbol);
            start += symbol.len();
            value -= amount;
        }
        if value >= amount {
            break;
        }
    }
    if value == 0 && start != offset {
        player.full_name.0[start] = 0;
    } else {
        player.full_name.0[offset] = 0;
        msg(
            messages,
            events,
            Some(c"Sorry, could not deal with suffix"),
            &[],
        );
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
// END GENERATED SIGNATURE STUBS
