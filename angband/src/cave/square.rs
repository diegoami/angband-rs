#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_off, flag_on};
use crate::base::types::loc_sum;
use crate::cave::trap::{
    lookup_trap, place_trap, square_door_power, square_remove_all_traps_of_type,
    square_set_door_lock, square_set_trap_timeout, square_trap_flag, square_trap_specific,
    square_trap_timeout,
};
use crate::cave::{next_grid, object_chain};
use crate::game::message::msg;
use crate::list::player_timed::TMD_BLIND;
use crate::list::square_flags::*;
use crate::list::terrain::*;
use crate::list::terrain_flags::*;
use crate::list::trap_flags::{TRF_TRAP, TRF_VISIBLE};
use crate::mon::types::Monster;
use crate::obj::knowledge::{object_see, object_sense, object_touch};
use crate::obj::pile::{object_delete, object_pile_free, pile_excise};
use crate::obj::types::{Object, ObjectLocation, OBJ_NOTICE_IMAGINED};
use crate::player::types::{ChunkId, Player};
use crate::types::cave::{
    Chunk, Feature, Square, DIR_E, DIR_N, DIR_NE, DIR_NW, DIR_S, DIR_SE, DIR_SW, DIR_W,
    SQUARE_SIZE, TF_SIZE,
};
use crate::types::misc::{Loc, ObjectContainer, ObjectId, ObjectRef};
use crate::types::slots::LinkCursor;
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng};
use crate::types::trap::{Trap, GLYPH_DECOY, GLYPH_WARDING};
use std::ffi::CStr;

fn grid_in_bounds(chunk: &Chunk<Object, Monster>, grid: Loc) -> bool {
    (0..chunk.width).contains(&grid.x) && (0..chunk.height).contains(&grid.y)
}

/// Check whether the grid is inside the declared rectangle.
/// Port of `src/cave-square.c:square_in_bounds:886-891`.
pub fn square_in_bounds(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    grid_in_bounds(c, grid)
}

/// Check whether the grid is inside the rectangle and off its border.
/// Port of `src/cave-square.c:square_in_bounds_fully:893-898`.
pub fn square_in_bounds_fully(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    grid_in_bounds(c, grid)
        && grid.x > 0
        && grid.x < c.width - 1
        && grid.y > 0
        && grid.y < c.height - 1
}

/// Borrow a stored square at an in-bounds grid.
/// Port of `src/cave-square.c:square:962-966`.
pub fn square(c: &Chunk<Object, Monster>, grid: Loc) -> Option<&Square> {
    if !grid_in_bounds(c, grid) {
        return None;
    }
    c.squares.get(grid.y as usize)?.get(grid.x as usize)
}

/// Read the stored light value of a valid grid.
/// Port of `src/cave-square.c:square_light:974-978`.
pub fn square_light(c: &Chunk<Object, Monster>, grid: Loc) -> i32 {
    at(c, grid).light
}

/// `square(c, grid)` after the C's own `assert(square_in_bounds(c, grid))`:
/// the stored square. A grid outside the chunk is a violated invariant.
fn at(c: &Chunk<Object, Monster>, grid: Loc) -> &Square {
    square(c, grid).expect("a stored square")
}

/// `square(c, grid)` for change, after the C's own bounds assertion.
fn at_mut(c: &mut Chunk<Object, Monster>, grid: Loc) -> &mut Square {
    assert!(grid_in_bounds(c, grid), "a stored square");
    &mut c.squares[grid.y as usize][grid.x as usize]
}

/// Borrow the pile head and its chunk's object slots together. The slots
/// belong to the same chunk that owns the head.
pub(crate) fn square_pile_mut(
    c: &mut Chunk<Object, Monster>,
    grid: Loc,
) -> Option<(&mut Option<ObjectId>, &mut [Option<Object>])> {
    if !grid_in_bounds(c, grid) {
        return None;
    }
    let head = &mut c
        .squares
        .get_mut(grid.y as usize)?
        .get_mut(grid.x as usize)?
        .obj;
    Some((head, &mut c.objects))
}

/// `square(c, grid)->feat` as the `int` the feature predicates take.
fn feature_of(c: &Chunk<Object, Monster>, grid: Loc) -> i32 {
    i32::from(at(c, grid).feat)
}

/// `tf_has(f_info[feat].flags, flag)` (`cave.h:tf_has`).
fn tf_has(game_data: &GameData, feat: i32, flag: i32) -> bool {
    flag_has(&game_data.features[feat as usize].flags, TF_SIZE, flag)
}

/// `sqinfo_has(square(c, grid)->info, flag)` (`cave.h:sqinfo_has`).
fn sqinfo_has(c: &Chunk<Object, Monster>, grid: Loc, flag: i32) -> bool {
    flag_has(&at(c, grid).info, SQUARE_SIZE, flag)
}

/// True if the square is a magma wall.
/// Port of `src/cave-square.c:feat_is_magma:43-46`.
pub fn feat_is_magma(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_MAGMA)
}

/// True if the square is a quartz wall.
/// Port of `src/cave-square.c:feat_is_quartz:51-54`.
pub fn feat_is_quartz(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_QUARTZ)
}

/// True if the square is a granite wall.
/// Port of `src/cave-square.c:feat_is_granite:59-62`.
pub fn feat_is_granite(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_GRANITE)
}

/// True if the square is a mineral wall with treasure (magma/quartz).
/// Port of `src/cave-square.c:feat_is_treasure:67-70`.
pub fn feat_is_treasure(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_GOLD)
}

/// True if the feature is a solid wall (not rubble).
/// Port of `src/cave-square.c:feat_is_wall:75-78`.
pub fn feat_is_wall(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_WALL)
}

/// True if the feature is a floor.
/// Port of `src/cave-square.c:feat_is_floor:83-86`.
pub fn feat_is_floor(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_FLOOR)
}

/// True if the feature can hold a trap.
/// Port of `src/cave-square.c:feat_is_trap_holding:91-94`.
pub fn feat_is_trap_holding(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_TRAP)
}

/// True if the feature can hold an object.
/// Port of `src/cave-square.c:feat_is_object_holding:99-102`.
pub fn feat_is_object_holding(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_OBJECT)
}

/// True if a monster can walk through the feature.
/// Port of `src/cave-square.c:feat_is_monster_walkable:107-110`.
pub fn feat_is_monster_walkable(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_PASSABLE)
}

/// True if the feature is a shop entrance.
/// Port of `src/cave-square.c:feat_is_shop:115-118`.
pub fn feat_is_shop(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_SHOP)
}

/// True if the feature allows line-of-sight.
/// Port of `src/cave-square.c:feat_is_los:123-126`.
pub fn feat_is_los(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_LOS)
}

/// True if the feature is passable by the player.
/// Port of `src/cave-square.c:feat_is_passable:131-134`.
pub fn feat_is_passable(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_PASSABLE)
}

/// True if any projectable can pass through the feature.
/// Port of `src/cave-square.c:feat_is_projectable:139-142`.
pub fn feat_is_projectable(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_PROJECT)
}

/// True if the feature can be lit by light sources.
/// Port of `src/cave-square.c:feat_is_torch:147-150`.
pub fn feat_is_torch(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_TORCH)
}

/// True if the feature is internally lit.
/// Port of `src/cave-square.c:feat_is_bright:155-158`.
pub fn feat_is_bright(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_BRIGHT)
}

/// True if the feature is internally lit.
/// Port of `src/cave-square.c:feat_is_fiery:163-166`.
pub fn feat_is_fiery(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_FIERY)
}

/// True if the feature doesn't carry monster flow information.
/// Port of `src/cave-square.c:feat_is_no_flow:171-174`.
pub fn feat_is_no_flow(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_NO_FLOW)
}

/// True if the feature doesn't carry player scent.
/// Port of `src/cave-square.c:feat_is_no_scent:179-182`.
pub fn feat_is_no_scent(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_NO_SCENT)
}

/// True if the feature should have smooth boundaries (for dungeon generation).
/// Port of `src/cave-square.c:feat_is_smooth:187-190`.
pub fn feat_is_smooth(game_data: &GameData, feat: i32) -> bool {
    tf_has(game_data, feat, TF_SMOOTH)
}

/// True if the square is normal open floor.
/// Port of `src/cave-square.c:square_isfloor:211-214`.
pub fn square_isfloor(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_floor(game_data, feature_of(c, grid))
}

/// True if the square can hold a trap.
/// Port of `src/cave-square.c:square_istrappable:219-222`.
pub fn square_istrappable(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_trap_holding(game_data, feature_of(c, grid))
}

/// True if the square can hold an object.
/// Port of `src/cave-square.c:square_isobjectholding:227-230`.
pub fn square_isobjectholding(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_object_holding(game_data, feature_of(c, grid))
}

/// True if the square is a normal granite rock wall.
/// Port of `src/cave-square.c:square_isrock:235-239`.
pub fn square_isrock(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    let feat = feature_of(c, grid);
    tf_has(game_data, feat, TF_GRANITE) && !tf_has(game_data, feat, TF_DOOR_ANY)
}

/// True if the square is granite.
/// Port of `src/cave-square.c:square_isgranite:244-247`.
pub fn square_isgranite(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_granite(game_data, feature_of(c, grid))
}

