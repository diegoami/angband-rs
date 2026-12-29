//! \file cave.c
//! \brief chunk allocation and utility functions
//!
//! Copyright (c) 1997 Ben Harrison, James E. Wilson, Robert A. Koeneke.
//! See the repository licence and the upstream file's full notice.
//!
//! Port citation: `src/cave.c:cave_new:345-377`. T1.15 reviews the generated
//! functions here and the `square`, `view`, `map` and `trap` child declarations.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CStr;

use crate::base::types::{loc, loc_eq, loc_is_zero, loc_sum};
use crate::cave::trap::square_free_trap;
use crate::game::world::level_by_depth;
use crate::gen::chunk::chunk_find_name;
use crate::list::terrain::{FEAT_COUNT, FEAT_LESS, FEAT_MORE, FEAT_NONE};
use crate::mon::types::Monster;
use crate::obj::pile::{object_delete, object_pile_free};
use crate::obj::types::Object;
use crate::player::types::{ChunkId, Player};
use crate::types::cave::{Chunk, Connector, Heatmap, Square, SQUARE_SIZE};
use crate::types::misc::{ConnectorId, Loc, ObjectContainer, ObjectId};
use crate::types::slots;
use crate::types::state::{GameData, GameState, Rng};

const FEATURE_CODES: [&CStr; FEAT_COUNT] = {
    let mut names = [c""; FEAT_COUNT];
    let mut count = 0;
    macro_rules! feature {
        ($name:ident) => {
            names[count] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => name,
                    Err(_) => panic!("terrain identifiers must be valid C strings"),
                };
            count += 1;
        };
    }
    crate::list_terrain_entries!(feature);
    assert!(count == FEAT_COUNT);
    names
};

/// Find a terrain feature by its code name.
/// Port of `src/cave.c:lookup_feat_code:316-331`.
pub fn lookup_feat_code(code: Option<&CStr>) -> i32 {
    let Some(code) = code else {
        return -1;
    };
    FEATURE_CODES
        .iter()
        .position(|name| *name == code)
        .map_or(-1, |index| index as i32)
}

/// Return the code name of a terrain feature by its index.
/// Port of `src/cave.c:get_feat_code_name:337-340`.
pub fn get_feat_code_name<'a>(idx: i32) -> Option<&'a CStr> {
    FEATURE_CODES.get(usize::try_from(idx).ok()?).copied()
}

#[test]
fn terrain_code_lookup_uses_the_c_codes_and_order() {
    use crate::list::terrain::{FEAT_FLOOR, FEAT_STORE_ARMOR};
    assert_eq!(lookup_feat_code(Some(c"FLOOR")), FEAT_FLOOR);
    assert_eq!(lookup_feat_code(Some(c"STORE_ARMOR")), FEAT_STORE_ARMOR);
    assert_eq!(lookup_feat_code(Some(c"floor")), -1);
    assert_eq!(lookup_feat_code(Some(c"XYZZY")), -1);
    assert_eq!(lookup_feat_code(None), -1);
    assert_eq!(get_feat_code_name(FEAT_FLOOR), Some(c"FLOOR"));
    for index in 0..FEAT_COUNT as i32 {
        assert_eq!(lookup_feat_code(get_feat_code_name(index)), index);
    }
    assert_eq!(get_feat_code_name(-1), None);
    assert_eq!(get_feat_code_name(FEAT_COUNT as i32), None);
}

/// Find a terrain feature index by its printable name.
/// Port of `src/cave.c:lookup_feat:286-304`.
pub fn lookup_feat(
    features: &[crate::types::cave::Feature],
    log: &mut dyn crate::types::state::Log,
    name: Option<&std::ffi::CStr>,
) -> Result<i32, crate::base::util::Quit> {
    if let Some(index) = name.and_then(|name| {
        features
            .iter()
            .take(crate::list::terrain::FEAT_COUNT)
            .position(|feature| feature.name.as_deref() == Some(name))
    }) {
        return Ok(index as i32);
    }
    let mut buffer = crate::base::form::FormatBuffer::default();
    let name = name.map_or(crate::types::state::VariadicArg::Pointer(0), |name| {
        crate::types::state::VariadicArg::Text(name.to_owned())
    });
    let message = crate::base::form::format(
        &mut buffer,
        Some(c"Failed to find terrain feature %s"),
        &[name],
    );
    Err(crate::base::util::quit(log, Some(message)))
}

// Initial object slot table size, including slot zero (src/obj-pile.h:22).
const OBJECT_LIST_SIZE: u16 = 128;
/// Number of slots added when a cave object list fills (`src/obj-pile.h:23`).
const OBJECT_LIST_INCR: u16 = 128;

fn allocate_slots<T>(length: usize, initial: impl FnMut() -> T) -> Option<Vec<T>> {
    let mut slots = Vec::new();
    slots.try_reserve_exact(length).ok()?;
    slots.resize_with(length, initial);
    Some(slots)
}

fn allocate_rows<T>(
    height: usize,
    width: usize,
    mut initial: impl FnMut() -> T,
) -> Option<Vec<Vec<T>>> {
    let mut rows = Vec::new();
    rows.try_reserve_exact(height).ok()?;
    for _ in 0..height {
        rows.push(allocate_slots(width, &mut initial)?);
    }
    Some(rows)
}

/// Allocate a new chunk of the world in an empty slot of the game's chunks
/// and return the id of that slot.
///
/// Every monster slot exists and is dead (`race == NULL`), as the C's zeroed
/// array (`cave.c:368`). Invalid dimensions or an allocation failure return
/// None, and nothing is published.
/// Port of `src/cave.c:cave_new:345-377`.
pub fn cave_new(
    game_data: &GameData,
    game_state: &mut GameState,
    height: i32,
    width: i32,
) -> Option<ChunkId> {
    let rows = usize::try_from(height).ok()?;
    let columns = usize::try_from(width).ok()?;
    let cell_bytes = rows
        .checked_mul(columns)?
        .checked_mul(std::mem::size_of::<Square>())?;
    if cell_bytes > isize::MAX as usize {
        return None;
    }

    let monster_slots = usize::from(game_data.constants.level_monster_max);
    let chunk = Chunk {
        name: None,
        turn: game_state.turn,
        depth: 0,
        feeling: 0,
        obj_rating: 0,
        mon_rating: 0,
        good_item: false,
        height,
        width,
        feeling_squares: 0,
        feat_count: allocate_slots(FEAT_COUNT + 1, || 0)?,
        squares: allocate_rows(rows, columns, || Square {
            feat: 0,
            info: [0; SQUARE_SIZE],
            light: 0,
            mon: 0,
            obj: None,
            trap: None,
        })?,
        noise: Heatmap {
            grids: allocate_rows(rows, columns, || 0)?,
        },
        scent: Heatmap {
            grids: allocate_rows(rows, columns, || 0)?,
        },
        decoy: Loc::default(),
        objects: allocate_slots(usize::from(OBJECT_LIST_SIZE), || None)?,
        obj_max: OBJECT_LIST_SIZE - 1,
        monsters: allocate_slots(monster_slots, || Some(Monster::default()))?,
        mon_max: 1,
        mon_cnt: 0,
        mon_current: -1,
        num_repro: 0,
        monster_groups: allocate_slots(monster_slots, || None)?,
        join: None,
    };
    slots::try_insert(&mut game_state.chunks, chunk)
        .ok()
        .map(ChunkId)
}

