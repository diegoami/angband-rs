#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_on};
use crate::base::color::BASIC_COLORS;
use crate::base::rand::{damroll, rand_normal, rand_range};
use crate::base::types::loc_sum;
use crate::base::util::{quit, Quit};
use crate::cave::map::square_light_spot;
use crate::cave::square::{
    square, square_delete_object, square_is_monster_walkable, square_isdecoyed, square_isempty,
    square_ismon_restrict, square_isopen, square_iswarded, square_object, square_set_mon,
};
use crate::cave::{cave_monster, scatter_ext, view::distance, DDGRID_DDD};
use crate::game::message::msg;
use crate::game::world::turn_energy;
use crate::list::kind_flags::KF_QUEST_ART;
use crate::list::mon_race_flags::{
    RF_ATTR_RAND, RF_DROP_1, RF_DROP_2, RF_DROP_20, RF_DROP_3, RF_DROP_4, RF_DROP_40, RF_DROP_60,
    RF_DROP_GOOD, RF_DROP_GREAT, RF_FORCE_DEPTH, RF_FORCE_SLEEP, RF_MIMIC_INV, RF_MULTIPLY,
    RF_ONLY_GOLD, RF_ONLY_ITEM, RF_QUESTOR, RF_SEASONAL, RF_UNAWARE, RF_UNIQUE,
};
use crate::list::mon_temp_flags::{MFLAG_CAMOUFLAGE, MFLAG_NICE};
use crate::list::mon_timed::{MON_TMD_COMMAND, MON_TMD_SLEEP};
use crate::list::options::{OPT_CHEAT_HEAR, OPT_CHEAT_XTRA};
use crate::list::origins::{ORIGIN_DROP, ORIGIN_DROP_MIMIC};
use crate::list::player_timed::TMD_COMMAND;
use crate::mon::group::{
    monster_group_assign, monster_group_change_index, monster_group_free, monster_group_index_new,
    monster_remove_from_groups,
};
use crate::mon::predicate::monster_is_unique;
use crate::mon::types::MonsterGroupType::PRIMARY_GROUP;
use crate::mon::types::{Monster, MonsterDrop, MonsterGroupInfo, MonsterRace, MFLAG_SIZE, RF_SIZE};
use crate::mon::util::{monster_carry, update_mon};
use crate::obj::make::{apply_magic, copy_artifact_data, make_gold, make_object, object_prep};
use crate::obj::pile::{floor_carry, object_copy, object_delete};
use crate::obj::tval::tval_is_money_k;
use crate::obj::types::{ArtifactId, DetachedObject, Object, KF_SIZE};
use crate::obj::util::{
    convert_depth_to_origin, lookup_kind, mark_artifact_created, obj_is_known_artifact,
};
use crate::player::timed::{player_clear_timed, PlayerTimedContext, PlayerTimedHooks};
use crate::player::types::{ChunkId, Player};
use crate::types::cave::Chunk;
use crate::types::misc::{
    Aspect, EffectId, Loc, MonsterGroupId, MonsterId, MonsterRaceId, ObjectContainer, ObjectId,
    ObjectRef,
};
use crate::types::slots::follow_links;
use crate::types::state::{
    CommandQueue, EventBus, GameData, GameState, Log, Messages, Paths, Rng, Ui, VariadicArg,
};
use crate::types::target::Target;

const PU_UPDATE_VIEW: u32 = 0x20;
const PU_MONSTERS: u32 = 0x40;
const PR_HEALTH: u32 = 0x0200;

/// Reserve the next high-water slot, or the first dead slot once at capacity.
/// Port of `src/mon-make.c:mon_pop:646-684`.
pub fn mon_pop(
    game_data: &GameData,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    chunk: ChunkId,
) -> Option<MonsterId> {
    let arena = game_state.chunk_mut(chunk)?;
    let addressable = arena.monsters.len().min(i16::MAX as usize + 1);
    let limit = usize::from(game_data.constants.level_monster_max).min(addressable);
    let next = usize::from(arena.mon_max);
    let index = if (1..limit).contains(&next) {
        arena.mon_max += 1;
        Some(next)
    } else {
        (1..next.min(addressable)).find(|&index| {
            arena.monsters[index]
                .as_ref()
                .is_none_or(|monster| monster.race.is_none())
        })
    };
    if let Some(index) = index {
        arena.mon_cnt += 1;
        return Some(MonsterId(index as i16));
    }
    if game_state.character_dungeon {
        msg(
            &mut game_state.messages,
            event_bus,
            Some(c"Too many monsters!"),
            &[],
        );
    }
    None
}

/// Count general drops and walk the race's linked specified drops in order.
/// Port of `src/mon-make.c:mon_create_drop_count:699-743`.
pub fn mon_create_drop_count(
    rng: &mut Rng,
    race: &MonsterRace,
    drops: &[MonsterDrop],
    maximize: bool,
    specific: bool,
    specific_count: Option<&mut i32>,
) -> i32 {
    let mut total = 0;
    for (flag, chance) in [(RF_DROP_20, 20), (RF_DROP_40, 40), (RF_DROP_60, 60)] {
        if flag_has(&race.flags, RF_SIZE, flag) && (maximize || rng.randint0(100) < chance) {
            total += 1;
        }
    }
    for (flag, min, max) in [(RF_DROP_4, 2, 6), (RF_DROP_3, 2, 4), (RF_DROP_2, 1, 3)] {
        if flag_has(&race.flags, RF_SIZE, flag) {
            total += if maximize {
                max
            } else {
                rand_range(rng, min, max)
            };
        }
    }
    if flag_has(&race.flags, RF_SIZE, RF_DROP_1) {
        total += 1;
    }

    let mut specified = 0;
    let mut next = race.drops;
    while let Some(id) = next {
        let drop = &drops[id.0];
        if maximize {
            specified += drop.max as i32;
        } else if (rng.randint0(100) as u32) < drop.percent_chance {
            // The pinned specified range excludes its maximum unless it is fixed.
            specified += rng.randint0((drop.max - drop.min) as i32) + drop.min as i32;
        }
        next = drop.next;
    }
    if let Some(count) = specific_count {
        *count = specified;
    }
    if specific {
        total += specified;
    }
    total
}

/// Return the race's hit-point distribution at the requested aspect.
/// Port of `src/mon-make.c:mon_hp:956-976`.
pub fn mon_hp(rng: &mut Rng, race: Option<&MonsterRace>, hp_aspect: Aspect) -> i32 {
    let average = race.expect("monster hit points require a race").avg_hp;
    let deviation = (((average * 10) / 8) + 5) / 10 + i32::from(average > 1);
    match hp_aspect {
        Aspect::MINIMISE => average - 4 * deviation,
        Aspect::MAXIMISE | Aspect::EXTREMIFY => average + 4 * deviation,
        Aspect::AVERAGE => average,
        Aspect::RANDOMISE => i32::from(rand_normal(rng, average, deviation)),
    }
}

/// Add to the level's monster rating, saturating at its storage limit.
/// Port of `src/mon-make.c:add_to_monster_rating:1528-1534`.
pub fn add_to_monster_rating(chunk: &mut Chunk<Object, Monster>, part: u32) {
    chunk.mon_rating = chunk.mon_rating.saturating_add(part);
}

#[test]
fn construction_draws_match_pinned_hit_points_and_drop_counts() {
    use crate::base::bitflag::flag_on;
    use crate::mon::types::MonsterDropId;

    // 100 hit-point results from the pinned C mon_hp and Rand_normal.
    let seeds = [1, 3, 1234, 2026];
    let random_states = [2_524_885_223, 465_823_161, 128_476_320, 783_686_008];
    for (average, min, max, random) in [
        (1, 1, 1, [1, 1, 1, 1]),
        (2, -2, 6, [2, 1, 2, 2]),
        (17, 5, 29, [17, 14, 17, 15]),
        (100, 44, 156, [104, 84, 100, 90]),
        (3000, 1496, 4504, [3123, 2548, 2977, 2718]),
    ] {
        let race = MonsterRace {
            avg_hp: average,
            ..MonsterRace::default()
        };
        for (index, seed) in seeds.into_iter().enumerate() {
            for (aspect, expected) in [
                (Aspect::MINIMISE, min),
                (Aspect::MAXIMISE, max),
                (Aspect::EXTREMIFY, max),
                (Aspect::AVERAGE, average),
                (Aspect::RANDOMISE, random[index]),
            ] {
                let mut rng = Rng::default();
                rng.rand_value = seed;
                assert_eq!(mon_hp(&mut rng, Some(&race), aspect), expected);
                let state = if aspect == Aspect::RANDOMISE && average > 1 {
                    random_states[index]
                } else {
                    seed
                };
                assert_eq!(rng.rand_value, state);
            }
        }
    }

    let mut race = MonsterRace {
        drops: Some(MonsterDropId(0)),
        ..MonsterRace::default()
    };
    for flag in [
        RF_DROP_20, RF_DROP_40, RF_DROP_60, RF_DROP_4, RF_DROP_3, RF_DROP_2, RF_DROP_1,
    ] {
        flag_on(&mut race.flags, RF_SIZE, flag);
    }
    let drops = [
        MonsterDrop {
            next: Some(MonsterDropId(1)),
            min: 1,
            max: 6,
            percent_chance: 45,
            ..MonsterDrop::default()
        },
        MonsterDrop {
            min: 2,
            max: 2,
            percent_chance: 100,
            ..MonsterDrop::default()
        },
    ];
    // 24 count, specified-count, and RNG results from the pinned C drop helper.
    for (seed, random_total, random_specific, rng_after) in [
        (1, 13, 2, 2_633_739_833),
        (3, 13, 4, 3_746_093_720),
        (7, 11, 2, 2_083_449_087),
        (42, 13, 2, 3_884_214_914),
        (1234, 13, 6, 2_998_352_411),
        (2026, 13, 2, 3_741_690_434),
    ] {
        for (maximize, general, specified, state) in [
            (false, random_total, random_specific, rng_after),
            (true, 17, 8, seed),
        ] {
            for include in [false, true] {
                let mut rng = Rng::default();
                rng.rand_value = seed;
                let mut count = 0;
                let total = mon_create_drop_count(
                    &mut rng,
                    &race,
                    &drops,
                    maximize,
                    include,
                    Some(&mut count),
                );
                assert_eq!(total, general + if include { specified } else { 0 });
                assert_eq!(count, specified);
                assert_eq!(rng.rand_value, state);
            }
        }
    }
}