/// True if the square is a permanent wall.
/// Port of `src/cave-square.c:square_isperm:252-256`.
pub fn square_isperm(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    let feat = feature_of(c, grid);
    tf_has(game_data, feat, TF_PERMANENT) && tf_has(game_data, feat, TF_ROCK)
}

/// True if the square is a magma wall.
/// Port of `src/cave-square.c:square_ismagma:261-264`.
pub fn square_ismagma(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_magma(game_data, feature_of(c, grid))
}

/// True if the square is a quartz wall.
/// Port of `src/cave-square.c:square_isquartz:269-272`.
pub fn square_isquartz(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_quartz(game_data, feature_of(c, grid))
}

/// True if the square is a mineral wall (magma/quartz/granite).
/// Port of `src/cave-square.c:square_ismineral:277-281`.
pub fn square_ismineral(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_isrock(game_data, c, grid)
        || square_ismagma(game_data, c, grid)
        || square_isquartz(game_data, c, grid)
}

/// Port of `src/cave-square.c:square_hasgoldvein:283-286`.
pub fn square_hasgoldvein(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    tf_has(game_data, feature_of(c, grid), TF_GOLD)
}

/// True if the square is rubble.
/// Port of `src/cave-square.c:square_isrubble:291-295`.
pub fn square_isrubble(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    let feat = feature_of(c, grid);
    !tf_has(game_data, feat, TF_WALL) && tf_has(game_data, feat, TF_ROCK)
}

/// True if the square is a hidden secret door.
///
/// These squares appear as if they were granite--when detected a secret door
/// is replaced by a closed door.
/// Port of `src/cave-square.c:square_issecretdoor:303-307`.
pub fn square_issecretdoor(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    let feat = feature_of(c, grid);
    tf_has(game_data, feat, TF_DOOR_ANY) && tf_has(game_data, feat, TF_ROCK)
}

/// True if the square is an open door.
/// Port of `src/cave-square.c:square_isopendoor:312-315`.
pub fn square_isopendoor(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    tf_has(game_data, feature_of(c, grid), TF_CLOSABLE)
}

/// True if the square is a closed door (possibly locked or jammed).
/// Port of `src/cave-square.c:square_iscloseddoor:320-324`.
pub fn square_iscloseddoor(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    tf_has(game_data, feature_of(c, grid), TF_DOOR_CLOSED)
}

/// Port of `src/cave-square.c:square_isbrokendoor:326-332`.
pub fn square_isbrokendoor(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    let feat = feature_of(c, grid);
    tf_has(game_data, feat, TF_DOOR_ANY)
        && tf_has(game_data, feat, TF_PASSABLE)
        && !tf_has(game_data, feat, TF_CLOSABLE)
}

/// True if the square is a door.
///
/// This includes open, closed, and hidden doors.
/// Port of `src/cave-square.c:square_isdoor:339-343`.
pub fn square_isdoor(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    tf_has(game_data, feature_of(c, grid), TF_DOOR_ANY)
}

/// True if square is any stair
/// Port of `src/cave-square.c:square_isstairs:348-352`.
pub fn square_isstairs(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    tf_has(game_data, feature_of(c, grid), TF_STAIR)
}

/// True if square is an up stair.
/// Port of `src/cave-square.c:square_isupstairs:357-361`.
pub fn square_isupstairs(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    tf_has(game_data, feature_of(c, grid), TF_UPSTAIR)
}

/// True if square is a down stair.
/// Port of `src/cave-square.c:square_isdownstairs:366-370`.
pub fn square_isdownstairs(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    tf_has(game_data, feature_of(c, grid), TF_DOWNSTAIR)
}

/// True if the square is a shop entrance.
/// Port of `src/cave-square.c:square_isshop:375-378`.
pub fn square_isshop(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_shop(game_data, feature_of(c, grid))
}

/// True if the square contains the player
/// Port of `src/cave-square.c:square_isplayer:383-385`.
pub fn square_isplayer(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    at(c, grid).mon < 0
}

/// True if the square contains the player or a monster
/// Port of `src/cave-square.c:square_isoccupied:390-392`.
pub fn square_isoccupied(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    at(c, grid).mon != 0
}

/// The chunk a `ChunkId` names in the C's own terms: a chunk the functions
/// dereference unconditionally.
fn level(game_state: &GameState, c: ChunkId) -> &Chunk<Object, Monster> {
    game_state.chunk(c).expect("a chunk of the game")
}

/// True if the player knows the terrain of the square
/// Port of `src/cave-square.c:square_isknown:397-401`.
pub fn square_isknown(game_state: &GameState, player: &Player, c: ChunkId, grid: Loc) -> bool {
    if Some(c) != game_state.cave && Some(c) != player.cave {
        return false;
    }
    let Some(known) = player.cave else {
        return false;
    };
    at(level(game_state, known), grid).feat != u8::try_from(FEAT_NONE).unwrap()
}

/// True if the player's knowledge of the terrain of the square is wrong
/// or missing
/// Port of `src/cave-square.c:square_ismemorybad:407-410`.
pub fn square_ismemorybad(game_state: &GameState, player: &Player, c: ChunkId, grid: Loc) -> bool {
    if !square_isknown(game_state, player, c, grid) {
        return true;
    }
    let known = level(game_state, player.cave.expect("the player's chunk"));
    let cave = level(game_state, game_state.cave.expect("a level in play"));
    at(known, grid).feat != at(cave, grid).feat
}

/// True if the square is marked
/// Port of `src/cave-square.c:square_ismark:423-426`.
pub fn square_ismark(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_MARK)
}

/// True if the square is lit
/// Port of `src/cave-square.c:square_isglow:431-434`.
pub fn square_isglow(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_GLOW)
}

/// True if the square is part of a vault.
///
/// This doesn't say what kind of square it is, just that it is part of a vault.
/// Port of `src/cave-square.c:square_isvault:441-444`.
pub fn square_isvault(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_VAULT)
}

/// True if the square is part of a room.
/// Port of `src/cave-square.c:square_isroom:449-452`.
pub fn square_isroom(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_ROOM)
}

/// True if the square has been seen by the player
/// Port of `src/cave-square.c:square_isseen:457-460`.
pub fn square_isseen(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_SEEN)
}

/// True if the cave square is currently viewable by the player
/// Port of `src/cave-square.c:square_isview:465-468`.
pub fn square_isview(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_VIEW)
}

/// True if the cave square was seen before the current update
/// Port of `src/cave-square.c:square_wasseen:473-476`.
pub fn square_wasseen(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_WASSEEN)
}

/// True if cave square is a feeling trigger square
/// Port of `src/cave-square.c:square_isfeel:481-484`.
pub fn square_isfeel(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_FEEL)
}

/// True if the square has a known trap
/// Port of `src/cave-square.c:square_istrap:489-492`.
pub fn square_istrap(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_TRAP)
}

/// True if the square has an unknown trap
/// Port of `src/cave-square.c:square_isinvis:497-500`.
pub fn square_isinvis(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_INVIS)
}

/// True if cave square is an inner wall (generation)
/// Port of `src/cave-square.c:square_iswall_inner:505-508`.
pub fn square_iswall_inner(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_WALL_INNER)
}

/// True if cave square is an outer wall (generation)
/// Port of `src/cave-square.c:square_iswall_outer:513-516`.
pub fn square_iswall_outer(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_WALL_OUTER)
}

/// True if cave square is a solid wall (generation)
/// Port of `src/cave-square.c:square_iswall_solid:521-524`.
pub fn square_iswall_solid(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_WALL_SOLID)
}

/// True if cave square has monster restrictions (generation)
/// Port of `src/cave-square.c:square_ismon_restrict:529-532`.
pub fn square_ismon_restrict(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_MON_RESTRICT)
}

/// True if cave square can't be teleported from by the player
/// Port of `src/cave-square.c:square_isno_teleport:537-540`.
pub fn square_isno_teleport(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_NO_TELEPORT)
}

/// True if cave square can't be magically mapped by the player
/// Port of `src/cave-square.c:square_isno_map:545-548`.
pub fn square_isno_map(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_NO_MAP)
}

/// True if cave square can't be detected by player ESP
/// Port of `src/cave-square.c:square_isno_esp:553-556`.
pub fn square_isno_esp(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_NO_ESP)
}

/// True if cave square is marked for projection processing
/// Port of `src/cave-square.c:square_isproject:561-564`.
pub fn square_isproject(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_PROJECT)
}

/// True if cave square has been detected for traps
/// Port of `src/cave-square.c:square_isdtrap:569-572`.
pub fn square_isdtrap(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_DTRAP)
}

/// True if cave square is inappropriate to place stairs
/// Port of `src/cave-square.c:square_isno_stairs:577-580`.
pub fn square_isno_stairs(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    sqinfo_has(c, grid, SQUARE_NO_STAIRS)
}

/// True if the square is open (a floor square not occupied by a monster).
/// Port of `src/cave-square.c:square_isopen:596-598`.
pub fn square_isopen(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_isfloor(game_data, c, grid) && at(c, grid).mon == 0
}

/// True if the square is empty (an open square without any items).
/// Port of `src/cave-square.c:square_isempty:603-607`.
pub fn square_isempty(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    if square_isplayertrap(c, grid) {
        return false;
    }
    if square_iswebbed(game_data, c, grid) {
        return false;
    }
    square_isopen(game_data, c, grid) && square_object(c, grid).is_none()
}

