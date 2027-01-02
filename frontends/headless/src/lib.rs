//! Generated C signature frame; see docs/STUBS.md.
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
#![allow(dead_code, unused_variables)]

pub mod player_dump;
pub mod state;
pub mod stock_birth;
pub mod stock_setup;
pub mod stock_terminal;

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/main-test.c:init_test:301-321`.
pub fn init_test(
    game_state: &mut crate::state::GameState,
    terminals: &mut crate::state::Terminals,
    argc: i32,
    argv: &mut [Option<&mut std::ffi::CStr>],
) -> angband::types::misc::Errr {
    todo!()
}
// END GENERATED SIGNATURE STUBS
