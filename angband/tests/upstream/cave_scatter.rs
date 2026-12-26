//! Port of `src/tests/cave/scatter.c` at the pin.
#![allow(clippy::needless_range_loop, clippy::too_many_arguments)] // the C loops index grids by a counter, and a block's bounds are its parameters

#[path = "../common/mod.rs"]
mod common;

use angband::base::rand::rand_range;
use angband::base::rand::Rng;
use angband::base::util::Log;
use angband::cave::square::{square_isfloor, square_isstairs, square_set_feat};
use angband::cave::view::distance;
use angband::cave::{cave_free, cave_new, scatter, scatter_ext};
use angband::data::gamedata::{GameData, GameState};
use angband::data::init::{cleanup_angband, init_angband, init_file_paths};
use angband::game::event::EventBus;
use angband::game::message::Messages;
use angband::list::terrain::{FEAT_FLOOR, FEAT_GRANITE, FEAT_LESS, FEAT_PERM};
use angband::player::types::{ChunkId, Player};
use angband::types::misc::Loc;
use angband::types::state::Paths;
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::CString;
use std::path::Path;
use std::process::ExitCode;

type Cave = angband::types::cave::Chunk<angband::obj::types::Object, angband::mon::types::Monster>;

struct TestLog;
impl Log for TestLog {}

/// The suite's `struct chunk *c` and the parts the cave functions take.
struct Fixture {
    data: GameData,
    state: GameState,
    paths: Paths,
    events: EventBus,
    player: Player,
    messages: Messages,
    rng: Rng,
    c: ChunkId,
}

// src/tests/cave/scatter.c:create_empty_cave:8-30.
fn create_empty_cave(f: &mut Fixture, height: i32, width: i32) -> ChunkId {
    let c = cave_new(&f.data, &mut f.state, height, width).expect("a chunk");
    let mut grid = Loc { x: 0, y: 0 };
    for x in 0..width {
        grid.x = x;
        square_set_feat(
            &mut f.data,
            &mut f.player,
            &mut f.rng,
            &mut f.messages,
            &mut f.events,
            &mut f.state,
            c,
            grid,
            FEAT_PERM,
        );
    }
    for y in 1..height - 1 {
        grid.y = y;
        grid.x = 0;
        square_set_feat(
            &mut f.data,
            &mut f.player,
            &mut f.rng,
            &mut f.messages,
            &mut f.events,
            &mut f.state,
            c,
            grid,
            FEAT_PERM,
        );
        for x in 1..width - 1 {
            grid.x = x;
            square_set_feat(
                &mut f.data,
                &mut f.player,
                &mut f.rng,
                &mut f.messages,
                &mut f.events,
                &mut f.state,
                c,
                grid,
                FEAT_FLOOR,
            );
        }
        grid.x = width - 1;
        square_set_feat(
            &mut f.data,
            &mut f.player,
            &mut f.rng,
            &mut f.messages,
            &mut f.events,
            &mut f.state,
            c,
            grid,
            FEAT_PERM,
        );
    }
    grid.y = height - 1;
    for x in 0..width {
        grid.x = x;
        square_set_feat(
            &mut f.data,
            &mut f.player,
            &mut f.rng,
            &mut f.messages,
            &mut f.events,
            &mut f.state,
            c,
            grid,
            FEAT_PERM,
        );
    }
    c
}

// src/tests/cave/scatter.c:setup_tests:32-47.
fn setup(_: &RunOptions) -> Result<Fixture, String> {
    /* Need to initialize the terrain information. */
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repository root");
    let lib = CString::new(
        root.join("engine/angband/lib")
            .as_os_str()
            .as_encoded_bytes(),
    )
    .map_err(|error| error.to_string())?;
    let mut paths = Paths::default();
    init_file_paths(&mut paths, Some(&lib), Some(&lib), Some(&lib));
    let mut data = GameData::default();
    let mut state = GameState::default();
    let mut events = EventBus::default();
    let mut rng = Rng::default();
    init_angband(
        &paths,
        &mut data,
        &mut rng,
        &mut events,
        &mut state,
        &mut TestLog,
    )
    .map_err(|error| format!("init_angband: {error:?}"))?;
    let mut messages = Messages::default();
    angband::game::message::messages_init(&mut messages);
    let mut fixture = Fixture {
        data,
        state,
        paths,
        events,
        player: Player::default(),
        messages,
        rng,
        c: ChunkId(0),
    };
    fixture.c = create_empty_cave(&mut fixture, 7, 9);
    Ok(fixture)
}

