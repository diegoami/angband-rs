//! Generated C signature frame; see docs/STUBS.md.
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
#![allow(dead_code, unused_variables)]

pub mod state;

// BEGIN GENERATED SIGNATURE STUBS

/// Prepare "curses" for use by the file "ui-term.c"
///
/// Installs the "hook" functions defined above, and then activates
/// the main screen "term", which clears the screen and such things.
///
/// Someone should really check the semantics of "initscr()"
/// Port of `src/main-gcu.c:init_gcu:1293-1671`.
pub fn init_gcu(
    game_state: &mut crate::state::GameState,
    terminals: &mut crate::state::Terminals,
    log: &mut dyn crate::state::Log,
    argc: i32,
    argv: Option<&mut Option<&mut std::ffi::CStr>>,
) -> angband::types::misc::Errr {
    todo!()
}
// END GENERATED SIGNATURE STUBS