#[test]
fn construction_reuses_dead_slots_and_saturates_the_level_rating() {
    use crate::cave::cave_new;
    use crate::game::message::{message_str, messages_init, messages_num};

    let mut data = GameData::default();
    data.constants.level_monster_max = 4;
    let mut state = GameState::default();
    let mut event_bus = EventBus::default();
    messages_init(&mut state.messages);
    let chunk = cave_new(&data, &mut state, 3, 3).unwrap();
    state.chunk_mut(chunk).unwrap().mon_max = 2;

    // The pinned C probe extends before recycling slot one.
    for (slot, high_water, count) in [(2, 3, 1), (3, 4, 2), (1, 4, 3)] {
        assert_eq!(
            mon_pop(&data, &mut event_bus, &mut state, chunk),
            Some(MonsterId(slot))
        );
        let arena = state.chunk_mut(chunk).unwrap();
        assert_eq!((arena.mon_max, arena.mon_cnt), (high_water, count));
        arena.monsters[slot as usize].as_mut().unwrap().race = Some(MonsterRaceId(0));
    }
    assert_eq!(mon_pop(&data, &mut event_bus, &mut state, chunk), None);
    assert_eq!(messages_num(&state.messages), 0);
    state.character_dungeon = true;
    assert_eq!(mon_pop(&data, &mut event_bus, &mut state, chunk), None);
    assert_eq!(message_str(&state.messages, 0), c"Too many monsters!");

    let arena = state.chunk_mut(chunk).unwrap();
    assert_eq!((arena.mon_max, arena.mon_cnt), (4, 3));
    arena.mon_rating = u32::MAX - 20;
    for (add, expected) in [(19, u32::MAX - 1), (1, u32::MAX), (19, u32::MAX)] {
        add_to_monster_rating(arena, add);
        assert_eq!(arena.mon_rating, expected);
    }
}

/// One monster race allocation row (`src/alloc.h:alloc_entry:29-37`).
pub struct MonsterAllocationEntry {
    pub race: MonsterRaceId,
    pub min_depth: i32,
    /// Weight computed when allocation is initialized (`prob1`).
    pub base_weight: i32,
    /// Weight after the restriction hook is applied (`prob2`).
    pub prepared_weight: i32,
    /// Weight after eligibility is checked for the current selection (`prob3`).
    pub eligible_weight: i32,
}

/// Build the nonzero-rarity allocation rows.
/// Port of `src/mon-make.c:init_race_allocs:59-137`.
pub(crate) fn init_race_allocations(
    game_data: &GameData,
    game_state: &mut GameState,
    log: &mut dyn Log,
) -> Result<(), Quit> {
    let race_end = usize::from(game_data.constants.r_max).saturating_sub(1);
    let mut entries: Vec<_> = game_data
        .monsters
        .records
        .iter()
        .enumerate()
        .take(race_end)
        .skip(1)
        .filter(|(_, race)| race.rarity != 0)
        .map(|(index, race)| {
            let weight = (100 / race.rarity) * (1 + race.level / 10);
            MonsterAllocationEntry {
                race: MonsterRaceId(index as u32),
                min_depth: race.level,
                base_weight: weight,
                prepared_weight: weight,
                eligible_weight: weight,
            }
        })
        .collect();
    if !entries.iter().any(|entry| entry.min_depth == 0) {
        return Err(quit(log, Some(c"No town monsters!")));
    }

    // At equal depth the C places rows in loaded race index order.
    entries.sort_by_key(|entry| entry.min_depth);
    game_state.monster_allocations = entries;
    Ok(())
}

/// Release a game's race allocation rows.
/// Port of `src/mon-make.c:cleanup_race_allocs:139-141`.
pub(crate) fn cleanup_race_allocations(game_state: &mut GameState) {
    game_state.monster_allocations = Vec::new();
}

/// Prepare the allocation weights with an optional race filter.
/// Port of `src/mon-make.c:get_mon_num_prep:150-168`.
pub fn get_mon_num_prep(
    game_data: &GameData,
    game_state: &mut GameState,
    get_mon_num_hook: Option<&dyn Fn(&MonsterRace) -> bool>,
) {
    for entry in &mut game_state.monster_allocations {
        let race = &game_data.monsters.records[entry.race.0 as usize];
        entry.prepared_weight = if get_mon_num_hook.is_none_or(|hook| hook(race)) {
            entry.base_weight
        } else {
            0
        };
    }
}

/// Draw from the eligible weights in table order.
/// Port of `src/mon-make.c:get_mon_race_aux:175-193`.
fn get_mon_race_aux(
    rng: &mut Rng,
    total: i64,
    entries: &[MonsterAllocationEntry],
) -> MonsterRaceId {
    let mut value = i64::from(rng.randint0(total as i32));
    for entry in entries {
        if value < i64::from(entry.eligible_weight) {
            return entry.race;
        }
        value -= i64::from(entry.eligible_weight);
    }
    unreachable!("positive race allocation weight has no row");
}

/// Select a race by generated depth, actual depth, and seasonal eligibility.
/// Port of `src/mon-make.c:get_mon_num:221-303`.
pub fn get_mon_num(
    game_data: &GameData,
    rng: &mut Rng,
    game_state: &mut GameState,
    mut generated_level: i32,
    current_level: i32,
    seasonal_allowed: bool,
) -> Option<MonsterRaceId> {
    if generated_level > 0 && rng.one_in_(i32::from(game_data.constants.ood_monster_chance)) {
        generated_level +=
            (generated_level / 4 + 2).min(i32::from(game_data.constants.ood_monster_amount));
    }

    let mut total = 0i64;
    let races = &game_data.monsters.records;
    let entries = &mut game_state.monster_allocations;
    for entry in entries
        .iter_mut()
        .take_while(|entry| entry.min_depth <= generated_level)
    {
        entry.eligible_weight = 0;
        if generated_level > 0 && entry.min_depth <= 0 {
            continue;
        }

        let race = &races[entry.race.0 as usize];
        if (!seasonal_allowed && flag_has(&race.flags, RF_SIZE, RF_SEASONAL))
            || (race.cur_num >= i32::from(race.max_num)
                && flag_has(&race.flags, RF_SIZE, RF_UNIQUE))
            || (race.level > current_level && flag_has(&race.flags, RF_SIZE, RF_FORCE_DEPTH))
        {
            continue;
        }
        entry.eligible_weight = entry.prepared_weight;
        total += i64::from(entry.eligible_weight);
    }

    if total <= 0 {
        return None;
    }

    let mut selected = get_mon_race_aux(rng, total, entries);
    let reroll = rng.randint0(100);
    for cutoff in [60, 10] {
        if reroll < cutoff {
            let next = get_mon_race_aux(rng, total, entries);
            if races[next.0 as usize].level >= races[selected.0 as usize].level {
                selected = next;
            }
        }
    }
    Some(selected)
}

#[cfg(test)]
struct TestLog;

#[cfg(test)]
impl Log for TestLog {
    fn plog_aux(&mut self, _: &std::ffi::CStr) -> bool {
        true
    }
}

#[cfg(test)]
fn allocation_data() -> GameData {
    use crate::base::bitflag::flag_on;

    let mut data = GameData::default();
    data.constants.max_depth = 40;
    data.constants.ood_monster_amount = 5;
    // Rows 0 and 9 are excluded by index, and row 6 by rarity.
    data.monsters.records = [
        (0, 1),
        (0, 2),
        (20, 4),
        (4, 3),
        (4, 4),
        (10, 1),
        (4, 0),
        (20, 8),
        (4, 5),
        (0, 1),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (level, rarity))| MonsterRace {
        ridx: index as u32,
        level,
        rarity,
        ..MonsterRace::default()
    })
    .collect();
    data.constants.r_max = data.monsters.records.len() as u16;
    let races = &mut data.monsters.records;
    flag_on(&mut races[2].flags, RF_SIZE, RF_FORCE_DEPTH);
    flag_on(&mut races[4].flags, RF_SIZE, RF_UNIQUE);
    races[4].max_num = 1;
    races[4].cur_num = 1;
    flag_on(&mut races[5].flags, RF_SIZE, RF_SEASONAL);
    data
}

#[test]
fn race_allocation_rows_follow_loaded_order_at_equal_depth() {
    let data = allocation_data();
    let mut state = GameState::default();
    let mut other = GameState::default();
    cleanup_race_allocations(&mut state);
    init_race_allocations(&data, &mut state, &mut TestLog).unwrap();
    init_race_allocations(&data, &mut other, &mut TestLog).unwrap();
    let rows: Vec<_> = state
        .monster_allocations
        .iter()
        .map(|entry| {
            assert_eq!(entry.prepared_weight, entry.base_weight);
            assert_eq!(entry.eligible_weight, entry.base_weight);
            (entry.race.0, entry.min_depth, entry.base_weight)
        })
        .collect();
    assert_eq!(
        rows,
        [
            (1, 0, 50),
            (3, 4, 33),
            (4, 4, 25),
            (8, 4, 20),
            (5, 10, 200),
            (2, 20, 75),
            (7, 20, 36)
        ]
    );

    cleanup_race_allocations(&mut state);
    assert!(state.monster_allocations.is_empty());
    assert_eq!(other.monster_allocations.len(), rows.len());
    init_race_allocations(&data, &mut state, &mut TestLog).unwrap();
    assert_eq!(state.monster_allocations.len(), rows.len());
}

#[test]
fn race_allocation_requires_a_town_race() {
    let mut data = allocation_data();
    data.monsters.records[1].rarity = 0;
    let mut state = GameState::default();
    assert!(matches!(
        init_race_allocations(&data, &mut state, &mut TestLog),
        Err(Quit::Fatal(_))
    ));
    assert!(state.monster_allocations.is_empty());
}