// src/tests/cave/scatter.c:teardown_tests:49-53.
fn teardown(f: &mut Fixture) -> Result<(), String> {
    cave_free(&mut f.state, Some(&mut f.player), f.c);
    cleanup_angband(&mut f.paths, &mut f.data, &mut f.events, &mut f.state);
    Ok(())
}

const NOWHERE: Loc = Loc { x: -1, y: -1 };

fn reset(grids: &mut [Loc]) {
    grids.fill(NOWHERE);
}

fn nowhere(grid: Loc) -> bool {
    grid.x == -1 && grid.y == -1
}

fn inside(grid: Loc, xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> bool {
    grid.x >= xmin && grid.x <= xmax && grid.y >= ymin && grid.y <= ymax
}

/// The block `scatter_ext`, `eq(n, expected)`, the untouched grids, every
/// result inside the bounds and distinct, and the grid after them untouched
/// (scatter.c:125-137 and its repeats); `distinct_from` is the C's first `j`.
fn check_block(
    data: &GameData,
    rng: &mut Rng,
    cave: &Cave,
    grids: &mut [Loc],
    need_los: bool,
    expected: i32,
    ctr: Loc,
    d: i32,
    xmin: i32,
    xmax: i32,
    ymin: i32,
    ymax: i32,
    distinct_from: usize,
) -> TestResult {
    let n = scatter_ext(data, rng, cave, &mut grids[1..], 10, ctr, d, need_los, None);
    eq!(n, expected);
    require!(nowhere(grids[0]));
    for i in 1..n as usize + 1 {
        require!(inside(grids[i], xmin, xmax, ymin, ymax));
        for j in distinct_from..i {
            require!(grids[i].x != grids[j].x || grids[i].y != grids[j].y);
        }
    }
    require!(nowhere(grids[n as usize + 1]));
    ok!()
}

/// The block of `scatter` (scatter.c:156-162 and its repeats) on the caller's
/// `grids`, whose first entries the C resets first: `scatter(c, grids + 1, ...)`
/// leaves `grids[0]` and `grids[2]` alone.
fn check_single(
    data: &GameData,
    rng: &mut Rng,
    cave: &Cave,
    grids: &mut [Loc],
    need_los: bool,
    ctr: Loc,
    d: i32,
    xmin: i32,
    xmax: i32,
    ymin: i32,
    ymax: i32,
) -> TestResult {
    scatter(data, rng, cave, &mut grids[1], ctr, d, need_los);
    require!(nowhere(grids[0]));
    require!(inside(grids[1], xmin, xmax, ymin, ymax));
    require!(nowhere(grids[2]));
    ok!()
}

// src/tests/cave/scatter.c:test_scatter_0:54-113.
fn test_scatter_0(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let ctr = Loc { x: 4, y: 3 };

    /* For a point fully in bounds, should get the search origin back. */
    let mut grids = [NOWHERE; 3];
    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        9,
        ctr,
        0,
        false,
        None,
    );
    eq!(n, 1);
    require!(nowhere(grids[0]));
    require!(grids[1] == ctr);
    require!(nowhere(grids[2]));

    grids[1] = NOWHERE;
    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        9,
        ctr,
        0,
        true,
        None,
    );
    eq!(n, 1);
    require!(nowhere(grids[0]));
    require!(grids[1] == ctr);
    require!(nowhere(grids[2]));

    grids[1] = NOWHERE;
    scatter(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1],
        ctr,
        0,
        false,
    );
    require!(nowhere(grids[0]));
    require!(grids[1] == ctr);
    require!(nowhere(grids[2]));

    grids[1] = NOWHERE;
    scatter(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1],
        ctr,
        0,
        true,
    );
    require!(nowhere(grids[0]));
    require!(grids[1] == ctr);
    require!(nowhere(grids[2]));

    /* For a point not fully in bounds, should get nothing. */
    let ctr = Loc { x: 8, y: -1 };
    grids[1] = NOWHERE;
    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        9,
        ctr,
        0,
        false,
        None,
    );
    eq!(n, 0);
    require!(grids.iter().all(|&grid| nowhere(grid)));

    grids[1] = NOWHERE;
    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        9,
        ctr,
        0,
        true,
        None,
    );
    eq!(n, 0);
    require!(grids.iter().all(|&grid| nowhere(grid)));

    scatter(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1],
        ctr,
        0,
        false,
    );
    require!(grids.iter().all(|&grid| nowhere(grid)));

    scatter(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1],
        ctr,
        0,
        true,
    );
    require!(grids.iter().all(|&grid| nowhere(grid)));

    ok!()
}

