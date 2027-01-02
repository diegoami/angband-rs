//! Upstream `src/tests/player/pathfind.c` at the engine pin.

use angband::player::path::pathfind_direction_to;
use angband::types::cave::{DIR_E, DIR_N, DIR_NE, DIR_NONE, DIR_NW, DIR_S, DIR_SE, DIR_SW, DIR_W};
use angband::types::misc::Loc;

#[test]
fn dir_to() {
    let origin = Loc { x: 0, y: 0 };
    for (x, y, direction) in [
        (0, 1, DIR_S),
        (1, 0, DIR_E),
        (1, 1, DIR_SE),
        (0, -1, DIR_N),
        (-1, 0, DIR_W),
        (-1, -1, DIR_NW),
        (-1, 1, DIR_SW),
        (1, -1, DIR_NE),
        (0, 0, DIR_NONE),
        (1, 10, DIR_S),
        (8, 10, DIR_SE),
        (12, 4, DIR_E),
    ] {
        assert_eq!(pathfind_direction_to(origin, Loc { x, y }), direction);
    }
}
