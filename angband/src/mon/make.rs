#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::mon::types::{Monster, MonsterGroupInfo, MonsterRace};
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

// BEGIN GENERATED SIGNATURE STUBS

/// Apply a monster restriction function to the monster allocation table.
/// This way, we can use get_mon_num() to get a level-appropriate monster that
/// satisfies certain conditions (such as belonging to a particular monster
/// family).
/// Rust ownership signature.
/// Port of `src/mon-make.c:get_mon_num_prep:150-168`.
pub fn get_mon_num_prep(
    game_data: &GameData,
    game_state: &mut GameState,
    get_mon_num_hook: Option<&dyn Fn(&MonsterRace) -> bool>,
) {
    todo!()
}
/// Chooses a monster race that seems appropriate to the given level
///
/// \param generated_level is the level to use when choosing the race.
/// \param current_level is the level where the monster will be placed - used
/// for checks on an out-of-depth monster.
///
/// This function uses the "prob2" field of the monster allocation table,
/// and various local information, to calculate the "prob3" field of the
/// same table, which is then used to choose an appropriate monster, in
/// a relatively efficient manner.
///
/// Note that town monsters will *only* be created in the town, and
/// "normal" monsters will *never* be created in the town, unless the
/// level is modified, for example, by polymorph or summoning.
///
/// There is a small chance (1/25) of boosting the given depth by
/// a small amount (up to four levels), except in the town.
///
/// It is (slightly) more likely to acquire a monster of the given level
/// than one of a lower level.  This is done by choosing several monsters
/// appropriate to the given level and keeping the deepest one.
///
/// Note that if no monsters are appropriate, then this function will
/// fail, and return zero, but this should *almost* never happen.
/// Rust ownership signature.
/// Port of `src/mon-make.c:get_mon_num:221-303`.
pub fn get_mon_num(
    game_data: &GameData,
    rng: &mut Rng,
    game_state: &mut GameState,
    generated_level: i32,
    current_level: i32,
    seasonal_allowed: bool,
) -> Option<MonsterRaceId> {
    todo!()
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
