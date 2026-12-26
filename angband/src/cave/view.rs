#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_off, flag_on};
use crate::base::types::{loc_eq, loc_sum};
use crate::base::util::abs;
use crate::cave::map::{square_light_spot, square_note_spot};
use crate::cave::square::{
    square, square_allowslos, square_forget, square_isbright, square_isfeel, square_isglow,
    square_isknown, square_islit, square_ispassable, square_isprojectable, square_isseen,
    square_wasseen,
};
use crate::cave::trap::square_reveal_trap;
use crate::cave::DDGRID_DDD;
use crate::cave::{cave_monster, cave_monster_max, motion_dir, next_grid};
use crate::list::player_flags::PF_UNLIGHT;
use crate::list::player_timed::TMD_BLIND;
use crate::list::square_flags::{
    SQUARE_CLOSE_PLAYER, SQUARE_FEEL, SQUARE_SEEN, SQUARE_VIEW, SQUARE_WASSEEN,
};
use crate::mon::predicate::monster_is_camouflaged;
use crate::mon::types::Monster;
use crate::obj::types::Object;
use crate::player::types::{ChunkId, Player};
use crate::types::cave::{Chunk, SQUARE_SIZE};
use crate::types::misc::{Bitflag, Loc, PF_SIZE};
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng};

// The update and redraw bits the view sets (`player-calcs.h:41,77`, P6.9's).
const PU_UPDATE_VIEW: u32 = 0x0000_0020;
const PR_LIGHT: u32 = 0x0400_0000;
const PR_FEELING: u32 = 0x0200_0000;

/// `player_has(p, flag)` (`player.h:440`): `pf_has(p->state.pflags, flag)`.
fn player_has(p: &Player, flag: i32) -> bool {
    flag_has(&p.state.pflags, PF_SIZE, flag)
}

/// A chunk the C dereferences unconditionally.
fn level(game_state: &GameState, c: ChunkId) -> &Chunk<Object, Monster> {
    game_state.chunk(c).expect("a chunk of the game")
}

/// A chunk the C changes.
fn level_mut(game_state: &mut GameState, c: ChunkId) -> &mut Chunk<Object, Monster> {
    game_state.chunk_mut(c).expect("a chunk of the game")
}

/// A grid's square flags, for reading (`square(c, grid)->info`).
fn info(c: &Chunk<Object, Monster>, grid: Loc) -> &[Bitflag] {
    &square(c, grid).expect("a stored square").info
}

/// `sqinfo_has(square(c, grid)->info, flag)`.
fn sqinfo_has(c: &Chunk<Object, Monster>, grid: Loc, flag: i32) -> bool {
    flag_has(info(c, grid), SQUARE_SIZE, flag)
}

/// `sqinfo_on(square(c, grid)->info, flag)`.
fn sqinfo_on(c: &mut Chunk<Object, Monster>, grid: Loc, flag: i32) {
    flag_on(
        &mut c.squares[grid.y as usize][grid.x as usize].info,
        SQUARE_SIZE,
        flag,
    );
}

/// `sqinfo_off(square(c, grid)->info, flag)`.
fn sqinfo_off(c: &mut Chunk<Object, Monster>, grid: Loc, flag: i32) {
    flag_off(
        &mut c.squares[grid.y as usize][grid.x as usize].info,
        SQUARE_SIZE,
        flag,
    );
}

/// Approximate distance between two points.
///
/// When either the X or Y component dwarfs the other component,
/// this function is almost perfect, and otherwise, it tends to
/// over-estimate about one grid per fifteen grids of distance.
///
/// Algorithm: hypot(dy,dx) = max(dy,dx) + min(dy,dx) / 2
/// Port of `src/cave-view.c:distance:38-46`.
pub fn distance(grid1: Loc, grid2: Loc) -> i32 {
    /* Find the absolute y/x distance components */
    let ay = abs(grid2.y - grid1.y);
    let ax = abs(grid2.x - grid1.x);

    /* Approximate the distance */
    if ay > ax {
        ay + (ax >> 1)
    } else {
        ax + (ay >> 1)
    }
}

