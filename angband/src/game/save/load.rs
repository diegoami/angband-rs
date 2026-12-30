#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Read an object.
/// Port of `src/load.c:rd_item:99-253`.
pub fn rd_item<'a>(
    game_data: &'a mut crate::types::state::GameData,
    player: &'a mut crate::player::types::Player,
    messages: &'a mut crate::types::state::Messages,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    save_reader: &'a mut crate::types::savefile::SaveReader,
    log: &'a mut dyn crate::types::state::Log,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Read RNG state
///
/// There were originally 64 bytes of randomizer saved. Now we only need
/// 32 + 5 bytes saved, so we'll read an extra 27 bytes at the end which won't
/// be used.
/// Rust ownership signature.
/// Port of `src/load.c:rd_randomizer:388-418`.
pub fn rd_randomizer(
    rng: &mut crate::types::state::Rng,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> Result<(), crate::base::util::Quit> {
    todo!()
}
/// Read options.
/// Port of `src/load.c:rd_options:424-466`.
pub fn rd_options(
    player: &mut crate::player::types::Player,
    save_reader: &mut crate::types::savefile::SaveReader,
    terminals: &mut crate::types::state::Terminals,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the saved messages
/// Rust ownership signature.
/// Port of `src/load.c:rd_messages:471-495`.
pub fn rd_messages(
    messages: &mut crate::types::state::Messages,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> Result<(), crate::base::util::Quit> {
    todo!()
}
/// Read monster memory.
/// Port of `src/load.c:rd_monster_memory:500-545`.
pub fn rd_monster_memory(
    game_data: &mut crate::types::state::GameData,
    lore: &mut crate::types::state::Lore,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Port of `src/load.c:rd_object_memory:548-619`.
pub fn rd_object_memory(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Port of `src/load.c:rd_quests:623-645`.
pub fn rd_quests(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the player information
/// Port of `src/load.c:rd_player:651-856`.
pub fn rd_player(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read ignore and autoinscription submenu for all known objects
/// Port of `src/load.c:rd_ignore:862-964`.
pub fn rd_ignore(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Port of `src/load.c:rd_misc:967-1050`.
pub fn rd_misc(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Port of `src/load.c:rd_artifacts:1052-1078`.
pub fn rd_artifacts(
    game_data: &crate::types::state::GameData,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Port of `src/load.c:rd_player_hp:1082-1099`.
pub fn rd_player_hp(
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the player spells
/// Port of `src/load.c:rd_player_spells:1105-1132`.
pub fn rd_player_spells(
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the player gear - wrapper functions
/// Port of `src/load.c:rd_gear:1183-1206`.
pub fn rd_gear(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the stores - wrapper functions
/// Port of `src/load.c:rd_stores:1283-1283`.
pub fn rd_stores(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Port of `src/load.c:rd_dungeon:1524-1572`.
pub fn rd_dungeon(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the objects - wrapper functions
/// Port of `src/load.c:rd_objects:1578-1586`.
pub fn rd_objects(
    paths: &crate::types::state::Paths,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the monster list - wrapper functions
/// Port of `src/load.c:rd_monsters:1591-1622`.
pub fn rd_monsters(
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
    save_reader: &mut crate::types::savefile::SaveReader,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the traps - wrapper functions
/// Port of `src/load.c:rd_traps:1627-1634`.
pub fn rd_traps(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the chunk list
/// Port of `src/load.c:rd_chunks:1639-1728`.
pub fn rd_chunks(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &mut crate::types::state::ChunkList,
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Port of `src/load.c:rd_history:1731-1777`.
pub fn rd_history(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// For blocks that don't need loading anymore.
/// Port of `src/load.c:rd_null:1782-1784`.
pub fn rd_null() -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
