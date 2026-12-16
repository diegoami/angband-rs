#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Initialise the command list.
/// Port of `src/ui-game.c:cmd_init:373-442`.
pub fn cmd_init(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// Port of `src/ui-game.c:cmd_lookup_key:444-458`.
pub fn cmd_lookup_key(
    game_state: &crate::types::state::GameState,
    lookup_cmd: crate::types::state::OpaqueCmdCode,
    mode: i32,
) -> u8 {
    todo!()
}
/// Port of `src/ui-game.c:cmd_lookup_key_unktrl:460-472`.
pub fn cmd_lookup_key_unktrl(
    game_state: &crate::types::state::GameState,
    lookup_cmd: crate::types::state::OpaqueCmdCode,
    mode: i32,
) -> u8 {
    todo!()
}
/// Port of `src/ui-game.c:cmd_lookup:474-482`.
pub fn cmd_lookup(
    game_state: &crate::types::state::GameState,
    key: u8,
    mode: i32,
) -> crate::types::state::OpaqueCmdCode {
    todo!()
}
/// Return the index into cmds_all for the given name or -2 if not found.
/// Port of `src/ui-game.c:cmd_list_lookup_by_name:488-507`.
pub fn cmd_list_lookup_by_name(
    game_state: &crate::types::state::GameState,
    name: Option<&std::ffi::CStr>,
) -> usize {
    todo!()
}
/// Parse and execute the current command
/// Give "Warning" on illegal commands.
/// Port of `src/ui-game.c:textui_process_command:514-627`.
pub fn textui_process_command(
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
    save_writer: &mut crate::types::savefile::SaveWriter,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Port of `src/ui-game.c:textui_get_cmd:629-636`.
pub fn textui_get_cmd(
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
    save_writer: &mut crate::types::savefile::SaveWriter,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: crate::types::state::OpaqueCmdContext,
) -> crate::types::misc::Errr {
    todo!()
}
/// Allow for user abort during repeated commands, running and resting.
///
/// This will only check during every 128th game turn while resting.
/// Port of `src/ui-game.c:check_for_player_interrupt:644-665`.
pub fn check_for_player_interrupt(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    r#type: crate::types::event::GameEventType,
    data: Option<&mut crate::types::event::GameEventData>,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Play Angband
/// Port of `src/ui-game.c:play_game:907-965`.
pub fn play_game(
    paths: &mut crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &mut crate::types::state::ChunkList,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    save_writer: &mut crate::types::savefile::SaveWriter,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    mode: crate::ui::types::GameModeType,
) {
    todo!()
}
/// Set the savefile name.
/// Port of `src/ui-game.c:savefile_set_name:970-996`.
pub fn savefile_set_name(
    paths: &crate::types::state::Paths,
    game_state: &crate::types::state::GameState,
    fname: Option<&std::ffi::CStr>,
    make_safe: bool,
    strip_suffix: bool,
) {
    todo!()
}
/// Test whether savefile_set_name() generates a name that's already in use.
/// Port of `src/ui-game.c:savefile_name_already_used:1001-1014`.
pub fn savefile_name_already_used(
    paths: &crate::types::state::Paths,
    game_state: &crate::types::state::GameState,
    fname: Option<&std::ffi::CStr>,
    make_safe: bool,
    strip_suffix: bool,
) -> bool {
    todo!()
}
/// Save the game.
///
/// Assumes the player is alive.
/// Port of `src/ui-game.c:save_game:1021-1026`.
pub fn save_game(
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
    game_state: &mut crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Save the game.
///
/// \param is_dead specifies whether the character being saved is dead.
/// \return whether the save was successful.
/// Port of `src/ui-game.c:save_game_checked:1034-1098`.
pub fn save_game_checked(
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
    game_state: &mut crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    is_dead: bool,
) -> bool {
    todo!()
}
/// Close up the current game (player may or may not be dead).
///
/// \param prompt_failed_save If true, prompt the user to retry if saving fails.
/// Otherwise, no prompt is issued.
///
/// Note that the savefile is not saved until the tombstone is
/// actually displayed and the player has a chance to examine
/// the inventory and such.  This allows cheating if the game
/// is equipped with a "quit without save" method.  XXX XXX XXX
/// Port of `src/ui-game.c:close_game:1112-1185`.
pub fn close_game(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    prompt_failed_save: bool,
) {
    todo!()
}
/// Enumerate savefiles in the savefile directory that are available to the
/// current player.
///
/// \param pg points to the state for the enumeration.  If *pg is NULL, the
/// enumeration will start from scratch.  After enumerating, *pg should be
/// passed to cleanup_savefile_getter() to release any allocated resources.
/// \return true if another savefile useful for the player was found.  In
/// that case calling get_savefile_details() on *pg will return a non-NULL
/// result.  Otherwise, return false.
/// Port of `src/ui-game.c:got_savefile:1199-1268`.
pub fn got_savefile(
    paths: &crate::types::state::Paths,
    save_reader: &mut crate::types::savefile::SaveReader,
    pg: Option<&mut crate::types::state::OpaqueSavefileGetter>,
) -> bool {
    todo!()
}
/// Return whether the savefile directory was at all readable.
/// Port of `src/ui-game.c:got_savefile_dir:1274-1277`.
pub fn got_savefile_dir(g: crate::types::state::OpaqueSavefileGetter) -> bool {
    todo!()
}
/// Return the details for a savefile enumerated by a prior call to
/// got_savefile().
///
/// \return is NULL if the prior call to get_savefile() failed.  Otherwise,
/// returns a non-null pointer with the details about the enumerated savefile.
/// Port of `src/ui-game.c:get_savefile_details:1287-1290`.
pub fn get_savefile_details<'a>(
    g: crate::types::state::OpaqueSavefileGetter,
) -> Option<&'a crate::ui::types::SavefileDetails> {
    todo!()
}
/// Cleanup resources allocated by got_savefile().
/// Port of `src/ui-game.c:cleanup_savefile_getter:1296-1306`.
pub fn cleanup_savefile_getter(g: crate::types::state::OpaqueSavefileGetter) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
