//! Generated C signature frame; see docs/STUBS.md.
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
#![allow(dead_code, unused_variables)]

pub mod state;

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/snd-win.h:init_sound_win:31-31`.
pub fn init_sound_win(
    hooks: Option<&mut crate::state::OpaqueSoundHooks>,
    argc: i32,
    argv: Option<&mut Option<&mut std::ffi::CStr>>,
) -> angband::types::misc::Errr {
    todo!()
}
// END GENERATED SIGNATURE STUBS
