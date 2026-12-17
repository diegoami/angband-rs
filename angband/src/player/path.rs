#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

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
/// Port of `src/player-path.c:prepare_pfdistances:307-468`.
pub fn prepare_pfdistances<'a>(
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    start: crate::types::misc::Loc,
    only_known: bool,
    forbid_traps: bool,
) -> Option<&'a mut crate::types::state::OpaquePfdistances> {
    todo!()
}
/// Return the expected number of movement turns to reach the given grid.
///
/// \param a is a distance array previously computed for a player.
/// \param grid is the desired destination grid.
/// \return -1 if the destination grid is outside the bounds of a or is
/// unreachable.  Otherwise, return the expected number of movement turns to
/// return the destination grid.
/// Port of `src/player-path.c:pfdistances_to_turncount:479-489`.
pub fn pfdistances_to_turncount(
    a: Option<&crate::types::state::OpaquePfdistances>,
    grid: crate::types::misc::Loc,
) -> i32 {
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
/// Port of `src/player-path.c:pfdistances_to_path:506-590`.
pub fn pfdistances_to_path(
    a: Option<&crate::types::state::OpaquePfdistances>,
    grid: crate::types::misc::Loc,
    step_dirs: Option<&mut Vec<i16>>,
) -> i32 {
    todo!()
}
/// Release a path distance array computed by pfdistances_prepare().
/// Port of `src/player-path.c:release_pfdistances:595-602`.
pub fn release_pfdistances(a: Option<&mut crate::types::state::OpaquePfdistances>) {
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
/// Port of `src/player-path.c:path_nearest_known:834-909`.
pub fn path_nearest_known(
    game_data: &mut crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    start: crate::types::misc::Loc,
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
    dest_grid: Option<&mut crate::types::misc::Loc>,
    step_dirs: Option<&mut Option<&mut i16>>,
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
/// Port of `src/player-path.c:path_nearest_unknown:932-1044`.
pub fn path_nearest_unknown(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    start: crate::types::misc::Loc,
    dest_grid: Option<&mut crate::types::misc::Loc>,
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
/// Port of `src/player-path.c:find_path:1069-1340`.
pub fn find_path(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    start: crate::types::misc::Loc,
    dest: crate::types::misc::Loc,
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
/// Port of `src/player-path.c:run_step:1878-2068`.
pub fn run_step(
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
    dir: i32,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