/// A simple, fast, integer-based line-of-sight algorithm.  By Joseph Hall,
/// 4116 Brewster Drive, Raleigh NC 27606.  Email to jnh@ecemwl.ncsu.edu.
///
/// This function returns true if a "line of sight" can be traced from the
/// center of the grid (x1,y1) to the center of the grid (x2,y2), with all
/// of the grids along this path (except for the endpoints) being non-wall
/// grids.  Actually, the "chess knight move" situation is handled by some
/// special case code which allows the grid diagonally next to the player
/// to be obstructed, because this yields better gameplay semantics.  This
/// algorithm is totally reflexive, except for "knight move" situations.
///
/// Because this function uses (short) ints for all calculations, overflow
/// may occur if dx and dy exceed 90.
///
/// Once all the degenerate cases are eliminated, we determine the "slope"
/// ("m"), and we use special "fixed point" mathematics in which we use a
/// special "fractional component" for one of the two location components
/// ("qy" or "qx"), which, along with the slope itself, are "scaled" by a
/// scale factor equal to "abs(dy*dx*2)" to keep the math simple.  Then we
/// simply travel from start to finish along the longer axis, starting at
/// the border between the first and second tiles (where the y offset is
/// thus half the slope), using slope and the fractional component to see
/// when motion along the shorter axis is necessary.  Since we assume that
/// vision is not blocked by "brushing" the corner of any grid, we must do
/// some special checks to avoid testing grids which are "brushed" but not
/// actually "entered".
///
/// Angband three different "line of sight" type concepts, including this
/// function (which is used almost nowhere), the "project()" method (which
/// is used for determining the paths of projectables and spells and such),
/// and the "update_view()" concept (which is used to determine which grids
/// are "viewable" by the player, which is used for many things, such as
/// determining which grids are illuminated by the player's torch, and which
/// grids and monsters can be "seen" by the player, etc).
/// Port of `src/cave-view.c:los:85-248`.
pub fn los(game_data: &GameData, c: &Chunk<Object, Monster>, grid1: Loc, grid2: Loc) -> bool {
    /* Extract the offset */
    let dy = grid2.y - grid1.y;
    let dx = grid2.x - grid1.x;

    /* Extract the absolute offset */
    let ay = abs(dy);
    let ax = abs(dx);

    /* Handle adjacent (or identical) grids */
    if ax < 2 && ay < 2 {
        return true;
    }

    /* Directly South/North */
    if dx == 0 {
        /* South -- check for walls */
        if dy > 0 {
            for ty in grid1.y + 1..grid2.y {
                if !square_isprojectable(game_data, c, Loc { x: grid1.x, y: ty }) {
                    return false;
                }
            }
        } else {
            /* North -- check for walls */
            let mut ty = grid1.y - 1;
            while ty > grid2.y {
                if !square_isprojectable(game_data, c, Loc { x: grid1.x, y: ty }) {
                    return false;
                }
                ty -= 1;
            }
        }

        /* Assume los */
        return true;
    }

    /* Directly East/West */
    if dy == 0 {
        /* East -- check for walls */
        if dx > 0 {
            for tx in grid1.x + 1..grid2.x {
                if !square_isprojectable(game_data, c, Loc { x: tx, y: grid1.y }) {
                    return false;
                }
            }
        } else {
            /* West -- check for walls */
            let mut tx = grid1.x - 1;
            while tx > grid2.x {
                if !square_isprojectable(game_data, c, Loc { x: tx, y: grid1.y }) {
                    return false;
                }
                tx -= 1;
            }
        }

        /* Assume los */
        return true;
    }

    /* Extract some signs */
    let sx = if dx < 0 { -1 } else { 1 };
    let sy = if dy < 0 { -1 } else { 1 };

    /* Vertical and horizontal "knights" */
    if (ax == 1
        && ay == 2
        && square_isprojectable(
            game_data,
            c,
            Loc {
                x: grid1.x,
                y: grid1.y + sy,
            },
        ))
        || (ay == 1
            && ax == 2
            && square_isprojectable(
                game_data,
                c,
                Loc {
                    x: grid1.x + sx,
                    y: grid1.y,
                },
            ))
    {
        return true;
    }

    /* Calculate scale factor div 2 */
    let f2 = ax * ay;

    /* Calculate scale factor */
    let f1 = f2 << 1;

    /* Travel horizontally */
    if ax >= ay {
        /* Let m = dy / dx * 2 * (dy * dx) = 2 * dy * dy */
        let mut qy = ay * ay;
        let m = qy << 1;

        let mut tx = grid1.x + sx;
        let mut ty;

        /* Consider the special case where slope == 1. */
        if qy == f2 {
            ty = grid1.y + sy;
            qy -= f1;
        } else {
            ty = grid1.y;
        }

        /* Note (below) the case (qy == f2), where */
        /* the LOS exactly meets the corner of a tile. */
        while grid2.x - tx != 0 {
            if !square_isprojectable(game_data, c, Loc { x: tx, y: ty }) {
                return false;
            }

            qy += m;

            if qy < f2 {
                tx += sx;
            } else if qy > f2 {
                ty += sy;
                if !square_isprojectable(game_data, c, Loc { x: tx, y: ty }) {
                    return false;
                }
                qy -= f1;
                tx += sx;
            } else {
                ty += sy;
                qy -= f1;
                tx += sx;
            }
        }
    } else {
        /* Travel vertically */
        /* Let m = dx / dy * 2 * (dx * dy) = 2 * dx * dx */
        let mut qx = ax * ax;
        let m = qx << 1;

        let mut ty = grid1.y + sy;
        let mut tx;

        if qx == f2 {
            tx = grid1.x + sx;
            qx -= f1;
        } else {
            tx = grid1.x;
        }

        /* Note (below) the case (qx == f2), where */
        /* the LOS exactly meets the corner of a tile. */
        while grid2.y - ty != 0 {
            if !square_isprojectable(game_data, c, Loc { x: tx, y: ty }) {
                return false;
            }

            qx += m;

            if qx < f2 {
                ty += sy;
            } else if qx > f2 {
                tx += sx;
                if !square_isprojectable(game_data, c, Loc { x: tx, y: ty }) {
                    return false;
                }
                qx -= f1;
                ty += sy;
            } else {
                tx += sx;
                qx -= f1;
                ty += sy;
            }
        }
    }

    /* Assume los */
    true
}