/// Return the upper bound of the chunk's used monster slots.
/// Port of `src/cave.c:cave_monster_max:627-629`.
pub fn cave_monster_max(c: &Chunk<Object, Monster>) -> i32 {
    i32::from(c.mon_max)
}

/// Return the number of monsters present in the chunk.
/// Port of `src/cave.c:cave_monster_count:634-636`.
pub fn cave_monster_count(c: &Chunk<Object, Monster>) -> i32 {
    i32::from(c.mon_cnt)
}

/// Return the stored decoy coordinate.
/// Port of `src/cave.c:cave_find_decoy:720-723`.
pub fn cave_find_decoy(c: &Chunk<Object, Monster>) -> Loc {
    c.decoy
}

#[test]
fn cave_allocation_creates_independent_rectangular_storage() {
    use crate::mon::types::MonsterGroup;
    use crate::types::misc::MonsterId;

    let mut data = GameData::default();
    data.constants.level_monster_max = 4;
    let mut state = GameState {
        turn: 77,
        ..GameState::default()
    };

    let first = cave_new(&data, &mut state, 2, 3).unwrap();
    let first = state.chunk_mut(first).unwrap();
    assert_eq!((first.height, first.width), (2, 3));
    assert_eq!(first.turn, 77);
    assert_eq!(first.squares.len(), 2);
    for row in &first.squares {
        assert_eq!(row.len(), 3);
        assert!(row.iter().all(|square| {
            square.feat == 0
                && square.info == [0; SQUARE_SIZE]
                && square.light == 0
                && square.mon == 0
                && square.obj.is_none()
                && square.trap.is_none()
        }));
    }
    assert_eq!(first.feat_count, vec![0; FEAT_COUNT + 1]);
    assert_eq!(first.noise.grids, vec![vec![0; 3]; 2]);
    assert_eq!(first.scent.grids, first.noise.grids);
    assert_eq!(first.objects.len(), usize::from(first.obj_max) + 1);
    assert!(first.objects.iter().all(Option::is_none));
    // Every monster slot exists and is dead, as the C's zeroed array.
    assert_eq!(first.monsters.len(), 4);
    assert!(first
        .monsters
        .iter()
        .all(|slot| slot.as_ref().is_some_and(|monster| monster.race.is_none())));
    assert_eq!(first.monster_groups, vec![None; 4]);
    first.monster_groups[1] = Some(MonsterGroup {
        index: 1,
        leader: 3,
        member_list: vec![MonsterId(3)],
    });
    let adjacent_group = MonsterGroup {
        index: 2,
        leader: 1,
        member_list: vec![MonsterId(2), MonsterId(1)],
    };
    first.monster_groups[2] = Some(adjacent_group.clone());
    assert_eq!(first.monster_groups[1].take().unwrap().index, 1);
    assert_eq!(first.mon_current, -1);
    assert_eq!(cave_monster_max(first), 1);
    assert_eq!(cave_monster_count(first), 0);
    first.squares[0][1].light = 7;
    first.noise.grids[0][1] = 3;
    first.decoy = Loc { x: 1, y: 1 };

    let second = cave_new(&data, &mut state, 3, 2).unwrap();
    let second = state.chunk_mut(second).unwrap();
    assert_eq!(second.squares.len(), 3);
    assert!(second.squares.iter().all(|row| row.len() == 2));
    assert_eq!(second.squares[0][1].light, 0);
    assert_eq!(second.noise.grids[0][1], 0);
    assert_eq!(second.scent.grids[0][1], 0);
    assert_eq!(second.monster_groups, vec![None; 4]);
    assert_eq!(cave_find_decoy(second), Loc::default());
    let first = state.chunk_mut(ChunkId(0)).unwrap();
    assert_eq!(first.squares[0][1].light, 7);
    assert_eq!(first.noise.grids[0][1], 3);
    assert_eq!(first.scent.grids[0][1], 0);
    assert_eq!(
        first.monster_groups,
        vec![None, None, Some(adjacent_group), None]
    );
    assert_eq!(cave_find_decoy(first), Loc { x: 1, y: 1 });
}

#[test]
fn cave_allocation_rejects_invalid_dimensions_without_publishing_a_chunk() {
    let data = GameData::default();
    let mut state = GameState::default();
    cave_new(&data, &mut state, 1, 1).unwrap();

    assert!(cave_new(&data, &mut state, -1, 1).is_none());
    assert!(cave_new(&data, &mut state, 1, -1).is_none());
    assert!(cave_new(&data, &mut state, i32::MAX, i32::MAX).is_none());
    assert_eq!(state.chunks.len(), 1);
    assert_eq!(state.chunks[0].as_ref().unwrap().squares[0].len(), 1);
}

#[test]
fn a_freed_slot_is_reused_and_no_other_chunk_id_moves() {
    let data = GameData::default();
    let mut state = GameState::default();
    let first = cave_new(&data, &mut state, 1, 1).unwrap();
    let second = cave_new(&data, &mut state, 1, 1).unwrap();
    assert_eq!((first, second), (ChunkId(0), ChunkId(1)));

    state.chunks[first.0] = None;
    assert!(state.chunk(first).is_none());
    assert!(state.chunk(second).is_some());
    assert_eq!(cave_new(&data, &mut state, 1, 1), Some(ChunkId(0)));
    assert_eq!(state.chunks.len(), 2);
}

#[test]
fn chunk_objects_are_borrowed_by_slot() {
    let data = GameData::default();
    let mut state = GameState::default();
    let id = cave_new(&data, &mut state, 1, 1).unwrap();
    let chunk = state.chunk_mut(id).unwrap();

    chunk.objects[2] = Some(Object::default());
    assert_eq!(chunk.object(ObjectId(2)).map(|object| object.oidx), Some(0));
    assert!(chunk.object(ObjectId(1)).is_none());
    assert!(chunk.object(ObjectId(u16::MAX)).is_none());
}