#[test]
fn race_selection_matches_pinned_c_ids_and_quick_rng_states() {
    let mut data = allocation_data();
    let mut state = GameState::default();
    init_race_allocations(&data, &mut state, &mut TestLog).unwrap();
    let deny_all = |_: &MonsterRace| false;
    let only_seasonal = |race: &MonsterRace| race.ridx == 5;
    let only_forced = |race: &MonsterRace| race.ridx == 2;
    let scenarios: [(i32, i32, bool, u16, Option<&dyn Fn(&MonsterRace) -> bool>); 10] = [
        (0, 0, false, 3, None),
        (0, 0, false, 3, Some(&deny_all)),
        (4, 4, false, 3, None),
        (18, 5, false, 1, None),
        (10, 10, true, 3, None),
        (20, 20, false, 3, None),
        (10, 10, false, 3, Some(&only_seasonal)),
        (10, 10, true, 3, Some(&only_seasonal)),
        (20, 19, false, 3, Some(&only_forced)),
        (20, 20, false, 3, Some(&only_forced)),
    ];
    let seeds = [1, 3, 1234, 2026, 195_911_405];
    // Captured by calling the pinned mon-make.c and z-rand.c with this fixture.
    let expected_races = [
        [1, 1, 1, 1, 1],
        [0, 0, 0, 0, 0],
        [8, 8, 8, 3, 8],
        [3, 7, 3, 8, 3],
        [5, 5, 5, 5, 5],
        [2, 2, 7, 2, 7],
        [0, 0, 0, 0, 0],
        [5, 5, 5, 5, 5],
        [0, 0, 0, 0, 0],
        [2, 2, 2, 2, 2],
    ];
    let no_boost_draw = [
        662_824_084,
        679_304_702,
        833_985_566,
        2_317_064_273,
        336_023_920,
    ];
    let sampled = [
        3_295_386_429,
        2_692_258_143,
        3_709_390_079,
        2_513_352_886,
        3_669_613_934,
    ];
    let boost_only = [
        1_103_527_590,
        3_310_558_080,
        233_191_843,
        2_338_904_795,
        1_678_496_034,
    ];
    let expected_states = [
        no_boost_draw,
        seeds,
        sampled,
        no_boost_draw,
        sampled,
        sampled,
        boost_only,
        sampled,
        boost_only,
        sampled,
    ];

    for (scenario, (generated, current, seasonal, odds, filter)) in
        scenarios.into_iter().enumerate()
    {
        data.constants.ood_monster_chance = odds;
        get_mon_num_prep(&data, &mut state, filter);
        for (index, seed) in seeds.into_iter().enumerate() {
            let mut rng = Rng::default();
            rng.rand_value = seed;
            let selected = get_mon_num(&data, &mut rng, &mut state, generated, current, seasonal);
            assert_eq!(
                selected.map_or(0, |race| race.0),
                expected_races[scenario][index],
                "scenario {scenario}, seed {seed}"
            );
            assert_eq!(
                rng.rand_value, expected_states[scenario][index],
                "scenario {scenario}, seed {seed}"
            );
        }
        get_mon_num_prep(&data, &mut state, None);
        assert!(state
            .monster_allocations
            .iter()
            .all(|entry| entry.prepared_weight == entry.base_weight));
    }
}

/// Generate and carry the monster's initial drops.
/// `src/mon-make.c:mon_create_drop:751-892` (static).
fn mon_create_drop(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    chunk: ChunkId,
    monster: MonsterId,
    origin: u8,
) -> bool {
    let Some(arena) = game_state.chunk(chunk) else {
        return false;
    };
    let Some(mon) = cave_monster(arena, i32::from(monster.0)) else {
        return false;
    };
    let Some(current) = mon.race else {
        return false;
    };
    let effective = mon.original_race.unwrap_or(current);
    let races = &game_data.monsters.records;
    let race = &races[effective.0 as usize];
    let depth = arena.depth;
    let drop_depth = convert_depth_to_origin(depth);
    let unique = monster_is_unique(races, Some(mon));
    let has_flag = |flag| flag_has(&race.flags, RF_SIZE, flag);
    let great = has_flag(RF_DROP_GREAT);
    let good = great || has_flag(RF_DROP_GOOD);
    let gold_ok = !has_flag(RF_ONLY_ITEM);
    let item_ok = !has_flag(RF_ONLY_GOLD);
    let quest_artifacts = has_flag(RF_QUESTOR) && race.level == 100;
    let mut drop = race.drops;
    let mut number =
        mon_create_drop_count(rng, race, &game_data.monsters.drops, false, false, None);
    let mut monster_level = race.level;
    if unique {
        let thefts = game_state
            .lore
            .records
            .get(current.0 as usize)
            .map_or(0, |lore| lore.thefts);
        number = (number - i32::from(thefts)).max(0);
        monster_level = (monster_level + 15).min(monster_level * 2);
    }
    let level = ((monster_level + depth) / 2).max(monster_level).min(100);
    let mut any = false;

    if quest_artifacts {
        let end = usize::from(game_data.constants.a_max).min(game_data.artifacts.records.len());
        for index in 1..end {
            let artifact = &game_data.artifacts.records[index];
            let kind = lookup_kind(
                &game_data.object_kinds.records,
                messages,
                event_bus,
                artifact.tval,
                artifact.sval,
            )
            .expect("quest artifact's object kind");
            if !flag_has(&kind.kind_flags, KF_SIZE, KF_QUEST_ART) {
                continue;
            }
            let mut object = Object::default();
            object_prep(game_data, rng, &mut object, kind, 100, Aspect::RANDOMISE);
            object.artifact = Some(ArtifactId(artifact.aidx));
            copy_artifact_data(game_data, rng, &mut object, artifact);
            mark_artifact_created(&mut game_state.artifact_upkeep, Some(artifact), true);
            object.origin = origin;
            object.origin_depth = drop_depth;
            object.origin_race = Some(current);
            object.number = 1;
            let mut object = Some(DetachedObject {
                real: object,
                known: None,
            });
            if monster_carry(
                game_data,
                player,
                messages,
                event_bus,
                game_state,
                chunk,
                monster,
                &mut object,
            ) {
                any = true;
            } else {
                let artifact = &game_data.artifacts.records[index];
                mark_artifact_created(&mut game_state.artifact_upkeep, Some(artifact), false);
            }
        }
    }

    while let Some(id) = drop {
        let spec = game_data.monsters.drops[id.0].clone();
        drop = spec.next;
        if rng.randint0(100) as u32 >= spec.percent_chance {
            continue;
        }
        let mut object = if let Some(kind) = spec.kind {
            let kind = &game_data.object_kinds.records[kind.0 as usize];
            let mut object = Object::default();
            object_prep(game_data, rng, &mut object, kind, level, Aspect::RANDOMISE);
            apply_magic(
                game_data,
                player,
                rng,
                messages,
                event_bus,
                game_state,
                &mut object,
                level,
                true,
                good,
                great,
                unique,
            );
            object
        } else {
            let Some(object) = make_object(
                game_data,
                player,
                rng,
                messages,
                event_bus,
                game_state,
                Some(chunk),
                level,
                good,
                great,
                unique,
                None,
                spec.tval as i32,
            ) else {
                continue;
            };
            object
        };
        object.origin = origin;
        object.origin_depth = drop_depth;
        object.origin_race = Some(effective);
        object.number = if object.artifact.is_some() {
            1
        } else {
            (rng.randint0((spec.max - spec.min) as i32) as u32 + spec.min) as u8
        };
        let mut object = Some(DetachedObject {
            real: object,
            known: None,
        });
        any |= monster_carry(
            game_data,
            player,
            messages,
            event_bus,
            game_state,
            chunk,
            monster,
            &mut object,
        );
    }

    for _ in 0..number {
        let mut object = if gold_ok && (!item_ok || rng.randint0(100) < 50) {
            make_gold(
                game_data,
                player,
                rng,
                messages,
                event_bus,
                level,
                Some(c"any"),
            )
        } else {
            let Some(object) = make_object(
                game_data,
                player,
                rng,
                messages,
                event_bus,
                game_state,
                Some(chunk),
                level,
                good,
                great,
                unique,
                None,
                0,
            ) else {
                continue;
            };
            object
        };
        object.origin = origin;
        object.origin_depth = drop_depth;
        object.origin_race = Some(effective);
        let mut object = Some(DetachedObject {
            real: object,
            known: None,
        });
        if monster_carry(
            game_data,
            player,
            messages,
            event_bus,
            game_state,
            chunk,
            monster,
            &mut object,
        ) {
            any = true;
        } else if let Some(artifact) = object
            .and_then(|item| item.real.artifact)
            .and_then(|id| game_data.artifacts.records.get(id.0 as usize))
        {
            mark_artifact_created(&mut game_state.artifact_upkeep, Some(artifact), false);
        }
    }
    any
}

