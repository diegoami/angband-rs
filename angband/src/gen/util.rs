#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::types::misc::Loc;

/// Convert a location into a row-major index for the given width.
/// Port of `src/gen-util.c:grid_to_i:115-118`.
pub fn grid_to_i(grid: Loc, w: i32) -> i32 {
    grid.y * w + grid.x
}

/// Recover a location from a row-major index for the given width.
/// Port of `src/gen-util.c:i_to_grid:126-130`.
pub fn i_to_grid(i: i32, w: i32, grid: Option<&mut Loc>) {
    if let Some(grid) = grid {
        *grid = Loc { x: i % w, y: i / w };
    }
}

#[test]
fn grid_indices_round_trip_on_rectangular_grids() {
    for (width, height) in [(7, 3), (2, 5), (1, 4)] {
        for i in 0..width * height {
            let mut grid = Loc::default();
            i_to_grid(i, width, Some(&mut grid));
            assert!((0..width).contains(&grid.x));
            assert!((0..height).contains(&grid.y));
            assert_eq!(grid_to_i(grid, width), i);
        }
    }
    assert_eq!(grid_to_i(Loc { x: 3, y: 2 }, 7), 17);
}

// BEGIN GENERATED SIGNATURE STUBS

/// Shuffle an array using Knuth's shuffle.
/// \param arr array
/// \param n number of shuffle moves
/// Port of `src/gen-util.c:shuffle:137-146`.
pub fn shuffle(rng: &mut crate::types::state::Rng, arr: &mut [i32], n: i32) {
    todo!()
}
/// Set up to locate a square in a rectangular region of a chunk.
///
/// \param top_left is the upper left corner of the rectangle to be searched.
/// \param bottom_right is the lower right corner of the rectangle to be
/// searched.
/// \return the state for the search.  When no longer needed, the returned
/// value should be passed to mem_free().
/// Port of `src/gen-util.c:cave_find_init:158-179`.
pub fn cave_find_init<'a>(
    top_left: crate::types::misc::Loc,
    bottom_right: crate::types::misc::Loc,
) -> Option<&'a mut i32> {
    todo!()
}
/// Reset a search created by cave_find_init() to start again from fresh.
///
/// \param state is the search state created by cave_find_init().
/// Port of `src/gen-util.c:cave_find_reset:187-191`.
pub fn cave_find_reset(state: &mut [i32]) {
    todo!()
}
/// Get the next grid for a search created by cave_find_init().
///
/// \param grid is dereferenced and set to the grid to check.
/// \param state is the search state created by cave_find_init().
/// \return true if grid was dereferenced and set to the next grid to be
/// searched; otherwise return false to indicate that there are no more grids
/// available.
/// Port of `src/gen-util.c:cave_find_get_grid:202-227`.
pub fn cave_find_get_grid(
    rng: &mut crate::types::state::Rng,
    grid: Option<&mut crate::types::misc::Loc>,
    state: &mut [i32],
) -> bool {
    todo!()
}
/// Locate a square in a rectangle which satisfies the given predicate.
///
/// \param c current chunk
/// \param grid found grid
/// \param top_left top left grid of rectangle
/// \param bottom_right bottom right grid of rectangle
/// \param pred square_predicate specifying what we're looking for
/// \return success
/// Port of `src/gen-util.c:cave_find_in_range:240-252`.
pub fn cave_find_in_range(
    rng: &mut crate::types::state::Rng,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: Option<&mut crate::types::misc::Loc>,
    top_left: crate::types::misc::Loc,
    bottom_right: crate::types::misc::Loc,
    pred: Option<
        &dyn Fn(
            Option<
                &mut crate::types::cave::Chunk<
                    crate::obj::types::Object,
                    crate::mon::types::Monster,
                >,
            >,
            crate::types::misc::Loc,
        ) -> bool,
    >,
) -> bool {
    todo!()
}
/// Locate a square in the dungeon which satisfies the given predicate.
/// \param c current chunk
/// \param grid found grid
/// \param pred square_predicate specifying what we're looking for
/// \return success
/// Port of `src/gen-util.c:cave_find:262-267`.
pub fn cave_find(
    rng: &mut crate::types::state::Rng,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: Option<&mut crate::types::misc::Loc>,
    pred: Option<
        &dyn Fn(
            Option<
                &mut crate::types::cave::Chunk<
                    crate::obj::types::Object,
                    crate::mon::types::Monster,
                >,
            >,
            crate::types::misc::Loc,
        ) -> bool,
    >,
) -> bool {
    todo!()
}
/// Locate an empty square for 0 <= y < ymax, 0 <= x < xmax.
/// \param c current chunk
/// \param grid found grid
/// \return success
/// Port of `src/gen-util.c:find_empty:276-279`.
pub fn find_empty(
    rng: &mut crate::types::state::Rng,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: Option<&mut crate::types::misc::Loc>,
) -> bool {
    todo!()
}
/// Locate an empty square in a given rectangle.
/// \param c current chunk
/// \param grid found grid
/// \param top_left top left grid of rectangle
/// \param bottom_right bottom right grid of rectangle
/// \return success
/// Port of `src/gen-util.c:find_empty_range:290-295`.
pub fn find_empty_range(
    rng: &mut crate::types::state::Rng,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: Option<&mut crate::types::misc::Loc>,
    top_left: crate::types::misc::Loc,
    bottom_right: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Locate a grid within +/- yd, xd of a centre.
/// \param c current chunk
/// \param grid found grid
/// \param centre starting grid
/// \param yd y-range
/// \param xd x-range
/// \return success
/// Port of `src/gen-util.c:find_nearby_grid:307-314`.
pub fn find_nearby_grid(
    rng: &mut crate::types::state::Rng,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: Option<&mut crate::types::misc::Loc>,
    centre: crate::types::misc::Loc,
    yd: i32,
    xd: i32,
) -> bool {
    todo!()
}
/// Given two points, pick a valid cardinal direction from one to the other.
/// \param offset found offset direction from grid 1 to grid2
/// \param grid1 starting grid
/// \param grid2 target grid
/// Port of `src/gen-util.c:correct_dir:323-337`.
pub fn correct_dir(
    rng: &mut crate::types::state::Rng,
    offset: Option<&mut crate::types::misc::Loc>,
    grid1: crate::types::misc::Loc,
    grid2: crate::types::misc::Loc,
) {
    todo!()
}
/// Pick a random cardinal direction.
/// \param offset direction offset
/// Port of `src/gen-util.c:rand_dir:344-349`.
pub fn rand_dir(rng: &mut crate::types::state::Rng, offset: Option<&mut crate::types::misc::Loc>) {
    todo!()
}
/// Place the player at a random starting location.
/// \param c current chunk
/// \param p the player
/// \return true on success or false on failure
/// Port of `src/gen-util.c:new_player_spot:412-442`.
pub fn new_player_spot(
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
) -> bool {
    todo!()
}
/// Place random stairs at a given location.
///
/// \param c current chunk
/// \param grid location
/// \param quest is whether or not this is a quest level.
/// \param forced_descent is whether or not going up is forbidden.
///
/// Assumes the chunk will not be used for a persistent level.
/// Port of `src/gen-util.c:place_random_stairs:466-475`.
pub fn place_random_stairs(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk_list: &mut crate::types::state::ChunkList,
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
    quest: bool,
    forced_descent: bool,
) {
    todo!()
}
/// Place a random object at a given location.
/// \param c current chunk
/// \param grid location
/// \param level generation depth
/// \param good is it a good object?
/// \param great is it a great object?
/// \param origin item origin
/// \param tval specified tval, if any
/// Port of `src/gen-util.c:place_object:488-531`.
pub fn place_object(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    level: i32,
    good: bool,
    great: bool,
    origin: u8,
    tval: i32,
) {
    todo!()
}
/// Place a random amount of gold at a given location.
/// \param c current chunk
/// \param grid location
/// \param level generation depth
/// \param origin item origin
/// Port of `src/gen-util.c:place_gold:541-558`.
pub fn place_gold(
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
    grid: crate::types::misc::Loc,
    level: i32,
    origin: u8,
) {
    todo!()
}
/// Place a secret door at a given location.
/// \param c current chunk
/// \param grid location
/// Port of `src/gen-util.c:place_secret_door:566-569`.
pub fn place_secret_door(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Place a closed (and possibly locked) door at a given location.
/// \param c current chunk
/// \param grid location
/// Port of `src/gen-util.c:place_closed_door:577-582`.
pub fn place_closed_door(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Place a random door at a given location.
/// \param c current chunk
/// \param grid location
///
/// The door generated could be closed (and possibly locked), open, or broken.
/// Port of `src/gen-util.c:place_random_door:592-602`.
pub fn place_random_door(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Place some staircases near walls.
/// \param c the current chunk
/// \param feat the stair terrain type
/// \param num number of staircases to place
/// \param minsep If greater than zero, the stairs must be more than minsep
/// grids in x or y from other staircases.  sepany controls which types of
/// staircases are considered when enforcing the separation constraint.
/// \param sepany If true, the minimum separation contraint applies to any
/// type of staircase.  Otherwise, the minimum separation contraint only applies
/// to staircases of the same type.
/// \param avoid_list If not NULL and minsep is greater than zero, also avoid
/// the locations in avoid_list which have staircases of the opposite type.
/// \param quest is whether or not this is a quest level.
/// \param forced_descent is whether or not going up is forbidden.
/// Port of `src/gen-util.c:alloc_stairs:620-732`.
pub fn alloc_stairs(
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
    feat: i32,
    num: i32,
    minsep: i32,
    sepany: bool,
    avoid_list: Option<&crate::types::cave::Connector>,
    quest: bool,
    forced_descent: bool,
) {
    todo!()
}
/// Allocates 'num' random entities in the dungeon.
/// \param c the current chunk
/// \param set where the entity is placed (corridor, room or either)
/// \param typ what is placed (rubble, trap, gold, item)
/// \param num number to place
/// \param depth generation depth
/// \param origin item origin (if appropriate)
/// \return the number of entities that were not allocated.
///
/// See alloc_object() for more information.
/// Port of `src/gen-util.c:alloc_objects:747-756`.
pub fn alloc_objects(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    set: i32,
    typ: i32,
    num: i32,
    depth: i32,
    origin: u8,
) -> i32 {
    todo!()
}
/// Allocates a single random object in the dungeon.
/// \param c the current chunk
/// \param set where the entity is placed (corridor, room or either)
/// \param typ what is placed (rubble, trap, gold, item)
/// \param depth generation depth
/// \param origin item origin (if appropriate)
///
/// 'set' controls where the object is placed (corridor, room, either).
/// 'typ' conrols the kind of object (rubble, trap, gold, item).
/// Port of `src/gen-util.c:alloc_object:770-812`.
pub fn alloc_object(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    set: i32,
    typ: i32,
    depth: i32,
    origin: u8,
) -> bool {
    todo!()
}
/// Create up to 'num' objects near the given coordinates in a vault.
/// \param c the current chunk
/// \param grid location
/// \param depth generation depth
/// \param num number of objects
/// Port of `src/gen-util.c:vault_objects:821-847`.
pub fn vault_objects(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    depth: i32,
    num: i32,
) {
    todo!()
}
/// Place 'num' traps near a location, with a given displacement.
/// \param c the current chunk
/// \param grid location to place the trap near
/// \param yd how far afield to look for a place
/// \param xd how far afield to look for a place
/// \param num number of traps to place
/// Port of `src/gen-util.c:vault_traps:880-885`.
pub fn vault_traps(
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
    grid: crate::types::misc::Loc,
    yd: i32,
    xd: i32,
    num: i32,
) {
    todo!()
}
/// Place 'num' sleeping monsters near the location.
/// \param c the current chunk
/// \param grid location to place the monsters near
/// \param depth generation depth
/// \param num number of monsters to place
/// Port of `src/gen-util.c:vault_monsters:895-919`.
pub fn vault_monsters(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    depth: i32,
    num: i32,
) {
    todo!()
}
/// Mark artifacts in a failed chunk as not created
/// Port of `src/gen-util.c:uncreate_artifacts:924-941`.
pub fn uncreate_artifacts(
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
/// Dump the given level for post-mortem analysis; handle all I/O.
/// \param basefilename Is the base name (no directory or extension) for the
/// file to use.  If NULL, "dumpedlevel" will be used.
/// \param title Is the label to use within the file.  If NULL, "Dumped Level"
/// will be used.
/// \param c Is the chunk to dump.
/// Port of `src/gen-util.c:dump_level_simple:951-967`.
pub fn dump_level_simple(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    basefilename: Option<&std::ffi::CStr>,
    title: Option<&std::ffi::CStr>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
/// Dump the given level to a file for post-mortem analysis.
/// \param fo Is the file handle to use.  Must be capable of sequential writes
/// in text format.  The level is dumped starting at the current offset in the
/// file.
/// \param title Is the title to use for the contents.
/// \param c Is the chunk to dump.
/// \param dist If not NULL, must act like a two dimensional C array with the
/// first dimension being at least c->height elements and the second being at
/// least c->width elements.  For a location (x,y) in the level, if dist[y][x]
/// is negative, the contents will be rendered differently.
///
/// The current output format is HTML since a typical browser will happily
/// display the content in a scrollable area without wrapping lines.  This
/// function is a convenience to replace a set of calls to dump_level_header(),
/// dump_level_body(), and dump_level_footer().
/// Port of `src/gen-util.c:dump_level:987-992`.
pub fn dump_level(
    game_data: &mut crate::types::state::GameData,
    fo: Option<&mut crate::base::file::AngFile>,
    title: Option<&std::ffi::CStr>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    dist: Option<&mut [&mut [i32]]>,
) {
    todo!()
}
/// Write the introductory material for the dump of one or move levels.
/// \param fo Is the file handle to use.  Must be capable of sequential writes
/// in text format.  Writes start at the current offset in the file.
/// \param title Is the title to use for the contents of the file.
///
/// The current format uses HTML.  This should be called once per dump (or
/// take other measures to overwrite a previous call).
/// Port of `src/gen-util.c:dump_level_header:1038-1048`.
pub fn dump_level_header(
    fo: Option<&mut crate::base::file::AngFile>,
    title: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Dump the given level to a file.
/// \param fo Is the file handle to use.  Must be capable of sequential writes
/// in text format.  The level is dumped starting at the current offset in the
/// file.
/// \param title Is the title to use for the level.
/// \param c Is the chunk to dump.
/// \param dist If not NULL, must act like a two dimensional C array with the
/// first dimension being at least c->height elements and the second being at
/// least c->width elements.  For a location (x,y) in the level, if dist[y][x]
/// is negative, the contents will be rendered differently.
///
/// The current output format is HTML.  You can dump more than one level to
/// the same file by calling dump_level_header() once for the file, followed
/// by calling dump_level_body() for each level of interest, then calling
/// dump_level_footer() once to finish things off before you close the file
/// with file_close().
/// Port of `src/gen-util.c:dump_level_body:1069-1130`.
pub fn dump_level_body(
    game_data: &mut crate::types::state::GameData,
    fo: Option<&mut crate::base::file::AngFile>,
    title: Option<&std::ffi::CStr>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    dist: Option<&mut [&mut [i32]]>,
) {
    todo!()
}
/// Write the concluding material for the dump of one or more levels.
/// \param fo Is the file handle to use.  Must be capable of sequential writes
/// in text format.  Writes start at the current offset in the file.
/// Port of `src/gen-util.c:dump_level_footer:1138-1141`.
pub fn dump_level_footer(fo: Option<&mut crate::base::file::AngFile>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