/// Global array for looping through the "keypad directions" (`cave.c:43-44`).
pub const DDD: [i16; 9] = [2, 8, 6, 4, 3, 1, 9, 7, 5];

/// Global arrays for converting "keypad direction" into "offsets"
/// (`cave.c:49-53`).
pub const DDX: [i16; 10] = [0, -1, 0, 1, -1, 0, 1, -1, 0, 1];
pub const DDY: [i16; 10] = [0, 1, 1, 1, 0, 0, 0, -1, -1, -1];
pub const DDGRID: [Loc; 10] = [
    Loc { x: 0, y: 0 },
    Loc { x: -1, y: 1 },
    Loc { x: 0, y: 1 },
    Loc { x: 1, y: 1 },
    Loc { x: -1, y: 0 },
    Loc { x: 0, y: 0 },
    Loc { x: 1, y: 0 },
    Loc { x: -1, y: -1 },
    Loc { x: 0, y: -1 },
    Loc { x: 1, y: -1 },
];

/// Global arrays for optimizing "ddx[ddd[i]]", "ddy[ddd[i]]" and
/// "loc(ddx[ddd[i]], ddy[ddd[i]])": each entry is the direction of the same
/// index in `DDD` (`cave.c:60-74`).
pub const DDX_DDD: [i16; 9] = [0, 0, 1, -1, 1, -1, 1, -1, 0];
pub const DDY_DDD: [i16; 9] = [1, -1, 0, 0, 1, 1, -1, -1, 0];
pub const DDGRID_DDD: [Loc; 9] = [
    Loc { x: 0, y: 1 },
    Loc { x: 0, y: -1 },
    Loc { x: 1, y: 0 },
    Loc { x: -1, y: 0 },
    Loc { x: 1, y: 1 },
    Loc { x: -1, y: 1 },
    Loc { x: 1, y: -1 },
    Loc { x: -1, y: -1 },
    Loc { x: 0, y: 0 },
];

/// Can mult these by 45 deg or 1.5 o'clock e.g. [6] -> 270 deg or 9 o'clock
/// (`cave.c:76-81`).
pub const CLOCKWISE_DDD: [i16; 9] = [8, 9, 6, 3, 2, 1, 4, 7, 5];
pub const CLOCKWISE_GRID: [Loc; 9] = [
    Loc { x: 0, y: -1 },
    Loc { x: 1, y: -1 },
    Loc { x: 1, y: 0 },
    Loc { x: 1, y: 1 },
    Loc { x: 0, y: 1 },
    Loc { x: -1, y: 1 },
    Loc { x: -1, y: 0 },
    Loc { x: -1, y: -1 },
    Loc { x: 0, y: 0 },
];

/// Precomputed calls to `cave-view.c:distance`: the pair of arrays
/// `dist_offsets_y[n]` and `dist_offsets_x[n]` holds the offsets of all the
/// locations with a distance of n from a central point, an offset of (0,0)
/// ending each (`cave.c:83-209`).
pub const DIST_OFFSETS_Y: [&[i32]; 10] = [
    &[0],
    &[-1, -1, -1, 0, 0, 1, 1, 1, 0],
    &[-1, -1, -2, -2, -2, 0, 0, 1, 1, 2, 2, 2, 0],
    &[-1, -1, -2, -2, -3, -3, -3, 0, 0, 1, 1, 2, 2, 3, 3, 3, 0],
    &[
        -1, -1, -2, -2, -3, -3, -3, -3, -4, -4, -4, 0, 0, 1, 1, 2, 2, 3, 3, 3, 3, 4, 4, 4, 0,
    ],
    &[
        -1, -1, -2, -2, -3, -3, -4, -4, -4, -4, -5, -5, -5, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 4, 4, 5,
        5, 5, 0,
    ],
    &[
        -1, -1, -2, -2, -3, -3, -4, -4, -5, -5, -5, -5, -6, -6, -6, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4,
        5, 5, 5, 5, 6, 6, 6, 0,
    ],
    &[
        -1, -1, -2, -2, -3, -3, -4, -4, -5, -5, -5, -5, -6, -6, -6, -6, -7, -7, -7, 0, 0, 1, 1, 2,
        2, 3, 3, 4, 4, 5, 5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 0,
    ],
    &[
        -1, -1, -2, -2, -3, -3, -4, -4, -5, -5, -6, -6, -6, -6, -7, -7, -7, -7, -8, -8, -8, 0, 0,
        1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 6, 6, 7, 7, 7, 7, 8, 8, 8, 0,
    ],
    &[
        -1, -1, -2, -2, -3, -3, -4, -4, -5, -5, -6, -6, -7, -7, -7, -7, -8, -8, -8, -8, -9, -9, -9,
        0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 7, 7, 8, 8, 8, 8, 9, 9, 9, 0,
    ],
];
pub const DIST_OFFSETS_X: [&[i32]; 10] = [
    &[0],
    &[-1, 0, 1, -1, 1, -1, 0, 1, 0],
    &[-2, 2, -1, 0, 1, -2, 2, -2, 2, -1, 0, 1, 0],
    &[-3, 3, -2, 2, -1, 0, 1, -3, 3, -3, 3, -2, 2, -1, 0, 1, 0],
    &[
        -4, 4, -3, 3, -2, -3, 2, 3, -1, 0, 1, -4, 4, -4, 4, -3, 3, -2, -3, 2, 3, -1, 0, 1, 0,
    ],
    &[
        -5, 5, -4, 4, -4, 4, -2, -3, 2, 3, -1, 0, 1, -5, 5, -5, 5, -4, 4, -4, 4, -2, -3, 2, 3, -1,
        0, 1, 0,
    ],
    &[
        -6, 6, -5, 5, -5, 5, -4, 4, -2, -3, 2, 3, -1, 0, 1, -6, 6, -6, 6, -5, 5, -5, 5, -4, 4, -2,
        -3, 2, 3, -1, 0, 1, 0,
    ],
    &[
        -7, 7, -6, 6, -6, 6, -5, 5, -4, -5, 4, 5, -2, -3, 2, 3, -1, 0, 1, -7, 7, -7, 7, -6, 6, -6,
        6, -5, 5, -4, -5, 4, 5, -2, -3, 2, 3, -1, 0, 1, 0,
    ],
    &[
        -8, 8, -7, 7, -7, 7, -6, 6, -6, 6, -4, -5, 4, 5, -2, -3, 2, 3, -1, 0, 1, -8, 8, -8, 8, -7,
        7, -7, 7, -6, 6, -6, 6, -4, -5, 4, 5, -2, -3, 2, 3, -1, 0, 1, 0,
    ],
    &[
        -9, 9, -8, 8, -8, 8, -7, 7, -7, 7, -6, 6, -4, -5, 4, 5, -2, -3, 2, 3, -1, 0, 1, -9, 9, -9,
        9, -8, 8, -8, 8, -7, 7, -7, 7, -6, 6, -4, -5, 4, 5, -2, -3, 2, 3, -1, 0, 1, 0,
    ],
];

