#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::util::{quit, Quit};
use crate::list::mon_race_flags::{RF_FORCE_DEPTH, RF_SEASONAL, RF_UNIQUE};
use crate::mon::types::{Monster, MonsterGroupInfo, MonsterRace, RF_SIZE};
use crate::obj::types::Object;
use crate::player::types::{ChunkId, Player};
use crate::types::cave::Chunk;
use crate::types::misc::{Loc, MonsterId, MonsterRaceId};
use crate::types::state::{
    CommandQueue, EventBus, GameData, GameState, Log, Messages, Paths, Rng, Ui,
};
use crate::types::target::Target;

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

// BEGIN GENERATED SIGNATURE STUBS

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
    todo!()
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
    todo!()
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
    todo!()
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
    todo!()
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
    todo!()
}
/// Returns the index of a "free" monster, or 0 if no slot is available.
///
/// This routine should almost never fail, but it *can* happen.
/// The calling code must check for and handle a 0 return.
/// Rust ownership signature.
/// Port of `src/mon-make.c:mon_pop:646-684`.
pub fn mon_pop(
    game_data: &GameData,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    chunk: ChunkId,
) -> Option<MonsterId> {
    todo!()
}
/// Return the number of things dropped by a monster.
///
/// \param race is the monster race.
/// \param maximize should be set to false for a random number, true to find
/// out the maximum count.
/// \param specific if true, specific drops will be included in the total
/// returned; otherwise they are excluded from that value.
/// \param specific_count if not NULL, *specific_count will be set to the
/// number of specific objects (either a random value or the maximum if maximize
/// is true).
/// Port of `src/mon-make.c:mon_create_drop_count:699-743`.
pub fn mon_create_drop_count(
    rng: &mut crate::types::state::Rng,
    race: Option<&crate::mon::types::MonsterRace>,
    maximize: bool,
    specific: bool,
    specific_count: Option<&mut i32>,
) -> i32 {
    todo!()
}
/// Creates the onbject a mimic is imitating.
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
    todo!()
}
/// Calculates hp for a monster. This function assumes that the Rand_normal
/// function has limits of +/- 4x std_dev. If that changes, this function
/// will become inaccurate.
///
/// \param race is the race of the monster in question.
/// \param hp_aspect is the hp calc we want (min, max, avg, random).
/// Port of `src/mon-make.c:mon_hp:956-976`.
pub fn mon_hp(
    rng: &mut crate::types::state::Rng,
    race: Option<&crate::mon::types::MonsterRace>,
    hp_aspect: crate::types::misc::Aspect,
) -> i32 {
    todo!()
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
    todo!()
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
    todo!()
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
    todo!()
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
    todo!()
}
/// Add to the monster rating for the given chunk.
///
/// \param c is the chunk to manipulate
/// \param part is the amount to add to the rating.
/// Rust ownership signature.
/// Port of `src/mon-make.c:add_to_monster_rating:1528-1534`.
pub fn add_to_monster_rating(chunk: &mut Chunk<Object, Monster>, part: u32) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
