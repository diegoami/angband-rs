#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Generate artifact spoilers (CMD_SPOIL_ARTIFACT).  Takes no arguments
/// from cmd.
/// Port of `src/cmd-spoil.c:do_cmd_spoil_artifact:28-31`.
pub fn do_cmd_spoil_artifact(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Generate monster spoilers (CMD_SPOIL_MON).  Takes no arguments from cmd.
/// Port of `src/cmd-spoil.c:do_cmd_spoil_monster:37-40`.
pub fn do_cmd_spoil_monster(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Generate brief monster spoilers (CMD_SPOIL_MON_BRIEF).  Takes no arguments
/// from cmd.
/// Port of `src/cmd-spoil.c:do_cmd_spoil_monster_brief:47-50`.
pub fn do_cmd_spoil_monster_brief(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Generate object spoilers (CMD_SPOIL_OBJ).  Takes no arguments from cmd.
/// Port of `src/cmd-spoil.c:do_cmd_spoil_obj:56-59`.
pub fn do_cmd_spoil_obj(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
