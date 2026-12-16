#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/z-type.c:loc:23-28`.
pub fn loc(x: i32, y: i32) -> crate::types::misc::Loc {
    todo!()
}
/// Determine if two grid locations are equal
/// Port of `src/z-type.c:loc_eq:33-36`.
pub fn loc_eq(grid1: crate::types::misc::Loc, grid2: crate::types::misc::Loc) -> bool {
    todo!()
}
/// Determine if a grid location is the (0, 0) location
/// Port of `src/z-type.c:loc_is_zero:41-44`.
pub fn loc_is_zero(grid: crate::types::misc::Loc) -> bool {
    todo!()
}
/// Sum two grid locations
/// Port of `src/z-type.c:loc_sum:49-52`.
pub fn loc_sum(
    grid1: crate::types::misc::Loc,
    grid2: crate::types::misc::Loc,
) -> crate::types::misc::Loc {
    todo!()
}
/// Take the difference of two grid locations
/// Port of `src/z-type.c:loc_diff:57-60`.
pub fn loc_diff(
    grid1: crate::types::misc::Loc,
    grid2: crate::types::misc::Loc,
) -> crate::types::misc::Loc {
    todo!()
}
/// Get a random location with the given x and y centres and spread
/// Port of `src/z-type.c:rand_loc:65-68`.
pub fn rand_loc(
    rng: &mut crate::types::state::Rng,
    grid: crate::types::misc::Loc,
    x_spread: i32,
    y_spread: i32,
) -> crate::types::misc::Loc {
    todo!()
}
/// Port of `src/z-type.c:loc_offset:70-73`.
pub fn loc_offset(grid: crate::types::misc::Loc, dx: i32, dy: i32) -> crate::types::misc::Loc {
    todo!()
}
/// Utility functions to work with point_sets
/// Port of `src/z-type.c:point_set_new:78-85`.
pub fn point_set_new<'a>(initial_size: i32) -> Option<&'a mut crate::types::misc::PointSet> {
    todo!()
}
/// Port of `src/z-type.c:point_set_dispose:87-91`.
pub fn point_set_dispose(ps: Option<&mut crate::types::misc::PointSet>) {
    todo!()
}
/// Add the point to the given point set, making more space if there is
/// no more space left.
/// Port of `src/z-type.c:add_to_point_set:97-105`.
pub fn add_to_point_set(
    ps: Option<&mut crate::types::misc::PointSet>,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/z-type.c:point_set_size:107-110`.
pub fn point_set_size(ps: Option<&mut crate::types::misc::PointSet>) -> i32 {
    todo!()
}
/// Port of `src/z-type.c:point_set_contains:112-119`.
pub fn point_set_contains(
    ps: Option<&mut crate::types::misc::PointSet>,
    grid: crate::types::misc::Loc,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
