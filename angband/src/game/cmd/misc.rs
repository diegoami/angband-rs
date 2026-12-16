#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Toggle wizard mode
/// Port of `src/cmd-misc.c:do_cmd_wizard:37-68`.
pub fn do_cmd_wizard(
    player: &mut crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
) {
    todo!()
}
/// Retire
/// Port of `src/cmd-misc.c:do_cmd_retire:73-78`.
pub fn do_cmd_retire(
    player: &mut crate::player::types::Player,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Record the player's thoughts as a note.
///
/// This both displays the note back to the player and adds it to the game log.
/// If the note begins with "/" followed by specific strings, those will be
/// expanded when the history is viewed.  See history_expand_user_input()'s
/// documentation for details about that.
/// Port of `src/cmd-misc.c:do_cmd_note:88-106`.
pub fn do_cmd_note(
    player: &crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
