//! Synthetic path and reachability cases shared with the pinned C fixture.

use angband::base::bitflag::flag_on;
use angband::cave::cave_new;
use angband::list::player_timed::{TMD_COVERTRACKS, TMD_MAX};
use angband::list::terrain_flags::{TF_PASSABLE, TF_PROJECT};
use angband::player::types::{ChunkId, Player};
use angband::rules::project::{
    project_path, projectable, PROJECT_INFO, PROJECT_NONE, PROJECT_ROCK, PROJECT_SHORT,
    PROJECT_STOP, PROJECT_THRU,
};
use angband::types::cave::{Feature, TF_SIZE};
use angband::types::misc::Loc;
use angband::types::state::{GameData, GameState};

const SIDE: i32 = 16;
const FLOOR: u8 = 1;
const WALL: u8 = 2;
const PASSABLE_ONLY: u8 = 3;
const PROJECTABLE_ONLY: u8 = 4;
const SENTINEL: Loc = loc(99, 99);

const fn loc(x: i32, y: i32) -> Loc {
    Loc { x, y }
}

#[derive(Clone, Copy)]
enum Patch {
    None,
    Actual(Loc, u8),
    Remembered(Loc, u8),
    Mismatch(Loc, u8, u8),
    Occupied(Loc, i16),
    Decoy(Loc),
}

#[derive(Clone, Copy)]
struct Case {
    to: Loc,
    range: i32,
    flags: i32,
    patch: Patch,
    covertracks: bool,
}

const START: Loc = loc(6, 6);
const FIRST: Loc = loc(7, 6);
const MID: Loc = loc(8, 6);
const FINISH: Loc = loc(10, 6);
const STRAIGHT: &[Loc] = &[FIRST, MID, loc(9, 6), FINISH];
const PLAIN: Case = Case {
    to: FINISH,
    range: 12,
    flags: PROJECT_NONE,
    patch: Patch::None,
    covertracks: false,
};

fn fixture(case: Case) -> (GameData, GameState, Player, ChunkId) {
    let mut data = GameData {
        features: vec![Feature::default(); 5],
        ..GameData::default()
    };
    data.constants.max_range = u16::try_from(case.range).unwrap();
    for (tile, flag) in [
        (FLOOR, TF_PASSABLE),
        (FLOOR, TF_PROJECT),
        (PASSABLE_ONLY, TF_PASSABLE),
        (PROJECTABLE_ONLY, TF_PROJECT),
    ] {
        flag_on(&mut data.features[usize::from(tile)].flags, TF_SIZE, flag);
    }
    let mut state = GameState::default();
    let actual = cave_new(&data, &mut state, SIDE, SIDE).unwrap();
    let known = cave_new(&data, &mut state, SIDE, SIDE).unwrap();
    state.cave = Some(actual);
    for grid in state
        .chunk_mut(actual)
        .unwrap()
        .squares
        .iter_mut()
        .flatten()
    {
        grid.feat = FLOOR;
    }
    let mut p = Player {
        grid: START,
        cave: Some(known),
        timed: vec![0; TMD_MAX as usize],
        ..Player::default()
    };
    p.timed[TMD_COVERTRACKS as usize] = i16::from(case.covertracks);
    let mut feature = |id, loc: Loc, feat| {
        state.chunk_mut(id).unwrap().squares[loc.y as usize][loc.x as usize].feat = feat;
    };
    match case.patch {
        Patch::None => (),
        Patch::Actual(loc, feat) => feature(actual, loc, feat),
        Patch::Remembered(loc, feat) => feature(known, loc, feat),
        Patch::Mismatch(loc, actual_feat, known_feat) => {
            feature(actual, loc, actual_feat);
            feature(known, loc, known_feat);
        }
        Patch::Occupied(loc, occupant) => {
            state.chunk_mut(actual).unwrap().squares[loc.y as usize][loc.x as usize].mon = occupant;
        }
        Patch::Decoy(loc) => state.chunk_mut(actual).unwrap().decoy = loc,
    }
    (data, state, p, actual)
}

