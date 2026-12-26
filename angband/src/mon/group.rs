#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::mon::types::{Monster, MonsterGroup, MonsterGroupInfo, MonsterGroupType, GROUP_MAX};
use crate::obj::types::Object;
use crate::player::types::{ChunkId, Player};
use crate::types::cave::Chunk;
use crate::types::misc::{MonsterGroupId, MonsterId};
use crate::types::state::{EventBus, GameData, GameState, Log, Messages, Rng, Ui};

// BEGIN GENERATED SIGNATURE STUBS

/// Allocate a new monster group
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_new:30-34`.
pub fn monster_group_new() -> MonsterGroup {
    todo!()
}
/// Free a monster group
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_free:39-49`.
pub fn monster_group_free(chunk: &mut Chunk<Object, Monster>, group: MonsterGroupId) {
    todo!()
}
/// Remove a monster from a monster group, deleting the group if it's empty.
/// Deal with removal of the leader.
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_remove_from_groups:152-204`.
pub fn monster_remove_from_groups(
    game_data: &GameData,
    log: &mut dyn Log,
    chunk: &mut Chunk<Object, Monster>,
    monster: MonsterId,
) {
    todo!()
}
/// Get the next available monster group index
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_index_new:209-219`.
pub fn monster_group_index_new(
    game_data: &GameData,
    chunk: &Chunk<Object, Monster>,
) -> Option<MonsterGroupId> {
    todo!()
}
/// Add a monster to an existing monster group
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_add_to_group:224-237`.
pub fn monster_add_to_group(
    chunk: &mut Chunk<Object, Monster>,
    monster: MonsterId,
    group: MonsterGroupId,
) {
    todo!()
}
/// Make a monster group for a single monster
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_start:243-262`.
pub fn monster_group_start(
    game_data: &GameData,
    chunk: &mut Chunk<Object, Monster>,
    monster: MonsterId,
    which: MonsterGroupType,
) {
    todo!()
}
/// Assign a monster to a monster group
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_assign:267-317`.
pub fn monster_group_assign(
    game_data: &GameData,
    log: &mut dyn Log,
    chunk: &mut Chunk<Object, Monster>,
    monster: MonsterId,
    info: &[MonsterGroupInfo; GROUP_MAX],
    loading: bool,
) {
    todo!()
}
/// Get the index of a monster group
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_index:322-325`.
pub fn monster_group_index(group: &MonsterGroup) -> MonsterGroupId {
    todo!()
}
/// Get a monster group from its index
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_by_index:330-333`.
pub fn monster_group_by_index(
    chunk: &mut Chunk<Object, Monster>,
    group: MonsterGroupId,
) -> Option<&mut MonsterGroup> {
    todo!()
}
/// Change the group record of the index of a monster (for one or two groups)
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_change_index:338-374`.
pub fn monster_group_change_index(
    chunk: &mut Chunk<Object, Monster>,
    new: MonsterId,
    old: MonsterId,
) -> bool {
    todo!()
}
/// Get the group of summons of a monster
/// Rust ownership signature.
/// Port of `src/mon-group.c:summon_group:379-401`.
pub fn summon_group(
    game_data: &GameData,
    chunk: &mut Chunk<Object, Monster>,
    monster: MonsterId,
) -> Option<MonsterGroupId> {
    todo!()
}
/// Monster who is aware of the player tries to let its group know
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_rouse:407-429`.
pub fn monster_group_rouse(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    chunk: ChunkId,
    monster: MonsterId,
) {
    todo!()
}
/// Get the size of a monster's primary group
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_primary_group_size:434-446`.
pub fn monster_primary_group_size(chunk: &Chunk<Object, Monster>, monster: MonsterId) -> i32 {
    todo!()
}
/// Find a group monster which is tracking
/// Rust ownership signature.
/// Port of `src/mon-group.c:group_monster_tracking:451-469`.
pub fn group_monster_tracking(
    chunk: &Chunk<Object, Monster>,
    monster: MonsterId,
) -> Option<MonsterId> {
    todo!()
}
/// Get the index of the leader of a monster group
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_leader_idx:474-477`.
pub fn monster_group_leader_idx(group: &MonsterGroup) -> Option<MonsterId> {
    todo!()
}
/// Get the leader of a monster group
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_group_leader:482-487`.
pub fn monster_group_leader(
    chunk: &Chunk<Object, Monster>,
    monster: MonsterId,
) -> Option<MonsterId> {
    todo!()
}
/// Verify the integrity of all the monster groups
/// Rust ownership signature.
/// Port of `src/mon-group.c:monster_groups_verify:492-522`.
pub fn monster_groups_verify(
    game_data: &GameData,
    log: &mut dyn Log,
    chunk: &Chunk<Object, Monster>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
