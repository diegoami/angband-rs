#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Generate a new dungeon level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// This level builder ignores the minimum height and width.
/// Port of `src/gen-cave.c:classic_gen:1139-1331`.
pub fn classic_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Build a labyrinth level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:labyrinth_gen:1523-1619`.
pub fn labyrinth_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    dun: &'a crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Make sure that all the regions of the dungeon are connected.
/// \param c is the current chunk
/// \param allow_vault_disconnect will, if true, allows vaults to be included in
/// path planning which can leave regions disconnected
///
/// This function colors each connected region of the dungeon, then uses that
/// information to join them into one conected region.
/// Port of `src/gen-cave.c:ensure_connectedness:2086-2096`.
pub fn ensure_connectedness(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    allow_vault_disconnect: bool,
) {
    todo!()
}
/// Make a cavern level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:cavern_gen:2187-2248`.
pub fn cavern_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Town logic flow for generation of new town.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// We start with a fully wiped cave of normal floors. This function does NOT do
/// anything about the owners of the stores, nor the contents thereof. It only
/// handles the physical layout.  This level builder ignores the minimum height
/// and width.
/// Port of `src/gen-cave.c:town_gen:2684-2736`.
pub fn town_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a new dungeon level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
///
/// This is sample code to illustrate some of the new dungeon generation
/// methods; I think it actually produces quite nice levels.  New stuff:
///
/// - different sized levels
/// - independence from block size: the block size can be set to any number
/// from 1 (no blocks) to about 15; beyond that it struggles to generate
/// enough floor space
/// - the find_space function, called from the room builder functions, allows
/// the room to find space for itself rather than the generation algorithm
/// allocating it; this helps because the room knows better what size it is
/// - a count is now kept of grids of the various terrains, allowing dungeon
/// generation to terminate when enough floor is generated
/// - there are three new room types - huge rooms, rooms of chambers
/// and interesting rooms - as well as many new vaults
/// - there is the ability to place specific monsters and objects in vaults and
/// interesting rooms, as well as to make general monster restrictions in
/// areas or the whole dungeon
/// Port of `src/gen-cave.c:modified_gen:2892-2982`.
pub fn modified_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate an Oangband-style moria level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
///
/// Most rooms on these levels are large, ragged-edged and roughly oval-shaped.
///
/// Monsters are mostly "Moria dwellers" - orcs, ogres, trolls and giants.
///
/// Apart from the room and monster changes, generation is similar to modified
/// levels.  A good way of selecting these instead of modified (similar to
/// labyrinth levels are selected) would be
/// if ((c->depth >= 10) && (c->depth < 40) && one_in_(40))
/// Port of `src/gen-cave.c:moria_gen:3130-3223`.
pub fn moria_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a hard centre level - a greater vault surrounded by caverns
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// This level builder ignores the minimum height and width.
/// Port of `src/gen-cave.c:hard_centre_gen:3311-3544`.
pub fn hard_centre_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a lair level - a regular cave generated with the modified
/// algorithm, connected to a cavern with themed monsters
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:lair_gen:3559-3741`.
pub fn lair_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a gauntlet level - two separate caverns with an unmappable labyrinth
/// between them, and no teleport and only upstairs from the side where the
/// player starts.
///
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// This level builder ignores the minimum height and width.
/// Port of `src/gen-cave.c:gauntlet_gen:3759-3998`.
pub fn gauntlet_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate an arena level - an open single combat arena.
///
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level
/// \param min_width is the minimum expected width, in grids, for the level
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:arena_gen:4010-4046`.
pub fn arena_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
// END GENERATED SIGNATURE STUBS