fn check(label: &str, case: Case, expected: &[Loc], reachable: bool) {
    let (data, state, p, actual) = fixture(case);
    let mut path = [SENTINEL; 32];
    let count = project_path(
        &data, &state, &p, actual, &mut path, case.range, START, case.to, case.flags,
    );
    let reaches = projectable(&data, &state, &p, actual, START, case.to, case.flags);
    print!("projection-path {label} {count} {}", u8::from(reaches));
    for grid in &path[..count as usize] {
        print!(" {}:{}", grid.x, grid.y);
    }
    println!();
    assert_eq!(&path[..count as usize], expected, "{label}");
    assert!(
        path[count as usize..].iter().all(|&grid| grid == SENTINEL),
        "{label}"
    );
    assert_eq!(reaches, reachable, "{label}");
}

#[test]
fn paths_follow_signed_steps_and_octagonal_range() {
    check("same-grid", Case { to: START, ..PLAIN }, &[], false);
    check("east", PLAIN, STRAIGHT, true);
    check(
        "north",
        Case {
            to: loc(6, 2),
            ..PLAIN
        },
        &[loc(6, 5), loc(6, 4), loc(6, 3), loc(6, 2)],
        true,
    );
    check(
        "diagonal-cutoff",
        Case {
            to: loc(2, 10),
            range: 2,
            ..PLAIN
        },
        &[loc(5, 7), loc(4, 8)],
        false,
    );
    check(
        "diagonal-northeast",
        Case {
            to: loc(9, 3),
            ..PLAIN
        },
        &[loc(7, 5), loc(8, 4), loc(9, 3)],
        true,
    );
    check(
        "east-slope",
        Case {
            to: loc(11, 8),
            ..PLAIN
        },
        &[loc(7, 6), loc(8, 7), loc(9, 7), loc(10, 7), loc(11, 8)],
        true,
    );
    check(
        "west-slope",
        Case {
            to: loc(1, 8),
            ..PLAIN
        },
        &[loc(5, 6), loc(4, 7), loc(3, 7), loc(2, 7), loc(1, 8)],
        true,
    );
    check(
        "south-slope",
        Case {
            to: loc(8, 11),
            ..PLAIN
        },
        &[loc(6, 7), loc(7, 8), loc(7, 9), loc(7, 10), loc(8, 11)],
        true,
    );
    check(
        "north-slope",
        Case {
            to: loc(4, 1),
            ..PLAIN
        },
        &[loc(6, 5), loc(5, 4), loc(5, 3), loc(5, 2), loc(4, 1)],
        true,
    );
    check(
        "slope-tie",
        Case {
            to: loc(9, 5),
            ..PLAIN
        },
        &[loc(7, 6), loc(8, 5), loc(9, 5)],
        true,
    );
    check(
        "sloped-cutoff",
        Case {
            to: loc(11, 8),
            range: 4,
            ..PLAIN
        },
        &[loc(7, 6), loc(8, 7), loc(9, 7), loc(10, 7)],
        false,
    );
    check(
        "through-finish",
        Case {
            to: MID,
            range: 4,
            flags: PROJECT_THRU,
            ..PLAIN
        },
        STRAIGHT,
        false,
    );
    check("zero-range", Case { range: 0, ..PLAIN }, &[FIRST], false);
}

