#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::cave::square::{square_isfloor, square_isshop};
use crate::mon::types::Monster;
use crate::obj::types::Object;
use crate::types::cave::Chunk;
use crate::types::misc::{AngbandConstants, Loc};
use crate::types::state::GameData;

/// Compute the inclusive northwest and southeast corners of a town lot.
/// Port of `src/gen-cave.c:get_lot_bounds:2263-2291`.
fn get_lot_bounds(
    constants: &AngbandConstants,
    crossroads: Loc,
    lot: Loc,
    lot_width: i32,
    lot_height: i32,
) -> (Loc, Loc) {
    if lot.x == 0 || lot.y == 0 {
        return (Loc::default(), Loc::default());
    }

    let (west, east) = if lot.x < 0 {
        (
            crossroads.x - 1 + lot.x * lot_width,
            crossroads.x - 2 + (lot.x + 1) * lot_width,
        )
    } else {
        (
            crossroads.x + 2 + (lot.x - 1) * lot_width,
            crossroads.x + 1 + lot.x * lot_width,
        )
    };
    let (north, south) = if lot.y < 0 {
        (
            crossroads.y + lot.y * lot_height,
            crossroads.y - 1 + (lot.y + 1) * lot_height,
        )
    } else {
        (
            crossroads.y + 2 + (lot.y - 1) * lot_height,
            crossroads.y + 1 + lot.y * lot_height,
        )
    };

    (
        Loc {
            x: west.max(2),
            y: north.max(2),
        },
        Loc {
            x: east.min(i32::from(constants.town_wid) - 3),
            y: south.min(i32::from(constants.town_hgt) - 3),
        },
    )
}

/// Port of `src/gen-cave.c:lot_is_clear:2293-2313`.
fn lot_is_clear(
    data: &GameData,
    chunk: &Chunk<Object, Monster>,
    crossroads: Loc,
    lot: Loc,
    lot_width: i32,
    lot_height: i32,
) -> bool {
    let (nw, se) = get_lot_bounds(&data.constants, crossroads, lot, lot_width, lot_height);
    if se.x - nw.x < lot_width - 1 || se.y - nw.y < lot_height - 1 {
        return false;
    }
    (nw.x..=se.x).all(|x| (nw.y..=se.y).all(|y| square_isfloor(data, chunk, Loc { x, y })))
}

/// Port of `src/gen-cave.c:lot_has_shop:2315-2331`.
fn lot_has_shop(
    data: &GameData,
    chunk: &Chunk<Object, Monster>,
    crossroads: Loc,
    lot: Loc,
    lot_width: i32,
    lot_height: i32,
) -> bool {
    let (nw, se) = get_lot_bounds(&data.constants, crossroads, lot, lot_width, lot_height);
    (nw.x..=se.x).any(|x| (nw.y..=se.y).any(|y| square_isshop(data, chunk, Loc { x, y })))
}

#[test]
fn town_lots_match_pinned_c_bounds_and_terrain_checks() {
    use crate::base::bitflag::flag_on;
    use crate::cave::cave_new;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_GRANITE, FEAT_STORE_GENERAL};
    use crate::list::terrain_flags::{TF_FLOOR, TF_SHOP};
    use crate::types::cave::Feature;
    use crate::types::cave::TF_SIZE;
    use crate::types::state::GameState;

    let mut data = GameData::default();
    data.constants.town_hgt = 20;
    data.constants.town_wid = 30;
    data.features = vec![Feature::default(); FEAT_GRANITE as usize + 1];
    flag_on(
        &mut data.features[FEAT_FLOOR as usize].flags,
        TF_SIZE,
        TF_FLOOR,
    );
    flag_on(
        &mut data.features[FEAT_STORE_GENERAL as usize].flags,
        TF_SIZE,
        TF_SHOP,
    );

    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 20, 30).unwrap();
    let chunk = state.chunk_mut(chunk).unwrap();
    let crossroads = Loc { x: 15, y: 10 };
    let mut rows = include_str!("../../../parity/tests/fixtures/town-lots.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("mode	x	y	west	north	east	south	clear	shop")
    );
    for mode in 0..3 {
        for row in &mut chunk.squares {
            for square in row {
                square.feat = FEAT_FLOOR as u8;
            }
        }
        if mode == 1 {
            chunk.squares[7][10].feat = FEAT_GRANITE as u8;
        }
        if mode == 2 {
            chunk.squares[12][17].feat = FEAT_STORE_GENERAL as u8;
        }
        for y in -4..=4 {
            for x in -4..=4 {
                let lot = Loc { x, y };
                let (nw, se) = get_lot_bounds(&data.constants, crossroads, lot, 6, 4);
                let actual = format!(
                    "{mode}	{x}	{y}	{}	{}	{}	{}	{}	{}",
                    nw.x,
                    nw.y,
                    se.x,
                    se.y,
                    i32::from(lot_is_clear(&data, chunk, crossroads, lot, 6, 4)),
                    i32::from(lot_has_shop(&data, chunk, crossroads, lot, 6, 4))
                );
                assert_eq!(rows.next(), Some(actual.as_str()));
            }
        }
    }
    assert_eq!(rows.next(), None);
}