/// Mark the currently seen grids, then wipe in preparation for recalculating
/// (`src/cave-view.c:mark_wasseen:435-450`, static).
fn mark_wasseen(c: &mut Chunk<Object, Monster>) {
    /* Save the old "view" grids for later */
    for y in 0..c.height {
        for x in 0..c.width {
            let grid = Loc { x, y };
            if sqinfo_has(c, grid, SQUARE_SEEN) {
                sqinfo_on(c, grid, SQUARE_WASSEEN);
                sqinfo_off(c, grid, SQUARE_SEEN);
            }
            sqinfo_off(c, grid, SQUARE_VIEW);
            sqinfo_off(c, grid, SQUARE_CLOSE_PLAYER);
        }
    }
}

/// Help glow_can_light_wall(), add_light() and calc_lighting():  check for
/// whether a wall can appear to be lit, as viewed by the player, by a light
/// source regardless of line-of-sight details.
/// \param c Is the chunk in which to do the evaluation.
/// \param p Is the player to test.
/// \param sgrid Is the location of the light source.
/// \param wgrid Is the location of the wall.
/// \return Return true if the wall will appear to be lit for the player.
/// Otherwise, return false.
/// (`src/cave-view.c:source_can_light_wall:463-521`, static.)
fn source_can_light_wall(
    game_data: &GameData,
    c: &Chunk<Object, Monster>,
    p: &Player,
    sgrid: Loc,
    wgrid: Loc,
) -> bool {
    let sn = next_grid(wgrid, motion_dir(wgrid, sgrid));

    /*
     * If the light source is coincident with the wall, all faces will be
     * lit, and the player can potentially see it if it's within range and
     * the line of sight isn't broken.
     */
    if loc_eq(sn, wgrid) {
        return true;
    }

    /*
     * If the player is coincident with the wall, all faces of the wall are
     * visible to the player and the player can see whichever of those is
     * lit by the light source.
     */
    let pn = next_grid(wgrid, motion_dir(wgrid, p.grid));
    if loc_eq(pn, wgrid) {
        return true;
    }

    /*
     * For the lit face of the wall to be visible to the player, the
     * view directions from the wall to the player and the wall to the
     * light source must share at least one component.
     */
    let cn = if sn.x == pn.x {
        /*
         * If the view directions share both components, the lit face
         * will be visible to the player if in range and the line of
         * sight isn't broken.
         */
        if sn.y == pn.y {
            return true;
        }
        Loc {
            x: sn.x,
            y: wgrid.y,
        }
    } else if sn.y == pn.y {
        Loc {
            x: wgrid.x,
            y: sn.y,
        }
    } else {
        /*
         * If the view directions don't share a component, the lit face
         * is not visible to the player.
         */
        return false;
    };

    /*
     * When only one component of the view directions is shared, take the
     * common component and test whether there's a wall there that would
     * block the player's view of the lit face.  That prevents instances
     * like this:
     *  p
     * ###1#
     *  @
     * where both the light-emitting monster, 'p', and the player, '@',
     * have line of sight to the wall, '1', but the face of '1' that would
     * be lit is blocked by the wall immediately to the left of '1'.
     */
    square_allowslos(game_data, c, cn)
}

