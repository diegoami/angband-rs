#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use crate::base::util::Quit;
use crate::types::misc::{GraphicsMode, Wchar};
use crate::types::state::EventBus;
use std::ffi::CStr;

/// Graphics modes in file order, with the selected mode and highest numeric
/// ID from `src/grafmode.c:24-26,105-151`.
#[derive(Default)]
pub struct GraphicsModes {
    pub modes: Vec<GraphicsMode>,
    pub current: Option<usize>,
    pub high_id: i32,
}

// BEGIN GENERATED SIGNATURE STUBS

/// Rust ownership signature.
/// Port of `src/grafmode.c:init_graphics_modes:175-214`.
pub fn init_graphics_modes(
    tiles_dir: &CStr,
    context: &mut FileParserContext<'_>,
    event_bus: &mut EventBus,
    modes: &mut GraphicsModes,
) -> Result<bool, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/grafmode.c:close_graphics_modes:216-221`.
pub fn close_graphics_modes(modes: &mut GraphicsModes) {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/grafmode.c:get_graphics_mode:223-232`.
pub fn get_graphics_mode(modes: &mut GraphicsModes, id: u8) -> Option<&mut GraphicsMode> {
    todo!()
}
/// Test for whether an attribute/character pair corresponds to a double-height
/// tile.
/// \param a Is the attribute.
/// \param c Is the character.
/// Intended for use as struct term's dblh_hook field.
/// Rust ownership signature.
/// Port of `src/grafmode.c:is_dh_tile:241-258`.
pub fn is_dh_tile(modes: &GraphicsModes, a: i32, c: Wchar) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