/// True if the square is empty (an open square without any items).
/// Port of `src/cave-square.c:square_isarrivable:612-620`.
pub fn square_isarrivable(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    if at(c, grid).mon != 0 {
        return false;
    }
    if square_isplayertrap(c, grid) {
        return false;
    }
    if square_iswebbed(game_data, c, grid) {
        return false;
    }
    if square_isfloor(game_data, c, grid) {
        return true;
    }
    if square_isstairs(game_data, c, grid) {
        return true;
    }
    // maybe allow open doors or suchlike?
    false
}

/// True if the square is an untrapped floor square without items.
/// Port of `src/cave-square.c:square_canputitem:625-629`.
pub fn square_canputitem(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    if !square_isobjectholding(game_data, c, grid) {
        return false;
    }
    if square_istrap(c, grid) {
        return false;
    }
    square_object(c, grid).is_none()
}

/// True if the square can be dug: this includes rubble and non-permanent walls.
/// Port of `src/cave-square.c:square_isdiggable:634-638`.
pub fn square_isdiggable(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_ismineral(game_data, c, grid)
        || square_issecretdoor(game_data, c, grid)
        || square_isrubble(game_data, c, grid)
}

/// True if the square is a floor with no traps.
/// Port of `src/cave-square.c:square_iswebbable:643-646`.
pub fn square_iswebbable(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    if square_trap(c, grid).is_some() {
        return false;
    }
    square_isfloor(game_data, c, grid)
}

/// True if a monster can walk through the tile.
///
/// This is needed for polymorphing. A monster may be on a feature that isn't
/// an empty space, causing problems when it is replaced with a new monster.
/// Port of `src/cave-square.c:square_is_monster_walkable:654-658`.
pub fn square_is_monster_walkable(
    game_data: &GameData,
    c: &Chunk<Object, Monster>,
    grid: Loc,
) -> bool {
    feat_is_monster_walkable(game_data, feature_of(c, grid))
}

/// True if the square is passable by the player.
/// Port of `src/cave-square.c:square_ispassable:663-666`.
pub fn square_ispassable(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_passable(game_data, feature_of(c, grid))
}

/// True if any projectable can pass through the square.
/// Port of `src/cave-square.c:square_isprojectable:671-674`.
pub fn square_isprojectable(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    if !square_in_bounds(c, grid) {
        return false;
    }
    feat_is_projectable(game_data, feature_of(c, grid))
}

/// True if the square could be used as a feeling square.
/// Port of `src/cave-square.c:square_allowsfeel:679-681`.
pub fn square_allowsfeel(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_ispassable(game_data, c, grid) && !square_isdamaging(game_data, c, grid)
}

/// True if the square allows line-of-sight.
/// Port of `src/cave-square.c:square_allowslos:686-689`.
pub fn square_allowslos(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_los(game_data, feature_of(c, grid))
}

/// True if the square is a permanent wall or one of the "stronger" walls.
///
/// The stronger walls are granite, magma and quartz. This excludes things like
/// secret doors and rubble.
/// Port of `src/cave-square.c:square_isstrongwall:697-700`.
pub fn square_isstrongwall(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_ismineral(game_data, c, grid) || square_isperm(game_data, c, grid)
}

/// True if the cave square is internally lit.
/// Port of `src/cave-square.c:square_isbright:705-708`.
pub fn square_isbright(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_bright(game_data, feature_of(c, grid))
}

/// True if the cave square is fire-based.
/// Port of `src/cave-square.c:square_isfiery:713-716`.
pub fn square_isfiery(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_fiery(game_data, feature_of(c, grid))
}

/// True if the cave square is lit.
/// Port of `src/cave-square.c:square_islit:721-724`.
pub fn square_islit(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_light(c, grid) > 0
}

/// True if the cave square can damage the inhabitant - only lava so far
/// Port of `src/cave-square.c:square_isdamaging:729-732`.
pub fn square_isdamaging(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_fiery(game_data, feature_of(c, grid))
}

/// True if the cave square doesn't allow monster flow information.
/// Port of `src/cave-square.c:square_isnoflow:737-740`.
pub fn square_isnoflow(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_no_flow(game_data, feature_of(c, grid))
}

/// True if the cave square doesn't carry player scent.
/// Port of `src/cave-square.c:square_isnoscent:745-748`.
pub fn square_isnoscent(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    feat_is_no_scent(game_data, feature_of(c, grid))
}

/// Port of `src/cave-square.c:square_iswarded:750-754`.
pub fn square_iswarded(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    let rune = lookup_trap(game_data, Some(c"glyph of warding")).expect("a glyph of warding kind");
    square_trap_specific(c, grid, rune.tidx)
}

/// Port of `src/cave-square.c:square_isdecoyed:756-760`.
pub fn square_isdecoyed(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    let glyph = lookup_trap(game_data, Some(c"decoy")).expect("a decoy kind");
    square_trap_specific(c, grid, glyph.tidx)
}

/// Port of `src/cave-square.c:square_iswebbed:762-766`.
pub fn square_iswebbed(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    let web = lookup_trap(game_data, Some(c"web")).expect("a web kind");
    square_trap_specific(c, grid, web.tidx)
}

/// Port of `src/cave-square.c:square_seemslikewall:768-771`.
pub fn square_seemslikewall(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    tf_has(game_data, feature_of(c, grid), TF_ROCK)
}

/// Port of `src/cave-square.c:square_isinteresting:773-777`.
pub fn square_isinteresting(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    tf_has(game_data, feature_of(c, grid), TF_INTERESTING)
}

/// True if the square is a closed, locked door.
/// Port of `src/cave-square.c:square_islockeddoor:782-785`.
pub fn square_islockeddoor(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_door_power(game_data, c, grid) > 0
}

/// True if the square is a closed, unlocked door.
/// Port of `src/cave-square.c:square_isunlockeddoor:790-793`.
pub fn square_isunlockeddoor(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_iscloseddoor(game_data, c, grid) && square_door_power(game_data, c, grid) == 0
}

/// True if there is a player trap (known or unknown) in this square.
/// Port of `src/cave-square.c:square_isplayertrap:798-801`.
pub fn square_isplayertrap(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_trap_flag(c, grid, TRF_TRAP)
}

/// True if there is a visible trap in this square.
/// Port of `src/cave-square.c:square_isvisibletrap:806-810`.
pub fn square_isvisibletrap(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    /* Look for a visible trap */
    square_trap_flag(c, grid, TRF_VISIBLE)
}

/// True if the square is an unknown player trap (it will appear as a floor tile)
/// Port of `src/cave-square.c:square_issecrettrap:814-817`.
pub fn square_issecrettrap(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    !square_isvisibletrap(c, grid) && square_isplayertrap(c, grid)
}

/// True if the square is a known, disabled player trap.
/// Port of `src/cave-square.c:square_isdisabledtrap:822-826`.
pub fn square_isdisabledtrap(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_isvisibletrap(c, grid) && (square_trap_timeout(c, grid, -1) > 0)
}

/// True if the square is a known, disarmable player trap.
/// Port of `src/cave-square.c:square_isdisarmabletrap:831-835`.
pub fn square_isdisarmabletrap(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    if square_isdisabledtrap(c, grid) {
        return false;
    }
    square_isvisibletrap(c, grid) && square_isplayertrap(c, grid)
}

/// Checks if a square is at the (inner) edge of a trap detect area
/// Port of `src/cave-square.c:square_dtrap_edge:840-860`.
pub fn square_dtrap_edge(c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    /* Check if the square is a dtrap in the first place */
    if !square_isdtrap(c, grid) {
        return false;
    }

    /* Check for non-dtrap adjacent grids */
    for dir in [DIR_S, DIR_E, DIR_N, DIR_W] {
        let next = next_grid(grid, dir);
        if square_in_bounds_fully(c, next) && !square_isdtrap(c, next) {
            return true;
        }
    }

    false
}

/// Determine if a given location may be "destroyed"
///
/// Used by destruction spells, and for placing stairs, etc.
/// Port of `src/cave-square.c:square_changeable:867-883`.
pub fn square_changeable(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    /* Forbid perma-grids */
    if square_isperm(game_data, c, grid)
        || square_isshop(game_data, c, grid)
        || square_isstairs(game_data, c, grid)
    {
        return false;
    }

    /* Check objects */
    for object in object_chain(c, square_object(c, grid)) {
        let object = object.expect("a listed pile object");
        /* Forbid artifact grids */
        if object.artifact.is_some() {
            return false;
        }
    }

    /* Accept */
    true
}

/// Checks if a square is thought by the player to block projections
/// Port of `src/cave-square.c:square_isbelievedwall:903-911`.
pub fn square_isbelievedwall(
    game_data: &GameData,
    game_state: &GameState,
    player: &Player,
    c: ChunkId,
    grid: Loc,
) -> bool {
    // the edge of the world is definitely gonna block things
    if !square_in_bounds_fully(level(game_state, c), grid) {
        return true;
    }
    // if we dont know assume its projectable
    if !square_isknown(game_state, player, c, grid) {
        return false;
    }
    // report what we think (we may be wrong)
    !square_isprojectable(
        game_data,
        level(game_state, player.cave.expect("the player's chunk")),
        grid,
    )
}

