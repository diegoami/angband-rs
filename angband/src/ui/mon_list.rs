#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Display the monster list statically. This will force the list to be
/// displayed to the provided dimensions. Contents will be adjusted accordingly.
///
/// In order to support more efficient monster flicker animations, this function
/// uses a shared list object so that it's not constantly allocating and freeing
/// the list.
///
/// \param height is the height of the list.
/// \param width is the width of the list.
/// Port of `src/ui-mon-list.c:monster_list_show_subwindow:349-379`.
pub fn monster_list_show_subwindow(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    height: i32,
    width: i32,
) {
    todo!()
}
/// Display the monster list interactively. This will dynamically size the list
/// for the best appearance. This should only be used in the main term.
///
/// \param height is the height limit for the list.
/// \param width is the width limit for the list.
/// Port of `src/ui-mon-list.c:monster_list_show_interactive:388-457`.
pub fn monster_list_show_interactive(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    height: i32,
    width: i32,
) {
    todo!()
}
/// Force an update to the monster list subwindow.
///
/// There are conditions that monster_list_reset() can't catch, so we set the
/// turn an invalid value to force the list to update.
/// Port of `src/ui-mon-list.c:monster_list_force_subwindow_update:465-469`.
pub fn monster_list_force_subwindow_update(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