/// Help calc_lighting():  check for whether a wall marked with SQUARE_GLOW
/// can appear to be lit, as viewed by the player regardless of line-of-sight
/// details.
/// \param c Is the chunk in which to do the evaluation.
/// \param p Is the player to test.
/// \param wgrid Is the location of the wall.
/// \return Return true if the wall will appear to be lit for the player.
/// Otherwise, return false.
/// (`src/cave-view.c:glow_can_light_wall:533-603`, static.)
fn glow_can_light_wall(
    game_data: &GameData,
    c: &Chunk<Object, Monster>,
    p: &Player,
    wgrid: Loc,
) -> bool {
    let pn = next_grid(wgrid, motion_dir(wgrid, p.grid));

    /*
     * If the player is in the wall grid, the player will see the lit face.
     */
    if loc_eq(pn, wgrid) {
        return true;
    }

    /*
     * If the grid in the direction of the player is not a wall and is
     * glowing, it'll illuminate the wall.
     */
    if square_allowslos(game_data, c, pn) && square_isglow(c, pn) {
        return true;
    }

    /*
     * Try the two neighboring squares adjacent to the one in the direction
     * of the player to see if one or more will illuminate the wall by
     * glowing.  Those could be out of bounds if the direction isn't
     * diagonal.
     */
    if pn.x != wgrid.x {
        if pn.y != wgrid.y {
            let chk = Loc {
                x: pn.x,
                y: wgrid.y,
            };
            if square_allowslos(game_data, c, chk)
                && square_isglow(c, chk)
                && source_can_light_wall(game_data, c, p, chk, wgrid)
            {
                return true;
            }
            let chk = Loc {
                x: wgrid.x,
                y: pn.y,
            };
            if square_allowslos(game_data, c, chk)
                && square_isglow(c, chk)
                && source_can_light_wall(game_data, c, p, chk, wgrid)
            {
                return true;
            }
        } else {
            let chk = Loc {
                x: pn.x,
                y: wgrid.y - 1,
            };
            if crate::cave::square::square_in_bounds(c, chk)
                && square_allowslos(game_data, c, chk)
                && square_isglow(c, chk)
                && source_can_light_wall(game_data, c, p, chk, wgrid)
            {
                return true;
            }
            let chk = Loc {
                x: pn.x,
                y: wgrid.y + 1,
            };
            if crate::cave::square::square_in_bounds(c, chk)
                && square_allowslos(game_data, c, chk)
                && square_isglow(c, chk)
                && source_can_light_wall(game_data, c, p, chk, wgrid)
            {
                return true;
            }
        }
    } else {
        let chk = Loc {
            x: wgrid.x - 1,
            y: pn.y,
        };
        if crate::cave::square::square_in_bounds(c, chk)
            && square_allowslos(game_data, c, chk)
            && square_isglow(c, chk)
            && source_can_light_wall(game_data, c, p, chk, wgrid)
        {
            return true;
        }
        let chk = Loc {
            x: wgrid.x + 1,
            y: pn.y,
        };
        if crate::cave::square::square_in_bounds(c, chk)
            && square_allowslos(game_data, c, chk)
            && square_isglow(c, chk)
            && source_can_light_wall(game_data, c, p, chk, wgrid)
        {
            return true;
        }
    }

    /*
     * The adjacent squares towards the player won't light the wall by
     * by glowing.
     */
    false
}

