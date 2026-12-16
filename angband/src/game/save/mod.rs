//! \file save.c
//! \brief Individual saving functions
//!
//! Copyright (c) 1997 Ben Harrison. See the upstream file's full notice.
//!
//! Port citation: `src/save.c:wr_gear:738-742`. T1.20 adds `savefile`, `load`
//! and `charoutput`; the directional codec design is ARCHITECTURE §7.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod charoutput;
pub mod load;
pub mod savefile;

// BEGIN GENERATED SIGNATURE STUBS

/// Write a description of the character
/// Port of `src/save.c:wr_description:49-66`.
pub fn wr_description(
    player: &crate::player::types::Player,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Write RNG state
///
/// There were originally 64 bytes of randomizer saved. Now we only need
/// 32 + 5 bytes saved, so we'll write an extra 27 bytes at the end which won't
/// be used.
/// Port of `src/save.c:wr_randomizer:286-308`.
pub fn wr_randomizer(
    rng: &mut crate::types::state::Rng,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Write the "options"
/// Port of `src/save.c:wr_options:314-336`.
pub fn wr_options(
    player: &crate::player::types::Player,
    save_writer: &mut crate::types::savefile::SaveWriter,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Port of `src/save.c:wr_messages:339-353`.
pub fn wr_messages(
    messages: &mut crate::types::state::Messages,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_monster_memory:356-373`.
pub fn wr_monster_memory(
    game_data: &mut crate::types::state::GameData,
    lore: &mut crate::types::state::Lore,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_object_memory:377-402`.
pub fn wr_object_memory(
    game_data: &mut crate::types::state::GameData,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_quests:405-415`.
pub fn wr_quests(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_player:418-512`.
pub fn wr_player(
    player: &crate::player::types::Player,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_ignore:515-608`.
pub fn wr_ignore(
    game_data: &crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_misc:611-672`.
pub fn wr_misc(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_artifacts:675-690`.
pub fn wr_artifacts(
    game_data: &crate::types::state::GameData,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_player_hp:693-700`.
pub fn wr_player_hp(
    player: &crate::player::types::Player,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_player_spells:703-714`.
pub fn wr_player_spells(
    player: &crate::player::types::Player,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_gear:738-742`.
pub fn wr_gear(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_stores:745-766`.
pub fn wr_stores(
    game_data: &mut crate::types::state::GameData,
    stores: &mut crate::types::state::Stores,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_dungeon:960-978`.
pub fn wr_dungeon(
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Port of `src/save.c:wr_objects:981-985`.
pub fn wr_objects(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_monsters:987-991`.
pub fn wr_monsters(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_traps:993-997`.
pub fn wr_traps(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Write the chunk list
/// Port of `src/save.c:wr_chunks:1002-1046`.
pub fn wr_chunks(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk_list: &mut crate::types::state::ChunkList,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
/// Port of `src/save.c:wr_history:1049-1071`.
pub fn wr_history(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    save_writer: &mut crate::types::savefile::SaveWriter,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
