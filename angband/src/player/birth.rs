#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::data::history::HistoryTable;
use crate::player::types::{HistoryChartId, Player, PlayerClassId, PlayerRaceId};
use crate::types::state::{GameData, Rng};

// BEGIN GENERATED SIGNATURE STUBS

/// Get the racial history, and social class, using the "history charts".
/// Rust ownership signature.
/// Port of `src/player-birth.c:get_history:330-347`.
pub fn get_history(
    histories: &HistoryTable,
    rng: &mut Rng,
    chart: Option<HistoryChartId>,
) -> Option<String> {
    todo!()
}
/// Port of `src/player-birth.c:player_init:395-457`.
pub fn player_init(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Try to wield everything wieldable in the inventory.
/// Port of `src/player-birth.c:wield_all:462-507`.
pub fn wield_all(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Initialize the global player as if the full birth process happened.
/// \param nrace Is the name of the race to use.  It may be NULL to use *races.
/// \param nclass Is the name of the class to use.  It may be NULL to use
/// *classes.
/// \param nplayer Is the name to use for the player.  It may be NULL.
/// \return The return value will be true if the full birth process will be
/// successful.  It will be false if the process failed.  One reason for that
/// would be that the requested race or class could not be found.
/// Requires a prior call to init_angband().  Intended for use by test cases
/// or stub front ends that need a fully initialized player.
/// Port of `src/player-birth.c:player_make_simple:522-576`.
pub fn player_make_simple(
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    nrace: Option<&std::ffi::CStr>,
    nclass: Option<&std::ffi::CStr>,
    nplayer: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// This fleshes out a full player based on the choices currently made,
/// and so is called whenever things like race or class are chosen.
/// Rust ownership signature.
/// Port of `src/player-birth.c:player_generate:979-1028`.
pub fn player_generate(
    game_data: &GameData,
    rng: &mut Rng,
    player: &mut Player,
    race: Option<PlayerRaceId>,
    class: Option<PlayerClassId>,
    old_history: bool,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_birth_init:1049-1084`.
pub fn do_cmd_birth_init(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_birth_reset:1086-1092`.
pub fn do_cmd_birth_reset(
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
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_choose_race:1094-1103`.
pub fn do_cmd_choose_race(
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_choose_class:1105-1114`.
pub fn do_cmd_choose_class(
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_buy_stat:1116-1125`.
pub fn do_cmd_buy_stat(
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_sell_stat:1127-1136`.
pub fn do_cmd_sell_stat(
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_reset_stats:1138-1150`.
pub fn do_cmd_reset_stats(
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_refresh_stats:1152-1157`.
pub fn do_cmd_refresh_stats(
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_roll_stats:1159-1193`.
pub fn do_cmd_roll_stats(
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_prev_stats:1195-1208`.
pub fn do_cmd_prev_stats(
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_choose_name:1210-1217`.
pub fn do_cmd_choose_name(
    player: &crate::player::types::Player,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_choose_history:1219-1230`.
pub fn do_cmd_choose_history(
    player: &mut crate::player::types::Player,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/player-birth.c:do_cmd_accept_character:1232-1319`.
pub fn do_cmd_accept_character(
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
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Find the start of a possible Roman numerals suffix by going back from the
/// end of the string to a space, then checking that all the remaining chars
/// are valid Roman numerals.
///
/// Return the start position, or NULL if there isn't a valid suffix.
/// Port of `src/player-birth.c:find_roman_suffix_start:1336-1354`.
pub fn find_roman_suffix_start(buf: Option<&std::ffi::CStr>) -> Option<&mut std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
