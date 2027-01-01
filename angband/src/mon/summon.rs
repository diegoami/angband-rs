#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::cave::square::square_allows_summon;
use crate::cave::view::los;
use crate::cave::{cave_monster, cave_monster_max, scatter_ext};
use crate::data::summon::SummonTable;
use crate::game::world::turn_energy;
use crate::list::mon_race_flags::RF_UNIQUE;
use crate::list::mon_timed::MON_TMD_HOLD;
use crate::list::origins::ORIGIN_DROP_SUMMON;
use crate::mon::group::summon_group;
use crate::mon::make::place_new_monster;
use crate::mon::make::{get_mon_num, get_mon_num_prep};
use crate::mon::types::{Monster, MonsterGroupInfo, MonsterGroupRole};
use crate::mon::types::{MonsterRace, SummonId, RF_SIZE};
use crate::mon::util::{monster_swap, monster_wake, MonsterTransition};
use crate::obj::types::Object;
use crate::rules::effects::EffectRuntime;
use crate::types::cave::Chunk;
use crate::types::misc::{Loc, MonsterId};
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

/// The message type for a particular summon
/// Port of `src/mon-summon.c:summon_message_type:242-245`.
pub fn summon_message_type(game_data: &GameData, summon_type: i32) -> i32 {
    game_data.summons.records[summon_type as usize].message_type
}

/// The fallback type for a particular summon
/// Port of `src/mon-summon.c:summon_fallback_type:250-253`.
pub fn summon_fallback_type(game_data: &GameData, summon_type: i32) -> i32 {
    game_data.summons.records[summon_type as usize].fallback
}

/// Check to see if the monster can be called to the grid.
/// Port of `src/mon-summon.c:can_call_monster:311-323`.
fn can_call_monster(
    game_data: &GameData,
    chunk: &Chunk<Object, Monster>,
    summon: SummonId,
    kin_base: Option<MonsterBaseId>,
    grid: Loc,
    index: i32,
) -> Option<Loc> {
    // Skip dead monsters
    let mon = cave_monster(chunk, index)?;
    let race = &game_data.monsters.records[mon.race?.0 as usize];
    // Only consider callable monsters, out of the summoner's line of sight
    (summon_specific_okay(&game_data.summons, summon, kin_base, race)
        && !los(game_data, chunk, grid, mon.grid))
    .then_some(mon.grid)
}

/// Call a monster from the level and move it to the desired spot.
/// Port of `src/mon-summon.c:call_monster:329-380`.
fn call_monster(runtime: &mut EffectRuntime<'_, '_>, summon: SummonId, grid: Loc) -> i32 {
    let cave_id = runtime.context.state.cave.expect("the active dungeon");
    let kin_base = runtime.context.state.kin_base;
    let chunk = runtime
        .context
        .state
        .chunk(cave_id)
        .expect("the active dungeon");
    let callable: Vec<(i32, Loc)> = (1..cave_monster_max(chunk))
        .filter_map(|index| {
            can_call_monster(runtime.context.data, chunk, summon, kin_base, grid, index)
                .map(|from| (index, from))
        })
        .collect();

    // There were no good monsters on the level
    if callable.is_empty() {
        return 0;
    }

    // Pick one. The C never draws the last of them.
    let choice = runtime.context.rng.randint0(callable.len() as i32 - 1);
    let (index, from) = callable[choice as usize];

    // Swap the monster
    monster_swap(
        runtime.paths,
        runtime.context,
        runtime.messages,
        runtime.target,
        runtime.ui,
        runtime.log,
        runtime.timed_hooks,
        from,
        grid,
    );

    // Wake it up, make it aware
    let id = MonsterId(index as i16);
    monster_wake(
        &mut MonsterTransition {
            data: runtime.context.data,
            player: runtime.context.player,
            rng: runtime.context.rng,
            events: runtime.context.events,
            state: runtime.context.state,
            chunk: cave_id,
            monster: id,
            panel_contains: runtime.panel_contains,
            relocate: runtime.relocate,
        },
        runtime.log,
        false,
        100,
    );

    // Set its energy to 0
    let chunk = runtime
        .context
        .state
        .chunk_mut(cave_id)
        .expect("the active dungeon");
    let mon = chunk.monsters[index as usize]
        .as_mut()
        .expect("the called monster");
    mon.energy = 0;
    let race = mon.race.expect("a live monster");
    runtime.context.data.monsters.records[race.0 as usize].level
}