// BEGIN GENERATED SIGNATURE STUBS

/// Generate a new dungeon level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// This level builder ignores the minimum height and width.
/// Port of `src/gen-cave.c:classic_gen:1139-1331`.
pub fn classic_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Build a labyrinth level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:labyrinth_gen:1523-1619`.
pub fn labyrinth_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    dun: &'a crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Make sure that all the regions of the dungeon are connected.
/// \param c is the current chunk
/// \param allow_vault_disconnect will, if true, allows vaults to be included in
/// path planning which can leave regions disconnected
///
/// This function colors each connected region of the dungeon, then uses that
/// information to join them into one conected region.
/// Port of `src/gen-cave.c:ensure_connectedness:2086-2096`.
pub fn ensure_connectedness(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    allow_vault_disconnect: bool,
) {
    todo!()
}
/// Make a cavern level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:cavern_gen:2187-2248`.
pub fn cavern_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Town logic flow for generation of new town.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// We start with a fully wiped cave of normal floors. This function does NOT do
/// anything about the owners of the stores, nor the contents thereof. It only
/// handles the physical layout.  This level builder ignores the minimum height
/// and width.
/// Port of `src/gen-cave.c:town_gen:2684-2736`.
pub fn town_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a new dungeon level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
///
/// This is sample code to illustrate some of the new dungeon generation
/// methods; I think it actually produces quite nice levels.  New stuff:
///
/// - different sized levels
/// - independence from block size: the block size can be set to any number
/// from 1 (no blocks) to about 15; beyond that it struggles to generate
/// enough floor space
/// - the find_space function, called from the room builder functions, allows
/// the room to find space for itself rather than the generation algorithm
/// allocating it; this helps because the room knows better what size it is
/// - a count is now kept of grids of the various terrains, allowing dungeon
/// generation to terminate when enough floor is generated
/// - there are three new room types - huge rooms, rooms of chambers
/// and interesting rooms - as well as many new vaults
/// - there is the ability to place specific monsters and objects in vaults and
/// interesting rooms, as well as to make general monster restrictions in
/// areas or the whole dungeon
/// Port of `src/gen-cave.c:modified_gen:2892-2982`.
pub fn modified_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate an Oangband-style moria level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
///
/// Most rooms on these levels are large, ragged-edged and roughly oval-shaped.
///
/// Monsters are mostly "Moria dwellers" - orcs, ogres, trolls and giants.
///
/// Apart from the room and monster changes, generation is similar to modified
/// levels.  A good way of selecting these instead of modified (similar to
/// labyrinth levels are selected) would be
/// if ((c->depth >= 10) && (c->depth < 40) && one_in_(40))
/// Port of `src/gen-cave.c:moria_gen:3130-3223`.
pub fn moria_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a hard centre level - a greater vault surrounded by caverns
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// This level builder ignores the minimum height and width.
/// Port of `src/gen-cave.c:hard_centre_gen:3311-3544`.
pub fn hard_centre_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a lair level - a regular cave generated with the modified
/// algorithm, connected to a cavern with themed monsters
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:lair_gen:3559-3741`.
pub fn lair_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a gauntlet level - two separate caverns with an unmappable labyrinth
/// between them, and no teleport and only upstairs from the side where the
/// player starts.
///
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// This level builder ignores the minimum height and width.
/// Port of `src/gen-cave.c:gauntlet_gen:3759-3998`.
pub fn gauntlet_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate an arena level - an open single combat arena.
///
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level
/// \param min_width is the minimum expected width, in grids, for the level
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:arena_gen:4010-4046`.
pub fn arena_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
// END GENERATED SIGNATURE STUBS