/// Checks if a square is known by the player to be passable
/// Port of `src/cave-square.c:square_isknownpassable:917-923`.
pub fn square_isknownpassable(
    game_data: &GameData,
    game_state: &GameState,
    player: &Player,
    c: ChunkId,
    grid: Loc,
) -> bool {
    if !square_isknown(game_state, player, c, grid) {
        return false;
    }

    square_ispassable(
        game_data,
        level(game_state, player.cave.expect("the player's chunk")),
        grid,
    )
}

/// Checks if a square is in a cul-de-sac
/// Port of `src/cave-square.c:square_suits_stairs_well:928-933`.
pub fn square_suits_stairs_well(
    game_data: &GameData,
    c: &Chunk<Object, Monster>,
    grid: Loc,
) -> bool {
    if square_isvault(c, grid) || square_isno_stairs(c, grid) {
        return false;
    }
    (square_num_walls_adjacent(game_data, c, grid) == 3)
        && (square_num_walls_diagonal(game_data, c, grid) == 4)
        && square_isempty(game_data, c, grid)
}

/// Checks if a square is in a corridor
/// Port of `src/cave-square.c:square_suits_stairs_ok:938-943`.
pub fn square_suits_stairs_ok(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    if square_isvault(c, grid) || square_isno_stairs(c, grid) {
        return false;
    }
    (square_num_walls_adjacent(game_data, c, grid) == 2)
        && (square_num_walls_diagonal(game_data, c, grid) == 4)
        && square_isempty(game_data, c, grid)
}

/// Checks if a square is appropriate for placing a summoned creature.
/// Port of `src/cave-square.c:square_allows_summon:948-952`.
pub fn square_allows_summon(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> bool {
    square_isempty(game_data, c, grid)
        && !square_iswarded(game_data, c, grid)
        && !square_isdecoyed(game_data, c, grid)
}

/// Port of `src/cave-square.c:square_feat:968-972`.
pub fn square_feat<'a>(
    game_data: &'a GameData,
    c: &Chunk<Object, Monster>,
    grid: Loc,
) -> Option<&'a Feature> {
    game_data.features.get(feature_of(c, grid) as usize)
}

/// Get a monster on the current level by its position.
/// Port of `src/cave-square.c:square_monster:983-992`.
pub fn square_monster(c: &Chunk<Object, Monster>, grid: Loc) -> Option<&Monster> {
    if !square_in_bounds(c, grid) {
        return None;
    }
    if at(c, grid).mon > 0 {
        let mon = crate::cave::cave_monster(c, i32::from(at(c, grid).mon));
        return mon.filter(|mon| mon.race.is_some());
    }

    None
}

/// Get the top object of a pile on the current level by its position.
/// Port of `src/cave-square.c:square_object:997-1000`.
pub fn square_object(c: &Chunk<Object, Monster>, grid: Loc) -> Option<ObjectId> {
    if !square_in_bounds(c, grid) {
        return None;
    }
    at(c, grid).obj
}

/// Get the first (and currently only) trap in a position on the current level.
/// Port of `src/cave-square.c:square_trap:1005-1009`.
pub fn square_trap(c: &Chunk<Object, Monster>, grid: Loc) -> Option<&Trap> {
    if !square_in_bounds(c, grid) {
        return None;
    }
    at(c, grid).trap.as_deref()
}

/// Return true if the given object is on the floor at this grid
/// Port of `src/cave-square.c:square_holds_object:1014-1017`.
pub fn square_holds_object(c: &Chunk<Object, Monster>, grid: Loc, obj: Option<ObjectId>) -> bool {
    obj.is_some_and(|obj| crate::cave::pile_holds(c, square_object(c, grid), obj))
}

/// Excise an object from a floor pile, leaving its slot occupied.
/// Port of `src/cave-square.c:square_excise_object:1022-1025`.
pub fn square_excise_object(c: &mut Chunk<Object, Monster>, grid: Loc, obj: ObjectId) {
    let (head, arena) = square_pile_mut(c, grid).expect("an in-bounds floor pile");
    pile_excise(arena, head, obj);
}

fn excise_floor_objects(
    game_state: &mut GameState,
    player: &mut Player,
    c: ChunkId,
    grid: Loc,
    object: Option<ObjectId>,
) {
    let is_current = game_state.cave == Some(c);
    let (chunk, known) = if let Some(known) = player.cave.filter(|_| is_current) {
        let [chunk, known] = game_state
            .chunk_pair_mut(c, known)
            .expect("distinct live and remembered chunks");
        (chunk, Some(known.objects.as_mut_slice()))
    } else {
        (game_state.chunk_mut(c).expect("the chunk"), None)
    };
    let is_remembered = player.cave == Some(c);
    let container = if is_remembered {
        ObjectContainer::KnownChunk
    } else {
        ObjectContainer::Chunk
    };
    let (head, arena) = square_pile_mut(chunk, grid).expect("an in-bounds floor pile");
    let mut untracked = None;
    let tracked = if is_current || is_remembered {
        &mut player.upkeep.object
    } else {
        &mut untracked
    };
    if let Some(id) = object {
        pile_excise(arena, head, id);
        object_delete(container, tracked, arena, known, &mut Some(id));
    } else {
        object_pile_free(container, tracked, arena, known, *head);
        *head = None;
    }
}

/// Excise the floor pile, retaining objects still remembered on the current level.
/// Port of `src/cave-square.c:square_excise_pile:1030-1035`.
pub fn square_excise_pile(game_state: &mut GameState, player: &mut Player, c: ChunkId, grid: Loc) {
    excise_floor_objects(game_state, player, c, grid, None);
}

/// Excise a single object and apply the requested square updates.
/// Rust ownership signature.
/// Port of `src/cave-square.c:square_delete_object:1087-1099`.
pub fn square_delete_object(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    obj: ObjectId,
    do_note: bool,
    do_light: bool,
) {
    excise_floor_objects(game_state, player, c, grid, Some(obj));
    if do_note {
        crate::cave::map::square_note_spot(
            game_data, game_state, player, rng, messages, event_bus, c, grid,
        );
    }
    if do_light {
        crate::cave::map::square_light_spot(game_state, player, event_bus, c, grid);
    }
}

/// Remove imagined objects and their orphaned twins from a remembered pile.
/// Port of `src/cave-square.c:square_excise_all_imagined:1050-1074`.
pub fn square_excise_all_imagined(
    game_state: &mut GameState,
    player: &mut Player,
    p_c: ChunkId,
    c: ChunkId,
    grid: Loc,
) {
    let known = game_state.chunk(p_c).expect("the remembered chunk");
    assert!(square_in_bounds(known, grid));
    let mut pile = LinkCursor::new(square_object(known, grid));
    while let Some(entry) = pile.advance(
        |id| {
            game_state
                .chunk(p_c)
                .expect("the remembered chunk")
                .object(id)
        },
        |obj| obj.next,
    ) {
        let (id, obj) = entry.expect("a listed remembered object");
        if obj.notice & OBJ_NOTICE_IMAGINED as u8 != 0 {
            excise_remembered_object(game_state, player, c, p_c, grid, id);
        }
    }
}

/// Remove a location from the remembered pile. Imagined records and their
/// orphaned real twins also leave their aligned arena slots.
fn excise_remembered_object(
    game_state: &mut GameState,
    player: &mut Player,
    c: ChunkId,
    knownc: ChunkId,
    grid: Loc,
    id: ObjectId,
) {
    let is_current = game_state.cave == Some(c);
    let is_remembered = player.cave == Some(knownc);
    let [real, known] = game_state
        .chunk_pair_mut(c, knownc)
        .expect("distinct live and remembered chunks");
    let remembered = known.object(id).expect("a listed remembered object");
    assert_eq!(remembered.oidx, id.0);
    let imagined = remembered.notice & OBJ_NOTICE_IMAGINED as u8 != 0;
    let index = usize::from(id.0);
    let original = imagined.then(|| {
        real.objects[index]
            .as_mut()
            .expect("a remembered object has its original")
    });

    square_excise_object(known, grid, id);
    if let Some(original) = original {
        // Deleting an arena record also delists it. Clear the known slot
        // first so deletion can also release its real counterpart.
        let mut untracked = None;
        let tracked = if is_remembered {
            &mut player.upkeep.object
        } else {
            &mut untracked
        };
        object_delete(
            ObjectContainer::KnownChunk,
            tracked,
            &mut known.objects,
            None,
            &mut Some(id),
        );
        original.known = None;
        let tracked = if is_current {
            &mut player.upkeep.object
        } else {
            &mut untracked
        };
        object_delete(
            ObjectContainer::Chunk,
            tracked,
            &mut real.objects,
            None,
            &mut Some(id),
        );
    } else {
        known.objects[index].as_mut().unwrap().grid = Loc::default();
    }
}

