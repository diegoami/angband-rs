#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Converts stat num into a six-char (right justified) string
/// Port of `src/ui-display.c:cnv_stat:115-130`.
pub fn cnv_stat(val: i32, out_val: Option<&mut std::ffi::CStr>, out_len: usize) {
    todo!()
}
/// Calculate the monster bar color separately, for ports.
/// Port of `src/ui-display.c:monster_health_attr:365-423`.
pub fn monster_health_attr(player: &crate::player::types::Player) -> u8 {
    todo!()
}
/// Set animations to allowed
/// Port of `src/ui-display.c:allow_animations:1497-1500`.
pub fn allow_animations(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// Set animations to disallowed
/// Port of `src/ui-display.c:disallow_animations:1505-1508`.
pub fn disallow_animations(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// This is used when the user is idle to allow for simple animations.
/// Currently the only thing it really does is animate shimmering monsters.
/// Port of `src/ui-display.c:idle_update:1522-1536`.
pub fn idle_update(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Flip "inven" and "equip" in any sub-windows
/// Port of `src/ui-display.c:toggle_inven_equip:1786-1819`.
pub fn toggle_inven_equip(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Called with an array of the new flags for all the subwindows, in order
/// to set them to the new values, with a chance to perform housekeeping.
/// Port of `src/ui-display.c:subwindows_set_flags:2382-2394`.
pub fn subwindows_set_flags(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    new_flags: Option<&mut u32>,
    n_subwindows: usize,
) {
    todo!()
}
/// Port of `src/ui-display.c:init_display:2910-2922`.
pub fn init_display(event_bus: &mut crate::types::state::EventBus) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
