#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::mon::types::Monster;
use crate::obj::types::Object;
use crate::types::cave::{Chunk, Square};
use crate::types::misc::Loc;

fn grid_in_bounds(chunk: &Chunk<Object, Monster>, grid: Loc) -> bool {
    (0..chunk.width).contains(&grid.x) && (0..chunk.height).contains(&grid.y)
}

/// Check whether the grid is inside the declared rectangle.
/// Port of `src/cave-square.c:square_in_bounds:886-891`.
pub fn square_in_bounds(c: Option<&mut Chunk<Object, Monster>>, grid: Loc) -> bool {
    c.is_some_and(|chunk| grid_in_bounds(chunk, grid))
}

/// Check whether the grid is inside the rectangle and off its border.
/// Port of `src/cave-square.c:square_in_bounds_fully:893-898`.
pub fn square_in_bounds_fully(c: Option<&mut Chunk<Object, Monster>>, grid: Loc) -> bool {
    c.is_some_and(|chunk| {
        grid_in_bounds(chunk, grid)
            && grid.x > 0
            && grid.x < chunk.width - 1
            && grid.y > 0
            && grid.y < chunk.height - 1
    })
}

/// Borrow a stored square at an in-bounds grid.
/// Port of `src/cave-square.c:square:962-966`.
pub fn square(c: Option<&mut Chunk<Object, Monster>>, grid: Loc) -> Option<&Square> {
    let chunk = c?;
    if !grid_in_bounds(chunk, grid) {
        return None;
    }
    chunk.squares.get(grid.y as usize)?.get(grid.x as usize)
}

/// Read the stored light value of a valid grid.
/// Port of `src/cave-square.c:square_light:974-978`.
pub fn square_light(c: Option<&mut Chunk<Object, Monster>>, grid: Loc) -> i32 {
    square(c, grid)
        .expect("square_light requires a stored grid")
        .light
}

#[test]
fn cave_grid_distinguishes_rectangle_edges_from_interior() {
    use crate::cave::cave_new;
    use crate::types::state::{GameData, GameState};

    let data = GameData::default();
    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 3, 5).unwrap();
    let fixtures = [
        (Loc { x: 0, y: 0 }, true, false),
        (Loc { x: 4, y: 2 }, true, false),
        (Loc { x: 3, y: 1 }, true, true),
        (Loc { x: 5, y: 1 }, false, false),
        (Loc { x: 2, y: 3 }, false, false),
        (Loc { x: -1, y: 1 }, false, false),
        (Loc { x: 3, y: i32::MIN }, false, false),
    ];
    for (grid, bounds, interior) in fixtures {
        assert_eq!(square_in_bounds(Some(chunk), grid), bounds, "{grid:?}");
        assert_eq!(
            square_in_bounds_fully(Some(chunk), grid),
            interior,
            "{grid:?}"
        );
        assert_eq!(square(Some(chunk), grid).is_some(), bounds, "{grid:?}");
    }
    chunk.squares[1][3].light = 17;
    assert_eq!(square_light(Some(chunk), Loc { x: 3, y: 1 }), 17);
    assert_eq!(square_light(Some(chunk), Loc { x: 1, y: 2 }), 0);
}

#[test]
fn cave_grid_bounds_handle_singleton_and_empty_storage() {
    use crate::cave::cave_new;
    use crate::types::state::{GameData, GameState};

    let data = GameData::default();
    let mut state = GameState::default();
    let origin = Loc::default();
    let single = cave_new(&data, &mut state, 1, 1).unwrap();
    assert!(square_in_bounds(Some(single), origin));
    assert!(!square_in_bounds_fully(Some(single), origin));
    assert!(square(Some(single), origin).is_some());
    let empty = cave_new(&data, &mut state, 0, 0).unwrap();
    assert!(!square_in_bounds(Some(empty), origin));
    assert!(!square_in_bounds_fully(Some(empty), origin));
    assert!(square(Some(empty), origin).is_none());
    assert!(square(None, origin).is_none());
}