/// Given a central direction at position [dir #][0], a series of directions
/// radiating out on both sides from the central direction all the way back to
/// its rear; the first ten rows bias right, the last ten left (`cave.c:212-244`).
pub const SIDE_DIRS: [[u8; 8]; 20] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [1, 4, 2, 7, 3, 8, 6, 9],
    [2, 1, 3, 4, 6, 7, 9, 8],
    [3, 2, 6, 1, 9, 4, 8, 7],
    [4, 7, 1, 8, 2, 9, 3, 6],
    [5, 5, 5, 5, 5, 5, 5, 5],
    [6, 3, 9, 2, 8, 1, 7, 4],
    [7, 8, 4, 9, 1, 6, 2, 3],
    [8, 9, 7, 6, 4, 3, 1, 2],
    [9, 6, 8, 3, 7, 2, 4, 1],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [1, 2, 4, 3, 7, 6, 8, 9],
    [2, 3, 1, 6, 4, 9, 7, 8],
    [3, 6, 2, 9, 1, 8, 4, 7],
    [4, 1, 7, 2, 8, 3, 9, 6],
    [5, 5, 5, 5, 5, 5, 5, 5],
    [6, 9, 3, 8, 2, 7, 1, 4],
    [7, 4, 8, 1, 9, 2, 6, 3],
    [8, 7, 9, 4, 6, 1, 3, 2],
    [9, 8, 6, 7, 3, 4, 2, 1],
];

/// Given a "start" and "finish" location, extract a "direction",
/// which will move one step from the "start" towards the "finish".
///
/// Note that we use "diagonal" motion whenever possible.
///
/// We return DIR_NONE if no motion is needed.
/// Port of `src/cave.c:motion_dir:254-273`.
pub fn motion_dir(start: Loc, finish: Loc) -> i32 {
    use crate::types::cave::{
        DIR_E, DIR_N, DIR_NE, DIR_NONE, DIR_NW, DIR_S, DIR_SE, DIR_SW, DIR_W,
    };

    /* No movement required */
    if loc_eq(start, finish) {
        return DIR_NONE;
    }

    /* South or North */
    if start.x == finish.x {
        return if start.y < finish.y { DIR_S } else { DIR_N };
    }

    /* East or West */
    if start.y == finish.y {
        return if start.x < finish.x { DIR_E } else { DIR_W };
    }

    /* South-east or South-west */
    if start.y < finish.y {
        return if start.x < finish.x { DIR_SE } else { DIR_SW };
    }

    /* North-east or North-west */
    if start.y > finish.y {
        return if start.x < finish.x { DIR_NE } else { DIR_NW };
    }

    /* Paranoia */
    DIR_NONE
}

/// Given a grid and a direction, extract the adjacent grid in that direction
/// Port of `src/cave.c:next_grid:278-281`.
pub fn next_grid(grid: Loc, dir: i32) -> Loc {
    let step = DDGRID[dir as usize];
    Loc {
        x: grid.x + step.x,
        y: grid.y + step.y,
    }
}

/// Randomly select a staircase terrain appropriate for the given conditions.
///
/// \param depth is the depth index of the level where the staircase would be
/// placed.
/// \param persist indicates whether persistent levels are used.
/// \param quest indicates whetether the level in question has a quest.
/// \param forced_descent indicates whether going up is forbidden.
/// \param grid holds the coordinates of the location where the staircase would
/// be placed.
/// \return the feature index selected or FEAT_NONE if it is not possible
/// to select a staircase for depth, p, and grid.
///
/// The random selection uses a uniform distribution over the types of
/// staircases that satisfy the constraints.
/// Port of `src/cave.c:random_staircase_terrain:741-845`.
pub fn random_staircase_terrain(
    game_data: &crate::types::state::GameData,
    chunk_list: &mut crate::types::state::ChunkList,
    rng: &mut crate::types::state::Rng,
    game_state: &crate::types::state::GameState,
    depth: i32,
    persist: bool,
    quest: bool,
    forced_descent: bool,
    grid: crate::types::misc::Loc,
) -> i32 {
    let blocked_by_saved_level = |direction, opposing_feature| {
        if level_by_depth(game_data, depth + direction).is_some() {
            return true;
        }
        let mut next = level_by_depth(game_data, depth + 2 * direction)
            .and_then(|level| chunk_find_name(chunk_list, game_state, Some(&level.name)))
            .and_then(|chunk| game_state.chunk(chunk))
            .and_then(|chunk| chunk.join);
        while let Some(connector) =
            next.and_then(|id| slots::get(&game_state.connectors, id.0 as usize))
        {
            if i32::from(connector.feat) == opposing_feature && loc_eq(connector.grid, grid) {
                return true;
            }
            next = connector.next;
        }
        false
    };
    let up = depth > 0 && !forced_descent && (!persist || !blocked_by_saved_level(-1, FEAT_MORE));
    let down = depth < i32::from(game_data.constants.max_depth) - 1
        && !quest
        && (!persist || !blocked_by_saved_level(1, FEAT_LESS));
    let choices = [up.then_some(FEAT_LESS), down.then_some(FEAT_MORE)];
    let count = i32::from(up) + i32::from(down);
    if count == 0 {
        return FEAT_NONE;
    }
    choices
        .into_iter()
        .flatten()
        .nth(rng.randint0(count) as usize)
        .expect("the random index selects one of the allowed staircases")
}

/// Release a linked list of cave connections without moving other arena entries.
/// Port of `src/cave.c:cave_connectors_free:382-391`.
pub fn cave_connectors_free(connectors: &mut [Option<Connector>], join: Option<ConnectorId>) {
    let mut next = join;
    while let Some(id) = next {
        next = connectors
            .get_mut(id.0 as usize)
            .and_then(Option::take)
            .and_then(|current| current.next);
    }
}