// src/tests/cave/scatter.c:test_scatter_1:115-537.
fn test_scatter_1(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let (width, height) = (
        f.state.chunk(f.c).unwrap().width,
        f.state.chunk(f.c).unwrap().height,
    );
    let ctr = Loc {
        x: width / 2,
        y: height / 2,
    };

    /* Asking for 9 locations should give nine distinct locations. */
    let mut grids = [NOWHERE; 11];
    reset(&mut grids);
    check_block(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        false,
        9,
        ctr,
        1,
        ctr.x - 1,
        ctr.x + 1,
        ctr.y - 1,
        ctr.y + 1,
        1,
    )?;
    reset(&mut grids);
    check_block(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        true,
        9,
        ctr,
        1,
        ctr.x - 1,
        ctr.x + 1,
        ctr.y - 1,
        ctr.y + 1,
        1,
    )?;
    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    check_single(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        false,
        ctr,
        1,
        ctr.x - 1,
        ctr.x + 1,
        ctr.y - 1,
        ctr.y + 1,
    )?;
    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    check_single(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        true,
        ctr,
        1,
        ctr.x - 1,
        ctr.x + 1,
        ctr.y - 1,
        ctr.y + 1,
    )?;

    /*
     * Put the search origin diagonally in from the corners to test for
     * fully in bounds.
     */
    let ctr = Loc { x: 1, y: 1 };
    reset(&mut grids);
    check_block(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        false,
        4,
        ctr,
        1,
        ctr.x,
        ctr.x + 1,
        ctr.y,
        ctr.y + 1,
        0,
    )?;
    reset(&mut grids);
    check_block(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        true,
        4,
        ctr,
        1,
        ctr.x,
        ctr.x + 1,
        ctr.y,
        ctr.y + 1,
        0,
    )?;
    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    check_single(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        false,
        ctr,
        1,
        ctr.x,
        ctr.x + 1,
        ctr.y,
        ctr.y + 1,
    )?;
    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    check_single(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        true,
        ctr,
        1,
        ctr.x,
        ctr.x + 1,
        ctr.y,
        ctr.y + 1,
    )?;

    let ctr = Loc { x: width - 2, y: 1 };
    reset(&mut grids);
    check_block(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        false,
        4,
        ctr,
        1,
        ctr.x - 1,
        ctr.x,
        ctr.y,
        ctr.y + 1,
        0,
    )?;
    reset(&mut grids);
    check_block(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        true,
        4,
        ctr,
        1,
        ctr.x - 1,
        ctr.x,
        ctr.y,
        ctr.y + 1,
        0,
    )?;
    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    check_single(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        false,
        ctr,
        1,
        ctr.x - 1,
        ctr.x,
        ctr.y,
        ctr.y + 1,
    )?;
    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    check_single(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        true,
        ctr,
        1,
        ctr.x - 1,
        ctr.x,
        ctr.y,
        ctr.y + 1,
    )?;

    let ctr = Loc {
        x: 1,
        y: height - 2,
    };
    reset(&mut grids);
    check_block(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        false,
        4,
        ctr,
        1,
        ctr.x,
        ctr.x + 1,
        ctr.y - 1,
        ctr.y,
        0,
    )?;
    reset(&mut grids);
    check_block(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        true,
        4,
        ctr,
        1,
        ctr.x,
        ctr.x + 1,
        ctr.y - 1,
        ctr.y,
        0,
    )?;
    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    check_single(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        false,
        ctr,
        1,
        ctr.x,
        ctr.x + 1,
        ctr.y - 1,
        ctr.y,
    )?;
    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    check_single(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        true,
        ctr,
        1,
        ctr.x,
        ctr.x + 1,
        ctr.y - 1,
        ctr.y,
    )?;

    let ctr = Loc {
        x: width - 2,
        y: height - 2,
    };
    reset(&mut grids);
    check_block(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        false,
        4,
        ctr,
        1,
        ctr.x - 1,
        ctr.x,
        ctr.y - 1,
        ctr.y,
        0,
    )?;
    reset(&mut grids);
    check_block(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        true,
        4,
        ctr,
        1,
        ctr.x - 1,
        ctr.x,
        ctr.y - 1,
        ctr.y,
        0,
    )?;
    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    check_single(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        false,
        ctr,
        1,
        ctr.x - 1,
        ctr.x,
        ctr.y - 1,
        ctr.y,
    )?;
    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    check_single(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids,
        true,
        ctr,
        1,
        ctr.x - 1,
        ctr.x,
        ctr.y - 1,
        ctr.y,
    )?;

    /* Check the four corners. */
    let mut grids = [NOWHERE; 3];
    let corners = [
        (Loc { x: 0, y: 0 }, Loc { x: 1, y: 1 }),
        (Loc { x: width - 1, y: 0 }, Loc { x: width - 2, y: 1 }),
        (
            Loc {
                x: 0,
                y: height - 1,
            },
            Loc {
                x: 1,
                y: height - 2,
            },
        ),
        (
            Loc {
                x: width - 1,
                y: height - 1,
            },
            Loc {
                x: width - 2,
                y: height - 2,
            },
        ),
    ];
    for (ctr, expected) in corners {
        grids[1] = NOWHERE;
        grids[2] = NOWHERE;
        let n = scatter_ext(
            &f.data,
            &mut f.rng,
            f.state.chunk(f.c).unwrap(),
            &mut grids[1..],
            2,
            ctr,
            1,
            false,
            None,
        );
        eq!(n, 1);
        require!(nowhere(grids[0]));
        require!(grids[1] == expected);
        require!(nowhere(grids[2]));

        grids[1] = NOWHERE;
        grids[2] = NOWHERE;
        let n = scatter_ext(
            &f.data,
            &mut f.rng,
            f.state.chunk(f.c).unwrap(),
            &mut grids[1..],
            2,
            ctr,
            1,
            true,
            None,
        );
        eq!(n, 1);
        require!(nowhere(grids[0]));
        require!(grids[1] == expected);
        require!(nowhere(grids[2]));

        grids[1] = NOWHERE;
        grids[2] = NOWHERE;
        scatter(
            &f.data,
            &mut f.rng,
            f.state.chunk(f.c).unwrap(),
            &mut grids[1],
            ctr,
            1,
            false,
        );
        require!(nowhere(grids[0]));
        require!(grids[1] == expected);
        require!(nowhere(grids[2]));

        grids[1] = NOWHERE;
        grids[2] = NOWHERE;
        scatter(
            &f.data,
            &mut f.rng,
            f.state.chunk(f.c).unwrap(),
            &mut grids[1],
            ctr,
            1,
            true,
        );
        require!(nowhere(grids[0]));
        require!(grids[1] == expected);
        require!(nowhere(grids[2]));
    }

    /* If it's far enough outside, there should be no matches. */
    let ctr = Loc { x: -1, y: height };
    let mut grids = [NOWHERE; 11];
    reset(&mut grids);
    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        9,
        ctr,
        1,
        false,
        None,
    );
    eq!(n, 0);
    require!(grids.iter().all(|&grid| nowhere(grid)));

    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        9,
        ctr,
        1,
        true,
        None,
    );
    eq!(n, 0);
    require!(grids.iter().all(|&grid| nowhere(grid)));

    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    scatter(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1],
        ctr,
        1,
        false,
    );
    require!(grids.iter().all(|&grid| nowhere(grid)));

    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    scatter(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1],
        ctr,
        1,
        true,
    );
    require!(grids.iter().all(|&grid| nowhere(grid)));

    ok!()
}

