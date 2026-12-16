#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/grafmode.c:init_graphics_modes:175-214`.
pub fn init_graphics_modes(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
) -> bool {
    todo!()
}
/// Port of `src/grafmode.c:close_graphics_modes:216-221`.
pub fn close_graphics_modes(game_data: &mut crate::types::state::GameData) {
    todo!()
}
/// Port of `src/grafmode.c:get_graphics_mode:223-232`.
pub fn get_graphics_mode(
    game_data: &crate::types::state::GameData,
    id: u8,
) -> Option<&mut crate::types::misc::GraphicsMode> {
    todo!()
}
/// Test for whether an attribute/character pair corresponds to a double-height
/// tile.
/// \param a Is the attribute.
/// \param c Is the character.
/// Intended for use as struct term's dblh_hook field.
/// Port of `src/grafmode.c:is_dh_tile:241-258`.
pub fn is_dh_tile(
    game_state: &crate::types::state::GameState,
    a: i32,
    c: crate::types::misc::Wchar,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
