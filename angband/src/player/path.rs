#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::mon::types::Monster;
use crate::obj::types::Object;
use crate::player::types::Player;
use crate::types::cave::Chunk;
use crate::types::misc::Loc;
use crate::types::state::{CommandQueue, EventBus, GameData, GameState, Log, Messages, Rng};

/// Owned row-major movement distances from one starting square.
/// `src/player-path.c:45-58` stores the same cells with C row pointers.
pub struct PfDistances {
    buffer: Vec<i32>,
    start: Loc,
    height: i32,
    width: i32,
}

/// Direction and corridor state of the current run (`src/player-path.c:1545-1549`).
#[derive(Default)]
pub struct RunState {
    cur_dir: i32,
    old_dir: i32,
    open_area: bool,
    break_right: bool,
    break_left: bool,
}

/// The live state available to running and its movement callback.
pub struct RunContext<'a> {
    pub game_data: &'a mut GameData,
    pub game_state: &'a mut GameState,
    pub player: &'a mut Player,
    pub rng: &'a mut Rng,
    pub messages: &'a mut Messages,
    pub command_queue: &'a mut CommandQueue,
    pub event_bus: &'a mut EventBus,
}

// BEGIN GENERATED SIGNATURE STUBS

/// Compute the distances, in movement turns, from a given location to all
/// locations in the cave.
///
/// \param p is the player of interest.
/// \param start is the starting point for the distance calculations.
/// \param only_known will, if true, cause unknown grids to be treated as
/// unreachable.
/// \param forbid_traps will, if true, cause grids with known visible traps
/// to be treated as unreachable.
/// \return a pointer to the opaque distance array type.  If not NULL, that
/// pointer should be passed to release_pfdistances() when it is no longer
/// needed.  The returned result will be NULL if p->cave is NULL or start
/// is not a valid location in p->cave.
///
/// The computed distances use the player's memory of the cave.  When
/// only_known is false, grids that the player does not remember and are
/// not on the boundary of the cave are treated as if they were easily passable.
/// Rust ownership signature.
/// Port of `src/player-path.c:prepare_pfdistances:307-468`.
pub fn prepare_pfdistances(
    game_data: &GameData,
    game_state: &GameState,
    log: &mut dyn Log,
    p: &mut Player,
    start: Loc,
    only_known: bool,
    forbid_traps: bool,
) -> Option<PfDistances> {
    todo!()
}
/// Return the expected number of movement turns to reach the given grid.
///
/// \param a is a distance array previously computed for a player.
/// \param grid is the desired destination grid.
/// \return -1 if the destination grid is outside the bounds of a or is
/// unreachable.  Otherwise, return the expected number of movement turns to
/// return the destination grid.
/// Rust ownership signature.
/// Port of `src/player-path.c:pfdistances_to_turncount:479-489`.
pub fn pfdistances_to_turncount(a: &PfDistances, grid: Loc) -> Option<i32> {
    todo!()
}
/// Compute a path given a previously computed distances array and a destination.
///
/// \param a is a distance array previously computed for a player.
/// \param grid is the desired desination grid.
/// \param step_dirs will, if not NULL, be dereferenced and set to the allocated
/// memory for the steps of the path in reverse order.  Each step is an index
/// to the ddgrid array, so *step_dirs[i] will be the direction to move for
/// the ith (in reverse order) step.  The allocated memory should be released
/// with mem_free() when it is no longer needed.
/// \return the number of steps in the path.  That will be -1 if the destination
/// is unreachable.  That will be zero if the destination is the same grid as
/// player.  When the number of steps is -1 or zero and step_dirs is not NULL,
/// *step_dirs will be set to NULL.
/// Rust ownership signature.
/// Port of `src/player-path.c:pfdistances_to_path:506-590`.
pub fn pfdistances_to_path(a: &PfDistances, grid: Loc, step_dirs: Option<&mut Vec<i16>>) -> i32 {
    todo!()
}
/// Release a path distance array computed by pfdistances_prepare().
/// Rust ownership signature.
/// Port of `src/player-path.c:release_pfdistances:595-602`.
pub fn release_pfdistances(a: Option<PfDistances>) {
    todo!()
}
/// Compute the path to the nearest (to the given starting point) known grid
/// that satisfies the given predicate and is not the same as the starting
/// point.
///
/// \param p is the player of interest.
/// \param start is the starting point for the search.
/// \param pred is the predicate that the destination must satisfy.
/// \param dest_grid will, if not NULL, be dereferenced and set to the
/// destination for the path.
/// \param step_dirs will, if not NULL, be dereferenced and set to the allocated
/// memory for the steps of the path in reverse order.  Each step is an index
/// to the ddgrid array, so *step_dirs[i] will be the direction to move for
/// the ith (in reverse order) step.  The allocated memory should be released
/// with mem_free() when it is no longer needed.
/// \return the number of steps in the path.  That will be -1 if no suitable
/// destination was found.  When the number of steps is -1, *dest_grid will be
/// set to loc(-1, -1) if dest_grid is not NULL and *step_dirs will be set to
/// NULL if step_dirs is not NULL.
/// Rust ownership signature.
/// Port of `src/player-path.c:path_nearest_known:834-909`.
pub fn path_nearest_known(
    game_data: &GameData,
    game_state: &GameState,
    log: &mut dyn Log,
    p: &mut Player,
    start: Loc,
    pred: &dyn Fn(&Chunk<Object, Monster>, Loc) -> bool,
    dest_grid: Option<&mut Loc>,
    step_dirs: Option<&mut Vec<i16>>,
) -> i32 {
    todo!()
}
/// Compute the path to either the nearest (to the starting point) known
/// passable grid that is not the staring point and has an unknown neighbor or,
/// if there is not such a grid, to the nearest (to the starting point) known
/// closed door or known rubble that has an unknown neighbor and a known
/// neighbor that is passable.
///
/// \param p is the player of interest.
/// \param start is the starting point for the search.
/// \param dest_grid will, if not NULL, be dereferenced and set to the
/// destination for the path.
/// \param step_dirs will, if not NULL, be dereferenced and set to the allocated
/// memory for the steps of the path in reverse order.  Each step is an index
/// to the ddgrid array, so *step_dirs[i] will be the direction to move for
/// the ith (in reverse order) step.  The allocated memory should be released
/// with mem_free() when it is no longer needed.
/// \return the number of steps in the path.  That will be -1 if no suitable
/// destination was found.  When the number of steps is -1, *dest_grid will be
/// set to loc(-1, -1) if dest_grid is not NULL and *step_dirs will be set to
/// NULL if step_dirs is not NULL.
/// Rust ownership signature.
/// Port of `src/player-path.c:path_nearest_unknown:932-1044`.
pub fn path_nearest_unknown(
    game_data: &GameData,
    game_state: &GameState,
    log: &mut dyn Log,
    p: &mut Player,
    start: Loc,
    dest_grid: Option<&mut Loc>,
    step_dirs: Option<&mut Vec<i16>>,
) -> i32 {
    todo!()
}
/// Compute the path from one location to another using the given player's
/// knowledge of the cave.
///
/// \param p is the player of interest.
/// \param start is the starting point for the path.
/// \param dest is the destination for the path.
/// \param step_dirs will, if not NULL, be dereferenced and set to the allocated
/// memory for the steps of the path in reverse order.  Each step is an index
/// to the ddgrid array, so *step_dirs[i] will be the direction to move for
/// the ith (in reverse order) step.  The allocated memory should be released
/// with mem_free() when it is no longer needed.
/// \return the number of steps in the path.  That will be -1 if the destination
/// is unreachable.  That will be zero if the destination is the same grid as
/// player.  When the number of steps is -1 or zero and step_dirs is not NULL,
/// *step_dirs will be set to NULL.
///
/// find_path() should perform better than prepare_pfdistances(),
/// pfdistances_to_path(), and release_pfdistances().  When there are paths
/// of the same distances (in expected turncounts) between start and dest, the
/// path returned by find_path() may be different than that returned by
/// pfdistances_to_path().
/// Rust ownership signature.
/// Port of `src/player-path.c:find_path:1069-1340`.
pub fn find_path(
    game_data: &GameData,
    game_state: &GameState,
    log: &mut dyn Log,
    p: &mut Player,
    start: Loc,
    dest: Loc,
    step_dirs: Option<&mut Vec<i16>>,
) -> i32 {
    todo!()
}
/// Compute the direction (in the angband 123456789 sense) from a point to a
/// point. We decide to use diagonals if dx and dy are within a factor of two of
/// each other; otherwise we choose a cardinal direction.
/// Port of `src/player-path.c:pathfind_direction_to:1347-1377`.
pub fn pathfind_direction_to(from: crate::types::misc::Loc, to: crate::types::misc::Loc) -> i32 {
    todo!()
}
/// Take one step along the current "run" path
///
/// Called with a real direction to begin a new run, and with zero
/// to continue a run in progress.
/// Rust ownership signature.
/// Port of `src/player-path.c:run_step:1878-2068`.
pub fn run_step(
    context: &mut RunContext<'_>,
    run: &mut RunState,
    dir: i32,
    move_player: &mut dyn FnMut(&mut RunContext<'_>, i32, bool),
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
