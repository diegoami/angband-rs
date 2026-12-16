#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Create a spoiler file for items
/// Port of `src/wiz-spoil.c:spoil_obj_desc:205-336`.
pub fn spoil_obj_desc(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    fname: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Create a spoiler file for artifacts
/// Port of `src/wiz-spoil.c:spoil_artifact:381-484`.
pub fn spoil_artifact(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    fname: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Create a brief spoiler file for monsters
/// Port of `src/wiz-spoil.c:spoil_mon_desc:494-628`.
pub fn spoil_mon_desc(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    fname: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Create a spoiler file for monsters (-SHAWN-)
/// Port of `src/wiz-spoil.c:spoil_mon_info:642-749`.
pub fn spoil_mon_info(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    fname: Option<&std::ffi::CStr>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