// src/tests/cave/scatter.c:test_scatter_2:539-600.
fn test_scatter_2(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let (width, height) = (
        f.state.chunk(f.c).unwrap().width,
        f.state.chunk(f.c).unwrap().height,
    );
    let ctr = Loc {
        x: width / 2,
        y: height / 2,
    };

    /*
     * Should get 21 locations with the way distance is currently
     * approximated.
     */
    let mut grids = [NOWHERE; 27];
    reset(&mut grids);
    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        26,
        ctr,
        2,
        false,
        None,
    );
    eq!(n, 21);
    require!(nowhere(grids[0]));
    for i in 1..n as usize + 1 {
        require!(distance(ctr, grids[i]) <= 2);
        for j in 1..i {
            require!(grids[i].x != grids[j].x || grids[i].y != grids[j].y);
        }
    }
    for i in n as usize + 1..grids.len() {
        require!(nowhere(grids[i]));
    }

    reset(&mut grids);
    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        26,
        ctr,
        2,
        true,
        None,
    );
    eq!(n, 21);
    require!(nowhere(grids[0]));
    for i in 1..n as usize + 1 {
        require!(distance(ctr, grids[i]) <= 2);
        for j in 1..i {
            require!(grids[i].x != grids[j].x || grids[i].y != grids[j].y);
        }
    }
    for i in n as usize + 1..grids.len() {
        require!(nowhere(grids[i]));
    }

    let mut grids = [NOWHERE; 3];
    scatter(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1],
        ctr,
        2,
        false,
    );
    require!(nowhere(grids[0]));
    require!(distance(ctr, grids[1]) <= 2);
    require!(nowhere(grids[2]));

    grids[1] = NOWHERE;
    grids[2] = NOWHERE;
    scatter(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1],
        ctr,
        2,
        true,
    );
    require!(nowhere(grids[0]));
    require!(distance(ctr, grids[1]) <= 2);
    require!(nowhere(grids[2]));

    ok!()
}