#[test]
fn monster_drop_inventory_and_rng_match_the_pinned_fixture() {
    use crate::base::bitflag::flag_on;
    use crate::cave::cave_new;
    use crate::list::origins::ORIGIN_DROP;
    use crate::list::tvals::{TV_FOOD, TV_GOLD};
    use crate::mon::types::{MonsterDropId, MonsterLore};
    use crate::obj::types::{Artifact, ArtifactUpkeep, ObjectBase, ObjectBaseId, ObjectKind};
    use crate::types::misc::ObjectKindId;

    let mut data = GameData::default();
    data.constants.a_max = 3;
    data.constants.great_ego = 20;
    data.constants.max_depth = 40;
    data.constants.level_monster_max = 2;
    data.object_bases.push(ObjectBase {
        max_stack: 99,
        ..ObjectBase::default()
    });
    data.object_kinds.records = [(TV_FOOD, 1), (TV_FOOD, 2), (TV_GOLD, 1)]
        .into_iter()
        .enumerate()
        .map(|(index, (tval, sval))| ObjectKind {
            kidx: index as u32,
            tval,
            sval,
            base: Some(ObjectBaseId(0)),
            ..ObjectKind::default()
        })
        .collect();
    flag_on(
        &mut data.object_kinds.records[0].kind_flags,
        KF_SIZE,
        KF_QUEST_ART,
    );
    data.artifacts.records = vec![
        Artifact::default(),
        Artifact {
            aidx: 1,
            tval: TV_FOOD,
            sval: 1,
            ..Artifact::default()
        },
        Artifact {
            aidx: 2,
            tval: TV_FOOD,
            sval: 2,
            ..Artifact::default()
        },
    ];
    let mut ordinary = MonsterRace {
        level: 6,
        ..MonsterRace::default()
    };
    for flag in [RF_DROP_2, RF_ONLY_GOLD] {
        flag_on(&mut ordinary.flags, RF_SIZE, flag);
    }
    let mut questor = MonsterRace {
        level: 100,
        drops: Some(MonsterDropId(0)),
        ..MonsterRace::default()
    };
    for flag in [RF_DROP_1, RF_ONLY_GOLD, RF_UNIQUE, RF_QUESTOR] {
        flag_on(&mut questor.flags, RF_SIZE, flag);
    }
    data.monsters.records = vec![ordinary, questor];
    data.monsters.drops = vec![
        MonsterDrop {
            next: Some(MonsterDropId(1)),
            kind: Some(ObjectKindId(1)),
            ..MonsterDrop::default()
        },
        MonsterDrop {
            kind: Some(ObjectKindId(1)),
            percent_chance: 100,
            min: 2,
            max: 5,
            ..MonsterDrop::default()
        },
    ];

    let expected_gold = [(2, 3, 129, 0, false)];
    let expected_quest = [(1, 3, 0, 1, false), (0, 1, 0, 0, true)];
    for (shapechanged, allowed, expected_rng, expected) in [
        (false, true, 812178982, expected_gold.as_slice()),
        (true, true, 2491909318, expected_quest.as_slice()),
        (true, false, 2491909318, [].as_slice()),
    ] {
        let mut state = GameState::default();
        state.lore.records = vec![
            MonsterLore {
                thefts: 1,
                ..MonsterLore::default()
            },
            MonsterLore::default(),
        ];
        state.artifact_upkeep = (0..3)
            .map(|aidx| ArtifactUpkeep {
                aidx,
                ..ArtifactUpkeep::default()
            })
            .collect();
        let chunk = cave_new(&data, &mut state, 3, 3).unwrap();
        let arena = state.chunk_mut(chunk).unwrap();
        arena.depth = 12;
        if !allowed {
            arena.obj_max = 0;
        }
        let monster = MonsterId(1);
        arena.monsters[1] = Some(Monster {
            midx: 1,
            race: Some(MonsterRaceId(0)),
            original_race: shapechanged.then_some(MonsterRaceId(1)),
            ..Monster::default()
        });
        let mut rng = Rng::default();
        rng.rand_value = 12345;
        let any = mon_create_drop(
            &mut data,
            &mut Player::default(),
            &mut rng,
            &mut Messages::default(),
            &mut EventBus::default(),
            &mut state,
            chunk,
            monster,
            ORIGIN_DROP as u8,
        );
        assert_eq!(any, allowed);
        assert_eq!(rng.rand_value, expected_rng);
        assert_eq!(state.artifact_upkeep[1].created, shapechanged && allowed);
        assert!(!state.artifact_upkeep[2].created);
        let arena = state.chunk(chunk).unwrap();
        let holder = cave_monster(arena, 1).unwrap();
        let inventory: Vec<_> =
            follow_links(holder.held_obj, |id| arena.object(id), |obj| obj.next)
                .map(|obj| {
                    let obj = obj.unwrap();
                    assert_eq!(
                        (obj.origin, obj.origin_depth, obj.held_m_idx),
                        (ORIGIN_DROP as u8, 12, 1)
                    );
                    (
                        obj.kind.unwrap().0,
                        obj.number,
                        obj.pval,
                        obj.origin_race.unwrap().0,
                        obj.artifact.is_some(),
                    )
                })
                .collect();
        assert_eq!(inventory, expected);
    }
}

/// Create the floor object a monster imitates.
/// Rust ownership signature.
/// Port of `src/mon-make.c:mon_create_mimicked_object:899-946`.
pub fn mon_create_mimicked_object(
    paths: &Paths,
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    log: &mut dyn Log,
    chunk: ChunkId,
    monster: MonsterId,
) {
    let Some(arena) = game_state.chunk(chunk) else {
        return;
    };
    let Some(mon) = cave_monster(arena, i32::from(monster.0)) else {
        return;
    };
    let Some(race) = mon
        .race
        .and_then(|id| game_data.monsters.records.get(id.0 as usize))
    else {
        return;
    };
    let (grid, depth, level) = (mon.grid, arena.depth, race.level);
    let carry = flag_has(&race.flags, RF_SIZE, RF_MIMIC_INV);

    let kinds = follow_links(
        race.mimic_kinds,
        |id| game_data.monsters.mimics.get(id.0),
        |mimic| mimic.next,
    );
    let mut selected = None;
    for (index, mimic) in kinds.enumerate() {
        let mimic = mimic.expect("listed mimic kind");
        if rng.one_in_(index as i32 + 1) {
            selected = mimic.kind;
        }
    }
    let Some(kind) = selected.and_then(|id| game_data.object_kinds.records.get(id.0 as usize))
    else {
        return;
    };

    let mut real = if tval_is_money_k(Some(kind)) {
        make_gold(
            game_data,
            player,
            rng,
            messages,
            event_bus,
            depth,
            kind.name.as_deref(),
        )
    } else {
        let mut object = Object::default();
        object_prep(game_data, rng, &mut object, kind, level, Aspect::RANDOMISE);
        apply_magic(
            game_data,
            player,
            rng,
            messages,
            event_bus,
            game_state,
            &mut object,
            level,
            true,
            false,
            false,
            false,
        );
        object.number = 1;
        object.origin = ORIGIN_DROP_MIMIC as u8;
        object.origin_depth = convert_depth_to_origin(depth);
        object
    };
    real.mimicking_m_idx = monster.0;
    place_disguise(
        game_data,
        game_state,
        player,
        rng,
        messages,
        event_bus,
        chunk,
        monster,
        grid,
        DetachedObject { real, known: None },
        carry,
    );
}

/// Move an unknown disguise, keeping a separately remembered original if needed.
/// Port of `src/mon-util.c:move_mimicked_object:526-565`.
pub(crate) fn move_mimicked_object(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    chunk: ChunkId,
    monster: MonsterId,
    src: Loc,
    dest: Loc,
) {
    let Some(arena) = game_state.chunk(chunk) else {
        return;
    };
    let Some(mon) = cave_monster(arena, i32::from(monster.0)) else {
        return;
    };
    let Some(race) = mon
        .race
        .and_then(|id| game_data.monsters.records.get(id.0 as usize))
    else {
        return;
    };
    let carry = flag_has(&race.flags, RF_SIZE, RF_MIMIC_INV);
    let old_id = mon.mimicked_obj.expect("mimic has a disguise");
    let old = arena.object(old_id).expect("listed disguise");
    let mut real = Object::default();
    object_copy(&mut real, old);
    real.oidx = 0;
    real.known = None;
    let known = old.known.map(|id| {
        let original = player
            .cave
            .and_then(|chunk| game_state.chunk(chunk))
            .and_then(|memory| memory.object(id))
            .expect("remembered disguise");
        let mut copy = Object::default();
        object_copy(&mut copy, original);
        copy.oidx = 0;
        copy.grid = Loc::default();
        copy
    });
    game_state.chunk_mut(chunk).expect("mimic chunk").objects[usize::from(old_id.0)]
        .as_mut()
        .expect("listed disguise")
        .mimicking_m_idx = 0;
    place_disguise(
        game_data,
        game_state,
        player,
        rng,
        messages,
        event_bus,
        chunk,
        monster,
        dest,
        DetachedObject { real, known },
        carry,
    );
    square_delete_object(
        game_data, game_state, player, rng, messages, event_bus, chunk, src, old_id, true, false,
    );
}

fn place_disguise(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    chunk: ChunkId,
    monster: MonsterId,
    grid: Loc,
    disguise: DetachedObject,
    carry: bool,
) {
    let mut object = Some(disguise);
    let placed = floor_carry(
        game_data,
        game_state,
        player,
        rng,
        messages,
        event_bus,
        chunk,
        grid,
        &mut object,
        None,
    );
    let arena = game_state.chunk_mut(chunk).expect("live mimic chunk");
    // An object with a mimic backlink cannot stack with another floor object.
    let disguise = placed.then(|| square_object(arena, grid).expect("placed disguise"));
    arena.monsters[monster.0 as usize]
        .as_mut()
        .expect("live mimic")
        .mimicked_obj = disguise;
    if !placed && carry {
        object
            .as_mut()
            .expect("rejected disguise")
            .real
            .mimicking_m_idx = 0;
        monster_carry(
            game_data,
            player,
            messages,
            event_bus,
            game_state,
            chunk,
            monster,
            &mut object,
        );
    }
}

