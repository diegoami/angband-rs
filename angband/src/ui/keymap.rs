#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Find a keymap, given a keypress.
/// Port of `src/ui-keymap.c:keymap_find:60-70`.
pub fn keymap_find(
    game_state: &crate::types::state::GameState,
    keymap: i32,
    kc: crate::ui::types::Keypress,
) -> Option<&crate::ui::types::Keypress> {
    todo!()
}
/// Add a keymap to the mappings table.
/// Port of `src/ui-keymap.c:keymap_add:99-114`.
pub fn keymap_add(
    game_state: &mut crate::types::state::GameState,
    keymap: i32,
    trigger: crate::ui::types::Keypress,
    actions: Option<&mut crate::ui::types::Keypress>,
    user: bool,
) {
    todo!()
}
/// Remove a keymap.  Return true if one was removed.
/// Port of `src/ui-keymap.c:keymap_remove:120-141`.
pub fn keymap_remove(
    game_state: &mut crate::types::state::GameState,
    keymap: i32,
    trigger: crate::ui::types::Keypress,
) -> bool {
    todo!()
}
/// Forget and free all keymaps.
/// Port of `src/ui-keymap.c:keymap_free:147-160`.
pub fn keymap_free(game_state: &crate::types::state::GameState) {
    todo!()
}
/// Append active keymaps to a given file.
/// Port of `src/ui-keymap.c:keymap_dump:166-193`.
pub fn keymap_dump(
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