/// Release connectors, orphaned objects, traps and floor piles before dropping the chunk.
/// Port of `src/cave.c:cave_free:396-432`.
pub fn cave_free(game_state: &mut GameState, player: Option<&mut Player>, c: ChunkId) {
    let Some(mut chunk) = game_state.chunks.get_mut(c.0).and_then(Option::take) else {
        return;
    };
    cave_connectors_free(&mut game_state.connectors, chunk.join);
    let is_current = game_state.cave == Some(c);
    let remembered = player.as_ref().and_then(|player| player.cave);
    let is_remembered = remembered == Some(c);
    let mut known = remembered
        .filter(|&known| is_current && known != c)
        .and_then(|known| game_state.chunk_mut(known))
        .map(|known| known.objects.as_mut_slice());
    let container = if is_remembered {
        ObjectContainer::KnownChunk
    } else {
        ObjectContainer::Chunk
    };
    // These container tags name the current level's lists.
    let mut untracked = None;
    let tracked = player
        .filter(|_| is_current || is_remembered)
        .map_or(&mut untracked, |player| &mut player.upkeep.object);

    for id in (1..chunk.obj_max).map(ObjectId) {
        if chunk.object(id).is_some_and(|obj| loc_is_zero(obj.grid)) {
            object_delete(
                container,
                tracked,
                &mut chunk.objects,
                known.as_deref_mut(),
                &mut Some(id),
            );
        }
    }
    for y in 0..chunk.squares.len() {
        for x in 0..chunk.squares[y].len() {
            square_free_trap(&mut chunk, loc(x as i32, y as i32));
            if let Some(head) = chunk.squares[y][x].obj {
                object_pile_free(
                    container,
                    tracked,
                    &mut chunk.objects,
                    known.as_deref_mut(),
                    Some(head),
                );
            }
        }
    }
}

/// Borrow the objects in a pile in link order, reporting a missing slot by ID.
fn object_chain(
    chunk: &Chunk<Object, Monster>,
    head: Option<ObjectId>,
) -> impl Iterator<Item = Result<&Object, ObjectId>> + '_ {
    slots::follow_links(head, move |id| chunk.object(id), |object| object.next)
}

/// Borrow a chunk's object list and the player's corresponding list on the current level.
fn object_list_chunks<'a>(
    game_state: &'a mut GameState,
    player: &Player,
    c: ChunkId,
) -> Option<(
    &'a mut Chunk<Object, Monster>,
    Option<&'a mut Chunk<Object, Monster>>,
)> {
    if game_state.cave == Some(c) {
        if let Some(known) = player.cave {
            let [actual, known] = game_state.chunk_pair_mut(c, known)?;
            return Some((actual, Some(known)));
        }
    }
    Some((game_state.chunk_mut(c)?, None))
}

/// Move an object into the first unoccupied, unreserved slot of a chunk.
/// The caller keeps ownership if the lists cannot accommodate it.
/// Port of `src/cave.c:list_object:439-480`.
pub fn list_object(
    game_state: &mut GameState,
    player: &Player,
    c: ChunkId,
    obj: &mut Option<Object>,
) -> Option<ObjectId> {
    obj.as_ref()?;
    let id = reserve_object_slot(game_state, player, c, None)?;
    let mut obj = obj.take().unwrap();
    obj.oidx = id.0;
    game_state.chunk_mut(c).expect("the reserved chunk").objects[usize::from(id.0)] = Some(obj);
    Some(id)
}

/// Find space for a new listed object, growing both arenas if necessary.
/// A caller replacing an object must remove it before writing to the chosen slot.
pub(crate) fn reserve_object_slot(
    game_state: &mut GameState,
    player: &Player,
    c: ChunkId,
    replacing: Option<ObjectId>,
) -> Option<ObjectId> {
    let (actual, known) = object_list_chunks(game_state, player, c)?;
    let end = usize::from(actual.obj_max);
    let vacancy = actual
        .objects
        .get(1..end)?
        .iter()
        .enumerate()
        .find_map(|(offset, slot)| {
            let index = offset + 1;
            ((slot.is_none() || replacing == Some(ObjectId(index as u16)))
                && known
                    .as_ref()
                    .is_none_or(|known| slots::get(&known.objects, index).is_none()))
            .then_some(index)
        });

    let index = if let Some(index) = vacancy {
        index
    } else {
        if actual.objects.get(end)?.is_some()
            || known
                .as_ref()
                .is_some_and(|known| slots::get(&known.objects, end).is_some())
        {
            return None;
        }
        let new_max = actual.obj_max.checked_add(OBJECT_LIST_INCR)?;
        let new_len = usize::from(new_max) + 1;
        actual
            .objects
            .try_reserve_exact(new_len.checked_sub(actual.objects.len())?)
            .ok()?;
        if let Some(known) = known {
            known
                .objects
                .try_reserve_exact(new_len.checked_sub(known.objects.len())?)
                .ok()?;
            known.objects.resize_with(new_len, || None);
            known.obj_max = new_max;
        }
        actual.objects.resize_with(new_len, || None);
        actual.obj_max = new_max;
        end
    };

    Some(ObjectId(index as u16))
}

/// Remove and return an indexed object unless its known counterpart is still listed.
/// Port of `src/cave.c:delist_object:486-496`.
pub fn delist_object(
    game_state: &mut GameState,
    player: &Player,
    c: ChunkId,
    obj: ObjectId,
) -> Option<Object> {
    let (actual, known) = object_list_chunks(game_state, player, c)?;
    let index = usize::from(obj.0);
    if obj.0 == 0 || known.is_some_and(|known| slots::get(&known.objects, index).is_some()) {
        return None;
    }
    let entry = actual.objects.get_mut(index)?;
    if entry.as_ref()?.oidx != obj.0 {
        return None;
    }
    let mut obj = entry.take().unwrap();
    obj.oidx = 0;
    Some(obj)
}

/// Whether `obj` is in the pile that starts at `top`.
pub(crate) fn pile_holds(
    chunk: &Chunk<Object, Monster>,
    top: Option<ObjectId>,
    obj: ObjectId,
) -> bool {
    crate::obj::pile::pile_contains(&chunk.objects, top, Some(obj))
}

/// Check consistency of an object list or a pair of object lists
///
/// If one list, check the listed objects relate to locations of
/// objects correctly
///
/// The C's checks are `assert`s, which the oracle's Release build compiles
/// out: they are `debug_assert!`s here and run in a debug build only.
/// Port of `src/cave.c:object_lists_check_integrity:504-538`.
pub fn object_lists_check_integrity(
    game_state: &GameState,
    player: &Player,
    c: ChunkId,
    c_k: Option<ChunkId>,
) {
    let chunk = game_state
        .chunk(c)
        .expect("object_lists_check_integrity requires a chunk");
    let known = c_k.map(|c_k| {
        game_state
            .chunk(c_k)
            .expect("object_lists_check_integrity requires the known chunk")
    });
    // One listed object and its checks, as the C repeats them in both branches.
    fn listed(chunk: &Chunk<Object, Monster>, i: usize) -> Option<&Object> {
        let obj = chunk.objects[i].as_ref();
        if let Some(obj) = obj {
            debug_assert_eq!(obj.oidx as usize, i);
            if !loc_is_zero(obj.grid) {
                debug_assert!(pile_holds(
                    chunk,
                    crate::cave::square::square_object(chunk, obj.grid),
                    ObjectId(i as u16)
                ));
            }
        }
        obj
    }
    if let Some(known) = known {
        debug_assert_eq!(chunk.obj_max, known.obj_max);
        for i in 0..chunk.obj_max as usize {
            let obj = listed(chunk, i);
            let known_obj = listed(known, i);
            if known_obj.is_some() {
                let obj = obj.expect("a known object has its object");
                if player.upkeep.playing {
                    // known_obj == obj->known
                    debug_assert_eq!(obj.known, Some(ObjectId(i as u16)));
                }
            }
        }
    } else {
        for i in 0..chunk.obj_max as usize {
            listed(chunk, i);
        }
    }
}

