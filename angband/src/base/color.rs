#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// XXX: having color_{char,text}_to_attr() separately is moronic.
/// Port of `src/z-color.c:color_char_to_attr:165-185`.
pub fn color_char_to_attr(game_state: &mut crate::types::state::GameState, c: i8) -> i32 {
    todo!()
}
/// Converts a string to a terminal color byte.
/// Port of `src/z-color.c:color_text_to_attr:191-202`.
pub fn color_text_to_attr(
    game_state: &crate::types::state::GameState,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Extract a textual representation of an attribute
/// Port of `src/z-color.c:attr_to_text:208-214`.
pub fn attr_to_text(game_state: &crate::types::state::GameState, a: u8) -> Option<&std::ffi::CStr> {
    todo!()
}
/// Translate text colours.
///
/// This translates a color based on the attribute. We use this to set terrain to
/// be lighter or darker, make metallic monsters shimmer, highlight text under
/// the mouse, and reduce the colours on mono colour or 16 colour terms to the
/// correct colour space.
///
/// TODO: Honour the attribute for the term (full color, mono, 16 color) but
/// ensure that e.g. the lighter version of yellow becomes white in a 16 color
/// term, but light yellow in a full colour term.
/// Port of `src/z-color.c:get_color:228-246`.
pub fn get_color(game_state: &crate::types::state::GameState, a: u8, attr: i32, n: i32) -> u8 {
    todo!()
}
/// Build the gamma table so that floating point isn't needed.
///
/// Note gamma goes from 0->256.  The old value of 100 is now 128.
/// Port of `src/z-color.c:build_gamma_table:320-378`.
pub fn build_gamma_table(game_state: &mut crate::types::state::GameState, gamma: i32) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