#[test]
fn moving_mimic_disguises_matches_pinned_c() {
    use crate::base::bitflag::flag_off;
    use crate::cave::{cave_new, object_lists_check_integrity};
    use crate::game::message::{messages_init, messages_num};
    use crate::list::square_flags::{SQUARE_SEEN, SQUARE_VIEW};
    use crate::list::terrain::FEAT_FLOOR;
    use crate::list::terrain_flags::{TF_FLOOR, TF_LOS, TF_OBJECT};
    use crate::list::tvals::TV_WAND;
    use crate::obj::types::{ObjectBase, ObjectBaseId, ObjectKind, OBJ_NOTICE_IMAGINED};
    use crate::types::cave::{Feature, SQUARE_SIZE, TF_SIZE};
    use crate::types::misc::ObjectKindId;
    use std::fmt::Write;

    const FLOOR: u8 = 1;
    const MEMORY: u8 = 2;
    const CARRY: u8 = 4;
    const FORGET: u8 = 8;
    const PEER: u8 = 16;
    const SRC: Loc = Loc { x: 4, y: 4 };
    const DEST: Loc = Loc { x: 5, y: 4 };
    const MONSTER: MonsterId = MonsterId(7);

    fn item(remembered: bool, mimic: i16) -> Option<DetachedObject> {
        let object = Object {
            kind: Some(ObjectKindId(1)),
            tval: TV_WAND as u8,
            number: 1,
            pval: 4,
            held_m_idx: MONSTER.0,
            ..Object::default()
        };
        let known = remembered.then(|| {
            let mut known = Object::default();
            object_copy(&mut known, &object);
            known
        });
        Some(DetachedObject {
            real: Object {
                mimicking_m_idx: mimic,
                ..object
            },
            known,
        })
    }

    let mut trace = String::new();
    for (scenario, flags) in [
        ("floor", FLOOR | PEER),
        ("remembered", FLOOR | MEMORY),
        ("inventory", CARRY),
        ("discard", 0),
        ("unobserved", FLOOR | FORGET),
    ] {
        let mut data = GameData {
            features: vec![Feature::default(); FEAT_FLOOR as usize + 1],
            ..GameData::default()
        };
        data.constants.floor_size = 2;
        data.constants.level_monster_max = 8;
        data.constants.ordinary_kind_max = 3;
        data.object_bases.push(ObjectBase {
            max_stack: 20,
            ..ObjectBase::default()
        });
        data.object_kinds.records = vec![
            ObjectKind::default(),
            ObjectKind {
                kidx: 1,
                tval: TV_WAND,
                base: Some(ObjectBaseId(0)),
                aware: true,
                ..ObjectKind::default()
            },
        ];
        for flag in [TF_LOS, TF_OBJECT, TF_FLOOR] {
            flag_on(&mut data.features[FEAT_FLOOR as usize].flags, TF_SIZE, flag);
        }
        let mut race = MonsterRace::default();
        if flags & CARRY != 0 {
            flag_on(&mut race.flags, RF_SIZE, RF_MIMIC_INV);
        }
        data.monsters.records = vec![race];
        let mut state = GameState::default();
        let chunk = cave_new(&data, &mut state, 9, 9).unwrap();
        let memory = cave_new(&data, &mut state, 9, 9).unwrap();
        state.cave = Some(chunk);
        let mut player = Player {
            cave: Some(memory),
            obj_k: Some(Box::default()),
            ..Player::default()
        };
        player.opts.opt[crate::list::options::OPT_BIRTH_STACKING as usize] = true;
        let mut events = EventBus::default();
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut rng = Rng::default();
        let cave = state.chunk_mut(chunk).unwrap();
        let index = MONSTER.0 as usize;
        cave.monsters[index] = Some(Monster {
            midx: i32::from(MONSTER.0),
            grid: SRC,
            race: Some(MonsterRaceId(0)),
            ..Monster::default()
        });
        let src = &mut cave.squares[SRC.y as usize][SRC.x as usize];
        src.feat = FEAT_FLOOR as u8;
        if flags & MEMORY != 0 {
            for flag in [SQUARE_VIEW, SQUARE_SEEN] {
                flag_on(&mut src.info, SQUARE_SIZE, flag);
            }
        }
        if flags & FLOOR != 0 {
            cave.squares[DEST.y as usize][DEST.x as usize].feat = FEAT_FLOOR as u8;
        }
        assert!(floor_carry(
            &mut data,
            &mut state,
            &mut player,
            &mut rng,
            &mut messages,
            &mut events,
            chunk,
            SRC,
            &mut item(flags & FORGET == 0, MONSTER.0),
            None,
        ));
        let cave = state.chunk_mut(chunk).unwrap();
        let original_id = square_object(cave, SRC).unwrap();
        cave.monsters[index].as_mut().unwrap().mimicked_obj = Some(original_id);
        player.upkeep.object = Some(ObjectRef {
            container: ObjectContainer::Chunk,
            id: original_id,
        });
        let source_info = &mut cave.squares[SRC.y as usize][SRC.x as usize].info;
        for flag in [SQUARE_VIEW, SQUARE_SEEN] {
            flag_off(source_info, SQUARE_SIZE, flag);
        }
        if flags & PEER != 0 {
            assert!(floor_carry(
                &mut data,
                &mut state,
                &mut player,
                &mut rng,
                &mut messages,
                &mut events,
                chunk,
                DEST,
                &mut item(true, 0),
                None,
            ));
        }

        move_mimicked_object(
            &mut data,
            &mut state,
            &mut player,
            &mut rng,
            &mut messages,
            &mut events,
            chunk,
            MONSTER,
            SRC,
            DEST,
        );
        object_lists_check_integrity(&state, &player, chunk, Some(memory));
        let cave = state.chunk(chunk).unwrap();
        let remembered = state.chunk(memory).unwrap();
        let monster = cave.monsters[index].as_ref().unwrap();
        let slot_id = |id: Option<ObjectId>| id.map_or(0, |id| id.0);
        writeln!(
            trace,
            "mimic-move {scenario} summary {} {} {} {} {} {} {} {}",
            slot_id(monster.mimicked_obj),
            slot_id(monster.held_obj),
            u8::from(square_object(cave, SRC).is_none()),
            slot_id(square_object(cave, DEST)),
            slot_id(square_object(remembered, SRC)),
            slot_id(player.upkeep.object.map(|item| item.id)),
            rng.rand_value,
            messages_num(&messages),
        )
        .unwrap();
        for slot in 1..=3 {
            let id = ObjectId(slot);
            let real = cave.object(id);
            let known = remembered.object(id);
            writeln!(
                trace,
                "mimic-move {scenario} slot {slot} {} {} {} {} {} {} {} {} {} {}",
                u8::from(real.is_some()),
                real.map_or(0, |item| item.mimicking_m_idx),
                real.map_or(0, |item| item.held_m_idx),
                real.map_or(0, |item| item.grid.x),
                real.map_or(0, |item| item.grid.y),
                u8::from(known.is_some()),
                known.map_or(0, |item| item.held_m_idx),
                known.map_or(0, |item| item.grid.x),
                known.map_or(0, |item| item.grid.y),
                u8::from(known.is_some_and(|item| item.notice & OBJ_NOTICE_IMAGINED as u8 != 0)),
            )
            .unwrap();
        }
    }
    assert_eq!(
        trace,
        include_str!("../../../parity/tests/fixtures/move-mimic-disguise.txt")
    );
}

#[test]
fn seeded_mimic_disguises_use_floor_inventory_and_discard() {
    use crate::base::bitflag::{flag_off, flag_on};
    use crate::cave::cave_new;
    use crate::list::terrain_flags::TF_OBJECT;
    use crate::list::tvals::{TV_FOOD, TV_GOLD};
    use crate::mon::types::{MonsterMimic, MonsterMimicId};
    use crate::obj::types::{ObjectBase, ObjectBaseId, ObjectKind};
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::misc::ObjectKindId;

    let mut data = GameData::default();
    data.constants.level_monster_max = 2;
    data.constants.max_depth = 40;
    data.constants.great_ego = 20;
    data.constants.floor_size = 8;
    data.features = vec![Feature::default(), Feature::default()];
    flag_on(&mut data.features[1].flags, TF_SIZE, TF_OBJECT);
    data.object_bases.push(ObjectBase {
        max_stack: 8,
        ..ObjectBase::default()
    });
    data.object_kinds.records = [
        (0, TV_FOOD, c"first"),
        (1, TV_FOOD, c"second"),
        (2, TV_GOLD, c"copper"),
    ]
    .map(|(kidx, tval, name)| ObjectKind {
        kidx,
        tval,
        sval: kidx as i32 + 1,
        name: Some(name.to_owned()),
        base: Some(ObjectBaseId(0)),
        ..ObjectKind::default()
    })
    .into();
    data.monsters.records.push(MonsterRace {
        level: 8,
        mimic_kinds: Some(MonsterMimicId(0)),
        ..MonsterRace::default()
    });
    data.monsters.mimics = (0..3)
        .map(|index| MonsterMimic {
            next: (index < 2).then_some(MonsterMimicId(index + 1)),
            kind: Some(ObjectKindId(index as u32)),
        })
        .collect();
    let grid = Loc { x: 2, y: 3 };
    // Pinned C fixture with controlled floor acceptance. F = floor, H = held, D = discarded.
    for (seed, kind, destination) in [
        (1, 1, 'F'),
        (2, 0, 'H'),
        (3, 2, 'D'),
        (4, 1, 'F'),
        (5, 1, 'H'),
        (6, 0, 'D'),
        (7, 2, 'F'),
        (8, 1, 'H'),
        (9, 1, 'D'),
    ] {
        let flags = &mut data.monsters.records[0].flags;
        if destination == 'H' {
            flag_on(flags, RF_SIZE, RF_MIMIC_INV);
        } else {
            flag_off(flags, RF_SIZE, RF_MIMIC_INV);
        }
        let mut state = GameState::default();
        let chunk = cave_new(&data, &mut state, 5, 5).unwrap();
        let arena = state.chunk_mut(chunk).unwrap();
        arena.depth = 12;
        arena.squares[3][2].feat = u8::from(destination == 'F');
        arena.monsters[1] = Some(Monster {
            midx: 1,
            race: Some(MonsterRaceId(0)),
            grid,
            ..Monster::default()
        });
        let mut rng = Rng::default();
        rng.rand_value = seed;
        mon_create_mimicked_object(
            &Paths::default(),
            &mut data,
            &mut Player::default(),
            &mut rng,
            &mut Messages::default(),
            &mut EventBus::default(),
            &mut state,
            &mut TestLog,
            chunk,
            MonsterId(1),
        );
        let arena = state.chunk(chunk).unwrap();
        let monster = arena.monsters[1].as_ref().unwrap();
        let fixed = square_object(arena, grid);
        assert_eq!(fixed.is_some(), destination == 'F', "seed {seed}");
        assert_eq!(monster.mimicked_obj, fixed, "seed {seed}");
        assert_eq!(
            monster.held_obj.is_some(),
            destination == 'H',
            "seed {seed}"
        );
        if let Some(id) = fixed.or(monster.held_obj) {
            let object = arena.object(id).unwrap();
            let floor = destination == 'F';
            assert_eq!(object.kind, Some(ObjectKindId(kind)), "seed {seed}");
            assert_eq!(object.number, 1);
            assert_eq!(object.mimicking_m_idx, i16::from(floor));
            assert_eq!(object.held_m_idx, i16::from(!floor));
            assert_eq!(object.grid, if floor { grid } else { Loc::default() });
            let origin = if kind == 2 {
                (0, 0)
            } else {
                (ORIGIN_DROP_MIMIC as u8, 12)
            };
            assert_eq!((object.origin, object.origin_depth), origin);
        } else {
            assert!(arena.objects.iter().all(Option::is_none));
        }
    }
}