/// Standard "find me a location" function, now with all legal outputs!
///
/// Obtains a legal location within the given distance of the initial
/// location, and with "los()" from the source to destination location.
///
/// This function is often called from inside a loop which searches for
/// locations while increasing the "d" distance.
///
/// need_los determines whether line of sight is needed
/// Port of `src/cave.c:scatter:551-555`.
pub fn scatter(
    game_data: &GameData,
    rng: &mut Rng,
    c: &Chunk<Object, Monster>,
    place: &mut Loc,
    grid: Loc,
    d: i32,
    need_los: bool,
) {
    scatter_ext(
        game_data,
        rng,
        c,
        std::slice::from_mut(place),
        1,
        grid,
        d,
        need_los,
        None,
    );
}

/// Try to find a given number of distinct, randomly selected, locations that
/// are within a given distance of a grid, fully in bounds, and, optionally,
/// are in the line of sight of the given grid and satisfy an additional
/// condition.
/// \param c Is the chunk to search.
/// \param places Points to the storage for the locations found.  That storage
/// must have space for at least n grids.
/// \param n Is the number of locations to find.
/// \param grid Is the location to use as the origin for the search.
/// \param d Is the maximum distance, in grids, that a location can be from
/// grid and still be accepted.
/// \param need_los If true, any locations found will also be in the line of
/// sight from grid.
/// \param pred If not NULL, evaluating that function at a found location, lct,
/// will return true, i.e. (*pred)(c, lct) will be true.
/// \return Return the number of locations found.  That number will be less
/// than or equal to n if n is not negative and will be zero if n is negative.
/// Port of `src/cave.c:scatter_ext:577-614`.
pub fn scatter_ext(
    game_data: &GameData,
    rng: &mut Rng,
    c: &Chunk<Object, Monster>,
    places: &mut [Loc],
    n: i32,
    grid: Loc,
    d: i32,
    need_los: bool,
    pred: Option<&dyn Fn(&Chunk<Object, Monster>, Loc) -> bool>,
) -> i32 {
    let mut result = 0;
    /* Stores feasible locations. */
    let mut feas: Vec<Loc> = Vec::new();

    /* Get the feasible locations. */
    for y in grid.y - d..=grid.y + d {
        for x in grid.x - d..=grid.x + d {
            let g = Loc { x, y };
            if !crate::cave::square::square_in_bounds_fully(c, g) {
                continue;
            }
            if d > 1 && crate::cave::view::distance(grid, g) > d {
                continue;
            }
            if need_los && !crate::cave::view::los(game_data, c, grid, g) {
                continue;
            }
            if let Some(pred) = pred {
                if !pred(c, g) {
                    continue;
                }
            }
            feas.push(g);
        }
    }

    /* Assemble the result. */
    while result < n && !feas.is_empty() {
        /* Choose one at random and append it to the outgoing list. */
        let choice = rng.randint0(feas.len() as i32);

        places[result as usize] = feas[choice as usize];
        result += 1;
        /* Shift the last feasible one to replace the one selected. */
        let last = feas.len() - 1;
        feas.swap(choice as usize, last);
        feas.pop();
    }

    result
}

/// Get a monster on the current level by its index.
///
/// A slot that exists is returned dead or alive (`race == NULL` marks a dead
/// one), as the C's pointer into the zeroed array is.
/// Port of `src/cave.c:cave_monster:619-622`.
pub fn cave_monster(c: &Chunk<Object, Monster>, idx: i32) -> Option<&Monster> {
    if idx <= 0 {
        return None;
    }
    c.monsters.get(idx as usize).and_then(|slot| slot.as_ref())
}

/// Return the number of matching grids around (or under) the character.
/// \param grid If not NULL, *grid is set to the location of the last match.
/// \param test Is the predicate to use when testing for a match.
/// \param under If true, the character's grid is tested as well.
/// Only tests grids that are known and fully in bounds.
/// Port of `src/cave.c:count_feats:645-680`.
pub fn count_feats(
    game_state: &GameState,
    player: &Player,
    grid: Option<&mut Loc>,
    test: &dyn Fn(&Chunk<Object, Monster>, Loc) -> bool,
    under: bool,
) -> i32 {
    let mut grid = grid;
    let cave_id = game_state
        .cave
        .expect("count_feats requires a level in play");
    let cave = game_state
        .chunk(cave_id)
        .expect("count_feats requires a level in play");
    let known = player
        .cave
        .and_then(|known| game_state.chunk(known))
        .expect("count_feats requires the player's knowledge of the level");
    let mut count = 0; /* Count how many matches */

    /* Check around (and under) the character */
    for (d, step) in DDGRID_DDD.iter().enumerate() {
        /* if not searching under player continue */
        if d == 8 && !under {
            continue;
        }

        /* Extract adjacent (legal) location */
        let grid1 = loc_sum(player.grid, *step);

        /* Paranoia */
        if !crate::cave::square::square_in_bounds_fully(cave, grid1) {
            continue;
        }

        /* Must have knowledge */
        if !crate::cave::square::square_isknown(game_state, player, cave_id, grid1) {
            continue;
        }

        /* Not looking for this feature; test against player's memory */
        if !test(known, grid1) {
            continue;
        }

        /* Count it */
        count += 1;

        /* Remember the location of the last match */
        if let Some(grid) = grid.as_deref_mut() {
            *grid = grid1;
        }
    }

    /* All done */
    count
}