/// Help calc_lighting():  add in the effect of a light source.
/// \param c Is the chunk to use.
/// \param p Is the player to use.
/// \param sgrid Is the location of the light source.
/// \param radius Is the radius, in grids, of the light source.
/// \param inten Is the intensity of the light source.
/// This is a brute force approach.  Some computation probably could be saved by
/// propagating the light out from the source and terminating paths when they
/// reach a wall.
/// (`src/cave-view.c:add_light:616-649`, static.)
fn add_light(
    game_data: &GameData,
    c: &mut Chunk<Object, Monster>,
    p: &Player,
    sgrid: Loc,
    radius: i32,
    inten: i32,
) {
    for y in -radius..=radius {
        for x in -radius..=radius {
            let grid = loc_sum(sgrid, Loc { x, y });
            let dist = distance(sgrid, grid);
            if !crate::cave::square::square_in_bounds(c, grid) {
                continue;
            }
            if dist > radius {
                continue;
            }
            /* Don't propagate the light through walls. */
            if !los(game_data, c, sgrid, grid) {
                continue;
            }
            /*
             * Only light a wall if the face lit is possibly visible
             * to the player.
             */
            if !square_allowslos(game_data, c, grid)
                && !source_can_light_wall(game_data, c, p, sgrid, grid)
            {
                continue;
            }
            /* Adjust the light level */
            let light = &mut c.squares[grid.y as usize][grid.x as usize].light;
            if inten > 0 {
                /* Light getting less further away */
                *light += inten - dist;
            } else {
                /* Light getting greater further away */
                *light += inten + dist;
            }
        }
    }
}

/// Calculate light level for every grid in view - stolen from Sil
/// (`src/cave-view.c:calc_lighting:654-725`, static.)
fn calc_lighting(game_data: &GameData, p: &mut Player, c: &mut Chunk<Object, Monster>) {
    let light = p.state.cur_light;
    let radius = abs(light) - 1;
    let old_light = crate::cave::square::square_light(c, p.grid);

    /* Starting values based on permanent light */
    for y in 0..c.height {
        for x in 0..c.width {
            let grid = Loc { x, y };
            let lit = square_isglow(c, grid)
                && (square_allowslos(game_data, c, grid)
                    || glow_can_light_wall(game_data, c, p, grid));
            c.squares[y as usize][x as usize].light = i32::from(lit);

            /* Squares with bright terrain have intensity 2 */
            if square_isbright(game_data, c, grid) {
                c.squares[y as usize][x as usize].light += 2;
                for step in DDGRID_DDD.iter().take(8) {
                    let adj_grid = loc_sum(grid, *step);
                    if !crate::cave::square::square_in_bounds(c, adj_grid) {
                        continue;
                    }
                    /*
                     * Only brighten a wall if the player
                     * is in position to view the face
                     * that's lit up.
                     */
                    if !square_allowslos(game_data, c, adj_grid)
                        && !source_can_light_wall(game_data, c, p, grid, adj_grid)
                    {
                        continue;
                    }
                    c.squares[adj_grid.y as usize][adj_grid.x as usize].light += 1;
                }
            }
        }
    }

    /* Light around the player */
    add_light(game_data, c, p, p.grid, radius, light);

    /* Scan monster list and add monster light or darkness */
    for k in 1..cave_monster_max(c) {
        /* Check the k'th monster */
        let mon = cave_monster(c, k).expect("a monster slot");

        /* Skip dead monsters */
        if mon.race.is_none() {
            continue;
        }

        /* Skip if the monster is hidden */
        if monster_is_camouflaged(Some(mon)) {
            continue;
        }

        /* Get light info for this monster */
        let light = game_data.monsters.records[mon.race.expect("a live monster").0 as usize].light;
        let radius = abs(light) - 1;

        /* Skip monsters not affecting light */
        if light == 0 {
            continue;
        }

        /* Skip if the player can't see it. */
        if distance(p.grid, mon.grid) - radius > i32::from(game_data.constants.max_sight) {
            continue;
        }

        add_light(game_data, c, p, mon.grid, radius, light);
    }

    /* Update light level indicator */
    if crate::cave::square::square_light(c, p.grid) != old_light {
        p.upkeep.redraw |= PR_LIGHT;
    }
}