struct Placement<'a> {
    paths: &'a Paths,
    data: &'a mut GameData,
    player: &'a mut Player,
    rng: &'a mut Rng,
    messages: &'a mut Messages,
    commands: &'a mut CommandQueue,
    events: &'a mut EventBus,
    state: &'a mut GameState,
    log: &'a mut dyn Log,
    chunk: ChunkId,
    origin: u8,
}

impl Placement<'_> {
    fn install(&mut self, grid: Loc, mut mon: Monster) -> Option<MonsterId> {
        let arena = self.state.chunk(self.chunk)?;
        if square(arena, grid)?.mon > 0 {
            return None;
        }
        let current = mon.race?;
        let reproduces = flag_has(
            &self.data.monsters.records.get(current.0 as usize)?.flags,
            RF_SIZE,
            RF_MULTIPLY,
        );
        let effective = mon.original_race.unwrap_or(current);
        self.data.monsters.records.get(effective.0 as usize)?;

        let loading = mon.midx > 0;
        let id = if loading {
            let id = MonsterId(i16::try_from(mon.midx).ok()?);
            if arena
                .monsters
                .get(id.0 as usize)?
                .as_ref()
                .is_some_and(|slot| slot.race.is_some())
            {
                return None;
            }
            let arena = self.state.chunk_mut(self.chunk)?;
            let high_water = arena.mon_max.checked_add(1)?;
            arena.mon_cnt = arena.mon_cnt.checked_add(1)?;
            arena.mon_max = high_water;
            id
        } else {
            mon_pop(self.data, self.events, self.state, self.chunk)?
        };

        mon.midx = i32::from(id.0);
        mon.grid = grid;
        let group = mon.group_info;
        let arena = self
            .state
            .chunk_mut(self.chunk)
            .expect("reserved monster chunk");
        arena.monsters[id.0 as usize] = Some(mon);
        square_set_mon(arena, grid, i32::from(id.0));
        monster_group_assign(self.data, self.log, arena, id, &group, loading);
        update_mon(
            self.data,
            self.player,
            self.commands,
            self.events,
            self.state,
            id,
            self.chunk,
            true,
        );
        let arena = self
            .state
            .chunk_mut(self.chunk)
            .expect("placed monster chunk");
        arena.num_repro += i32::from(reproduces);
        self.data.monsters.records[effective.0 as usize].cur_num += 1;

        if self.origin != 0 {
            mon_create_drop(
                self.data,
                self.player,
                self.rng,
                self.messages,
                self.events,
                self.state,
                self.chunk,
                id,
                self.origin,
            );
            if self.data.monsters.records[current.0 as usize]
                .mimic_kinds
                .is_some()
            {
                mon_create_mimicked_object(
                    self.paths,
                    self.data,
                    self.player,
                    self.rng,
                    self.messages,
                    self.events,
                    self.state,
                    self.log,
                    self.chunk,
                    id,
                );
            }
        }
        Some(id)
    }

    /// `src/mon-make.c:place_new_monster_one:1079-1190` (static).
    fn spawn_one(
        &mut self,
        grid: Loc,
        race_id: MonsterRaceId,
        sleep: bool,
        group: MonsterGroupInfo,
    ) -> bool {
        let Some(arena) = self.state.chunk(self.chunk) else {
            return false;
        };
        let Some(race) = self.data.monsters.records.get(race_id.0 as usize) else {
            return false;
        };
        let unique = flag_has(&race.flags, RF_SIZE, RF_UNIQUE);
        if square(arena, grid).is_none_or(|cell| cell.mon > 0)
            || self.player.grid == grid
            || !square_is_monster_walkable(self.data, arena, grid)
            || square_iswarded(self.data, arena, grid)
            || square_isdecoyed(self.data, arena, grid)
            || (unique && race.cur_num >= i32::from(race.max_num))
            || (flag_has(&race.flags, RF_SIZE, RF_FORCE_DEPTH) && arena.depth < race.level)
        {
            return false;
        }
        let depth = arena.depth;
        let rank = race.level * race.level;
        add_to_monster_rating(self.state.chunk_mut(self.chunk).unwrap(), rank as u32);
        if self.player.opts.opt[OPT_CHEAT_HEAR as usize] {
            let format = match (race.level > depth, unique) {
                (true, true) => Some(c"Deep unique (%s)."),
                (true, false) => Some(c"Deep monster (%s)."),
                (false, true) => Some(c"Unique (%s)."),
                (false, false) => None,
            };
            if let Some(format) = format {
                let name = race.name.as_ref().expect("named monster race");
                msg(
                    &mut self.state.messages,
                    self.events,
                    Some(format),
                    &[VariadicArg::Text(name.clone())],
                );
            }
        }
        if race.level > depth {
            add_to_monster_rating(
                self.state.chunk_mut(self.chunk).unwrap(),
                ((race.level - depth) * rank) as u32,
            );
        }
        let mut mon = Monster {
            race: Some(race_id),
            mspeed: race.speed as u8,
            ..Monster::default()
        };
        if sleep && race.sleep != 0 {
            mon.m_timed[MON_TMD_SLEEP as usize] =
                (race.sleep * 2 + self.rng.randint1(race.sleep * 10)) as i16;
        }
        mon.maxhp = if unique {
            race.avg_hp as i16
        } else {
            mon_hp(self.rng, Some(race), Aspect::RANDOMISE).max(1) as i16
        };
        mon.hp = mon.maxhp;
        if !unique {
            let delta = turn_energy(self.data, race.speed) / 10;
            if delta != 0 {
                mon.mspeed = (i32::from(mon.mspeed) + self.rng.rand_spread(0, delta)) as u8;
            }
        }
        mon.energy = self.rng.randint0(50) as u8;
        if flag_has(&race.flags, RF_SIZE, RF_FORCE_SLEEP) {
            flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_NICE);
        }
        if race.light != 0 {
            self.player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
        }
        if flag_has(&race.flags, RF_SIZE, RF_UNAWARE) {
            flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
        }
        if flag_has(&race.flags, RF_SIZE, RF_ATTR_RAND) {
            mon.attr = self.rng.randint1(BASIC_COLORS as i32 - 1) as u8;
        }
        mon.group_info[PRIMARY_GROUP as usize] = group;
        self.install(grid, mon).is_some()
    }

    /// `src/mon-make.c:place_new_monster_group:1208-1242` (static).
    fn spread_group(
        &mut self,
        grid: Loc,
        race: MonsterRaceId,
        sleep: bool,
        group: MonsterGroupInfo,
        total: i32,
    ) {
        let total = total.min(i32::from(self.data.constants.monster_group_max)) as usize;
        let mut placed = vec![grid];
        let mut next = 0;
        while next < placed.len() && placed.len() < total {
            let from = placed[next];
            next += 1;
            for step in DDGRID_DDD.iter().take(8) {
                let candidate = loc_sum(from, *step);
                let arena = self.state.chunk(self.chunk).expect("group's chunk");
                if square(arena, candidate).is_some()
                    && square_isempty(self.data, arena, candidate)
                    && self.spawn_one(candidate, race, sleep, group)
                {
                    placed.push(candidate);
                    if placed.len() == total {
                        break;
                    }
                }
            }
        }
    }

    /// `src/mon-make.c:place_friends:1270-1342` (static).
    fn place_friends(
        &mut self,
        grid: Loc,
        parent: MonsterRaceId,
        race: MonsterRaceId,
        mut total: i32,
        sleep: bool,
        group: MonsterGroupInfo,
    ) {
        let arena = self.state.chunk(self.chunk).expect("group's chunk");
        let friend = &self.data.monsters.records[race.0 as usize];
        let offset = arena.depth - friend.level + 5;
        let unique = flag_has(&friend.flags, RF_SIZE, RF_UNIQUE);
        if (unique && friend.cur_num >= i32::from(friend.max_num)) || (!unique && offset <= 0) {
            return;
        }
        if !unique && offset < 10 {
            let scaled = total * offset;
            total = scaled / 10 + i32::from(self.rng.randint0(10) > scaled % 10);
        }
        if total <= 0 {
            return;
        }
        if parent == race {
            self.spread_group(grid, race, sleep, group, total);
            return;
        }
        let mut nearby = [Loc::default()];
        let open = |arena: &Chunk<Object, Monster>, grid| square_isopen(self.data, arena, grid);
        if scatter_ext(
            self.data,
            self.rng,
            arena,
            &mut nearby,
            1,
            grid,
            i32::from(self.data.constants.monster_group_dist),
            false,
            Some(&open),
        ) > 0
        {
            self.spawn_one(nearby[0], race, sleep, group);
            if total > 1 {
                self.spread_group(nearby[0], race, sleep, group, total);
            }
        }
    }

    fn spawn_group(
        &mut self,
        grid: Loc,
        race: MonsterRaceId,
        sleep: bool,
        include_friends: bool,
        mut group: MonsterGroupInfo,
        seasonal_allowed: bool,
    ) -> bool {
        let Some(arena) = self.state.chunk(self.chunk) else {
            return false;
        };
        if group.index == 0 {
            if let Some(index) = monster_group_index_new(self.data, arena) {
                group.index = i32::from(index.0);
            }
        }
        if !self.spawn_one(grid, race, sleep, group) {
            return false;
        }
        if !include_friends {
            return true;
        }

        let record = &self.data.monsters.records[race.0 as usize];
        let (mut friends, mut bases) = (record.friends, record.friends_base);
        let generated_level = record.level;
        let current_level = self.state.chunk(self.chunk).unwrap().depth;
        while let Some(id) = friends {
            let friend = &self.data.monsters.friends[id.0];
            friends = friend.next;
            if (self.rng.randint0(100) as u32) < friend.percent_chance {
                let total = damroll(
                    self.rng,
                    friend.number_dice as i32,
                    friend.number_side as i32,
                );
                group.role = friend.role;
                self.place_friends(
                    grid,
                    race,
                    friend.race.expect("resolved friend race"),
                    total,
                    sleep,
                    group,
                );
            }
        }
        while let Some(id) = bases {
            let friend = &self.data.monsters.friends_bases[id.0];
            bases = friend.next;
            if self.rng.randint0(100) as u32 >= friend.percent_chance {
                continue;
            }
            let total = damroll(
                self.rng,
                friend.number_dice as i32,
                friend.number_side as i32,
            );
            group.role = friend.role;
            let base = friend.base;
            get_mon_num_prep(
                self.data,
                self.state,
                Some(&|candidate| {
                    candidate.base == base && !flag_has(&candidate.flags, RF_SIZE, RF_UNIQUE)
                }),
            );
            let escort = get_mon_num(
                self.data,
                self.rng,
                self.state,
                generated_level,
                current_level,
                seasonal_allowed,
            );
            get_mon_num_prep(self.data, self.state, None);
            let Some(escort) = escort else {
                break;
            };
            self.place_friends(grid, race, escort, total, sleep, group);
        }
        true
    }
}