/// Return the number of matching grids around a location.
/// \param match If not NULL, *match is set to the location of the last match.
/// \param c Is the chunk to use.
/// \param grid Is the location whose neighbors will be tested.
/// \param test Is the predicate to use when testing for a match.
/// \param under If true, grid is tested as well.
/// Port of `src/cave.c:count_neighbors:690-718`.
pub fn count_neighbors(
    r#match: Option<&mut Loc>,
    c: &Chunk<Object, Monster>,
    grid: Loc,
    test: &dyn Fn(&Chunk<Object, Monster>, Loc) -> bool,
    under: bool,
) -> i32 {
    let dlim = if under { 9 } else { 8 };
    let mut r#match = r#match;
    let mut count = 0; /* Count how many matches */

    /* Check the grid's neighbors and, if under is true, grid */
    for step in DDGRID_DDD.iter().take(dlim) {
        /* Extract adjacent (legal) location */
        let grid1 = loc_sum(grid, *step);
        if !crate::cave::square::square_in_bounds(c, grid1) {
            continue;
        }

        /* Reject those that don't match */
        if !test(c, grid1) {
            continue;
        }

        /* Count it */
        count += 1;

        /* Remember the location of the last match */
        if let Some(r#match) = r#match.as_deref_mut() {
            *r#match = grid1;
        }
    }

    /* All done */
    count
}

#[test]
fn motion_dir_follows_the_keypad_and_prefers_diagonals() {
    use crate::types::cave::{
        DIR_E, DIR_N, DIR_NE, DIR_NONE, DIR_NW, DIR_S, DIR_SE, DIR_SW, DIR_W,
    };
    let start = Loc { x: 5, y: 5 };
    assert_eq!(motion_dir(start, start), DIR_NONE);
    assert_eq!(motion_dir(start, Loc { x: 5, y: 9 }), DIR_S);
    assert_eq!(motion_dir(start, Loc { x: 5, y: 1 }), DIR_N);
    assert_eq!(motion_dir(start, Loc { x: 9, y: 5 }), DIR_E);
    assert_eq!(motion_dir(start, Loc { x: 1, y: 5 }), DIR_W);
    assert_eq!(motion_dir(start, Loc { x: 9, y: 9 }), DIR_SE);
    assert_eq!(motion_dir(start, Loc { x: 1, y: 9 }), DIR_SW);
    assert_eq!(motion_dir(start, Loc { x: 9, y: 1 }), DIR_NE);
    assert_eq!(motion_dir(start, Loc { x: 1, y: 1 }), DIR_NW);
    // Far corners take the same diagonals.
    assert_eq!(
        motion_dir(
            start,
            Loc {
                x: i32::MIN,
                y: i32::MAX
            }
        ),
        DIR_SW
    );
    assert_eq!(
        motion_dir(
            start,
            Loc {
                x: i32::MAX,
                y: i32::MIN
            }
        ),
        DIR_NE
    );
}