// src/tests/cave/scatter.c:test_scatter_los:602-643.
fn test_scatter_los(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let (width, height) = (
        f.state.chunk(f.c).unwrap().width,
        f.state.chunk(f.c).unwrap().height,
    );
    let ctr = Loc {
        x: width / 2,
        y: height / 2,
    };

    for i in 1..height - 1 {
        let grid = Loc { x: ctr.x - 1, y: i };
        square_set_feat(
            &mut f.data,
            &mut f.player,
            &mut f.rng,
            &mut f.messages,
            &mut f.events,
            &mut f.state,
            f.c,
            grid,
            FEAT_GRANITE,
        );
    }

    /*
     * Should get 18 locations (the wall is in the line of sight) with
     * the way distance is currently approximated.
     */
    let mut grids = [NOWHERE; 27];
    reset(&mut grids);
    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        26,
        ctr,
        2,
        true,
        None,
    );
    eq!(n, 18);
    require!(nowhere(grids[0]));
    for i in 1..n as usize + 1 {
        require!(distance(ctr, grids[i]) <= 2 && grids[i].x >= ctr.x - 1);
        for j in 1..i {
            require!(grids[i].x != grids[j].x || grids[i].y != grids[j].y);
        }
    }
    for i in n as usize + 1..grids.len() {
        require!(nowhere(grids[i]));
    }

    let mut grids = [NOWHERE; 3];
    scatter(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1],
        ctr,
        2,
        true,
    );
    require!(nowhere(grids[0]));
    require!(distance(ctr, grids[1]) <= 2 && grids[1].x >= ctr.x - 1);
    require!(nowhere(grids[2]));

    ok!()
}