/// Forget the remembered location of matching objects no longer on this grid.
/// `src/cave-square.c:forget_remembered_objects:1105-1134` (static).
fn forget_remembered_objects(
    game_state: &mut GameState,
    player: &mut Player,
    c: ChunkId,
    knownc: ChunkId,
    grid: Loc,
    pred: Option<&dyn Fn(&Object) -> bool>,
) {
    let known = game_state.chunk(knownc).expect("the known chunk");
    let mut pile = LinkCursor::new(square_object(known, grid));
    while let Some(remembered) = pile.advance(
        |id| {
            game_state
                .chunk(knownc)
                .expect("the known chunk")
                .object(id)
        },
        |object| object.next,
    ) {
        let (id, remembered) = remembered.expect("a listed known object");
        let real = game_state.chunk(c).expect("the chunk");
        let original = real
            .object(ObjectId(remembered.oidx))
            .expect("a known object has its object");
        if !square_holds_object(real, grid, Some(ObjectId(original.oidx)))
            && pred.is_none_or(|pred| pred(original))
        {
            excise_remembered_object(game_state, player, c, knownc, grid, id);
        }
    }
}

/// Sense matching objects on a grid in the current level.
/// Port of `src/cave-square.c:square_sense_pile:1141-1156`.
pub fn square_sense_pile(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &mut Player,
    c: ChunkId,
    grid: Loc,
    pred: Option<&dyn Fn(&Object) -> bool>,
) {
    if game_state.cave != Some(c) {
        return;
    }
    let chunk = game_state.chunk(c).expect("the chunk");
    let mut pile = LinkCursor::new(square_object(chunk, grid));
    while let Some(entry) = pile.advance(
        |id| game_state.chunk(c).expect("the chunk").object(id),
        |object| object.next,
    ) {
        let (id, object) = entry.expect("a listed pile object");
        if pred.is_none_or(|pred| pred(object)) {
            object_sense(game_data, game_state, c, player, id);
        }
    }
    let known = player.cave.expect("the player's chunk");
    forget_remembered_objects(game_state, player, c, known, grid, pred);
}

/// Update the player's knowledge of the objects on a grid in the current level
///
/// If pred is not NULL, only modify an object, o, if (*pred)(o) is true.
/// Rust ownership signature.
/// Port of `src/cave-square.c:square_know_pile:1163-1186`.
pub fn square_know_pile(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    pred: Option<&dyn Fn(&Object) -> bool>,
) {
    if Some(c) != game_state.cave {
        return;
    }

    crate::cave::object_lists_check_integrity(game_state, player, c, player.cave);

    /*
     * Know every item of the requested classes on this grid with greater
     * knowledge for the player grid.
     */
    let chunk = game_state.chunk(c).expect("the chunk");
    let mut pile = LinkCursor::new(square_object(chunk, grid));
    while let Some(object) = pile.advance(
        |id| game_state.chunk(c).expect("the chunk").object(id),
        |object| object.next,
    ) {
        let (id, object) = object.expect("a listed pile object");
        if pred.is_none_or(|pred| pred(object)) {
            object_see(game_data, game_state, c, player, id);
            if grid == player.grid {
                object_touch(
                    game_data,
                    game_state,
                    rng,
                    messages,
                    event_bus,
                    player,
                    ObjectLocation::Listed(ObjectRef {
                        container: ObjectContainer::Chunk,
                        id,
                    }),
                );
            }
        }
    }

    let known = player.cave.expect("the player's chunk");
    forget_remembered_objects(game_state, player, c, known, grid, pred);
}

/// Return how many cardinal directions around a grid contain walls.
///
/// \param c current chunk
/// \param grid is the location in c to examine
/// \return the number of walls
/// Port of `src/cave-square.c:square_num_walls_adjacent:1196-1207`.
pub fn square_num_walls_adjacent(
    game_data: &GameData,
    c: &Chunk<Object, Monster>,
    grid: Loc,
) -> i32 {
    let mut k = 0;

    if feat_is_wall(game_data, feature_of(c, next_grid(grid, DIR_S))) {
        k += 1;
    }
    if feat_is_wall(game_data, feature_of(c, next_grid(grid, DIR_N))) {
        k += 1;
    }
    if feat_is_wall(game_data, feature_of(c, next_grid(grid, DIR_E))) {
        k += 1;
    }
    if feat_is_wall(game_data, feature_of(c, next_grid(grid, DIR_W))) {
        k += 1;
    }

    k
}

/// Return how many diagonal directions around a grid contain walls.
/// \param c current chunk
/// \param grid is the location in c to examine
/// \return the number of walls
/// Port of `src/cave-square.c:square_num_walls_diagonal:1215-1226`.
pub fn square_num_walls_diagonal(
    game_data: &GameData,
    c: &Chunk<Object, Monster>,
    grid: Loc,
) -> i32 {
    let mut k = 0;

    if feat_is_wall(game_data, feature_of(c, next_grid(grid, DIR_SE))) {
        k += 1;
    }
    if feat_is_wall(game_data, feature_of(c, next_grid(grid, DIR_NW))) {
        k += 1;
    }
    if feat_is_wall(game_data, feature_of(c, next_grid(grid, DIR_NE))) {
        k += 1;
    }
    if feat_is_wall(game_data, feature_of(c, next_grid(grid, DIR_SW))) {
        k += 1;
    }

    k
}

/// Set the terrain type for a square.
///
/// This should be the only function that sets terrain, apart from the savefile
/// loading code.
/// Rust ownership signature.
/// Port of `src/cave-square.c:square_set_feat:1235-1268`.
pub fn square_set_feat(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
    feat: i32,
) {
    let chunk = game_state.chunk_mut(c).expect("a chunk of the game");

    let current_feat = feature_of(chunk, grid);

    /* Track changes */
    if current_feat != 0 {
        chunk.feat_count[current_feat as usize] -= 1;
    }
    if feat != 0 {
        chunk.feat_count[feat as usize] += 1;
    }

    /* Make the change */
    at_mut(chunk, grid).feat = feat as u8;

    /* Light bright terrain */
    if feat_is_bright(game_data, feat) {
        flag_on(&mut at_mut(chunk, grid).info, SQUARE_SIZE, SQUARE_GLOW);
    }

    /* Make the new terrain feel at home */
    if game_state.character_dungeon {
        /* Remove traps if necessary */
        if !crate::cave::trap::square_player_trap_allowed(game_data, level(game_state, c), grid) {
            square_destroy_trap(game_state, player, event_bus, c, grid);
        }

        crate::cave::map::square_note_spot(
            game_data, game_state, player, rng, messages, event_bus, c, grid,
        );
        crate::cave::map::square_light_spot(game_state, player, event_bus, c, grid);
    } else {
        /* Make sure no incorrect wall flags set for dungeon generation */
        let chunk = game_state.chunk_mut(c).expect("a chunk of the game");
        flag_off(
            &mut at_mut(chunk, grid).info,
            SQUARE_SIZE,
            SQUARE_WALL_INNER,
        );
        flag_off(
            &mut at_mut(chunk, grid).info,
            SQUARE_SIZE,
            SQUARE_WALL_OUTER,
        );
        flag_off(
            &mut at_mut(chunk, grid).info,
            SQUARE_SIZE,
            SQUARE_WALL_SOLID,
        );
    }
}

/// Set the player-"known" terrain type for a square
/// (`src/cave-square.c:square_set_known_feat:1273-1277`, static).
fn square_set_known_feat(
    game_state: &mut GameState,
    player: &Player,
    c: ChunkId,
    grid: Loc,
    feat: i32,
) {
    if Some(c) != game_state.cave {
        return;
    }
    let known = player.cave.expect("the player's chunk");
    at_mut(
        game_state.chunk_mut(known).expect("the player's chunk"),
        grid,
    )
    .feat = feat as u8;
}

/// Set the occupying monster for a square.
/// Port of `src/cave-square.c:square_set_mon:1282-1285`.
pub fn square_set_mon(c: &mut Chunk<Object, Monster>, grid: Loc, midx: i32) {
    at_mut(c, grid).mon = midx as i16;
}

/// Set the (first) object for a square.
/// Port of `src/cave-square.c:square_set_obj:1290-1293`.
pub fn square_set_obj(c: &mut Chunk<Object, Monster>, grid: Loc, obj: Option<ObjectId>) {
    at_mut(c, grid).obj = obj;
}

/// Set the (first) trap for a square.
/// Port of `src/cave-square.c:square_set_trap:1298-1301`.
pub fn square_set_trap(c: &mut Chunk<Object, Monster>, grid: Loc, trap: Option<Box<Trap>>) {
    at_mut(c, grid).trap = trap;
}

/// Port of `src/cave-square.c:square_add_trap:1303-1307`.
pub fn square_add_trap(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    let depth = level(game_state, c).depth;
    assert!(square_in_bounds_fully(level(game_state, c), grid));
    place_trap(
        game_data, player, rng, messages, event_bus, game_state, c, grid, -1, depth,
    );
}

/// Port of `src/cave-square.c:square_add_glyph:1309-1328`.
pub fn square_add_glyph(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
    r#type: i32,
) {
    let glyph = match r#type {
        GLYPH_WARDING => lookup_trap(game_data, Some(c"glyph of warding")),
        GLYPH_DECOY => {
            let glyph = lookup_trap(game_data, Some(c"decoy"));
            game_state.chunk_mut(c).expect("a chunk of the game").decoy = grid;
            glyph
        }
        _ => {
            msg(
                messages,
                event_bus,
                Some(c"Non-existent glyph requested. Please report this bug."),
                &[],
            );
            return;
        }
    };
    let trap_index = glyph.expect("a glyph kind").tidx;
    place_trap(
        game_data, player, rng, messages, event_bus, game_state, c, grid, trap_index, 0,
    );
}

