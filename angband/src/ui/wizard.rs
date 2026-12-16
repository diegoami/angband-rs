#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/ui-wizard.c:wiz_proj_demo:78-93`.
pub fn wiz_proj_demo(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Display the keycodes the user has been generating.
/// Port of `src/ui-wizard.c:wiz_display_keylog:99-142`.
pub fn wiz_display_keylog(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Choose and create an instance of an artifact or object kind
/// Port of `src/ui-wizard.c:wiz_create_item:377-426`.
pub fn wiz_create_item(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    art: bool,
) {
    todo!()
}
/// Confirm before quitting without a save.
/// Port of `src/ui-wizard.c:wiz_confirm_quit_no_save:432-437`.
pub fn wiz_confirm_quit_no_save(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
/// Shim for ui-game.c to call wiz_create_item(true).
/// Port of `src/ui-wizard.c:wiz_create_artifact:443-446`.
pub fn wiz_create_artifact(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Shim for ui-game.c to call wiz_create_item(false).
/// Port of `src/ui-wizard.c:wiz_create_nonartifact:452-455`.
pub fn wiz_create_nonartifact(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Shim for ui-game.c to set up CMD_WIZ_ACQUIRE for good objects.
/// Port of `src/ui-wizard.c:wiz_acquire_good:461-465`.
pub fn wiz_acquire_good(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
/// Shim for ui-game.c to set up CMD_WIZ_ACQUIRE for great objects.
/// Port of `src/ui-wizard.c:wiz_acquire_great:471-475`.
pub fn wiz_acquire_great(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
/// Shim for ui-game.c to set up CMD_WIZ_CREATE_ALL_OBJ_FROM_TVAL with
/// instant artifacts included.
/// Port of `src/ui-wizard.c:wiz_create_all_for_tval:482-486`.
pub fn wiz_create_all_for_tval(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
/// Shim for ui-game.c to set up CMD_WIZ_LEARN_OBJECT_KINDS for all levels.
/// Port of `src/ui-wizard.c:wiz_learn_all_object_kinds:492-496`.
pub fn wiz_learn_all_object_kinds(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
/// Shim for ui-game.c to set up CMD_WIZ_TELEPORT_RANDOM for short distances.
/// Port of `src/ui-wizard.c:wiz_phase_door:502-506`.
pub fn wiz_phase_door(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
/// Shim for ui-game.c to set up CMD_WIZ_TELEPORT_RANDOM for long distances.
/// Port of `src/ui-wizard.c:wiz_teleport:512-516`.
pub fn wiz_teleport(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
