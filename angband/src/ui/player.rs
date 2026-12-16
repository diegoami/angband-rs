#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Special display, part 2b
/// Port of `src/ui-player.c:display_player_stat_info:449-509`.
pub fn display_player_stat_info(
    player: &mut crate::player::types::Player,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Port of `src/ui-player.c:display_player_xtra_info:858-881`.
pub fn display_player_xtra_info(
    player: &crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Display the character on the screen (two different modes)
///
/// The top two lines, and the bottom line (or two) are left blank.
///
/// Mode 0 = standard display with skills/history
/// Mode 1 = special display with equipment flags
/// Port of `src/ui-player.c:display_player:891-920`.
pub fn display_player(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    mode: i32,
) {
    todo!()
}
/// Write a character dump
/// Port of `src/ui-player.c:write_character_dump:926-1193`.
pub fn write_character_dump(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
/// Save the lore to a file in the user directory.
///
/// \param path is the path to the filename
///
/// \returns true on success, false otherwise.
/// Port of `src/ui-player.c:dump_save:1202-1210`.
pub fn dump_save(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    path: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Change name
/// Port of `src/ui-player.c:do_cmd_change_name:1220-1311`.
pub fn do_cmd_change_name(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
