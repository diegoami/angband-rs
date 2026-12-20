#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Initialize the object list module.
/// Port of `src/obj-list.c:object_list_init:77-80`.
pub fn object_list_init(game_state: &mut crate::types::state::GameState) {
    game_state.object_list_subwindow = None;
}

// BEGIN GENERATED SIGNATURE STUBS

/// Allocate a new object list.
/// Port of `src/obj-list.c:object_list_new:33-51`.
pub fn object_list_new<'a>() -> Option<&'a mut crate::types::state::OpaqueObjectListT> {
    todo!()
}
/// Free an object list.
/// Port of `src/obj-list.c:object_list_free:56-67`.
pub fn object_list_free(list: Option<&mut crate::types::state::OpaqueObjectListT>) {
    todo!()
}
/// Tear down the object list module.
/// Port of `src/obj-list.c:object_list_finalize:85-88`.
pub fn object_list_finalize(game_state: &crate::types::state::GameState) {
    todo!()
}
/// Return a common object list instance.
/// Port of `src/obj-list.c:object_list_shared_instance:93-100`.
pub fn object_list_shared_instance(
    game_state: &mut crate::types::state::GameState,
) -> Option<&mut crate::types::state::OpaqueObjectListT> {
    todo!()
}
/// Zero out the contents of an object list.
/// Port of `src/obj-list.c:object_list_reset:117-131`.
pub fn object_list_reset(list: Option<&mut crate::types::state::OpaqueObjectListT>) {
    todo!()
}
/// Collect object information from the current cave.
/// Port of `src/obj-list.c:object_list_collect:156-252`.
pub fn object_list_collect(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    list: Option<&mut crate::types::state::OpaqueObjectListT>,
) {
    todo!()
}
/// Standard comparison function for the object list. Uses compare_items().
/// Port of `src/obj-list.c:object_list_standard_compare:275-292`.
pub fn object_list_standard_compare(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    a: Option<&dyn std::any::Any>,
    b: Option<&dyn std::any::Any>,
) -> i32 {
    todo!()
}
/// Sort the object list with the given sort function.
/// Port of `src/obj-list.c:object_list_sort:297-315`.
pub fn object_list_sort(
    list: Option<&mut crate::types::state::OpaqueObjectListT>,
    compare: Option<&dyn Fn(Option<&dyn std::any::Any>, Option<&dyn std::any::Any>) -> i32>,
) {
    todo!()
}
/// Return an attribute to display a particular list entry with.
///
/// \param entry is the object list entry to display.
/// \return a term attribute for the object entry.
/// Port of `src/obj-list.c:object_list_entry_line_attribute:323-350`.
pub fn object_list_entry_line_attribute(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    entry: Option<&crate::types::state::OpaqueObjectListEntryT>,
) -> u8 {
    todo!()
}
/// Format the object name so that the prefix is right aligned to a common
/// column.
///
/// This uses the default logic of object_desc() in order to handle flavors,
/// artifacts, vowels and so on. It was easier to do this and then use strtok()
/// to break it up than to do anything else.
///
/// \param entry is the object list entry that has a name to be formatted.
/// \param line_buffer is the buffer to format into.
/// \param size is the size of line_buffer.
/// Port of `src/obj-list.c:object_list_format_name:364-439`.
pub fn object_list_format_name(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    entry: Option<&crate::types::state::OpaqueObjectListEntryT>,
    line_buffer: &mut [u8],
    size: usize,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