/// Place a monster of the summon type near the grid. Returns the level of the
/// monster, or zero if none was summoned.
///
/// `lev` is the summoner's level, which with the dungeon level bounds the
/// desired monster. Seasonal monsters, which the C allows at Christmas by the
/// host clock, are never summoned.
/// Rust ownership signature.
/// Port of `src/mon-summon.c:summon_specific:402-483`.
pub fn summon_specific(
    runtime: &mut EffectRuntime<'_, '_>,
    grid: Loc,
    lev: i32,
    r#type: i32,
    delay: bool,
    call: bool,
) -> i32 {
    let cave_id = runtime.context.state.cave.expect("the active dungeon");
    let summon = SummonId(r#type as _);

    // Look for a location, allow up to 4 squares away
    let mut near = [grid];
    let mut found = false;
    for d in 1..5 {
        let data = &*runtime.context.data;
        let chunk = runtime
            .context
            .state
            .chunk(cave_id)
            .expect("the active dungeon");
        let allows = |c: &Chunk<Object, Monster>, grid| square_allows_summon(data, c, grid);
        if scatter_ext(
            data,
            runtime.context.rng,
            chunk,
            &mut near,
            1,
            grid,
            d,
            true,
            Some(&allows),
        ) > 0
        {
            found = true;
            break;
        }
    }
    // Failure
    if !found {
        return 0;
    }
    let near = near[0];

    // Use the new calling scheme if requested
    let summons = &runtime.context.data.summons.records;
    if call
        && r#type != summon_name_to_idx(summons, Some(c"UNIQUE"))
        && r#type != summon_name_to_idx(summons, Some(c"WRAITH"))
    {
        return call_monster(runtime, summon, near);
    }

    // Pick a monster, using the level calculation
    let depth = i32::from(runtime.context.player.depth);
    let kin_base = runtime.context.state.kin_base;
    let data = &*runtime.context.data;
    let filter = |race: &MonsterRace| summon_specific_okay(&data.summons, summon, kin_base, race);
    get_mon_num_prep(data, runtime.context.state, Some(&filter));
    let race = get_mon_num(
        data,
        runtime.context.rng,
        runtime.context.state,
        (depth + lev) / 2 + 5,
        depth,
        false,
    );
    get_mon_num_prep(data, runtime.context.state, None);
    // Handle failure
    let Some(race) = race else {
        return 0;
    };

    // Put summons in the group of any summoner
    let mut info = MonsterGroupInfo {
        index: 0,
        role: MonsterGroupRole::default(),
    };
    let chunk = runtime
        .context
        .state
        .chunk_mut(cave_id)
        .expect("the active dungeon");
    if chunk.mon_current > 0 {
        let summoner = MonsterId(chunk.mon_current as i16);
        let group = summon_group(runtime.context.data, chunk, summoner).expect("a summon group");
        info.index = i32::from(group.0);
        info.role = MonsterGroupRole::MON_GROUP_SUMMON;
    }

    // Attempt to place the monster (awake, don't allow groups)
    if !place_new_monster(
        runtime.paths,
        runtime.context.data,
        runtime.context.player,
        runtime.context.rng,
        runtime.messages,
        runtime.context.commands,
        runtime.context.events,
        runtime.context.state,
        runtime.log,
        cave_id,
        near,
        race,
        false,
        false,
        info,
        ORIGIN_DROP_SUMMON as u8,
        false,
    ) {
        return 0;
    }

    // Success, return the level of the monster
    let level = runtime.context.data.monsters.records[race.0 as usize].level;
    // If delay, try to let the player act before the summoned monsters,
    // including holding faster monsters for the required number of turns
    if delay {
        let player_energy = turn_energy(runtime.context.data, runtime.context.player.state.speed);
        let move_energy = i32::from(runtime.context.data.constants.move_energy);
        let chunk = runtime
            .context
            .state
            .chunk(cave_id)
            .expect("the active dungeon");
        let index = square_monster_index(chunk, near);
        let speed = chunk.monsters[index]
            .as_ref()
            .expect("the summoned monster")
            .mspeed;
        let monster_energy = turn_energy(runtime.context.data, i32::from(speed));
        // The player's turns to move from zero energy less the monster's,
        // rounded up to be safe.
        let turns =
            (move_energy * (monster_energy - player_energy) + monster_energy * player_energy - 1)
                / (monster_energy * player_energy);
        let chunk = runtime
            .context
            .state
            .chunk_mut(cave_id)
            .expect("the active dungeon");
        let mon = chunk.monsters[index]
            .as_mut()
            .expect("the summoned monster");
        mon.energy = 0;
        if turns > 0 {
            // Set the timer directly to avoid resistance
            mon.m_timed[MON_TMD_HOLD as usize] = turns.min(32767) as i16;
        }
    }

    level
}

fn square_monster_index(chunk: &Chunk<Object, Monster>, grid: Loc) -> usize {
    usize::try_from(chunk.squares[grid.y as usize][grid.x as usize].mon)
        .expect("a monster on the grid")
}
