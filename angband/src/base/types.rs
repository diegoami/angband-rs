#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
//! Support various data types (`z-type.c`, `z-type.h`): grid locations and the
//! append-only point set.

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
/// The C passes the two `rand_spread` calls as arguments of `loc`, which the
/// oracle's compiler (GCC on x86-64) evaluates right to left (RULES 15): the y
/// draw comes first.
/// Port of `src/z-type.c:rand_loc:65-68`.
pub fn rand_loc(rng: &mut Rng, grid: Loc, x_spread: i32, y_spread: i32) -> Loc {
    let y = rng.rand_spread(grid.y, y_spread);
    let x = rng.rand_spread(grid.x, x_spread);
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
    for &point in &ps.pts[..ps.n as usize] {
        if loc_eq(point, grid) {
            return 1;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loc_arithmetic() {
        let a = loc(3, -4);
        let b = loc(-1, 9);
        assert_eq!(loc_sum(a, b), loc(2, 5));
        assert_eq!(loc_diff(a, b), loc(4, -13));
        assert_eq!(loc_offset(a, 10, 20), loc(13, 16));
        assert!(loc_eq(a, loc(3, -4)) && !loc_eq(a, b));
        assert!(loc_is_zero(loc(0, 0)) && !loc_is_zero(loc(0, 1)) && !loc_is_zero(loc(1, 0)));
    }

    #[test]
    fn rand_loc_draws_y_before_x() {
        // The oracle's compiler evaluates the two rand_spread arguments of `loc`
        // right to left, so the y spread takes the first draw (RULES 15).
        let mut rng = Rng::default();
        rng.rand_quick = false;
        crate::base::rand::rand_state_init(&mut rng, 4242);
        let mut reference = Rng::default();
        reference.rand_quick = false;
        crate::base::rand::rand_state_init(&mut reference, 4242);
        let grid = loc(50, 60);
        // the first draw pair the oracle's rand_loc makes from this seed (a C program
        // built on z-rand.c and z-type.c at the pin gives 43 62; x first would be 55 57)
        let mut fresh = Rng::default();
        fresh.rand_quick = false;
        crate::base::rand::rand_state_init(&mut fresh, 4242);
        assert_eq!(rand_loc(&mut fresh, grid, 7, 3), loc(43, 62));
        for _ in 0..200 {
            let got = rand_loc(&mut rng, grid, 7, 3);
            let y = reference.rand_spread(grid.y, 3);
            let x = reference.rand_spread(grid.x, 7);
            assert_eq!(got, loc(x, y));
            assert!((43..=57).contains(&got.x) && (57..=63).contains(&got.y));
        }
    }

    #[test]
    fn a_point_set_is_append_only_with_a_linear_search() {
        let mut ps = point_set_new(2);
        assert_eq!((ps.n, ps.allocated, ps.pts.len()), (0, 2, 2));
        add_to_point_set(&mut ps, loc(1, 1));
        assert_eq!((ps.n, ps.allocated), (1, 2));
        // the set grows as soon as it is full, doubling its allocation
        add_to_point_set(&mut ps, loc(2, 2));
        assert_eq!((ps.n, ps.allocated, ps.pts.len()), (2, 4, 4));
        add_to_point_set(&mut ps, loc(1, 1));
        // duplicates are kept: the set never deduplicates
        assert_eq!(point_set_size(&ps), 3);
        assert_eq!(point_set_contains(&ps, loc(2, 2)), 1);
        assert_eq!(point_set_contains(&ps, loc(3, 3)), 0);
        // the unused entries are zero, not points of the set
        assert_eq!(point_set_contains(&ps, loc(0, 0)), 0);
        point_set_dispose(ps);
    }

    #[test]
    #[should_panic]
    fn a_set_of_no_entries_cannot_take_a_point_as_in_the_c() {
        // the C stores before it grows, one past an allocation of zero entries
        let mut ps = point_set_new(0);
        add_to_point_set(&mut ps, loc(1, 1));
    }
}