#[test]
fn next_grid_steps_by_the_keypad_offsets() {
    let grid = Loc { x: 10, y: 4 };
    let steps = [
        (0, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
        (-1, 0),
        (0, 0),
        (1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];
    for (dir, (dx, dy)) in steps.iter().enumerate() {
        assert_eq!(
            next_grid(grid, dir as i32),
            Loc {
                x: grid.x + dx,
                y: grid.y + dy
            }
        );
    }
    // The two forms of the keypad directions agree.
    for (i, dir) in DDD.iter().enumerate() {
        assert_eq!(DDX[*dir as usize], DDX_DDD[i]);
        assert_eq!(DDY[*dir as usize], DDY_DDD[i]);
        assert_eq!(
            Loc {
                x: DDX[*dir as usize] as i32,
                y: DDY[*dir as usize] as i32
            },
            DDGRID_DDD[i]
        );
    }
}

#[test]
fn cave_monster_returns_the_slot_dead_or_alive_and_nothing_below_one() {
    let mut data = GameData::default();
    data.constants.level_monster_max = 3;
    let mut state = GameState::default();
    let c = cave_new(&data, &mut state, 1, 1).unwrap();
    let chunk = state.chunk(c).unwrap();
    assert!(cave_monster(chunk, 0).is_none());
    assert!(cave_monster(chunk, -1).is_none());
    assert!(cave_monster(chunk, 1).is_some_and(|monster| monster.race.is_none()));
    assert!(cave_monster(chunk, 3).is_none());
}

#[test]
fn count_neighbors_reports_the_last_match_and_skips_the_grid_itself() {
    let data = GameData::default();
    let mut state = GameState::default();
    let c = cave_new(&data, &mut state, 5, 5).unwrap();
    let chunk = state.chunk_mut(c).unwrap();
    chunk.squares[2][3].mon = 1;
    chunk.squares[3][2].mon = 2;
    let occupied = |c: &Chunk<Object, Monster>, g: Loc| {
        crate::cave::square::square(c, g).is_some_and(|square| square.mon != 0)
    };
    let center = Loc { x: 2, y: 2 };
    let mut last = Loc::default();
    assert_eq!(
        count_neighbors(Some(&mut last), chunk, center, &occupied, false),
        2
    );
    // The keypad order reaches (2,3) first and (3,2) second: the last match.
    assert_eq!(last, Loc { x: 3, y: 2 });
    let mut last = Loc::default();
    assert_eq!(
        count_neighbors(Some(&mut last), chunk, center, &occupied, true),
        2
    );
    assert_eq!(last, Loc { x: 3, y: 2 });
    chunk.squares[2][2].mon = 3;
    assert_eq!(count_neighbors(None, chunk, center, &occupied, true), 3);
    // In a corner, three of the eight neighbors exist and none is occupied.
    assert_eq!(
        count_neighbors(None, chunk, Loc::default(), &occupied, true),
        0
    );
    // The grid itself is tested only when under is true: (2,2) and (2,3)
    // around (3,2), and (3,2) itself with under.
    assert_eq!(
        count_neighbors(None, chunk, Loc { x: 3, y: 2 }, &occupied, false),
        2
    );
    assert_eq!(
        count_neighbors(None, chunk, Loc { x: 3, y: 2 }, &occupied, true),
        3
    );
}

#[test]
fn scatter_at_distance_zero_returns_the_interior_grid_and_nothing_on_the_border() {
    let data = GameData::default();
    let mut state = GameState::default();
    let c = cave_new(&data, &mut state, 7, 9).unwrap();
    let chunk = state.chunk(c).unwrap();
    let mut rng = Rng::default();
    let center = Loc { x: 4, y: 3 };
    let mut single = Loc { x: -1, y: -1 };
    let before = rng.rand_value;
    scatter(&data, &mut rng, chunk, &mut single, center, 0, false);
    assert_eq!(single, center);
    assert_eq!(rng.rand_value, before, "one feasible grid draws nothing");
    // (need_los reaches `los`, T4.4's; upstream's cave/scatter.c covers it there.)
    let mut grids = [Loc { x: -1, y: -1 }; 3];
    assert_eq!(
        scatter_ext(
            &data,
            &mut rng,
            chunk,
            &mut grids[1..],
            9,
            center,
            0,
            false,
            None
        ),
        1
    );
    assert_eq!(grids, [Loc { x: -1, y: -1 }, center, Loc { x: -1, y: -1 }]);
    // For a point not fully in bounds, nothing.
    let mut grids = [Loc { x: -1, y: -1 }; 3];
    assert_eq!(
        scatter_ext(
            &data,
            &mut rng,
            chunk,
            &mut grids[1..],
            9,
            Loc { x: 8, y: -1 },
            0,
            false,
            None
        ),
        0
    );
    assert_eq!(grids, [Loc { x: -1, y: -1 }; 3]);
    // A negative count asks for nothing.
    assert_eq!(
        scatter_ext(&data, &mut rng, chunk, &mut grids, -1, center, 0, false, None),
        0
    );
}

#[test]
fn cave_free_empties_the_slot_and_the_integrity_check_passes_on_empty_lists() {
    let data = GameData::default();
    let mut state = GameState::default();
    let known = cave_new(&data, &mut state, 3, 3).unwrap();
    let actual = cave_new(&data, &mut state, 3, 3).unwrap();
    let mut player = Player {
        cave: Some(known),
        ..Player::default()
    };
    object_lists_check_integrity(&state, &player, actual, Some(known));
    object_lists_check_integrity(&state, &player, actual, None);
    cave_free(&mut state, Some(&mut player), actual);
    assert!(state.chunk(actual).is_none());
    assert!(state.chunk(known).is_some());
}

#[cfg(test)]
mod teardown_tests {
    use super::*;
    use crate::cave::square::{square_object, square_pile_mut};
    use crate::obj::pile::pile_insert_end;
    use crate::obj::types::OBJ_NOTICE_IMAGINED;
    use crate::types::misc::ObjectRef;

    const FLOOR: Loc = Loc { x: 1, y: 1 };

    fn place(
        state: &mut GameState,
        chunk: ChunkId,
        id: ObjectId,
        grid: Loc,
        known: Option<ObjectId>,
    ) {
        let chunk = state.chunk_mut(chunk).unwrap();
        chunk.objects[usize::from(id.0)] = Some(Object {
            oidx: id.0,
            grid,
            known,
            ..Object::default()
        });
        if !loc_is_zero(grid) {
            let (head, arena) = square_pile_mut(chunk, grid).unwrap();
            pile_insert_end(arena, head, id);
        }
    }

    #[test]
    fn cave_free_marks_remembered_orphans_and_floor_piles_imagined() {
        let data = GameData::default();
        let orphan = ObjectId(1);
        let tail = ObjectId(3);
        let ids = [orphan, ObjectId(2), tail];
        for tracked_id in [orphan, tail] {
            let mut state = GameState::default();
            let live = cave_new(&data, &mut state, 3, 3).unwrap();
            let remembered = cave_new(&data, &mut state, 3, 3).unwrap();
            state.cave = Some(live);
            let mut player = Player {
                cave: Some(remembered),
                ..Player::default()
            };
            for id in ids {
                let current_grid = if id == orphan { Loc::default() } else { FLOOR };
                place(&mut state, live, id, current_grid, Some(id));
                place(&mut state, remembered, id, FLOOR, None);
            }
            player.upkeep.object = Some(ObjectRef {
                container: ObjectContainer::Chunk,
                id: tracked_id,
            });

            cave_free(&mut state, Some(&mut player), live);

            assert!(state.chunk(live).is_none());
            assert!(player.upkeep.object.is_none());
            let remembered = state.chunk(remembered).unwrap();
            assert_eq!(square_object(remembered, FLOOR), Some(ids[0]));
            for (position, id) in ids.into_iter().enumerate() {
                let memory = remembered.object(id).unwrap();
                assert_eq!(memory.grid, FLOOR);
                assert_ne!(memory.notice & OBJ_NOTICE_IMAGINED as u8, 0);
                assert_eq!(memory.next, ids.get(position + 1).copied());
            }
        }
    }

    #[test]
    fn cave_free_remembered_chunk_clears_its_own_tracking() {
        let data = GameData::default();
        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, 3, 3).unwrap();
        let remembered = cave_new(&data, &mut state, 3, 3).unwrap();
        state.cave = Some(live);
        let id = ObjectId(1);
        place(&mut state, live, id, FLOOR, Some(id));
        place(&mut state, remembered, id, FLOOR, None);
        let mut player = Player {
            cave: Some(remembered),
            ..Player::default()
        };
        player.upkeep.object = Some(ObjectRef {
            container: ObjectContainer::KnownChunk,
            id,
        });

        cave_free(&mut state, Some(&mut player), remembered);

        assert!(state.chunk(remembered).is_none());
        assert!(player.upkeep.object.is_none());
        let live = state.chunk(live).unwrap();
        assert_eq!(square_object(live, FLOOR), Some(id));
        assert_eq!(live.object(id).unwrap().known, Some(id));
    }

    #[test]
    fn cave_free_inactive_chunk_keeps_current_tracking_and_memory() {
        let data = GameData::default();
        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, 3, 3).unwrap();
        let remembered = cave_new(&data, &mut state, 3, 3).unwrap();
        let inactive = cave_new(&data, &mut state, 3, 3).unwrap();
        state.cave = Some(live);
        let id = ObjectId(1);
        place(&mut state, live, id, FLOOR, Some(id));
        place(&mut state, remembered, id, FLOOR, None);
        place(&mut state, inactive, id, FLOOR, None);
        let mut player = Player {
            cave: Some(remembered),
            ..Player::default()
        };
        let tracked = Some(ObjectRef {
            container: ObjectContainer::Chunk,
            id,
        });
        player.upkeep.object = tracked;

        cave_free(&mut state, Some(&mut player), inactive);

        assert!(state.chunk(inactive).is_none());
        assert_eq!(player.upkeep.object, tracked);
        assert!(state.chunk(live).unwrap().object(id).is_some());
        assert_eq!(
            state.chunk(remembered).unwrap().object(id).unwrap().notice,
            0
        );
    }

    #[test]
    fn cave_free_can_release_objects_without_a_player() {
        let data = GameData::default();
        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, 3, 3).unwrap();
        state.cave = Some(live);
        place(&mut state, live, ObjectId(1), Loc::default(), None);
        place(&mut state, live, ObjectId(2), FLOOR, None);

        cave_free(&mut state, None, live);

        assert!(state.chunk(live).is_none());
    }
}

pub mod map;
pub mod square;
pub mod trap;
pub mod view;

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/cave.h:cave_update_flow:245-245`.
pub fn cave_update_flow(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
/// Port of `src/cave.h:cave_forget_flow:246-246`.
pub fn cave_forget_flow(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