// BEGIN GENERATED SIGNATURE STUBS

/// True if the square is a magma wall.
/// Port of `src/cave-square.c:feat_is_magma:43-46`.
pub fn feat_is_magma(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the square is a quartz wall.
/// Port of `src/cave-square.c:feat_is_quartz:51-54`.
pub fn feat_is_quartz(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the square is a granite wall.
/// Port of `src/cave-square.c:feat_is_granite:59-62`.
pub fn feat_is_granite(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the square is a mineral wall with treasure (magma/quartz).
/// Port of `src/cave-square.c:feat_is_treasure:67-70`.
pub fn feat_is_treasure(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature is a solid wall (not rubble).
/// Port of `src/cave-square.c:feat_is_wall:75-78`.
pub fn feat_is_wall(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature is a floor.
/// Port of `src/cave-square.c:feat_is_floor:83-86`.
pub fn feat_is_floor(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature can hold a trap.
/// Port of `src/cave-square.c:feat_is_trap_holding:91-94`.
pub fn feat_is_trap_holding(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature can hold an object.
/// Port of `src/cave-square.c:feat_is_object_holding:99-102`.
pub fn feat_is_object_holding(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if a monster can walk through the feature.
/// Port of `src/cave-square.c:feat_is_monster_walkable:107-110`.
pub fn feat_is_monster_walkable(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature is a shop entrance.
/// Port of `src/cave-square.c:feat_is_shop:115-118`.
pub fn feat_is_shop(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature allows line-of-sight.
/// Port of `src/cave-square.c:feat_is_los:123-126`.
pub fn feat_is_los(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature is passable by the player.
/// Port of `src/cave-square.c:feat_is_passable:131-134`.
pub fn feat_is_passable(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if any projectable can pass through the feature.
/// Port of `src/cave-square.c:feat_is_projectable:139-142`.
pub fn feat_is_projectable(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature can be lit by light sources.
/// Port of `src/cave-square.c:feat_is_torch:147-150`.
pub fn feat_is_torch(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature is internally lit.
/// Port of `src/cave-square.c:feat_is_bright:155-158`.
pub fn feat_is_bright(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature is internally lit.
/// Port of `src/cave-square.c:feat_is_fiery:163-166`.
pub fn feat_is_fiery(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature doesn't carry monster flow information.
/// Port of `src/cave-square.c:feat_is_no_flow:171-174`.
pub fn feat_is_no_flow(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature doesn't carry player scent.
/// Port of `src/cave-square.c:feat_is_no_scent:179-182`.
pub fn feat_is_no_scent(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the feature should have smooth boundaries (for dungeon generation).
/// Port of `src/cave-square.c:feat_is_smooth:187-190`.
pub fn feat_is_smooth(game_data: &crate::types::state::GameData, feat: i32) -> bool {
    todo!()
}
/// True if the square is normal open floor.
/// Port of `src/cave-square.c:square_isfloor:211-214`.
pub fn square_isfloor(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square can hold a trap.
/// Port of `src/cave-square.c:square_istrappable:219-222`.
pub fn square_istrappable(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square can hold an object.
/// Port of `src/cave-square.c:square_isobjectholding:227-230`.
pub fn square_isobjectholding(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a normal granite rock wall.
/// Port of `src/cave-square.c:square_isrock:235-239`.
pub fn square_isrock(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is granite.
/// Port of `src/cave-square.c:square_isgranite:244-247`.
pub fn square_isgranite(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a permanent wall.
/// Port of `src/cave-square.c:square_isperm:252-256`.
pub fn square_isperm(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a magma wall.
/// Port of `src/cave-square.c:square_ismagma:261-264`.
pub fn square_ismagma(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a quartz wall.
/// Port of `src/cave-square.c:square_isquartz:269-272`.
pub fn square_isquartz(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a mineral wall (magma/quartz/granite).
/// Port of `src/cave-square.c:square_ismineral:277-281`.
pub fn square_ismineral(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Port of `src/cave-square.c:square_hasgoldvein:283-286`.
pub fn square_hasgoldvein(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is rubble.
/// Port of `src/cave-square.c:square_isrubble:291-295`.
pub fn square_isrubble(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a hidden secret door.
///
/// These squares appear as if they were granite--when detected a secret door
/// is replaced by a closed door.
/// Port of `src/cave-square.c:square_issecretdoor:303-307`.
pub fn square_issecretdoor(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is an open door.
/// Port of `src/cave-square.c:square_isopendoor:312-315`.
pub fn square_isopendoor(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a closed door (possibly locked or jammed).
/// Port of `src/cave-square.c:square_iscloseddoor:320-324`.
pub fn square_iscloseddoor(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Port of `src/cave-square.c:square_isbrokendoor:326-332`.
pub fn square_isbrokendoor(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a door.
///
/// This includes open, closed, and hidden doors.
/// Port of `src/cave-square.c:square_isdoor:339-343`.
pub fn square_isdoor(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if square is any stair
/// Port of `src/cave-square.c:square_isstairs:348-352`.
pub fn square_isstairs(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if square is an up stair.
/// Port of `src/cave-square.c:square_isupstairs:357-361`.
pub fn square_isupstairs(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if square is a down stair.
/// Port of `src/cave-square.c:square_isdownstairs:366-370`.
pub fn square_isdownstairs(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a shop entrance.
/// Port of `src/cave-square.c:square_isshop:375-378`.
pub fn square_isshop(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square contains the player
/// Port of `src/cave-square.c:square_isplayer:383-385`.
pub fn square_isplayer(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square contains the player or a monster
/// Port of `src/cave-square.c:square_isoccupied:390-392`.
pub fn square_isoccupied(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the player knows the terrain of the square
/// Port of `src/cave-square.c:square_isknown:397-401`.
pub fn square_isknown(
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the player's knowledge of the terrain of the square is wrong
/// or missing
/// Port of `src/cave-square.c:square_ismemorybad:407-410`.
pub fn square_ismemorybad(
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is marked
/// Port of `src/cave-square.c:square_ismark:423-426`.
pub fn square_ismark(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is lit
/// Port of `src/cave-square.c:square_isglow:431-434`.
pub fn square_isglow(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is part of a vault.
///
/// This doesn't say what kind of square it is, just that it is part of a vault.
/// Port of `src/cave-square.c:square_isvault:441-444`.
pub fn square_isvault(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is part of a room.
/// Port of `src/cave-square.c:square_isroom:449-452`.
pub fn square_isroom(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square has been seen by the player
/// Port of `src/cave-square.c:square_isseen:457-460`.
pub fn square_isseen(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the cave square is currently viewable by the player
/// Port of `src/cave-square.c:square_isview:465-468`.
pub fn square_isview(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the cave square was seen before the current update
/// Port of `src/cave-square.c:square_wasseen:473-476`.
pub fn square_wasseen(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square is a feeling trigger square
/// Port of `src/cave-square.c:square_isfeel:481-484`.
pub fn square_isfeel(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square has a known trap
/// Port of `src/cave-square.c:square_istrap:489-492`.
pub fn square_istrap(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square has an unknown trap
/// Port of `src/cave-square.c:square_isinvis:497-500`.
pub fn square_isinvis(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square is an inner wall (generation)
/// Port of `src/cave-square.c:square_iswall_inner:505-508`.
pub fn square_iswall_inner(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square is an outer wall (generation)
/// Port of `src/cave-square.c:square_iswall_outer:513-516`.
pub fn square_iswall_outer(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square is a solid wall (generation)
/// Port of `src/cave-square.c:square_iswall_solid:521-524`.
pub fn square_iswall_solid(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square has monster restrictions (generation)
/// Port of `src/cave-square.c:square_ismon_restrict:529-532`.
pub fn square_ismon_restrict(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square can't be teleported from by the player
/// Port of `src/cave-square.c:square_isno_teleport:537-540`.
pub fn square_isno_teleport(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square can't be magically mapped by the player
/// Port of `src/cave-square.c:square_isno_map:545-548`.
pub fn square_isno_map(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square can't be detected by player ESP
/// Port of `src/cave-square.c:square_isno_esp:553-556`.
pub fn square_isno_esp(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square is marked for projection processing
/// Port of `src/cave-square.c:square_isproject:561-564`.
pub fn square_isproject(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square has been detected for traps
/// Port of `src/cave-square.c:square_isdtrap:569-572`.
pub fn square_isdtrap(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if cave square is inappropriate to place stairs
/// Port of `src/cave-square.c:square_isno_stairs:577-580`.
pub fn square_isno_stairs(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is open (a floor square not occupied by a monster).
/// Port of `src/cave-square.c:square_isopen:596-598`.
pub fn square_isopen(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is empty (an open square without any items).
/// Port of `src/cave-square.c:square_isempty:603-607`.
pub fn square_isempty(
    game_data: &mut crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is empty (an open square without any items).
/// Port of `src/cave-square.c:square_isarrivable:612-620`.
pub fn square_isarrivable(
    game_data: &mut crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is an untrapped floor square without items.
/// Port of `src/cave-square.c:square_canputitem:625-629`.
pub fn square_canputitem(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square can be dug: this includes rubble and non-permanent walls.
/// Port of `src/cave-square.c:square_isdiggable:634-638`.
pub fn square_isdiggable(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a floor with no traps.
/// Port of `src/cave-square.c:square_iswebbable:643-646`.
pub fn square_iswebbable(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if a monster can walk through the tile.
///
/// This is needed for polymorphing. A monster may be on a feature that isn't
/// an empty space, causing problems when it is replaced with a new monster.
/// Port of `src/cave-square.c:square_is_monster_walkable:654-658`.
pub fn square_is_monster_walkable(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is passable by the player.
/// Port of `src/cave-square.c:square_ispassable:663-666`.
pub fn square_ispassable(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if any projectable can pass through the square.
/// Port of `src/cave-square.c:square_isprojectable:671-674`.
pub fn square_isprojectable(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square could be used as a feeling square.
/// Port of `src/cave-square.c:square_allowsfeel:679-681`.
pub fn square_allowsfeel(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square allows line-of-sight.
/// Port of `src/cave-square.c:square_allowslos:686-689`.
pub fn square_allowslos(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a permanent wall or one of the "stronger" walls.
///
/// The stronger walls are granite, magma and quartz. This excludes things like
/// secret doors and rubble.
/// Port of `src/cave-square.c:square_isstrongwall:697-700`.
pub fn square_isstrongwall(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the cave square is internally lit.
/// Port of `src/cave-square.c:square_isbright:705-708`.
pub fn square_isbright(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the cave square is fire-based.
/// Port of `src/cave-square.c:square_isfiery:713-716`.
pub fn square_isfiery(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the cave square is lit.
/// Port of `src/cave-square.c:square_islit:721-724`.
pub fn square_islit(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the cave square can damage the inhabitant - only lava so far
/// Port of `src/cave-square.c:square_isdamaging:729-732`.
pub fn square_isdamaging(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the cave square doesn't allow monster flow information.
/// Port of `src/cave-square.c:square_isnoflow:737-740`.
pub fn square_isnoflow(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the cave square doesn't carry player scent.
/// Port of `src/cave-square.c:square_isnoscent:745-748`.
pub fn square_isnoscent(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Port of `src/cave-square.c:square_iswarded:750-754`.
pub fn square_iswarded(
    game_data: &mut crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Port of `src/cave-square.c:square_isdecoyed:756-760`.
pub fn square_isdecoyed(
    game_data: &mut crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Port of `src/cave-square.c:square_iswebbed:762-766`.
pub fn square_iswebbed(
    game_data: &mut crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Port of `src/cave-square.c:square_seemslikewall:768-771`.
pub fn square_seemslikewall(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Port of `src/cave-square.c:square_isinteresting:773-777`.
pub fn square_isinteresting(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a closed, locked door.
/// Port of `src/cave-square.c:square_islockeddoor:782-785`.
pub fn square_islockeddoor(
    game_data: &mut crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a closed, unlocked door.
/// Port of `src/cave-square.c:square_isunlockeddoor:790-793`.
pub fn square_isunlockeddoor(
    game_data: &mut crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if there is a player trap (known or unknown) in this square.
/// Port of `src/cave-square.c:square_isplayertrap:798-801`.
pub fn square_isplayertrap(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if there is a visible trap in this square.
/// Port of `src/cave-square.c:square_isvisibletrap:806-810`.
pub fn square_isvisibletrap(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is an unknown player trap (it will appear as a floor tile)
/// Port of `src/cave-square.c:square_issecrettrap:814-817`.
pub fn square_issecrettrap(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a known, disabled player trap.
/// Port of `src/cave-square.c:square_isdisabledtrap:822-826`.
pub fn square_isdisabledtrap(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// True if the square is a known, disarmable player trap.
/// Port of `src/cave-square.c:square_isdisarmabletrap:831-835`.
pub fn square_isdisarmabletrap(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Checks if a square is at the (inner) edge of a trap detect area
/// Port of `src/cave-square.c:square_dtrap_edge:840-860`.
pub fn square_dtrap_edge(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Determine if a given location may be "destroyed"
///
/// Used by destruction spells, and for placing stairs, etc.
/// Port of `src/cave-square.c:square_changeable:867-883`.
pub fn square_changeable(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Checks if a square is thought by the player to block projections
/// Port of `src/cave-square.c:square_isbelievedwall:903-911`.
pub fn square_isbelievedwall(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Checks if a square is known by the player to be passable
/// Port of `src/cave-square.c:square_isknownpassable:917-923`.
pub fn square_isknownpassable(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Checks if a square is in a cul-de-sac
/// Port of `src/cave-square.c:square_suits_stairs_well:928-933`.
pub fn square_suits_stairs_well(
    game_data: &mut crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Checks if a square is in a corridor
/// Port of `src/cave-square.c:square_suits_stairs_ok:938-943`.
pub fn square_suits_stairs_ok(
    game_data: &mut crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Checks if a square is appropriate for placing a summoned creature.
/// Port of `src/cave-square.c:square_allows_summon:948-952`.
pub fn square_allows_summon(
    game_data: &mut crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> bool {
    todo!()
}
/// Port of `src/cave-square.c:square_feat:968-972`.
pub fn square_feat<'a>(
    game_data: &'a mut crate::types::state::GameData,
    c: Option<
        &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> Option<&'a mut crate::types::cave::Feature> {
    todo!()
}
/// Get a monster on the current level by its position.
/// Port of `src/cave-square.c:square_monster:983-992`.
pub fn square_monster(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> Option<&mut crate::mon::types::Monster> {
    todo!()
}
/// Get the top object of a pile on the current level by its position.
/// Port of `src/cave-square.c:square_object:997-1000`.
pub fn square_object(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> Option<&mut crate::obj::types::Object> {
    todo!()
}
/// Get the first (and currently only) trap in a position on the current level.
/// Port of `src/cave-square.c:square_trap:1005-1009`.
pub fn square_trap(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> Option<&mut crate::types::trap::Trap> {
    todo!()
}
/// Return true if the given object is on the floor at this grid
/// Port of `src/cave-square.c:square_holds_object:1014-1017`.
pub fn square_holds_object(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    obj: Option<&mut crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Excise an object from a floor pile, leaving it orphaned.
/// Port of `src/cave-square.c:square_excise_object:1022-1025`.
pub fn square_excise_object(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Excise an entire floor pile.
/// Port of `src/cave-square.c:square_excise_pile:1030-1035`.
pub fn square_excise_pile(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Remove all imagined objects from a floor pile.
///
/// \param p_c is the chunk for a player's point of view which will be tested
/// for the imagined objects.
/// \param c is the chunk (typically cave) which holds the orphaned objects
/// corresponding to the imagined objects in p_c.
/// \param grid is the grid to check for imagined objects.
///
/// If calling square_excise_pile() on p_c it will necessary to call this
/// function first to avoid leaving dangling references (via the known pointer
/// in orphaned objects within c's object list).
/// Port of `src/cave-square.c:square_excise_all_imagined:1050-1074`.
pub fn square_excise_all_imagined(
    paths: &crate::types::state::Paths,
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p_c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Excise an object from a floor pile and delete it while doing the other
/// necessary bookkeeping.  Normally, this is only called for the chunk
/// representing the true nature of the environment and not the one
/// representing the player's view of it.  If do_note is true, call
/// square_note_spot().  If do_light is true, call square_light_spot().
/// Unless calling this on the player's view, those both would be true
/// except as an optimization/simplification when the caller would call
/// square_note_spot()/square_light_spot() anyways or knows that those aren't
/// necessary.
/// Port of `src/cave-square.c:square_delete_object:1087-1099`.
pub fn square_delete_object(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    obj: Option<&mut crate::obj::types::Object>,
    do_note: bool,
    do_light: bool,
) {
    todo!()
}
/// Sense the existence of objects on a grid in the current level
///
/// If pred is not NULL, only modify an object, o, if (*pred)(o) is true.
/// Port of `src/cave-square.c:square_sense_pile:1141-1156`.
pub fn square_sense_pile(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    pred: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
) {
    todo!()
}
/// Update the player's knowledge of the objects on a grid in the current level
///
/// If pred is not NULL, only modify an object, o, if (*pred)(o) is true.
/// Port of `src/cave-square.c:square_know_pile:1163-1186`.
pub fn square_know_pile(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    pred: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
) {
    todo!()
}
/// Return how many cardinal directions around a grid contain walls.
///
/// \param c current chunk
/// \param grid is the location in c to examine
/// \return the number of walls
/// Port of `src/cave-square.c:square_num_walls_adjacent:1196-1207`.
pub fn square_num_walls_adjacent(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> i32 {
    todo!()
}
/// Return how many diagonal directions around a grid contain walls.
/// \param c current chunk
/// \param grid is the location in c to examine
/// \return the number of walls
/// Port of `src/cave-square.c:square_num_walls_diagonal:1215-1226`.
pub fn square_num_walls_diagonal(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> i32 {
    todo!()
}
/// Set the terrain type for a square.
///
/// This should be the only function that sets terrain, apart from the savefile
/// loading code.
/// Port of `src/cave-square.c:square_set_feat:1235-1268`.
pub fn square_set_feat(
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
    grid: crate::types::misc::Loc,
    feat: i32,
) {
    todo!()
}
/// Set the occupying monster for a square.
/// Port of `src/cave-square.c:square_set_mon:1282-1285`.
pub fn square_set_mon(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    midx: i32,
) {
    todo!()
}
/// Set the (first) object for a square.
/// Port of `src/cave-square.c:square_set_obj:1290-1293`.
pub fn square_set_obj(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Set the (first) trap for a square.
/// Port of `src/cave-square.c:square_set_trap:1298-1301`.
pub fn square_set_trap(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    trap: Option<&mut crate::types::trap::Trap>,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_add_trap:1303-1307`.
pub fn square_add_trap(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_add_glyph:1309-1328`.
pub fn square_add_glyph(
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
    grid: crate::types::misc::Loc,
    r#type: i32,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_add_web:1330-1334`.
pub fn square_add_web(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_add_door:1336-1338`.
pub fn square_add_door(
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
    grid: crate::types::misc::Loc,
    closed: bool,
) {
    todo!()
}
/// Feature modifiers
/// Port of `src/cave-square.c:square_open_door:1340-1348`.
pub fn square_open_door(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_close_door:1350-1354`.
pub fn square_close_door(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_smash_door:1356-1364`.
pub fn square_smash_door(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_unlock_door:1366-1369`.
pub fn square_unlock_door(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_destroy_door:1371-1378`.
pub fn square_destroy_door(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_destroy_trap:1380-1383`.
pub fn square_destroy_trap(
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_disable_trap:1385-1389`.
pub fn square_disable_trap(
    player: &mut crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_destroy_decoy:1391-1401`.
pub fn square_destroy_decoy(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_tunnel_wall:1403-1406`.
pub fn square_tunnel_wall(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_destroy_wall:1408-1411`.
pub fn square_destroy_wall(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_smash_wall:1413-1446`.
pub fn square_smash_wall(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_destroy:1448-1460`.
pub fn square_destroy(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_earthquake:1462-1478`.
pub fn square_earthquake(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Add visible treasure to a mineral square.
/// Port of `src/cave-square.c:square_upgrade_mineral:1483-1489`.
pub fn square_upgrade_mineral(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_destroy_rubble:1491-1494`.
pub fn square_destroy_rubble(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_force_floor:1496-1498`.
pub fn square_force_floor(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Note that this returns the STORE_ index, which is one less than shopnum
/// Port of `src/cave-square.c:square_shopnum:1501-1505`.
pub fn square_shopnum(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> i32 {
    todo!()
}
/// Port of `src/cave-square.c:square_digging:1507-1511`.
pub fn square_digging(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> i32 {
    todo!()
}
/// Return the name for the terrain in a grid.  Accounts for the fact that
/// some terrain mimics another terrain.
///
/// \param c Is the chunk to use.  Usually it is the player's version of the
/// chunk.
/// \param grid Is the grid to use.
/// Port of `src/cave-square.c:square_apparent_name:1521-1526`.
pub fn square_apparent_name<'a>(
    game_data: &'a mut crate::types::state::GameData,
    c: Option<
        &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Return the prefix, appropriate for describing looking at the grid in
/// question, for the name returned by square_name().
///
/// \param c Is the chunk to use.  Usually it is the player's version of the
/// chunk.
/// \param grid Is the grid to use.
///
/// The prefix is usually an indefinite article.  It may be an empty string.
/// Port of `src/cave-square.c:square_apparent_look_prefix:1538-1544`.
pub fn square_apparent_look_prefix<'a>(
    game_data: &'a mut crate::types::state::GameData,
    c: Option<
        &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Return a preposition, appropriate for describing the grid the viewer is on,
/// for the name returned by square_name().  May return an empty string when
/// the name doesn't require a preposition.
///
/// \param c Is the chunk to use.  Usually it is the player's version of the
/// chunk.
/// \param grid Is the grid to use.
/// Port of `src/cave-square.c:square_apparent_look_in_preposition:1555-1560`.
pub fn square_apparent_look_in_preposition<'a>(
    game_data: &'a mut crate::types::state::GameData,
    c: Option<
        &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Memorize the terrain
/// Port of `src/cave-square.c:square_memorize:1563-1566`.
pub fn square_memorize(
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Forget the terrain
/// Port of `src/cave-square.c:square_forget:1569-1572`.
pub fn square_forget(
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_mark:1574-1576`.
pub fn square_mark(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/cave-square.c:square_unmark:1578-1580`.
pub fn square_unmark(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
