#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// This function takes a grid location and extracts information the
/// player is allowed to know about it, filling in the grid_data structure
/// passed in 'g'.
///
/// The information filled in is as follows:
/// - g->f_idx is filled in with the terrain's feature type, or FEAT_NONE
/// if the player doesn't know anything about the grid.  The function
/// makes use of the "mimic" field in terrain in order to allow one
/// feature to look like another (hiding secret doors, invisible traps,
/// etc).  This will return the terrain type the player "Knows" about,
/// not necessarily the real terrain.
/// - g->m_idx is set to the monster index, or 0 if there is none (or the
/// player doesn't know it).
/// - g->first_kind is set to the object_kind of the first object in a grid
/// that the player knows about, or NULL for no objects.
/// - g->muliple_objects is true if there is more than one object in the
/// grid that the player knows and cares about (to facilitate any special
/// floor stack symbol that might be used).
/// - g->in_view is true if the player can currently see the grid - this can
/// be used to indicate field-of-view, such as through the
/// OPT(player, view_bright_light) option.
/// - g->lighting is set to indicate the lighting level for the grid:
/// LIGHTING_LIT by default, LIGHTING_DARK for unlit but seen grids within the
/// detection radius of a player with the UNLIGHT ability and a light source
/// with an intensity of one or less, LIGHTING_TORCH for seen and lit grids
/// within the radius of the player's light source when the view_yellow_light
/// option is on, and LIGHTING_LOS for seen and lit grids that don't qualify
/// for LIGHTING_TORCH.
/// - g->is_player is true if the player is on the given grid.
/// - g->hallucinate is true if the player is hallucinating something "strange"
/// for this grid - this should pick a random monster to show if the m_idx
/// is non-zero, and a random object if first_kind is non-zero.
///
/// NOTES:
/// This is called pretty frequently, whenever a grid on the map display
/// needs updating, so don't overcomplicate it.
///
/// Terrain is remembered separately from objects and monsters, so can be
/// shown even when the player can't "see" it.  This leads to things like
/// doors out of the player's view still change from closed to open and so on.
///
/// TODO:
/// Hallucination is a display-level hack (mostly in ui-map.c's
/// grid_data_as_text(); some here) and we need it to be a knowledge-level
/// hack.  The idea is that objects may turn into different objects, monsters
/// into different monsters, and terrain may be objects, monsters, or stay the
/// same.
/// Port of `src/cave-map.c:map_info:82-190`.
pub fn map_info(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    grid: crate::types::misc::Loc,
    g: Option<&mut crate::types::cave::GridData>,
) {
    todo!()
}
/// Memorize interesting viewable object/features in the given grid
///
/// This function should only be called on "legal" grids.
///
/// This function will memorize the object and/or feature in the given grid,
/// if they are (1) see-able and (2) interesting.  Note that all objects are
/// interesting, all terrain features except floors (and invisible traps) are
/// interesting, and floors (and invisible traps) are interesting sometimes
/// (depending on various options involving the illumination of floor grids).
///
/// The automatic memorization of all objects and non-floor terrain features
/// as soon as they are displayed allows incredible amounts of optimization
/// in various places, especially "map_info()" and this function itself.
///
/// Note that the memorization of objects is completely separate from the
/// memorization of terrain features, preventing annoying floor memorization
/// when a detected object is picked up from a dark floor, and object
/// memorization when an object is dropped into a floor grid which is
/// memorized but out-of-sight.
///
/// This function should be called every time the "memorization" of a grid
/// (or the object in a grid) is called into question, such as when an object
/// is created in a grid, when a terrain feature "changes" from "floor" to
/// "non-floor", and when any grid becomes "see-able" for any reason.
///
/// This function is called primarily from the "update_view()" function, for
/// each grid which becomes newly "see-able".
/// Port of `src/cave-map.c:square_note_spot:222-242`.
pub fn square_note_spot(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Tell the UI that a given map location has been updated
///
/// This function should only be called on "legal" grids.
/// Port of `src/cave-map.c:square_light_spot:251-257`.
pub fn square_light_spot(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Illuminate or darken any room containing the given location.
/// Port of `src/cave-map.c:light_room:368-402`.
pub fn light_room(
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
    grid: crate::types::misc::Loc,
    light: bool,
) {
    todo!()
}
/// Light up the dungeon using "claravoyance"
///
/// This function "illuminates" every grid in the dungeon, memorizes all
/// "objects" (or notes the existence of an object "if" full is true),
/// and memorizes all grids as with magic mapping.
/// Port of `src/cave-map.c:wiz_light:413-474`.
pub fn wiz_light(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    p: Option<&mut crate::player::types::Player>,
    full: bool,
) {
    todo!()
}
/// Compeletly darken the level, and know all objects
///
/// This function darkens every grid in the dungeon, memorizes all
/// "objects" (or notes the existence of an object "if" full is true),
/// and memorizes all grids as with magic mapping.
/// Port of `src/cave-map.c:wiz_dark:484-545`.
pub fn wiz_dark(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    p: Option<&mut crate::player::types::Player>,
    full: bool,
) {
    todo!()
}
/// Light or Darken the town
/// Port of `src/cave-map.c:cave_illuminate:551-609`.
pub fn cave_illuminate(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    daytime: bool,
) {
    todo!()
}
/// Expose one grid on the surface to the sun.
///
/// Update the SQUARE_GLOW flag for one grid as cave_illuminate() would do based
/// on the new terrain in the grid.
/// Port of `src/cave-map.c:expose_to_sun:617-624`.
pub fn expose_to_sun(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    daytime: bool,
) {
    todo!()
}
/// Make map features known, except wall/lava surrounded by wall/lava
/// Port of `src/cave-map.c:cave_known:629-655`.
pub fn cave_known(
    game_data: &crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
