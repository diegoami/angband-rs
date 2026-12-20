#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Owned data from the three template parsers in `src/generate.c:641-659`.
pub struct TemplateTables {
    pub profiles: Vec<crate::types::misc::CaveProfile>,
    pub rooms: crate::data::room_template::RoomTemplates,
    pub vaults: crate::data::vault::Vaults,
}

// BEGIN GENERATED SIGNATURE STUBS

/// Rust ownership signature.
/// Port of `src/generate.c:run_template_parser:641-659`.
pub fn run_template_parser(
    constants: &mut crate::types::misc::AngbandConstants,
    event_bus: &mut crate::types::state::EventBus,
    context: &mut crate::data::datafile::FileParserContext<'_>,
) -> Result<TemplateTables, crate::base::util::Quit> {
    todo!()
}
/// Free the template arrays
/// Rust ownership signature.
/// Port of `src/generate.c:cleanup_template_parser:665-670`.
pub fn cleanup_template_parser(data: &mut TemplateTables) {
    todo!()
}
/// Prepare the level the player is about to enter, either by generating
/// or reloading
///
/// \param p is the current player struct, in practice the global player
/// Port of `src/generate.c:prepare_next_level:1390-1639`.
pub fn prepare_next_level(
    paths: &crate::types::state::Paths,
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Return the number of room builders available.
/// Port of `src/generate.c:get_room_builder_count:1644-1647`.
pub fn get_room_builder_count() -> i32 {
    todo!()
}
/// Convert the name of a room builder into its index.  Return -1 if the
/// name does not match any of the room builders.
/// Port of `src/generate.c:get_room_builder_index_from_name:1653-1666`.
pub fn get_room_builder_index_from_name(name: Option<&std::ffi::CStr>) -> i32 {
    todo!()
}
/// Get the name of a room builder given its index.  Return NULL if the index
/// is out of bounds (less than one or greater than or equal to
/// get_room_builder_count()).
/// Port of `src/generate.c:get_room_builder_name_from_index:1673-1677`.
pub fn get_room_builder_name_from_index<'a>(i: i32) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Convert the name of a level profile into its index in the cave_profiles
/// list.  Return -1 if the name does not match any of the profiles.
/// Port of `src/generate.c:get_level_profile_index_from_name:1683-1688`.
pub fn get_level_profile_index_from_name(
    game_data: &mut crate::types::state::GameData,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Get the name of a level profile given its index.  Return NULL if the index
/// is out of bounds (less than one or greater than or equal to
/// z_info->profile_max).
/// Port of `src/generate.c:get_level_profile_name_from_index:1695-1699`.
pub fn get_level_profile_name_from_index(
    game_data: &crate::types::state::GameData,
    i: i32,
) -> Option<&std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
