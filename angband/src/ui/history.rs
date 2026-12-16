#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Handles all of the display functionality for the history list.
/// Port of `src/ui-history.c:history_display:38-127`.
pub fn history_display(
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
/// Dump character history to a file, which we assume is already open.
/// Port of `src/ui-history.c:dump_history:133-160`.
pub fn dump_history(
    player: &crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    file: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