// src/tests/cave/scatter.c:test_scatter_pred:645-696.
fn test_scatter_pred(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let (width, height) = (
        f.state.chunk(f.c).unwrap().width,
        f.state.chunk(f.c).unwrap().height,
    );
    let ctr = Loc {
        x: width / 2,
        y: height / 2,
    };

    for y in ctr.y - 2..=ctr.y + 2 {
        for x in ctr.x - 2..=ctr.x + 2 {
            let grid = Loc { x, y };
            square_set_feat(
                &mut f.data,
                &mut f.player,
                &mut f.rng,
                &mut f.messages,
                &mut f.events,
                &mut f.state,
                f.c,
                grid,
                FEAT_FLOOR,
            );
        }
    }
    let mut g = Loc { x: 0, y: 0 };
    g.x = rand_range(&mut f.rng, ctr.x - 2, ctr.x + 2);
    g.y = match (g.x - ctr.x).abs() {
        0 => rand_range(&mut f.rng, ctr.y - 2, ctr.y + 2),
        1 => rand_range(&mut f.rng, ctr.y - 1, ctr.y + 1),
        _ => ctr.y,
    };
    square_set_feat(
        &mut f.data,
        &mut f.player,
        &mut f.rng,
        &mut f.messages,
        &mut f.events,
        &mut f.state,
        f.c,
        g,
        FEAT_LESS,
    );

    let mut grids = [NOWHERE; 27];
    reset(&mut grids);
    let stairs = |c: &angband::types::cave::Chunk<
        angband::obj::types::Object,
        angband::mon::types::Monster,
    >,
                  lct: Loc| { square_isstairs(&f.data, c, lct) };
    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        26,
        ctr,
        2,
        true,
        Some(&stairs),
    );
    eq!(n, 1);
    require!(nowhere(grids[0]));
    require!(g == grids[1]);
    require!(nowhere(grids[2]));

    /*
     * Should get 20 locations with the current approximation for distance.
     */
    reset(&mut grids);
    let floors = |c: &angband::types::cave::Chunk<
        angband::obj::types::Object,
        angband::mon::types::Monster,
    >,
                  lct: Loc| { square_isfloor(&f.data, c, lct) };
    let n = scatter_ext(
        &f.data,
        &mut f.rng,
        f.state.chunk(f.c).unwrap(),
        &mut grids[1..],
        26,
        ctr,
        2,
        true,
        Some(&floors),
    );
    eq!(n, 20);
    require!(nowhere(grids[0]));
    for i in 1..n as usize + 1 {
        require!(distance(ctr, grids[i]) <= 2 && !(g == grids[i]));
        for j in 1..i {
            require!(grids[i].x != grids[j].x || grids[i].y != grids[j].y);
        }
    }
    for i in n as usize + 1..grids.len() {
        require!(nowhere(grids[i]));
    }

    ok!()
}

// src/tests/cave/scatter.c:test_scatter_distribution:702-741.
fn test_scatter_distribution(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let (width, height) = (
        f.state.chunk(f.c).unwrap().width,
        f.state.chunk(f.c).unwrap().height,
    );
    let ctr = Loc {
        x: width / 2,
        y: height / 2,
    };
    let mut counts = [0i32; 9];
    let n: i32 = 9000;

    for _ in 0..n {
        let mut grid = NOWHERE;

        scatter(
            &f.data,
            &mut f.rng,
            f.state.chunk(f.c).unwrap(),
            &mut grid,
            ctr,
            1,
            false,
        );
        let dx = grid.x - ctr.x;
        let dy = grid.y - ctr.y;
        require!(dx.abs() <= 1 && dy.abs() <= 1);
        counts[(dx + 1 + 3 * (dy + 1)) as usize] += 1;
    }

    /* Locate the one that's furthest from the expected value. */
    let nexp = n / 9;
    let mut dmax = (counts[0] - nexp).abs();
    for &count in counts.iter().skip(1) {
        let d = (count - nexp).abs();

        if dmax < d {
            dmax = d;
        }
    }

    /*
     * By my calculation of the Chernoff upper bound for the cumulative
     * distribution function of the binomial distribution,
     * https://en.wikipedia.org/wiki/Binomial_distribution#Tail_bounds
     * , with n = 9000 and p = 1/9, 874 is the closest point to where the
     * upper bound crosses a probability of .0001.
     */
    require!(nexp - dmax >= 874);

    ok!()
}

fn main() -> ExitCode {
    let tests = [
        TestCase {
            name: "scatter dist=0",
            function: test_scatter_0,
        },
        TestCase {
            name: "scatter dist=1",
            function: test_scatter_1,
        },
        TestCase {
            name: "scatter dist=2",
            function: test_scatter_2,
        },
        TestCase {
            name: "scatter los",
            function: test_scatter_los,
        },
        TestCase {
            name: "scatter pred",
            function: test_scatter_pred,
        },
        TestCase {
            name: "scatter distribution",
            function: test_scatter_distribution,
        },
    ];
    suite_main("cave/scatter", setup, teardown, &tests)
}
