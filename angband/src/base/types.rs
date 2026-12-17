#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
//! Support various data types (`z-type.c`, `z-type.h`): grid locations and the
//! append-only point set.

use crate::base::rand::rand_div;
use crate::types::misc::{Loc, PointSet};
use crate::types::state::Rng;

/// Port of `src/z-type.c:loc:23-28`.
pub fn loc(x: i32, y: i32) -> Loc {
    Loc { x, y }
}

/// Determine if two grid locations are equal
/// Port of `src/z-type.c:loc_eq:33-36`.
pub fn loc_eq(grid1: Loc, grid2: Loc) -> bool {
    (grid1.x == grid2.x) && (grid1.y == grid2.y)
}

/// Determine if a grid location is the (0, 0) location
/// Port of `src/z-type.c:loc_is_zero:41-44`.
pub fn loc_is_zero(grid: Loc) -> bool {
    loc_eq(grid, loc(0, 0))
}

/// Sum two grid locations
///
/// The C's `int` addition is signed arithmetic with no overflow guard; the
/// engine's coordinates are small, and an overflow is a panic in a debug build.
/// Port of `src/z-type.c:loc_sum:49-52`.
pub fn loc_sum(grid1: Loc, grid2: Loc) -> Loc {
    loc(grid1.x + grid2.x, grid1.y + grid2.y)
}

/// Take the difference of two grid locations
/// Port of `src/z-type.c:loc_diff:57-60`.
pub fn loc_diff(grid1: Loc, grid2: Loc) -> Loc {
    loc(grid1.x - grid2.x, grid1.y - grid2.y)
}

/// Get a random location with the given x and y centres and spread
///
/// `rand_spread(A, D)` is `(A) + randint0(1 + (D) + (D)) - (D)` (`z-rand.h:93`).
/// The C passes the two `rand_spread` calls as arguments of `loc`, which the
/// oracle's compiler (GCC on x86-64) evaluates right to left (RULES 15): the y
/// draw comes first.
/// Port of `src/z-type.c:rand_loc:65-68`.
pub fn rand_loc(rng: &mut Rng, grid: Loc, x_spread: i32, y_spread: i32) -> Loc {
    let y = grid.y + rand_div(rng, (1 + y_spread + y_spread) as u32) as i32 - y_spread;
    let x = grid.x + rand_div(rng, (1 + x_spread + x_spread) as u32) as i32 - x_spread;
    loc(x, y)
}

/// Port of `src/z-type.c:loc_offset:70-73`.
pub fn loc_offset(grid: Loc, dx: i32, dy: i32) -> Loc {
    loc(grid.x + dx, grid.y + dy)
}

/// Utility functions to work with point_sets
///
/// `pts` is the C's zero-filled allocation of `initial_size` entries, so the
/// storage and `allocated` stay in step as in the C.
/// Port of `src/z-type.c:point_set_new:78-85`.
pub fn point_set_new(initial_size: i32) -> PointSet {
    PointSet {
        n: 0,
        allocated: initial_size,
        pts: vec![Loc::default(); initial_size as usize],
    }
}

/// The C frees the storage and the set; the Rust drops them.
/// Port of `src/z-type.c:point_set_dispose:87-91`.
pub fn point_set_dispose(ps: PointSet) {
    drop(ps);
}

/// Add the point to the given point set, making more space if there is
/// no more space left.
///
/// The C stores before it grows, so a set made with `initial_size` 0 writes one
/// past its allocation (undefined behaviour there); here that is an index panic.
/// Port of `src/z-type.c:add_to_point_set:97-105`.
pub fn add_to_point_set(ps: &mut PointSet, grid: Loc) {
    ps.pts[ps.n as usize] = grid;
    ps.n += 1;
    if ps.n >= ps.allocated {
        ps.allocated *= 2;
        ps.pts.resize(ps.allocated as usize, Loc::default());
    }
}

/// Port of `src/z-type.c:point_set_size:107-110`.
pub fn point_set_size(ps: &PointSet) -> i32 {
    ps.n
}

/// Port of `src/z-type.c:point_set_contains:112-119`.
pub fn point_set_contains(ps: &PointSet, grid: Loc) -> i32 {
    for i in 0..ps.n as usize {
        if loc_eq(ps.pts[i], grid) {
            return 1;
        }
    }
    0
}