/// Attempts to place a copy of the given monster at the given position in
/// the dungeon.
///
/// All of the monster placement routines eventually call this function. This
/// is what actually puts the monster in the dungeon (i.e., it notifies the cave
/// and sets the monster's position). The dungeon loading code also calls this
/// function directly.
///
/// `origin` is the item origin to use for any monster drops (e.g. ORIGIN_DROP,
/// ORIGIN_DROP_PIT, etc.) The dungeon loading code calls this with origin = 0,
/// which prevents the monster's drops from being generated again.
///
/// Returns the m_idx of the newly copied monster, or 0 if the placement fails.
/// Rust ownership signature.
/// Port of `src/mon-make.c:place_monster:999-1055`.
pub fn place_monster(
    paths: &Paths,
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    log: &mut dyn Log,
    chunk: ChunkId,
    grid: Loc,
    monster: Monster,
    origin: u8,
) -> Option<MonsterId> {
    Placement {
        paths,
        data: game_data,
        player,
        rng,
        messages,
        commands: command_queue,
        events: event_bus,
        state: game_state,
        log,
        chunk,
        origin,
    }
    .install(grid, monster)
}

/// Attempts to place a monster of the given race at the given location.
///
/// Note that certain monsters are placed with a large group of
/// identical or similar monsters. However, if `group_okay` is false,
/// then such monsters are placed by themselves.
///
/// If `sleep` is true, the monster is placed with its default sleep value,
/// which is given in monster.txt.
///
/// `origin` is the item origin to use for any monster drops (e.g. ORIGIN_DROP,
/// ORIGIN_DROP_PIT, etc.)
/// Rust ownership signature.
/// Port of `src/mon-make.c:place_new_monster:1360-1438`.
pub fn place_new_monster(
    paths: &Paths,
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    log: &mut dyn Log,
    chunk: ChunkId,
    grid: Loc,
    race: MonsterRaceId,
    sleep: bool,
    group_ok: bool,
    group_info: MonsterGroupInfo,
    origin: u8,
    seasonal_allowed: bool,
) -> bool {
    Placement {
        paths,
        data: game_data,
        player,
        rng,
        messages,
        commands: command_queue,
        events: event_bus,
        state: game_state,
        log,
        chunk,
        origin,
    }
    .spawn_group(grid, race, sleep, group_ok, group_info, seasonal_allowed)
}

/// Picks a monster race, makes a new monster of that race, then attempts to
/// place it in the dungeon. The monster race chosen will be appropriate for
/// dungeon level equal to `depth`.
///
/// If `sleep` is true, the monster is placed with its default sleep value,
/// which is given in monster.txt.
///
/// If `group_okay` is true, we allow the placing of a group, if the chosen
/// monster appears with friends or an escort.
///
/// `origin` is the item origin to use for any monster drops (e.g. ORIGIN_DROP,
/// ORIGIN_DROP_PIT, etc.)
///
/// Returns true if we successfully place a monster.
/// Rust ownership signature.
/// Port of `src/mon-make.c:pick_and_place_monster:1457-1470`.
pub fn pick_and_place_monster(
    paths: &Paths,
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    log: &mut dyn Log,
    chunk: ChunkId,
    grid: Loc,
    depth: i32,
    sleep: bool,
    group_okay: bool,
    origin: u8,
    seasonal_allowed: bool,
) -> bool {
    let Some(arena) = game_state.chunk(chunk) else {
        return false;
    };
    let Some(race) = get_mon_num(
        game_data,
        rng,
        game_state,
        depth,
        arena.depth,
        seasonal_allowed,
    ) else {
        return false;
    };
    place_new_monster(
        paths,
        game_data,
        player,
        rng,
        messages,
        command_queue,
        event_bus,
        game_state,
        log,
        chunk,
        grid,
        race,
        sleep,
        group_okay,
        MonsterGroupInfo::default(),
        origin,
        seasonal_allowed,
    )
}

/// Picks a monster race, makes a new monster of that race, then attempts to
/// place it in the dungeon at least `dis` away from the grid, to_avoid. The
/// monster race chosen will be appropriate for dungeon level equal to `depth`.
///
/// If `sleep` is true, the monster is placed with its default sleep value,
/// which is given in monster.txt.
///
/// Returns true if we successfully place a monster.
/// Rust ownership signature.
/// Port of `src/mon-make.c:pick_and_place_distant_monster:1483-1520`.
pub fn pick_and_place_distant_monster(
    paths: &Paths,
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    log: &mut dyn Log,
    chunk: ChunkId,
    to_avoid: Loc,
    dis: i32,
    sleep: bool,
    depth: i32,
    seasonal_allowed: bool,
) -> bool {
    let Some(arena) = game_state.chunk(chunk) else {
        return false;
    };
    for _ in 1..10000 {
        // The pinned GCC build draws the second argument to loc() first.
        let y = rng.randint0(arena.height);
        let grid = Loc {
            x: rng.randint0(arena.width),
            y,
        };
        if square(arena, grid).is_some()
            && square_isempty(game_data, arena, grid)
            && (game_state.character_dungeon || !square_ismon_restrict(arena, grid))
            && distance(grid, to_avoid) > dis
        {
            return pick_and_place_monster(
                paths,
                game_data,
                player,
                rng,
                messages,
                command_queue,
                event_bus,
                game_state,
                log,
                chunk,
                grid,
                depth,
                sleep,
                true,
                ORIGIN_DROP as u8,
                seasonal_allowed,
            );
        }
    }
    if player.opts.opt[OPT_CHEAT_XTRA as usize] || player.opts.opt[OPT_CHEAT_HEAR as usize] {
        msg(
            &mut game_state.messages,
            event_bus,
            Some(c"Warning!  Could not allocate a new monster."),
            &[],
        );
    }
    false
}

/// For a command expiry, the pinned timer has a message and no effect chain.
/// The timer owns its notifications and leaves updates queued for T6.13/T6.14.
struct CommandExpiry;

impl PlayerTimedHooks for CommandExpiry {
    fn run_effect(
        &mut self,
        _: &mut PlayerTimedContext<'_>,
        _: EffectId,
        _: crate::obj::source::EffectSource<'static>,
    ) {
        unreachable!("the command timer has no expiry effect chain");
    }

