//! Generated C signature frame; see docs/STUBS.md.
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
#![allow(dead_code, unused_variables)]

pub mod state;

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/main-sdl2.c:init_sdl2:7417-7541`.
pub fn init_sdl2(
    paths: &crate::state::Paths,
    game_data: &mut crate::state::GameData,
    messages: &mut crate::state::Messages,
    event_bus: &mut crate::state::EventBus,
    game_state: &mut crate::state::GameState,
    terminals: &mut crate::state::Terminals,
    log: &mut dyn crate::state::Log,
    argc: i32,
    argv: Option<&mut Option<&mut std::ffi::CStr>>,
) -> angband::types::misc::Errr {
    todo!()
}
/// Init the SDL sound module.
/// Port of `src/snd-sdl.c:init_sound_sdl:259-293`.
pub fn init_sound_sdl(
    game_state: &mut crate::state::GameState,
    hooks: Option<&mut crate::state::OpaqueSoundHooks>,
    argc: i32,
    argv: Option<&mut Option<&mut std::ffi::CStr>>,
) -> angband::types::misc::Errr {
    todo!()
}
// END GENERATED SIGNATURE STUBS