#[test]
fn blockers_are_included_and_reachability_uses_actual_destination_passability() {
    check(
        "first-wall",
        Case {
            patch: Patch::Actual(FIRST, WALL),
            ..PLAIN
        },
        &[FIRST],
        false,
    );
    check(
        "wall-finish",
        Case {
            patch: Patch::Actual(FINISH, WALL),
            ..PLAIN
        },
        STRAIGHT,
        false,
    );
    check(
        "passable-finish",
        Case {
            patch: Patch::Actual(FINISH, PASSABLE_ONLY),
            ..PLAIN
        },
        STRAIGHT,
        true,
    );
    check(
        "impassable-finish",
        Case {
            patch: Patch::Actual(FINISH, PROJECTABLE_ONLY),
            ..PLAIN
        },
        STRAIGHT,
        false,
    );
    check(
        "through-rock",
        Case {
            flags: PROJECT_INFO | PROJECT_ROCK,
            patch: Patch::Mismatch(MID, WALL, WALL),
            ..PLAIN
        },
        STRAIGHT,
        true,
    );
    check(
        "known-wall",
        Case {
            flags: PROJECT_INFO,
            patch: Patch::Remembered(MID, WALL),
            ..PLAIN
        },
        &[FIRST, MID],
        false,
    );
    check(
        "unknown-wall",
        Case {
            flags: PROJECT_INFO,
            patch: Patch::Actual(MID, WALL),
            ..PLAIN
        },
        STRAIGHT,
        true,
    );
    check(
        "wall-believed-floor",
        Case {
            flags: PROJECT_INFO,
            patch: Patch::Mismatch(MID, WALL, FLOOR),
            ..PLAIN
        },
        STRAIGHT,
        true,
    );
    check(
        "info-wall-finish",
        Case {
            flags: PROJECT_INFO,
            patch: Patch::Mismatch(FINISH, WALL, FLOOR),
            ..PLAIN
        },
        STRAIGHT,
        false,
    );
    check(
        "stop-monster",
        Case {
            flags: PROJECT_STOP,
            patch: Patch::Occupied(MID, 1),
            ..PLAIN
        },
        &[FIRST, MID],
        false,
    );
    check(
        "stop-player",
        Case {
            flags: PROJECT_STOP,
            patch: Patch::Occupied(MID, -1),
            ..PLAIN
        },
        &[FIRST, MID],
        false,
    );
    check(
        "occupied-finish",
        Case {
            flags: PROJECT_STOP,
            patch: Patch::Occupied(FINISH, 1),
            ..PLAIN
        },
        STRAIGHT,
        true,
    );
    check(
        "stop-decoy",
        Case {
            flags: PROJECT_STOP,
            patch: Patch::Decoy(MID),
            ..PLAIN
        },
        &[FIRST, MID],
        false,
    );
    check(
        "ignore-decoy",
        Case {
            patch: Patch::Decoy(MID),
            ..PLAIN
        },
        STRAIGHT,
        true,
    );
}

#[test]
fn covertracks_shortens_reachability_range_with_the_explicit_flag() {
    check(
        "short-inactive",
        Case {
            range: 8,
            flags: PROJECT_SHORT,
            ..PLAIN
        },
        STRAIGHT,
        true,
    );
    check(
        "short-covertracks",
        Case {
            range: 8,
            flags: PROJECT_SHORT,
            covertracks: true,
            ..PLAIN
        },
        STRAIGHT,
        false,
    );
    check(
        "short-finish",
        Case {
            to: MID,
            range: 8,
            flags: PROJECT_SHORT,
            covertracks: true,
            ..PLAIN
        },
        &[FIRST, MID],
        true,
    );
    check(
        "short-zero",
        Case {
            to: FIRST,
            range: 3,
            flags: PROJECT_SHORT,
            covertracks: true,
            ..PLAIN
        },
        &[FIRST],
        true,
    );
}

#[test]
fn rust_paths_stop_at_the_buffer_and_chunk_edges() {
    let (data, state, p, actual) = fixture(PLAIN);
    let mut short = [SENTINEL; 2];
    let count = project_path(
        &data,
        &state,
        &p,
        actual,
        &mut short,
        12,
        START,
        FINISH,
        PROJECT_NONE,
    );
    assert_eq!(count, 2);
    assert_eq!(short, [FIRST, MID]);
    assert_eq!(
        project_path(
            &data,
            &state,
            &p,
            actual,
            &mut [],
            12,
            START,
            FINISH,
            PROJECT_NONE
        ),
        0
    );

    let mut path = [SENTINEL; 32];
    let from = loc(SIDE - 2, 1);
    let outside = loc(SIDE + 5, 1);
    let count = project_path(
        &data,
        &state,
        &p,
        actual,
        &mut path,
        12,
        from,
        outside,
        PROJECT_ROCK,
    );
    assert_eq!(count, 1);
    assert_eq!(path[0], loc(SIDE - 1, 1));
    assert_eq!(path[1], SENTINEL);
    assert!(!projectable(
        &data,
        &state,
        &p,
        actual,
        from,
        outside,
        PROJECT_ROCK
    ));
}