    fn handle_stuff(&mut self, _: &mut PlayerTimedContext<'_>) {}

    fn learn_flag(&mut self, _: &mut PlayerTimedContext<'_>, _: i32) {
        unreachable!("clearing a timer makes no resistance check");
    }

    fn learn_element(&mut self, _: &mut PlayerTimedContext<'_>, _: i32) {
        unreachable!("clearing a timer makes no resistance check");
    }

    fn smart_learn_flag(
        &mut self,
        _: &mut PlayerTimedContext<'_>,
        _: ChunkId,
        _: MonsterId,
        _: i32,
    ) {
        unreachable!("clearing a timer makes no resistance check");
    }
}

/// Preserve unknown artifacts and release the held pile in linked order.
fn discard_held_objects(
    data: &mut GameData,
    state: &mut GameState,
    chunk: ChunkId,
    remembered: Option<ChunkId>,
    tracked: &mut Option<ObjectRef>,
    mut head: Option<ObjectId>,
    wiping: bool,
) {
    while let Some(id) = head {
        let obj = state
            .chunk(chunk)
            .and_then(|arena| arena.object(id))
            .expect("listed held object");
        head = obj.next;
        let mut known_id = obj.known;
        let known = remembered
            .and_then(|memory| state.chunk(memory))
            .and_then(|arena| arena.object(known_id?));
        let delete_known = !wiping && known.is_some_and(|known| known.grid == Loc::default());
        if let Some(artifact) = obj
            .artifact
            .filter(|_| !obj_is_known_artifact(Some(obj), known))
        {
            mark_artifact_created(
                &mut state.artifact_upkeep,
                data.artifacts.records.get(artifact.0 as usize),
                false,
            );
        }
        let index = usize::from(id.0);
        if !wiping {
            if let Some([arena, memory]) =
                remembered.and_then(|memory| state.chunk_pair_mut(chunk, memory))
            {
                if delete_known {
                    object_delete(
                        ObjectContainer::KnownChunk,
                        tracked,
                        &mut memory.objects,
                        None,
                        &mut known_id,
                    );
                    arena.objects[index]
                        .as_mut()
                        .expect("listed held object")
                        .known = None;
                }
                object_delete(
                    ObjectContainer::Chunk,
                    tracked,
                    &mut arena.objects,
                    Some(&mut memory.objects),
                    &mut Some(id),
                );
                continue;
            }
        }
        let arena = state.chunk_mut(chunk).expect("held object's chunk");
        object_delete(
            ObjectContainer::Chunk,
            tracked,
            &mut arena.objects,
            None,
            &mut Some(id),
        );
    }
}

/// Deletes a monster by index.
///
/// When a monster is deleted, all of its objects are deleted.
/// Rust ownership signature.
/// Port of `src/mon-make.c:delete_monster_idx:314-397`.
pub fn delete_monster_idx(
    paths: &Paths,
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    target: &mut Target,
    game_state: &mut GameState,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    chunk: ChunkId,
    monster: MonsterId,
) {
    let Some(arena) = game_state.chunk(chunk) else {
        return;
    };
    let Some(mon) = cave_monster(arena, i32::from(monster.0)) else {
        return;
    };
    let Some(current) = mon.race else {
        return;
    };
    let effective = mon.original_race.unwrap_or(current);
    let race = &game_data.monsters.records[current.0 as usize];
    let (grid, head, mimic) = (mon.grid, mon.held_obj, mon.mimicked_obj);
    let reproduces = flag_has(&race.flags, RF_SIZE, RF_MULTIPLY);
    let commanded = mon.m_timed[MON_TMD_COMMAND as usize] != 0;
    let active = game_state.cave == Some(chunk);
    let remembered = player.cave.filter(|&memory| active && memory != chunk);

    if race.light != 0 {
        player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
    }
    game_data.monsters.records[effective.0 as usize].cur_num -= 1;
    game_state.chunk_mut(chunk).unwrap().num_repro -= i32::from(reproduces);
    if active && target.midx == i32::from(monster.0) {
        *target = Target::default();
    }
    if active && player.upkeep.health_who == Some(monster) {
        player.upkeep.health_who = None;
        player.upkeep.redraw |= PR_HEALTH;
    }
    if commanded
        && player
            .timed
            .get(TMD_COMMAND as usize)
            .is_some_and(|&timer| timer != 0)
    {
        player_clear_timed(
            &mut PlayerTimedContext {
                data: game_data,
                state: game_state,
                player,
                rng,
                commands: command_queue,
                events: event_bus,
            },
            &mut CommandExpiry,
            TMD_COMMAND,
            true,
            true,
        );
    }

    let arena = game_state.chunk_mut(chunk).expect("live monster chunk");
    square_set_mon(arena, grid, 0);
    monster_remove_from_groups(game_data, log, arena, monster);
    discard_held_objects(
        game_data,
        game_state,
        chunk,
        remembered,
        &mut player.upkeep.object,
        head,
        false,
    );
    if let Some(mimic) = mimic {
        square_delete_object(
            game_data, game_state, player, rng, messages, event_bus, chunk, grid, mimic, true,
            false,
        );
    }
    let arena = game_state.chunk_mut(chunk).expect("live monster chunk");
    arena.monsters[monster.0 as usize] = Some(Monster::default());
    arena.mon_cnt -= 1;
    square_light_spot(game_state, player, event_bus, chunk, grid);
}

/// Deletes the monster, if any, at the given location.
/// Rust ownership signature.
/// Port of `src/mon-make.c:delete_monster:403-410`.
pub fn delete_monster(
    paths: &Paths,
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    target: &mut Target,
    game_state: &mut GameState,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    chunk: ChunkId,
    grid: Loc,
) {
    let Some(slot) = game_state
        .chunk(chunk)
        .and_then(|arena| square(arena, grid))
        .map(|cell| cell.mon)
    else {
        return;
    };
    if slot > 0 {
        delete_monster_idx(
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
            chunk,
            MonsterId(slot),
        );
    }
}

/// Move a monster from index i1 to index i2 in the monster list.
///
/// This should only be called when there is an actual monster at i1
/// Rust ownership signature.
/// Port of `src/mon-make.c:monster_index_move:418-465`.
pub fn monster_index_move(
    game_data: &GameData,
    player: &mut Player,
    target: &mut Target,
    game_state: &mut GameState,
    log: &mut dyn Log,
    chunk: ChunkId,
    old: MonsterId,
    new: MonsterId,
) {
    if old == new || old.0 <= 0 || new.0 <= 0 {
        return;
    }
    let active = game_state.cave == Some(chunk);
    let Some(arena) = game_state.chunk_mut(chunk) else {
        return;
    };
    let Some(mon) = cave_monster(arena, i32::from(old.0)).filter(|mon| mon.race.is_some()) else {
        return;
    };
    if arena
        .monsters
        .get(new.0 as usize)
        .is_none_or(|slot| slot.as_ref().is_some_and(|mon| mon.race.is_some()))
    {
        return;
    }
    let (grid, mut held, disguise) = (mon.grid, mon.held_obj, mon.mimicked_obj);
    if !monster_group_change_index(arena, new, old) {
        std::panic::panic_any(quit(log, Some(c"Bad monster group info!")));
    }
    square_set_mon(arena, grid, i32::from(new.0));
    while let Some(id) = held {
        let object = arena.objects[usize::from(id.0)]
            .as_mut()
            .expect("listed held object");
        object.held_m_idx = new.0;
        held = object.next;
    }
    if let Some(id) = disguise {
        arena.objects[usize::from(id.0)]
            .as_mut()
            .expect("listed disguise")
            .mimicking_m_idx = new.0;
    }
    // The pinned code sets the target before the move, while the destination is dead.
    if active && target.midx == i32::from(old.0) {
        *target = Target::default();
    }
    if active && player.upkeep.health_who == Some(old) {
        player.upkeep.health_who = Some(new);
    }
    let mut mon = arena.monsters[old.0 as usize]
        .replace(Monster::default())
        .expect("live monster");
    mon.midx = i32::from(new.0);
    arena.monsters[new.0 as usize] = Some(mon);
}

/// Compacts and reorders the monster list.
///
/// This function can be very dangerous, use with caution!
///
/// When `num_to_compact` is 0, we just reorder the monsters into a more compact
/// order, eliminating any "holes" left by dead monsters. If `num_to_compact` is
/// positive, then we delete at least that many monsters and then reorder.
/// We try not to delete monsters that are high level or close to the player.
/// Each time we make a full pass through the monster list, if we haven't
/// deleted enough monsters, we relax our bounds a little to accept
/// monsters of a slightly higher level, and monsters slightly closer to
/// the player.
/// Rust ownership signature.
/// Port of `src/mon-make.c:compact_monsters:482-550`.
pub fn compact_monsters(
    paths: &Paths,
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    target: &mut Target,
    game_state: &mut GameState,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    chunk: ChunkId,
    num_to_compact: i32,
) {
    let Some(arena) = game_state.chunk(chunk) else {
        return;
    };
    let goal = num_to_compact.min(i32::from(arena.mon_cnt));
    let end = arena.mon_max;
    if num_to_compact != 0 {
        msg(
            &mut game_state.messages,
            event_bus,
            Some(c"Compacting monsters..."),
            &[],
        );
    }
    let mut deleted = 0;
    let mut effort = 1;
    while deleted < goal {
        let max_level = 5 * effort;
        let min_distance = 5 * (20 - effort);
        for slot in 1..end {
            let arena = game_state.chunk(chunk).unwrap();
            let id = MonsterId(slot as i16);
            let Some(mon) = cave_monster(arena, i32::from(slot)) else {
                continue;
            };
            let Some(race) = mon
                .race
                .map(|race| &game_data.monsters.records[race.0 as usize])
            else {
                continue;
            };
            if race.level > max_level || i32::from(mon.cdis) < min_distance {
                continue;
            }
            let chance = if monster_is_unique(&game_data.monsters.records, Some(mon)) {
                99
            } else if flag_has(&race.flags, RF_SIZE, RF_QUESTOR) && effort < 1000 {
                100
            } else {
                90
            };
            if rng.randint0(100) >= chance {
                delete_monster_idx(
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
                    chunk,
                    id,
                );
                deleted += 1;
            }
        }
        effort += 1;
    }
    for slot in (1..end).rev() {
        let arena = game_state.chunk(chunk).unwrap();
        if cave_monster(arena, i32::from(slot)).is_some_and(|mon| mon.race.is_some()) {
            continue;
        }
        let last = MonsterId((arena.mon_max - 1) as i16);
        monster_index_move(
            game_data,
            player,
            target,
            game_state,
            log,
            chunk,
            last,
            MonsterId(slot as i16),
        );
        game_state.chunk_mut(chunk).unwrap().mon_max -= 1;
    }
}

/// Deletes all the monsters when the player leaves the level.
///
/// This is an efficient method of simulating multiple calls to the
/// "delete_monster()" function, with no visual effects.
///
/// Note that we must delete the objects the monsters are carrying, but we
/// do nothing with mimicked objects.
/// Rust ownership signature.
/// Port of `src/mon-make.c:wipe_mon_list:562-631`.
pub fn wipe_mon_list(
    game_data: &mut GameData,
    target: &mut Target,
    game_state: &mut GameState,
    chunk: ChunkId,
    player: Option<&mut Player>,
) {
    let Some(arena) = game_state.chunk(chunk) else {
        return;
    };
    let end = arena.mon_max;
    let mut player = player;
    let remembered = player
        .as_ref()
        .and_then(|player| player.cave)
        .filter(|&memory| game_state.cave == Some(chunk) && memory != chunk);
    let mut untracked = None;
    for slot in (1..end).rev() {
        let arena = game_state.chunk(chunk).unwrap();
        let Some(mon) = cave_monster(arena, i32::from(slot)) else {
            continue;
        };
        let Some(race) = mon.original_race.or(mon.race) else {
            continue;
        };
        let (grid, held) = (mon.grid, mon.held_obj);
        let tracked = player
            .as_deref_mut()
            .map_or(&mut untracked, |player| &mut player.upkeep.object);
        discard_held_objects(
            game_data, game_state, chunk, remembered, tracked, held, true,
        );
        game_data.monsters.records[race.0 as usize].cur_num -= 1;
        let arena = game_state.chunk_mut(chunk).unwrap();
        square_set_mon(arena, grid, 0);
        arena.monsters[usize::from(slot)] = Some(Monster::default());
    }
    let arena = game_state.chunk_mut(chunk).unwrap();
    for index in 1..arena.monster_groups.len() {
        monster_group_free(arena, MonsterGroupId(index as u16));
    }
    arena.mon_max = 1;
    arena.mon_cnt = 0;
    arena.num_repro = 0;
    *target = Target::default();
    if let Some(player) = player {
        player.upkeep.health_who = None;
        player.upkeep.redraw |= PR_HEALTH;
    }
}
