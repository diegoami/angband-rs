#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Edit birth options.
/// Port of `src/ui-options.c:do_cmd_options_birth:377-380`.
pub fn do_cmd_options_birth(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Display an ego-item type on the screen.
/// Port of `src/ui-options.c:ego_item_name:1301-1343`.
pub fn ego_item_name(
    game_data: &mut crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    buf: Option<&mut std::ffi::CStr>,
    buf_size: usize,
    desc: Option<&mut crate::types::state::OpaqueEgoDesc>,
) -> i32 {
    todo!()
}
/// Determines whether a tval is eligible for sval-ignore.
/// Port of `src/ui-options.c:ignore_tval:1699-1711`.
pub fn ignore_tval(
    game_data: &mut crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    tval: i32,
) -> bool {
    todo!()
}
/// Display and handle the main ignoring menu.
/// Port of `src/ui-options.c:do_cmd_options_item:2009-2028`.
pub fn do_cmd_options_item(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    title: Option<&std::ffi::CStr>,
    row: i32,
) {
    todo!()
}
/// Display the options main menu.
/// Port of `src/ui-options.c:do_cmd_options:2066-2084`.
pub fn do_cmd_options(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Port of `src/ui-options.c:cleanup_options:2086-2092`.
pub fn cleanup_options(game_state: &crate::types::state::GameState) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