/// Port of `src/cave-square.c:square_add_web:1330-1334`.
pub fn square_add_web(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    let trap_index = lookup_trap(game_data, Some(c"web"))
        .expect("a web kind")
        .tidx;
    place_trap(
        game_data, player, rng, messages, event_bus, game_state, c, grid, trap_index, 0,
    );
}

/// Rust ownership signature.
/// Port of `src/cave-square.c:square_add_door:1336-1338`.
pub fn square_add_door(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
    closed: bool,
) {
    square_set_feat(
        game_data,
        player,
        rng,
        messages,
        event_bus,
        game_state,
        c,
        grid,
        if closed { FEAT_CLOSED } else { FEAT_OPEN },
    );
}

/// Feature modifiers
/// Rust ownership signature.
/// Port of `src/cave-square.c:square_open_door:1340-1348`.
pub fn square_open_door(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    let lock = lookup_trap(game_data, Some(c"door lock")).expect("a door lock kind");

    assert!(
        square_iscloseddoor(game_data, level(game_state, c), grid)
            || square_issecretdoor(game_data, level(game_state, c), grid)
    );
    square_remove_all_traps_of_type(game_state, player, event_bus, c, grid, lock.tidx);
    square_set_feat(
        game_data, player, rng, messages, event_bus, game_state, c, grid, FEAT_OPEN,
    );
}

/// Rust ownership signature.
/// Port of `src/cave-square.c:square_close_door:1350-1354`.
pub fn square_close_door(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    assert!(square_isopendoor(game_data, level(game_state, c), grid));
    square_set_feat(
        game_data,
        player,
        rng,
        messages,
        event_bus,
        game_state,
        c,
        grid,
        FEAT_CLOSED,
    );
}

/// Rust ownership signature.
/// Port of `src/cave-square.c:square_smash_door:1356-1364`.
pub fn square_smash_door(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    let lock = lookup_trap(game_data, Some(c"door lock")).expect("a door lock kind");

    assert!(square_isdoor(game_data, level(game_state, c), grid));
    square_remove_all_traps_of_type(game_state, player, event_bus, c, grid, lock.tidx);
    square_set_feat(
        game_data,
        player,
        rng,
        messages,
        event_bus,
        game_state,
        c,
        grid,
        FEAT_BROKEN,
    );
}

/// Port of `src/cave-square.c:square_unlock_door:1366-1369`.
pub fn square_unlock_door(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    assert!(square_islockeddoor(game_data, level(game_state, c), grid));
    square_set_door_lock(
        game_data, player, rng, messages, event_bus, game_state, c, grid, 0,
    );
}

/// Rust ownership signature.
/// Port of `src/cave-square.c:square_destroy_door:1371-1378`.
pub fn square_destroy_door(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    let lock = lookup_trap(game_data, Some(c"door lock")).expect("a door lock kind");

    assert!(square_isdoor(game_data, level(game_state, c), grid));
    square_remove_all_traps_of_type(game_state, player, event_bus, c, grid, lock.tidx);
    square_set_feat(
        game_data, player, rng, messages, event_bus, game_state, c, grid, FEAT_FLOOR,
    );
}

/// Port of `src/cave-square.c:square_destroy_trap:1380-1383`.
pub fn square_destroy_trap(
    game_state: &mut GameState,
    player: &mut Player,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
) {
    crate::cave::trap::square_remove_all_traps(game_state, player, event_bus, c, grid);
}

/// Port of `src/cave-square.c:square_disable_trap:1385-1389`.
pub fn square_disable_trap(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
) {
    if !square_isplayertrap(level(game_state, c), grid) {
        return;
    }
    square_set_trap_timeout(
        game_data, game_state, player, messages, event_bus, c, grid, false, -1, 10,
    );
}

/// Port of `src/cave-square.c:square_destroy_decoy:1391-1401`.
pub fn square_destroy_decoy(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
) {
    let decoy_kind = lookup_trap(game_data, Some(c"decoy")).expect("a decoy kind");

    square_remove_all_traps_of_type(game_state, player, event_bus, c, grid, decoy_kind.tidx);
    game_state.chunk_mut(c).expect("a chunk of the game").decoy = Loc::default();
    let chunk = level(game_state, c);
    if crate::cave::view::los(game_data, chunk, player.grid, grid)
        && player.timed[TMD_BLIND as usize] == 0
    {
        msg(messages, event_bus, Some(c"The decoy is destroyed!"), &[]);
    }
}

/// Rust ownership signature.
/// Port of `src/cave-square.c:square_tunnel_wall:1403-1406`.
pub fn square_tunnel_wall(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    square_set_feat(
        game_data, player, rng, messages, event_bus, game_state, c, grid, FEAT_FLOOR,
    );
}

/// Rust ownership signature.
/// Port of `src/cave-square.c:square_destroy_wall:1408-1411`.
pub fn square_destroy_wall(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    square_set_feat(
        game_data, player, rng, messages, event_bus, game_state, c, grid, FEAT_FLOOR,
    );
}

/// Port of `src/cave-square.c:square_smash_wall:1413-1446`.
pub fn square_smash_wall(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    square_set_feat(
        game_data, player, rng, messages, event_bus, game_state, c, grid, FEAT_FLOOR,
    );

    for step in crate::cave::DDGRID_DDD.iter().take(8) {
        /* Extract adjacent location */
        let adj_grid = loc_sum(grid, *step);

        /* Check legality */
        if !square_in_bounds_fully(level(game_state, c), adj_grid) {
            continue;
        }

        /* Ignore permanent grids */
        if square_isperm(game_data, level(game_state, c), adj_grid) {
            continue;
        }

        /* Ignore floors, but destroy decoys */
        if square_isfloor(game_data, level(game_state, c), adj_grid) {
            if square_isdecoyed(game_data, level(game_state, c), adj_grid) {
                square_destroy_decoy(
                    game_data, game_state, player, messages, event_bus, c, adj_grid,
                );
            }
            continue;
        }

        /* Give this grid a chance to survive */
        if (square_isgranite(game_data, level(game_state, c), adj_grid) && rng.one_in_(4))
            || (square_isquartz(game_data, level(game_state, c), adj_grid) && rng.one_in_(10))
            || (square_ismagma(game_data, level(game_state, c), adj_grid) && rng.one_in_(20))
        {
            continue;
        }

        /* Remove it */
        square_set_feat(
            game_data, player, rng, messages, event_bus, game_state, c, adj_grid, FEAT_FLOOR,
        );
    }
}

/// Port of `src/cave-square.c:square_destroy:1448-1460`.
pub fn square_destroy(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    let mut feat = FEAT_FLOOR;
    let r = rng.randint0(200);

    if r < 20 {
        feat = FEAT_GRANITE;
    } else if r < 70 {
        feat = FEAT_QUARTZ;
    } else if r < 100 {
        feat = FEAT_MAGMA;
    }

    square_set_feat(
        game_data, player, rng, messages, event_bus, game_state, c, grid, feat,
    );
}

/// Port of `src/cave-square.c:square_earthquake:1462-1478`.
pub fn square_earthquake(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    let t = rng.randint0(100);

    if !square_ispassable(game_data, level(game_state, c), grid) {
        square_set_feat(
            game_data, player, rng, messages, event_bus, game_state, c, grid, FEAT_FLOOR,
        );
        return;
    }

    let f = if t < 20 {
        FEAT_GRANITE
    } else if t < 70 {
        FEAT_QUARTZ
    } else {
        FEAT_MAGMA
    };
    square_set_feat(
        game_data, player, rng, messages, event_bus, game_state, c, grid, f,
    );
}

/// Add visible treasure to a mineral square.
/// Rust ownership signature.
/// Port of `src/cave-square.c:square_upgrade_mineral:1483-1489`.
pub fn square_upgrade_mineral(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    if at(level(game_state, c), grid).feat == u8::try_from(FEAT_MAGMA).unwrap() {
        square_set_feat(
            game_data,
            player,
            rng,
            messages,
            event_bus,
            game_state,
            c,
            grid,
            FEAT_MAGMA_K,
        );
    }
    if at(level(game_state, c), grid).feat == u8::try_from(FEAT_QUARTZ).unwrap() {
        square_set_feat(
            game_data,
            player,
            rng,
            messages,
            event_bus,
            game_state,
            c,
            grid,
            FEAT_QUARTZ_K,
        );
    }
}

/// Rust ownership signature.
/// Port of `src/cave-square.c:square_destroy_rubble:1491-1494`.
pub fn square_destroy_rubble(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    assert!(square_isrubble(game_data, level(game_state, c), grid));
    square_set_feat(
        game_data, player, rng, messages, event_bus, game_state, c, grid, FEAT_FLOOR,
    );
}

/// Rust ownership signature.
/// Port of `src/cave-square.c:square_force_floor:1496-1498`.
pub fn square_force_floor(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
) {
    square_set_feat(
        game_data, player, rng, messages, event_bus, game_state, c, grid, FEAT_FLOOR,
    );
}

