#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Display the object list statically. This will force the list to be displayed
/// to the provided dimensions. Contents will be adjusted accordingly.
///
/// In order to be more efficient, this function uses a shared list object so
/// that it's not constantly allocating and freeing the list.
///
/// \param height is the height of the list.
/// \param width is the width of the list.
/// Port of `src/ui-obj-list.c:object_list_show_subwindow:307-327`.
pub fn object_list_show_subwindow(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    height: i32,
    width: i32,
) {
    todo!()
}
/// Display the object list interactively. This will dynamically size the list
/// for the best appearance. This should only be used in the main term.
///
/// \param height is the height limit for the list.
/// \param width is the width limit for the list.
/// Port of `src/ui-obj-list.c:object_list_show_interactive:336-384`.
pub fn object_list_show_interactive(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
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
// END GENERATED SIGNATURE STUBS
