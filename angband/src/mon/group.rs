#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Allocate a new monster group
/// Port of `src/mon-group.c:monster_group_new:30-34`.
pub fn monster_group_new<'a>() -> Option<&'a mut crate::mon::types::MonsterGroup> {
    todo!()
}
/// Free a monster group
/// Port of `src/mon-group.c:monster_group_free:39-49`.
pub fn monster_group_free(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    group: Option<&mut crate::mon::types::MonsterGroup>,
) {
    todo!()
}
/// Remove a monster from a monster group, deleting the group if it's empty.
/// Deal with removal of the leader.
/// Port of `src/mon-group.c:monster_remove_from_groups:152-204`.
pub fn monster_remove_from_groups(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    mon: Option<&mut crate::mon::types::Monster>,
) {
    todo!()
}
/// Get the next available monster group index
/// Port of `src/mon-group.c:monster_group_index_new:209-219`.
pub fn monster_group_index_new(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) -> i32 {
    todo!()
}
/// Add a monster to an existing monster group
/// Port of `src/mon-group.c:monster_add_to_group:224-237`.
pub fn monster_add_to_group(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    mon: Option<&mut crate::mon::types::Monster>,
    group: Option<&mut crate::mon::types::MonsterGroup>,
) {
    todo!()
}
/// Make a monster group for a single monster
/// Port of `src/mon-group.c:monster_group_start:243-262`.
pub fn monster_group_start(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    mon: Option<&mut crate::mon::types::Monster>,
    which: i32,
) {
    todo!()
}
/// Assign a monster to a monster group
/// Port of `src/mon-group.c:monster_group_assign:267-317`.
pub fn monster_group_assign(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    mon: Option<&mut crate::mon::types::Monster>,
    info: Option<&mut crate::mon::types::MonsterGroupInfo>,
    loading: bool,
) {
    todo!()
}
/// Get the index of a monster group
/// Port of `src/mon-group.c:monster_group_index:322-325`.
pub fn monster_group_index(group: Option<&mut crate::mon::types::MonsterGroup>) -> i32 {
    todo!()
}
/// Get a monster group from its index
/// Port of `src/mon-group.c:monster_group_by_index:330-333`.
pub fn monster_group_by_index(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    index: i32,
) -> Option<&mut crate::mon::types::MonsterGroup> {
    todo!()
}
/// Change the group record of the index of a monster (for one or two groups)
/// Port of `src/mon-group.c:monster_group_change_index:338-374`.
pub fn monster_group_change_index(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    new: i32,
    old: i32,
) -> bool {
    todo!()
}
/// Get the group of summons of a monster
/// Port of `src/mon-group.c:summon_group:379-401`.
pub fn summon_group<'a>(
    game_data: &'a crate::types::state::GameData,
    c: Option<
        &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    midx: i32,
) -> Option<&'a mut crate::mon::types::MonsterGroup> {
    todo!()
}
/// Monster who is aware of the player tries to let its group know
/// Port of `src/mon-group.c:monster_group_rouse:407-429`.
pub fn monster_group_rouse(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    mon: Option<&mut crate::mon::types::Monster>,
) {
    todo!()
}
/// Get the size of a monster's primary group
/// Port of `src/mon-group.c:monster_primary_group_size:434-446`.
pub fn monster_primary_group_size(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    mon: Option<&crate::mon::types::Monster>,
) -> i32 {
    todo!()
}
/// Find a group monster which is tracking
/// Port of `src/mon-group.c:group_monster_tracking:451-469`.
pub fn group_monster_tracking<'a>(
    c: Option<
        &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    mon: Option<&'a crate::mon::types::Monster>,
) -> Option<&'a mut crate::mon::types::Monster> {
    todo!()
}
/// Get the index of the leader of a monster group
/// Port of `src/mon-group.c:monster_group_leader_idx:474-477`.
pub fn monster_group_leader_idx(group: Option<&mut crate::mon::types::MonsterGroup>) -> i32 {
    todo!()
}
/// Get the leader of a monster group
/// Port of `src/mon-group.c:monster_group_leader:482-487`.
pub fn monster_group_leader<'a>(
    c: Option<
        &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    mon: Option<&'a mut crate::mon::types::Monster>,
) -> Option<&'a mut crate::mon::types::Monster> {
    todo!()
}
/// Verify the integrity of all the monster groups
/// Port of `src/mon-group.c:monster_groups_verify:492-522`.
pub fn monster_groups_verify(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
