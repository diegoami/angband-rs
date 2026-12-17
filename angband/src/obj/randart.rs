#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize random artifacts
/// This mostly uses the artifact functions
/// ------------------------------------------------------------------------
/// Port of `src/obj-init.c:run_parse_randart:3138-3140`.
pub fn run_parse_randart(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/obj-init.c:finish_parse_randart:3142-3174`.
pub fn finish_parse_randart(
    game_data: &mut crate::types::state::GameData,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Use W. Sheldon Simms' random name generator.
/// Port of `src/obj-randart.c:artifact_gen_name:2713-2726`.
pub fn artifact_gen_name<'a>(
    rng: &'a mut crate::types::state::Rng,
    game_state: &'a mut crate::types::state::GameState,
    a: Option<&'a mut crate::obj::types::Artifact>,
    words: Option<&'a mut Option<&'a mut Option<&'a std::ffi::CStr>>>,
) -> Option<&'a mut std::ffi::CStr> {
    todo!()
}
/// Randomize the artifacts
/// Port of `src/obj-randart.c:do_randart:3154-3219`.
pub fn do_randart(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    randart_seed: u32,
    create_file: bool,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