/// Make a square part of the current view
/// (`src/cave-view.c:become_viewable:730-760`, static.)
fn become_viewable(
    game_data: &GameData,
    c: &mut Chunk<Object, Monster>,
    grid: Loc,
    p: &Player,
    close: bool,
) {
    /* Already viewable, nothing to do */
    if sqinfo_has(c, grid, SQUARE_VIEW) {
        return;
    }

    /* Add the grid to the view, make seen if it's close enough to the player */
    sqinfo_on(c, grid, SQUARE_VIEW);
    if close {
        sqinfo_on(c, grid, SQUARE_SEEN);
        sqinfo_on(c, grid, SQUARE_CLOSE_PLAYER);
    }

    /* Mark lit grids, and walls near to them, as seen */
    if square_islit(c, grid) {
        if !square_allowslos(game_data, c, grid) {
            /* For walls, check for a lit grid closer to the player */
            let gc = Loc {
                x: if grid.x < p.grid.x {
                    grid.x + 1
                } else if grid.x > p.grid.x {
                    grid.x - 1
                } else {
                    grid.x
                },
                y: if grid.y < p.grid.y {
                    grid.y + 1
                } else if grid.y > p.grid.y {
                    grid.y - 1
                } else {
                    grid.y
                },
            };
            if square_islit(c, gc) {
                sqinfo_on(c, grid, SQUARE_SEEN);
            }
        } else {
            sqinfo_on(c, grid, SQUARE_SEEN);
        }
    }
}

/// Decide whether to include a square in the current view
/// (`src/cave-view.c:update_view_one:765-830`, static.)
fn update_view_one(game_data: &GameData, c: &mut Chunk<Object, Monster>, grid: Loc, p: &Player) {
    let x = grid.x;
    let y = grid.y;
    let mut xc = x;
    let mut yc = y;

    let d = distance(grid, p.grid);
    let mut close = d < p.state.cur_light;

    /* Too far away */
    if d > i32::from(game_data.constants.max_sight) {
        return;
    }

    /* UNLIGHT players have a special radius of view */
    if player_has(p, PF_UNLIGHT) && p.state.cur_light <= 1 {
        close = d < 2 + i32::from(p.lev) / 6 - p.state.cur_light;
    }

    /* Special case for wall lighting. If we are a wall and the square in
     * the direction of the player is in LOS, we are in LOS. This avoids
     * situations like:
     * #1#############
     * #............@#
     * ###############
     * where the wall cell marked '1' would not be lit because the LOS
     * algorithm runs into the adjacent wall cell.
     */
    if !square_allowslos(game_data, c, grid) {
        let dx = x - p.grid.x;
        let dy = y - p.grid.y;
        let ax = abs(dx);
        let ay = abs(dy);
        let sx = if dx > 0 { 1 } else { -1 };
        let sy = if dy > 0 { 1 } else { -1 };

        xc = if x < p.grid.x {
            x + 1
        } else if x > p.grid.x {
            x - 1
        } else {
            x
        };
        yc = if y < p.grid.y {
            y + 1
        } else if y > p.grid.y {
            y - 1
        } else {
            y
        };

        /* Check that the cell we're trying to steal LOS from isn't a
         * wall. If we don't do this, double-thickness walls will have
         * both sides visible.
         */
        if !square_allowslos(game_data, c, Loc { x: xc, y: yc }) {
            xc = x;
            yc = y;
        }

        /* Check if we got here via the 'knight's move' rule and, if so,
         * don't steal LOS. */
        if (ax == 2
            && ay == 1
            && square_allowslos(game_data, c, Loc { x: x - sx, y })
            && !square_allowslos(
                game_data,
                c,
                Loc {
                    x: x - sx,
                    y: y - sy,
                },
            ))
            || (ax == 1
                && ay == 2
                && square_allowslos(game_data, c, Loc { x, y: y - sy })
                && !square_allowslos(
                    game_data,
                    c,
                    Loc {
                        x: x - sx,
                        y: y - sy,
                    },
                ))
        {
            xc = x;
            yc = y;
        }
    }

    if los(game_data, c, p.grid, Loc { x: xc, y: yc }) {
        become_viewable(game_data, c, grid, p, close);
    }
}

