#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Approximate distance between two points.
///
/// When either the X or Y component dwarfs the other component,
/// this function is almost perfect, and otherwise, it tends to
/// over-estimate about one grid per fifteen grids of distance.
///
/// Algorithm: hypot(dy,dx) = max(dy,dx) + min(dy,dx) / 2
/// Port of `src/cave-view.c:distance:38-46`.
pub fn distance(grid1: crate::types::misc::Loc, grid2: crate::types::misc::Loc) -> i32 {
    todo!()
}
/// A simple, fast, integer-based line-of-sight algorithm.  By Joseph Hall,
/// 4116 Brewster Drive, Raleigh NC 27606.  Email to jnh@ecemwl.ncsu.edu.
///
/// This function returns true if a "line of sight" can be traced from the
/// center of the grid (x1,y1) to the center of the grid (x2,y2), with all
/// of the grids along this path (except for the endpoints) being non-wall
/// grids.  Actually, the "chess knight move" situation is handled by some
/// special case code which allows the grid diagonally next to the player
/// to be obstructed, because this yields better gameplay semantics.  This
/// algorithm is totally reflexive, except for "knight move" situations.
///
/// Because this function uses (short) ints for all calculations, overflow
/// may occur if dx and dy exceed 90.
///
/// Once all the degenerate cases are eliminated, we determine the "slope"
/// ("m"), and we use special "fixed point" mathematics in which we use a
/// special "fractional component" for one of the two location components
/// ("qy" or "qx"), which, along with the slope itself, are "scaled" by a
/// scale factor equal to "abs(dy*dx*2)" to keep the math simple.  Then we
/// simply travel from start to finish along the longer axis, starting at
/// the border between the first and second tiles (where the y offset is
/// thus half the slope), using slope and the fractional component to see
/// when motion along the shorter axis is necessary.  Since we assume that
/// vision is not blocked by "brushing" the corner of any grid, we must do
/// some special checks to avoid testing grids which are "brushed" but not
/// actually "entered".
///
/// Angband three different "line of sight" type concepts, including this
/// function (which is used almost nowhere), the "project()" method (which
/// is used for determining the paths of projectables and spells and such),
/// and the "update_view()" concept (which is used to determine which grids
/// are "viewable" by the player, which is used for many things, such as
/// determining which grids are illuminated by the player's torch, and which
/// grids and monsters can be "seen" by the player, etc).
/// Port of `src/cave-view.c:los:85-248`.
pub fn los(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid1: crate::types::misc::Loc,
    grid2: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Update the player's current view
/// Port of `src/cave-view.c:update_view:883-926`.
pub fn update_view(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Returns true if the player's grid is dark
/// Port of `src/cave-view.c:no_light:932-935`.
pub fn no_light(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    p: Option<&crate::player::types::Player>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