/// Note that this returns the STORE_ index, which is one less than shopnum
/// Port of `src/cave-square.c:square_shopnum:1501-1505`.
pub fn square_shopnum(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> i32 {
    if square_isshop(game_data, c, grid) {
        return i32::from(game_data.features[feature_of(c, grid) as usize].shopnum) - 1;
    }
    -1
}

/// Port of `src/cave-square.c:square_digging:1507-1511`.
pub fn square_digging(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> i32 {
    if square_isdiggable(game_data, c, grid) || square_iscloseddoor(game_data, c, grid) {
        return i32::from(game_data.features[feature_of(c, grid) as usize].dig);
    }
    0
}

/// Return the name for the terrain in a grid.  Accounts for the fact that
/// some terrain mimics another terrain.
///
/// \param c Is the chunk to use.  Usually it is the player's version of the
/// chunk.
/// \param grid Is the grid to use.
/// Port of `src/cave-square.c:square_apparent_name:1521-1526`.
pub fn square_apparent_name<'a>(
    game_data: &'a GameData,
    c: &Chunk<Object, Monster>,
    grid: Loc,
) -> Option<&'a CStr> {
    apparent(game_data, c, grid).name.as_deref()
}

/// The feature a grid appears to be: its own, or the one it mimics
/// (`cave-square.c:1523-1524`).
fn apparent<'a>(game_data: &'a GameData, c: &Chunk<Object, Monster>, grid: Loc) -> &'a Feature {
    let actual = feature_of(c, grid);
    let feature = &game_data.features[actual as usize];
    feature
        .mimic
        .map(|mimic| &game_data.features[mimic.0 as usize])
        .unwrap_or(feature)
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
    game_data: &'a GameData,
    c: &Chunk<Object, Monster>,
    grid: Loc,
) -> Option<&'a CStr> {
    let fp = apparent(game_data, c, grid);
    fp.look_prefix.as_deref().or_else(|| {
        let name = fp.name.as_ref().expect("a feature has a name");
        Some(
            if crate::base::util::is_a_vowel(i32::from(name.to_bytes()[0])) {
                c"an "
            } else {
                c"a "
            },
        )
    })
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
    game_data: &'a GameData,
    c: &Chunk<Object, Monster>,
    grid: Loc,
) -> Option<&'a CStr> {
    let fp = apparent(game_data, c, grid);
    Some(fp.look_in_preposition.as_deref().unwrap_or(c"on "))
}

/// Memorize the terrain
/// Port of `src/cave-square.c:square_memorize:1563-1566`.
pub fn square_memorize(game_state: &mut GameState, player: &Player, c: ChunkId, grid: Loc) {
    if Some(c) != game_state.cave {
        return;
    }
    let known = player.cave.expect("the player's chunk");
    if c == known {
        // The source is already the destination. Still validate the square.
        at(level(game_state, c), grid);
        return;
    }

    let [source, destination] = game_state
        .chunk_pair_mut(c, known)
        .expect("the live and remembered chunks");
    at_mut(destination, grid).feat = at(source, grid).feat;
}

/// Forget the terrain
/// Port of `src/cave-square.c:square_forget:1569-1572`.
pub fn square_forget(game_state: &mut GameState, player: &Player, c: ChunkId, grid: Loc) {
    if Some(c) != game_state.cave {
        return;
    }
    square_set_known_feat(game_state, player, c, grid, FEAT_NONE);
}

/// Port of `src/cave-square.c:square_mark:1574-1576`.
pub fn square_mark(c: &mut Chunk<Object, Monster>, grid: Loc) {
    flag_on(&mut at_mut(c, grid).info, SQUARE_SIZE, SQUARE_MARK);
}

/// Port of `src/cave-square.c:square_unmark:1578-1580`.
pub fn square_unmark(c: &mut Chunk<Object, Monster>, grid: Loc) {
    flag_off(&mut at_mut(c, grid).info, SQUARE_SIZE, SQUARE_MARK);
}

#[test]
fn square_memorize_copies_to_the_remembered_chunk_in_either_slot_order() {
    use crate::cave::cave_new;

    let data = GameData::default();
    let mut state = GameState::default();
    let first = cave_new(&data, &mut state, 1, 1).unwrap();
    let second = cave_new(&data, &mut state, 1, 1).unwrap();
    let grid = Loc::default();

    for (live, known) in [(first, second), (second, first)] {
        state.cave = Some(live);
        at_mut(state.chunk_mut(live).unwrap(), grid).feat = 7;
        at_mut(state.chunk_mut(known).unwrap(), grid).feat = 3;
        let player = Player {
            cave: Some(known),
            ..Player::default()
        };

        square_memorize(&mut state, &player, live, grid);

        assert_eq!(at(state.chunk(live).unwrap(), grid).feat, 7);
        assert_eq!(at(state.chunk(known).unwrap(), grid).feat, 7);
    }
}

#[test]
fn square_memorize_accepts_the_same_chunk_as_source_and_destination() {
    use crate::cave::cave_new;

    let data = GameData::default();
    let mut state = GameState::default();
    let id = cave_new(&data, &mut state, 1, 1).unwrap();
    state.cave = Some(id);
    at_mut(state.chunk_mut(id).unwrap(), Loc::default()).feat = 7;
    let player = Player {
        cave: Some(id),
        ..Player::default()
    };

    square_memorize(&mut state, &player, id, Loc::default());

    assert_eq!(at(state.chunk(id).unwrap(), Loc::default()).feat, 7);
}

#[test]
fn square_changeable_stops_at_the_first_artifact() {
    use crate::cave::cave_new;
    use crate::obj::types::ArtifactId;

    let data = GameData {
        features: vec![Feature::default()],
        ..GameData::default()
    };
    let mut state = GameState::default();
    let id = cave_new(&data, &mut state, 1, 1).unwrap();
    let chunk = state.chunk_mut(id).unwrap();
    let grid = Loc::default();

    chunk.squares[0][0].obj = Some(ObjectId(3));
    chunk.objects[3] = Some(Object {
        next: Some(ObjectId(1)),
        ..Object::default()
    });
    chunk.objects[1] = Some(Object {
        artifact: Some(ArtifactId(1)),
        // The rejected square's remaining links should never be resolved.
        next: Some(ObjectId(2)),
        ..Object::default()
    });

    assert!(!square_changeable(&data, chunk, grid));
}

#[test]
fn cave_grid_distinguishes_rectangle_edges_from_interior() {
    use crate::cave::cave_new;
    use crate::types::state::GameState;

    let data = GameData::default();
    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 3, 5).unwrap();
    let chunk = state.chunk_mut(chunk).unwrap();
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
        assert_eq!(square_in_bounds(chunk, grid), bounds, "{grid:?}");
        assert_eq!(square_in_bounds_fully(chunk, grid), interior, "{grid:?}");
        assert_eq!(square(&*chunk, grid).is_some(), bounds, "{grid:?}");
    }
    chunk.squares[1][3].light = 17;
    let chunk = &*chunk;
    assert_eq!(square_light(chunk, Loc { x: 3, y: 1 }), 17);
    assert_eq!(square_light(chunk, Loc { x: 1, y: 2 }), 0);
}

#[test]
fn cave_grid_bounds_handle_singleton_and_empty_storage() {
    use crate::cave::cave_new;
    use crate::types::state::GameState;

    let data = GameData::default();
    let mut state = GameState::default();
    let origin = Loc::default();
    let single = cave_new(&data, &mut state, 1, 1).unwrap();
    let single = state.chunk(single).unwrap();
    assert!(square_in_bounds(single, origin));
    assert!(!square_in_bounds_fully(single, origin));
    assert!(square(single, origin).is_some());
    let empty = cave_new(&data, &mut state, 0, 0).unwrap();
    let empty = state.chunk(empty).unwrap();
    assert!(!square_in_bounds(empty, origin));
    assert!(!square_in_bounds_fully(empty, origin));
    assert!(square(empty, origin).is_none());
}

#[test]
fn live_and_known_pile_heads_borrow_only_their_own_slots() {
    use crate::cave::cave_new;

    let data = GameData::default();
    let mut state = GameState::default();
    let known = cave_new(&data, &mut state, 1, 1).unwrap();
    let live = cave_new(&data, &mut state, 1, 1).unwrap();
    let [live, known] = state.chunk_pair_mut(live, known).unwrap();
    let grid = Loc::default();
    let slot = ObjectId(1);
    let (live_head, live_slots) = square_pile_mut(live, grid).unwrap();
    let (known_head, known_slots) = square_pile_mut(known, grid).unwrap();

    *live_head = Some(slot);
    *known_head = Some(slot);
    live_slots[1] = Some(Object {
        known: Some(slot),
        oidx: 1,
        ..Object::default()
    });
    known_slots[1] = Some(Object {
        oidx: 1,
        ..Object::default()
    });

    let _: fn(&mut [Option<Object>], &mut Option<ObjectId>, ObjectId) =
        crate::obj::pile::pile_excise;
    let _: fn(&GameData, &mut GameState, ChunkId, &Player, ObjectId) =
        crate::obj::knowledge::object_see;

    *known_head = None;
    assert_eq!(known_slots[1].take().unwrap().oidx, 1);
    assert_eq!(*live_head, Some(slot));
    assert_eq!(live_slots[1].as_ref().unwrap().known, Some(slot));
}