/// Update view for a single square
/// (`src/cave-view.c:update_one:835-878`, static.)
fn update_one(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
) {
    /* Remove view if blind */
    let is_seen = if player.timed[TMD_BLIND as usize] != 0 {
        sqinfo_off(level_mut(game_state, c), grid, SQUARE_SEEN);
        sqinfo_off(level_mut(game_state, c), grid, SQUARE_CLOSE_PLAYER);
        false
    } else {
        square_isseen(level(game_state, c), grid)
    };

    if is_seen {
        /* Check visible squares for traps. */
        square_reveal_trap(
            game_state, player, messages, event_bus, c, grid, false, true,
        );

        if !square_wasseen(level(game_state, c), grid) {
            /* Square went from unseen -> seen */
            if square_isfeel(level(game_state, c), grid) {
                let chunk = level_mut(game_state, c);
                chunk.feeling_squares += 1;
                flag_off(
                    &mut chunk.squares[grid.y as usize][grid.x as usize].info,
                    SQUARE_SIZE,
                    SQUARE_FEEL,
                );
                /*
                 * Don't display feeling if it will display
                 * for the new level
                 */
                if chunk.feeling_squares == game_data.constants.feeling_need
                    && !player.upkeep.only_partial
                {
                    // display_feeling(true) (cmd-cave.c:1737) and PR_FEELING
                    // (cave-view.c:863-864): M10's display, P6.9's redraw.
                    todo!("display_feeling is M10's (cave-view.c:863)")
                }
            }

            square_note_spot(
                game_data, game_state, player, rng, messages, event_bus, c, grid,
            );
            square_light_spot(game_state, player, event_bus, c, grid);
        } else {
            sqinfo_off(level_mut(game_state, c), grid, SQUARE_WASSEEN);
        }
    } else if square_wasseen(level(game_state, c), grid) {
        /* Square went from seen -> unseen */
        square_light_spot(game_state, player, event_bus, c, grid);
        sqinfo_off(level_mut(game_state, c), grid, SQUARE_WASSEEN);
    }
}

/// Update the player's current view
/// Rust ownership signature.
/// Port of `src/cave-view.c:update_view:883-926`.
pub fn update_view(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    p: &mut Player,
) {
    /* Record the current view */
    mark_wasseen(level_mut(game_state, c));

    /* Calculate light levels */
    calc_lighting(game_data, p, level_mut(game_state, c));

    /* Assume we can view the player grid */
    sqinfo_on(level_mut(game_state, c), p.grid, SQUARE_VIEW);
    if p.state.cur_light > 0
        || square_islit(level(game_state, c), p.grid)
        || player_has(p, PF_UNLIGHT)
    {
        sqinfo_on(level_mut(game_state, c), p.grid, SQUARE_SEEN);
        sqinfo_on(level_mut(game_state, c), p.grid, SQUARE_CLOSE_PLAYER);
    }
    /*
     * If the player is blind or has no light and in terrain that was
     * remembered to be impassable, forget the remembered terrain.  This
     * will have to be modified in variants that have timed effects which
     * allow a player to move through impassable terrain.  Cannot use
     * no_light() here:  still evaluating if the player's grid is seen.
     */
    if (p.timed[TMD_BLIND as usize] != 0 || (p.state.cur_light <= 0 && !player_has(p, PF_UNLIGHT)))
        && square_isknown(game_state, p, c, p.grid)
        && !square_ispassable(
            game_data,
            level(game_state, p.cave.expect("the player's chunk")),
            p.grid,
        )
    {
        square_forget(game_state, p, c, p.grid);
    }

    let (height, width) = {
        let chunk = level(game_state, c);
        (chunk.height, chunk.width)
    };
    for y in 0..height {
        for x in 0..width {
            let grid = Loc { x, y };
            /*
             * A square in LOS gets marked as in the view,
             * and perhaps seen
             */
            update_view_one(game_data, level_mut(game_state, c), grid, p);

            /* Update the grid */
            update_one(game_data, game_state, p, rng, messages, event_bus, c, grid);
        }
    }
}

/// Returns true if the player's grid is dark
/// Port of `src/cave-view.c:no_light:932-935`.
pub fn no_light(game_state: &GameState, p: &Player) -> bool {
    !square_isseen(
        level(game_state, game_state.cave.expect("a level in play")),
        p.grid,
    )
}
