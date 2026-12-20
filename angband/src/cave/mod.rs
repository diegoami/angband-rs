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

/// Find a terrain feature by its code name.
/// Port of `src/cave.c:lookup_feat_code:316-331`.
pub fn lookup_feat_code(code: Option<&std::ffi::CStr>) -> i32 {
    use crate::list::terrain::FEAT_COUNT;
    const CODES: [&str; FEAT_COUNT] = {
        let mut names = [""; FEAT_COUNT];
        let mut n = 0;
        macro_rules! feature {
            ($name:ident) => {
                names[n] = stringify!($name);
                n += 1;
            };
        }
        crate::list_terrain_entries!(feature);
        assert!(n == FEAT_COUNT);
        names
    };
    let Some(code) = code else {
        return -1;
    };
    CODES
        .iter()
        .position(|name| name.as_bytes() == code.to_bytes())
        .map_or(-1, |index| index as i32)
}

#[test]
fn terrain_code_lookup_uses_the_c_codes_and_order() {
    use crate::list::terrain::{FEAT_FLOOR, FEAT_STORE_ARMOR};
    assert_eq!(lookup_feat_code(Some(c"FLOOR")), FEAT_FLOOR);
    assert_eq!(lookup_feat_code(Some(c"STORE_ARMOR")), FEAT_STORE_ARMOR);
    assert_eq!(lookup_feat_code(Some(c"floor")), -1);
    assert_eq!(lookup_feat_code(Some(c"XYZZY")), -1);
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
/// Return the code name of feature, specified as an index.  Will return NULL
/// if the index is invalid.
/// Port of `src/cave.c:get_feat_code_name:337-340`.
pub fn get_feat_code_name<'a>(idx: i32) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Allocate a new chunk of the world
/// Port of `src/cave.c:cave_new:345-377`.
pub fn cave_new<'a>(
    game_data: &'a crate::types::state::GameData,
    game_state: &'a mut crate::types::state::GameState,
    height: i32,
    width: i32,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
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
/// The maximum number of monsters allowed in the level.
/// Port of `src/cave.c:cave_monster_max:627-629`.
pub fn cave_monster_max(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) -> i32 {
    todo!()
}
/// The current number of monsters present on the level.
/// Port of `src/cave.c:cave_monster_count:634-636`.
pub fn cave_monster_count(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) -> i32 {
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
/// Port of `src/cave.c:cave_find_decoy:720-723`.
pub fn cave_find_decoy(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) -> crate::types::misc::Loc {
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
