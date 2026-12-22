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

use crate::list::terrain::FEAT_COUNT;
use crate::mon::types::Monster;
use crate::obj::types::Object;
use crate::types::cave::{Chunk, Heatmap, Square, SQUARE_SIZE};
use crate::types::misc::Loc;
use crate::types::state::{GameData, GameState};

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

pub mod map;
pub mod square;
pub mod trap;
pub mod view;

// Initial object slot table size, including slot zero (src/obj-pile.h:22).
const OBJECT_LIST_SIZE: u16 = 128;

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

/// Allocate empty chunk storage in the owning game state.
/// Storage portion of `src/cave.c:cave_new:345-377`.
/// The turn field starts at zero until the caller associates the chunk with
/// a live game turn. Invalid dimensions or an allocation failure return None.
pub fn cave_new<'a>(
    game_data: &'a GameData,
    game_state: &'a mut GameState,
    height: i32,
    width: i32,
) -> Option<&'a mut Chunk<Object, Monster>> {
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
        turn: 0,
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
        monsters: allocate_slots(monster_slots, || None)?,
        mon_max: 1,
        mon_cnt: 0,
        mon_current: -1,
        num_repro: 0,
        monster_groups: allocate_slots(monster_slots, || None)?,
        join: None,
    };
    game_state.chunks.try_reserve(1).ok()?;
    game_state.chunks.push(chunk);
    game_state.chunks.last_mut()
}

/// Return the upper bound of the chunk's used monster slots.
/// Port of `src/cave.c:cave_monster_max:627-629`.
pub fn cave_monster_max(c: Option<&mut Chunk<Object, Monster>>) -> i32 {
    i32::from(c.expect("cave_monster_max requires a chunk").mon_max)
}

/// Return the number of monsters present in the chunk.
/// Port of `src/cave.c:cave_monster_count:634-636`.
pub fn cave_monster_count(c: Option<&mut Chunk<Object, Monster>>) -> i32 {
    i32::from(c.expect("cave_monster_count requires a chunk").mon_cnt)
}

/// Return the stored decoy coordinate.
/// Port of `src/cave.c:cave_find_decoy:720-723`.
pub fn cave_find_decoy(c: Option<&mut Chunk<Object, Monster>>) -> Loc {
    c.expect("cave_find_decoy requires a chunk").decoy
}

// BEGIN GENERATED SIGNATURE STUBS

/// Given a "start" and "finish" location, extract a "direction",
/// which will move one step from the "start" towards the "finish".
///
/// Note that we use "diagonal" motion whenever possible.
///
/// We return DIR_NONE if no motion is needed.
/// Port of `src/cave.c:motion_dir:254-273`.
pub fn motion_dir(start: crate::types::misc::Loc, finish: crate::types::misc::Loc) -> i32 {
    todo!()
}
/// Given a grid and a direction, extract the adjacent grid in that direction
/// Port of `src/cave.c:next_grid:278-281`.
pub fn next_grid(grid: crate::types::misc::Loc, dir: i32) -> crate::types::misc::Loc {
    todo!()
}
/// Free a linked list of cave connections.
/// Port of `src/cave.c:cave_connectors_free:382-391`.
pub fn cave_connectors_free(join: Option<&mut crate::types::cave::Connector>) {
    todo!()
}
/// Free a chunk
/// Port of `src/cave.c:cave_free:396-432`.
pub fn cave_free(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
/// Enter an object in the list of objects for the current level/chunk.  This
/// function is robust against listing of duplicates or non-objects
/// Port of `src/cave.c:list_object:439-480`.
pub fn list_object(
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Remove an object from the list of objects for the current level/chunk.  This
/// function is robust against delisting of unlisted objects.
/// Port of `src/cave.c:delist_object:486-496`.
pub fn delist_object(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Check consistency of an object list or a pair of object lists
///
/// If one list, check the listed objects relate to locations of
/// objects correctly
/// Port of `src/cave.c:object_lists_check_integrity:504-538`.
pub fn object_lists_check_integrity(
    player: &crate::player::types::Player,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    c_k: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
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
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    place: Option<&mut crate::types::misc::Loc>,
    grid: crate::types::misc::Loc,
    d: i32,
    need_los: bool,
) {
    todo!()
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
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    places: &mut [crate::types::misc::Loc],
    n: i32,
    grid: crate::types::misc::Loc,
    d: i32,
    need_los: bool,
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
) -> i32 {
    todo!()
}
/// Get a monster on the current level by its index.
/// Port of `src/cave.c:cave_monster:619-622`.
pub fn cave_monster(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    idx: i32,
) -> Option<&mut crate::mon::types::Monster> {
    todo!()
}
/// Return the number of matching grids around (or under) the character.
/// \param grid If not NULL, *grid is set to the location of the last match.
/// \param test Is the predicate to use when testing for a match.
/// \param under If true, the character's grid is tested as well.
/// Only tests grids that are known and fully in bounds.
/// Port of `src/cave.c:count_feats:645-680`.
pub fn count_feats(
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    grid: Option<&mut crate::types::misc::Loc>,
    test: Option<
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
    under: bool,
) -> i32 {
    todo!()
}
/// Return the number of matching grids around a location.
/// \param match If not NULL, *match is set to the location of the last match.
/// \param c Is the chunk to use.
/// \param grid Is the location whose neighbors will be tested.
/// \param test Is the predicate to use when testing for a match.
/// \param under If true, grid is tested as well.
/// Port of `src/cave.c:count_neighbors:690-718`.
pub fn count_neighbors(
    r#match: Option<&mut crate::types::misc::Loc>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    test: Option<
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
    under: bool,
) -> i32 {
    todo!()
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
    todo!()
}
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cave_allocation_creates_independent_rectangular_storage() {
        let mut data = GameData::default();
        data.constants.level_monster_max = 4;
        let mut state = GameState::default();

        let first = cave_new(&data, &mut state, 2, 3).unwrap();
        assert_eq!((first.height, first.width), (2, 3));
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
        assert_eq!(first.monsters.len(), 4);
        assert!(first.monsters.iter().all(Option::is_none));
        assert_eq!(first.monster_groups, vec![None; 4]);
        assert_eq!(first.mon_current, -1);
        assert_eq!(cave_monster_max(Some(first)), 1);
        assert_eq!(cave_monster_count(Some(first)), 0);
        first.squares[0][1].light = 7;
        first.noise.grids[0][1] = 3;
        first.decoy = Loc { x: 1, y: 1 };

        let second = cave_new(&data, &mut state, 3, 2).unwrap();
        assert_eq!(second.squares.len(), 3);
        assert!(second.squares.iter().all(|row| row.len() == 2));
        assert_eq!(second.squares[0][1].light, 0);
        assert_eq!(second.noise.grids[0][1], 0);
        assert_eq!(second.scent.grids[0][1], 0);
        assert_eq!(cave_find_decoy(Some(second)), Loc::default());
        let first = &mut state.chunks[0];
        assert_eq!(first.squares[0][1].light, 7);
        assert_eq!(first.noise.grids[0][1], 3);
        assert_eq!(first.scent.grids[0][1], 0);
        assert_eq!(cave_find_decoy(Some(first)), Loc { x: 1, y: 1 });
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
        assert_eq!(state.chunks[0].squares[0].len(), 1);
    }
}
