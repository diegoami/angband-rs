#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::data::summon::SummonTable;
use crate::list::mon_race_flags::RF_UNIQUE;
use crate::mon::make::{get_mon_num, get_mon_num_prep};
use crate::mon::types::{MonsterRace, SummonId, RF_SIZE};
use crate::types::misc::{MonsterBaseId, MonsterRaceId};
use crate::types::state::{GameData, GameState, Rng};

/// Port of `src/mon-summon.c:summon_name_to_idx:227-237`.
pub fn summon_name_to_idx(
    summons: &[crate::mon::types::Summon],
    name: Option<&std::ffi::CStr>,
) -> i32 {
    let Some(name) = name else {
        return -1;
    };
    summons
        .iter()
        .position(|summon| {
            summon
                .name
                .as_ref()
                .is_some_and(|candidate| candidate.as_bytes() == name.to_bytes())
        })
        .map_or(-1, |index| index as i32)
}

/// The description for a particular summon
/// Port of `src/mon-summon.c:summon_desc:258-264`.
pub fn summon_desc(
    game_data: &crate::types::state::GameData,
    r#type: i32,
) -> Option<&std::ffi::CStr> {
    game_data
        .summons
        .records
        .get(r#type as usize)?
        .desc
        .as_deref()
}

/// Check whether a race meets the summon descriptor and kin restrictions.
/// Port of `src/mon-summon.c:summon_specific_okay:273-303`.
pub fn summon_specific_okay(
    summons: &SummonTable,
    summon: SummonId,
    kin_base: Option<MonsterBaseId>,
    race: &MonsterRace,
) -> bool {
    let Some(descriptor) = summons.records.get(summon.0 as usize) else {
        return false;
    };
    let unique = flag_has(&race.flags, RF_SIZE, RF_UNIQUE);
    if unique && !descriptor.unique_allowed {
        return false;
    }

    if let Some(mut base) = descriptor.bases {
        loop {
            let Some(entry) = summons.bases.get(base.0) else {
                return false;
            };
            if race.base == entry.base {
                break;
            }
            let Some(next) = entry.next else {
                return false;
            };
            base = next;
        }
    }

    if descriptor.race_flag != 0 && !flag_has(&race.flags, RF_SIZE, descriptor.race_flag) {
        return false;
    }
    if summon.0 == summon_name_to_idx(&summons.records, Some(c"KIN")) {
        return !unique && race.base == kin_base;
    }
    true
}

/// Select a race using a temporary summon restriction on the allocator.
/// Port of `src/mon-summon.c:select_shape:488-505`.
pub fn select_shape(
    game_data: &GameData,
    rng: &mut Rng,
    game_state: &mut GameState,
    depth: i32,
    summon: SummonId,
    kin_base: Option<MonsterBaseId>,
    seasonal_allowed: bool,
) -> Option<MonsterRaceId> {
    let filter =
        |race: &MonsterRace| summon_specific_okay(&game_data.summons, summon, kin_base, race);
    get_mon_num_prep(game_data, game_state, Some(&filter));
    let selected = get_mon_num(
        game_data,
        rng,
        game_state,
        depth + 5,
        depth,
        seasonal_allowed,
    );
    get_mon_num_prep(game_data, game_state, None);
    selected
}

#[test]
fn summon_shape_selection_matches_pinned_c_filters_and_draws() {
    use crate::base::bitflag::flag_on;
    use crate::list::mon_race_flags::{RF_EVIL, RF_FORCE_DEPTH, RF_SEASONAL, RF_SMART};
    use crate::mon::make::init_race_allocations;
    use crate::mon::types::{MonsterBaseList, MonsterBaseListId, Summon};
    use crate::types::state::Log;

    struct TestLog;
    impl Log for TestLog {}

    let mut data = GameData::default();
    data.constants.max_depth = 40;
    data.constants.ood_monster_chance = 3;
    data.constants.ood_monster_amount = 5;
    let base_a = Some(MonsterBaseId(0));
    let base_b = Some(MonsterBaseId(1));
    let base_c = Some(MonsterBaseId(2));
    data.summons.bases = vec![
        MonsterBaseList {
            base: base_a,
            next: Some(MonsterBaseListId(1)),
        },
        MonsterBaseList {
            base: base_b,
            next: None,
        },
    ];
    data.summons.records = vec![
        Summon {
            name: Some(c"restricted".to_owned()),
            bases: Some(MonsterBaseListId(0)),
            race_flag: RF_EVIL,
            ..Summon::default()
        },
        Summon {
            name: Some(c"KIN".to_owned()),
            unique_allowed: true,
            ..Summon::default()
        },
        Summon {
            name: Some(c"unrestricted".to_owned()),
            unique_allowed: true,
            ..Summon::default()
        },
        Summon {
            name: Some(c"empty".to_owned()),
            race_flag: RF_SMART,
            ..Summon::default()
        },
    ];
    data.monsters.records = [
        (0, 0, None),
        (0, 2, base_a),
        (6, 3, base_a),
        (9, 2, base_b),
        (9, 2, base_b),
        (9, 1, base_c),
        (12, 1, base_a),
        (11, 2, base_a),
        (5, 1, base_a),
        (0, 0, None),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (level, rarity, base))| MonsterRace {
        ridx: index as u32,
        level,
        rarity,
        base,
        ..MonsterRace::default()
    })
    .collect();
    data.constants.r_max = data.monsters.records.len() as u16;
    for (index, race) in data.monsters.records.iter_mut().enumerate().take(9).skip(2) {
        if index != 7 {
            flag_on(&mut race.flags, RF_SIZE, RF_EVIL);
        }
    }
    let races = &mut data.monsters.records;
    flag_on(&mut races[4].flags, RF_SIZE, RF_UNIQUE);
    races[4].max_num = 1;
    flag_on(&mut races[6].flags, RF_SIZE, RF_FORCE_DEPTH);
    flag_on(&mut races[8].flags, RF_SIZE, RF_SEASONAL);

    let mut state = GameState::default();
    init_race_allocations(&data, &mut state, &mut TestLog).unwrap();
    let scenarios = [
        (8, SummonId(0), base_a, false),
        (8, SummonId(0), base_a, true),
        (12, SummonId(0), base_a, false),
        (8, SummonId(1), base_b, false),
        (8, SummonId(1), base_c, false),
        (8, SummonId(2), base_a, false),
        (8, SummonId(3), base_a, false),
        (0, SummonId(0), base_a, false),
    ];
    let seeds = [1, 3, 1234, 2026, 195_911_405];
    // Captured by calling the pinned summon and allocator code with this fixture.
    let restricted = [false, true, true, false, false, true, false, true];
    let expected_filters = [
        restricted,
        restricted,
        restricted,
        [false, false, true, false, false, false, false, false],
        [false, false, false, false, true, false, false, false],
        [true; 8],
        [false; 8],
        restricted,
    ];
    let expected_races = [
        [3, 3, 3, 3, 3],
        [3, 2, 3, 2, 3],
        [6, 6, 6, 6, 6],
        [3, 3, 3, 3, 3],
        [5, 5, 5, 5, 5],
        [7, 5, 7, 5, 7],
        [0, 0, 0, 0, 0],
        [2, 0, 2, 0, 0],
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

    for (scenario, (depth, summon, kin_base, seasonal)) in scenarios.into_iter().enumerate() {
        for (index, race) in data.monsters.records[1..9].iter().enumerate() {
            assert_eq!(
                summon_specific_okay(&data.summons, summon, kin_base, race),
                expected_filters[scenario][index],
                "scenario {scenario}, race {}",
                race.ridx
            );
        }
        for (index, seed) in seeds.into_iter().enumerate() {
            let mut rng = Rng::default();
            rng.rand_value = seed;
            let selected = select_shape(
                &data, &mut rng, &mut state, depth, summon, kin_base, seasonal,
            );
            let expected_race = expected_races[scenario][index];
            assert_eq!(
                selected.map_or(0, |race| race.0),
                expected_race,
                "scenario {scenario}, seed {seed}"
            );
            let expected_state = if expected_race == 0 {
                boost_only[index]
            } else {
                sampled[index]
            };
            assert_eq!(
                rng.rand_value, expected_state,
                "scenario {scenario}, seed {seed}"
            );
            assert!(state
                .monster_allocations
                .iter()
                .all(|entry| entry.prepared_weight == entry.base_weight));
        }
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// The message type for a particular summon
/// Port of `src/mon-summon.c:summon_message_type:242-245`.
pub fn summon_message_type(game_data: &crate::types::state::GameData, summon_type: i32) -> i32 {
    todo!()
}
/// The fallback type for a particular summon
/// Port of `src/mon-summon.c:summon_fallback_type:250-253`.
pub fn summon_fallback_type(game_data: &crate::types::state::GameData, summon_type: i32) -> i32 {
    todo!()
}
/// Places a monster (of the specified "type") near the given
/// location.  Return the siummoned monster's level iff a monster was
/// actually summoned.
///
/// We will attempt to place the monster up to 10 times before giving up.
///
/// This function takes the "monster level"
/// of the summoning monster as a parameter, and use that, along with
/// the current dungeon level, to help determine the level of the
/// desired monster.  Note that this is an upper bound, and also
/// tends to "prefer" monsters of that level.  Currently, we use
/// the average of the dungeon and monster levels, and then add
/// five to allow slight increases in monster power.
///
/// Note that we use the new "monster allocation table" creation code
/// to restrict the "get_mon_num()" function to the set of "legal"
/// monsters, making this function much faster and more reliable.
///
/// Note that this function may not succeed, though this is very rare.
/// Port of `src/mon-summon.c:summon_specific:402-483`.
pub fn summon_specific(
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
    grid: crate::types::misc::Loc,
    lev: i32,
    r#type: i32,
    delay: bool,
    call: bool,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
