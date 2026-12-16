#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Recursive file perusal.
///
/// Return false on "?", otherwise true.
///
/// This function could be made much more efficient with the use of "seek"
/// functionality, especially when moving backwards through a file, or
/// forwards through a file by less than a page at a time.  XXX XXX XXX
/// Port of `src/ui-help.c:show_file:47-464`.
pub fn show_file(
    paths: &crate::types::state::Paths,
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    name: Option<&std::ffi::CStr>,
    what: Option<&std::ffi::CStr>,
    line: i32,
    mode: i32,
) -> bool {
    todo!()
}
/// Peruse the On-Line-Help
/// Port of `src/ui-help.c:do_cmd_help:470-481`.
pub fn do_cmd_help(
    paths: &crate::types::state::Paths,
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