#[test]
fn square_knowledge_forgets_matching_stale_records() {
    use crate::cave::cave_new;
    use crate::obj::pile::pile_insert_end;
    use crate::types::misc::ObjectRef;

    let mut data = GameData::default();
    let mut state = GameState::default();
    let mut rng = Rng::default();
    let real = cave_new(&data, &mut state, 4, 4).unwrap();
    let known = cave_new(&data, &mut state, 4, 4).unwrap();
    let mut player = Player {
        cave: Some(known),
        ..Player::default()
    };
    state.cave = Some(real);
    let old = Loc { x: 1, y: 1 };
    let new = Loc { x: 2, y: 1 };
    let moved = ObjectId(1);
    let imagined = ObjectId(2);
    let excluded = ObjectId(3);

    let [actual, remembered] = state.chunk_pair_mut(real, known).unwrap();
    let (head, arena) = square_pile_mut(remembered, old).unwrap();
    for id in [moved, imagined, excluded] {
        let index = usize::from(id.0);
        actual.objects[index] = Some(Object {
            known: Some(id),
            oidx: id.0,
            grid: if id == moved { new } else { Loc::default() },
            number: if id == excluded { 2 } else { 1 },
            ..Object::default()
        });
        arena[index] = Some(Object {
            oidx: id.0,
            grid: old,
            notice: if id == moved {
                0
            } else {
                OBJ_NOTICE_IMAGINED as u8
            },
            ..Object::default()
        });
        pile_insert_end(arena, head, id);
    }
    square_set_obj(actual, new, Some(moved));
    player.upkeep.object = Some(ObjectRef {
        container: ObjectContainer::Chunk,
        id: imagined,
    });

    square_know_pile(
        &mut data,
        &mut state,
        &mut player,
        &mut rng,
        &mut Messages::default(),
        &mut EventBus::default(),
        real,
        old,
        Some(&|object| object.number == 1),
    );

    let actual = state.chunk(real).unwrap();
    let remembered = state.chunk(known).unwrap();
    assert_eq!(square_object(actual, new), Some(moved));
    assert_eq!(actual.object(moved).unwrap().known, Some(moved));
    let moved_memory = remembered.object(moved).unwrap();
    assert_eq!(moved_memory.grid, Loc::default());
    assert_eq!((moved_memory.prev, moved_memory.next), (None, None));
    assert!(actual.object(imagined).is_none());
    assert!(remembered.object(imagined).is_none());
    assert_eq!(player.upkeep.object, None);
    assert_eq!(square_object(remembered, old), Some(excluded));
    assert_eq!(remembered.object(excluded).unwrap().prev, None);

    player.upkeep.object = Some(ObjectRef {
        container: ObjectContainer::KnownChunk,
        id: excluded,
    });
    square_excise_all_imagined(&mut state, &mut player, known, real, old);
    let remembered = state.chunk(known).unwrap();
    assert_eq!(square_object(remembered, old), None);
    assert!(remembered.object(excluded).is_none());
    assert!(state.chunk(real).unwrap().object(excluded).is_none());
    assert_eq!(player.upkeep.object, None);
}

#[test]
fn clearing_a_live_pile_keeps_its_remembered_objects() {
    use crate::cave::cave_new;
    use crate::obj::pile::pile_insert_end;
    use crate::types::misc::ObjectRef;

    let mut data = GameData::default();
    let mut state = GameState::default();
    let mut rng = Rng::default();
    let real = cave_new(&data, &mut state, 3, 3).unwrap();
    let known = cave_new(&data, &mut state, 3, 3).unwrap();
    let inactive = cave_new(&data, &mut state, 3, 3).unwrap();
    let mut player = Player {
        cave: Some(known),
        ..Player::default()
    };
    state.cave = Some(real);
    let grid = Loc { x: 1, y: 1 };
    let seen = ObjectId(1);
    let unseen = ObjectId(2);
    let [actual, remembered] = state.chunk_pair_mut(real, known).unwrap();
    let (head, arena) = square_pile_mut(actual, grid).unwrap();
    arena[1] = Some(Object {
        known: Some(seen),
        oidx: seen.0,
        grid,
        ..Object::default()
    });
    arena[2] = Some(Object {
        oidx: unseen.0,
        grid,
        ..Object::default()
    });
    pile_insert_end(arena, head, seen);
    pile_insert_end(arena, head, unseen);
    remembered.objects[1] = Some(Object {
        oidx: seen.0,
        grid,
        ..Object::default()
    });
    square_set_obj(remembered, grid, Some(seen));

    let inactive_chunk = state.chunk_mut(inactive).unwrap();
    inactive_chunk.objects[1] = Some(Object {
        oidx: seen.0,
        grid,
        ..Object::default()
    });
    square_set_obj(inactive_chunk, grid, Some(seen));
    let live_tracking = Some(ObjectRef {
        container: ObjectContainer::Chunk,
        id: seen,
    });
    player.upkeep.object = live_tracking;
    square_delete_object(
        &mut data,
        &mut state,
        &mut player,
        &mut rng,
        &mut Messages::default(),
        &mut EventBus::default(),
        inactive,
        grid,
        seen,
        true,
        true,
    );
    assert_eq!(player.upkeep.object, live_tracking);
    assert_eq!(player.upkeep.redraw, 0);
    let inactive_chunk = state.chunk(inactive).unwrap();
    assert_eq!(square_object(inactive_chunk, grid), None);
    assert!(inactive_chunk.object(seen).is_none());

    player.upkeep.object = Some(ObjectRef {
        container: ObjectContainer::Chunk,
        id: unseen,
    });
    square_excise_pile(&mut state, &mut player, real, grid);
    let actual = state.chunk(real).unwrap();
    let remembered = state.chunk(known).unwrap();
    assert_eq!(square_object(actual, grid), None);
    assert!(actual.object(unseen).is_none());
    assert_eq!(actual.object(seen).unwrap().grid, Loc::default());
    assert_eq!(actual.object(seen).unwrap().known, Some(seen));
    assert_eq!(square_object(remembered, grid), Some(seen));
    assert_ne!(
        remembered.object(seen).unwrap().notice & OBJ_NOTICE_IMAGINED as u8,
        0
    );
    assert_eq!(player.upkeep.object, None);
}

#[test]
fn removing_one_floor_object_preserves_neighbors_and_refreshes_an_empty_square() {
    use crate::cave::cave_new;
    use crate::obj::pile::pile_insert_end;
    use crate::types::misc::ObjectRef;

    let mut data = GameData::default();
    let mut state = GameState::default();
    let real = cave_new(&data, &mut state, 3, 3).unwrap();
    let known = cave_new(&data, &mut state, 3, 3).unwrap();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let mut rng = Rng::default();
    rng.rand_value = 321;
    let initial_rng = rng.clone();
    let mut player = Player {
        cave: Some(known),
        ..Player::default()
    };
    state.cave = Some(real);
    let grid = Loc { x: 1, y: 1 };
    let seen = ObjectId(1);
    let unseen = ObjectId(2);
    let [actual, remembered] = state.chunk_pair_mut(real, known).unwrap();
    let (head, arena) = square_pile_mut(actual, grid).unwrap();
    arena[1] = Some(Object {
        known: Some(seen),
        oidx: seen.0,
        grid,
        ..Object::default()
    });
    arena[2] = Some(Object {
        oidx: unseen.0,
        grid,
        ..Object::default()
    });
    pile_insert_end(arena, head, seen);
    pile_insert_end(arena, head, unseen);
    remembered.objects[1] = Some(Object {
        oidx: seen.0,
        grid,
        ..Object::default()
    });
    square_set_obj(remembered, grid, Some(seen));
    player.upkeep.object = Some(ObjectRef {
        container: ObjectContainer::Chunk,
        id: seen,
    });

    square_delete_object(
        &mut data,
        &mut state,
        &mut player,
        &mut rng,
        &mut messages,
        &mut events,
        real,
        grid,
        seen,
        false,
        false,
    );
    let actual = state.chunk(real).unwrap();
    let remembered = state.chunk(known).unwrap();
    assert_eq!(square_object(actual, grid), Some(unseen));
    assert_eq!(actual.object(unseen).unwrap().prev, None);
    assert_eq!(actual.object(seen).unwrap().grid, Loc::default());
    assert_eq!(square_object(remembered, grid), Some(seen));
    assert_ne!(
        remembered.object(seen).unwrap().notice & OBJ_NOTICE_IMAGINED as u8,
        0
    );
    assert_eq!(player.upkeep.object, None);
    assert_eq!(player.upkeep.redraw, 0);

    let actual = state.chunk_mut(real).unwrap();
    flag_on(&mut at_mut(actual, grid).info, SQUARE_SIZE, SQUARE_SEEN);
    square_delete_object(
        &mut data,
        &mut state,
        &mut player,
        &mut rng,
        &mut messages,
        &mut events,
        real,
        grid,
        unseen,
        true,
        true,
    );
    let actual = state.chunk(real).unwrap();
    let remembered = state.chunk(known).unwrap();
    assert_eq!(square_object(actual, grid), None);
    assert_eq!(square_object(remembered, grid), None);
    assert!(actual.object(unseen).is_none());
    assert!(actual.object(seen).is_none());
    assert!(remembered.object(seen).is_none());
    assert_ne!(player.upkeep.redraw, 0);
    assert_eq!(rng, initial_rng);
}
