#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Initialize the monster list module.
/// Port of `src/mon-list.c:monster_list_init:75-78`.
pub fn monster_list_init(game_state: &mut crate::types::state::GameState) {
    game_state.monster_list_subwindow = None;
}

// BEGIN GENERATED SIGNATURE STUBS

/// Allocate a new monster list based on the size of the current cave's monster
/// array.
/// Port of `src/mon-list.c:monster_list_new:30-48`.
pub fn monster_list_new(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
) -> Option<&mut crate::types::state::OpaqueMonsterListT> {
    todo!()
}
/// Free a monster list.
/// Port of `src/mon-list.c:monster_list_free:53-65`.
pub fn monster_list_free(list: Option<&mut crate::types::state::OpaqueMonsterListT>) {
    todo!()
}
/// Tear down the monster list module.
/// Port of `src/mon-list.c:monster_list_finalize:83-86`.
pub fn monster_list_finalize(game_state: &crate::types::state::GameState) {
    todo!()
}
/// Return a common monster list instance.
/// Port of `src/mon-list.c:monster_list_shared_instance:91-98`.
pub fn monster_list_shared_instance<'a>(
    chunk: &'a crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &'a mut crate::types::state::GameState,
) -> Option<&'a mut crate::types::state::OpaqueMonsterListT> {
    todo!()
}
/// Zero out the contents of a monster list. If needed, this function will
/// reallocate the entry list if the number of monsters has changed.
/// Port of `src/mon-list.c:monster_list_reset:116-133`.
pub fn monster_list_reset(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    list: Option<&mut crate::types::state::OpaqueMonsterListT>,
) {
    todo!()
}
/// Collect monster information from the current cave's monster list.
/// Port of `src/mon-list.c:monster_list_collect:138-222`.
pub fn monster_list_collect(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
    list: Option<&mut crate::types::state::OpaqueMonsterListT>,
) {
    todo!()
}
/// Standard comparison function for the monster list: sort by depth and then
/// power.
/// Port of `src/mon-list.c:monster_list_standard_compare:228-245`.
pub fn monster_list_standard_compare(
    a: Option<&dyn std::any::Any>,
    b: Option<&dyn std::any::Any>,
) -> i32 {
    todo!()
}
/// Comparison function for the monster list: sort by exp
/// Port of `src/mon-list.c:monster_list_compare_exp:250-273`.
pub fn monster_list_compare_exp(
    player: &crate::player::types::Player,
    a: Option<&dyn std::any::Any>,
    b: Option<&dyn std::any::Any>,
) -> i32 {
    todo!()
}
/// Sort the monster list with the given sort function.
/// Port of `src/mon-list.c:monster_list_sort:278-296`.
pub fn monster_list_sort(
    list: Option<&mut crate::types::state::OpaqueMonsterListT>,
    compare: Option<&dyn Fn(Option<&dyn std::any::Any>, Option<&dyn std::any::Any>) -> i32>,
) {
    todo!()
}
/// Return an color to display a particular list entry with.
///
/// \param entry is the monster list entry to display.
/// \return a color for the monster entry.
/// Port of `src/mon-list.c:monster_list_entry_line_color:304-313`.
pub fn monster_list_entry_line_color(
    player: &crate::player::types::Player,
    entry: Option<&crate::types::state::OpaqueMonsterListEntryT>,
) -> u8 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
