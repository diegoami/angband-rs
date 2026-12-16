//! Generated C signature frame; see docs/STUBS.md.
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
#![allow(dead_code, unused_variables)]

pub mod state;

// BEGIN GENERATED SIGNATURE STUBS

/// Initialization function for an "X11" module to Angband
/// Port of `src/main-x11.c:init_x11:2696-2869`.
pub fn init_x11(
    paths: &crate::state::Paths,
    game_state: &mut crate::state::GameState,
    terminals: &mut crate::state::Terminals,
    log: &mut dyn crate::state::Log,
    argc: i32,
    argv: Option<&mut Option<&mut std::ffi::CStr>>,
) -> angband::types::misc::Errr {
    todo!()
}
// END GENERATED SIGNATURE STUBS
