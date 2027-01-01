//! \file project.c
//! \brief The project() function and helpers
//!
//! Copyright (c) 1997 Ben Harrison, James E. Wilson, Robert A. Koeneke.
//! See the repository licence and the upstream file's full notice.
//!
//! Port citation: `src/project.c:project:576`. T1.19 adds the generated root
//! functions and the `feat`, `mon`, `obj` and `player` child declarations.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_off, flag_on};
use crate::cave::square::{square, square_isbelievedwall, square_ispassable, square_isprojectable};
use crate::cave::square::{square_in_bounds, square_isproject, square_isview};
use crate::cave::view::{distance, los};
use crate::cave::{cave_find_decoy, cave_monster, DDGRID_DDD};
use crate::game::event::{event_signal_blast, event_signal_bolt};
use crate::gen::angles::ANGLE_TO_GRID;
use crate::list::player_timed::TMD_BLIND;
use crate::list::player_timed::TMD_COVERTRACKS;
use crate::list::square_flags::SQUARE_PROJECT;
use crate::mon::predicate::{monster_is_powerful, monster_is_visible};
use crate::mon::types::Monster;
use crate::obj::source::EffectSource;
use crate::obj::types::Object;
use crate::player::calcs::{
    handle_stuff, health_track, monster_race_track, update_stuff, PlayerDisplay,
};
use crate::player::types::ChunkId;
use crate::player::types::Player;
use crate::rules::effects::EffectRuntime;
use crate::rules::project::feat::project_f;
use crate::rules::project::mon::project_m;
use crate::rules::project::obj::project_o;
use crate::rules::project::player::project_p;
use crate::types::cave::Chunk;
use crate::types::cave::SQUARE_SIZE;
use crate::types::event::GameEventType::{EVENT_BOLT, EVENT_EXPLOSION};
use crate::types::misc::Loc;
use crate::types::misc::{MonsterId, ObjectRef};

// Flags used by the path and reachability queries (`src/project.h:83-99`).
pub const PROJECT_NONE: i32 = 0x0000;
pub const PROJECT_JUMP: i32 = 0x0001;
pub const PROJECT_BEAM: i32 = 0x0002;
pub const PROJECT_GRID: i32 = 0x0010;
pub const PROJECT_ITEM: i32 = 0x0020;
pub const PROJECT_KILL: i32 = 0x0040;
pub const PROJECT_HIDE: i32 = 0x0080;
pub const PROJECT_ARC: i32 = 0x0400;
pub const PROJECT_PLAY: i32 = 0x0800;
pub const PROJECT_SELF: i32 = 0x4000;
pub const PROJECT_THRU: i32 = 0x0004;
pub const PROJECT_STOP: i32 = 0x0008;
pub const PROJECT_INFO: i32 = 0x1000;
pub const PROJECT_SHORT: i32 = 0x2000;
pub const PROJECT_ROCK: i32 = 0x8000;

/// Port of `src/project.c:proj_name_to_idx:60-69`.
pub fn proj_name_to_idx(name: Option<&std::ffi::CStr>) -> i32 {
    use crate::list::elements::ELEM_COUNT;
    use crate::list::projections::PROJ_COUNT;

    const NAMES: [&str; ELEM_COUNT + PROJ_COUNT + 1] = {
        let mut names = ["MAX"; ELEM_COUNT + PROJ_COUNT + 1];
        let mut index = 0;
        macro_rules! add_name {
            ($name:ident) => {
                names[index] = stringify!($name);
                index += 1;
            };
        }
        crate::list_elements_entries!(add_name);
        crate::list_projections_entries!(add_name);
        assert!(index == ELEM_COUNT + PROJ_COUNT);
        names
    };
    let Some(name) = name else {
        return -1;
    };
    NAMES
        .iter()
        .position(|candidate| name.to_bytes().eq_ignore_ascii_case(candidate.as_bytes()))
        .map_or(-1, |index| index as i32)
}

#[test]
fn projection_name_lookup_matches_the_pinned_list() {
    use crate::list::elements::ELEM_COLD;
    use crate::list::projections::{PROJ_LIGHT_WEAK, PROJ_MAX};

    assert_eq!(proj_name_to_idx(Some(c"cold")), ELEM_COLD);
    assert_eq!(proj_name_to_idx(Some(c"light_weak")), PROJ_LIGHT_WEAK);
    assert_eq!(proj_name_to_idx(Some(c"MAX")), PROJ_MAX);
    assert_eq!(proj_name_to_idx(Some(c"LIGHT_WEAKx")), -1);
}

/// Determine the path taken by a projection.
///
/// The projection will always start from the grid1, and will travel
/// towards grid2, touching one grid per unit of distance along
/// the major axis, and stopping when it enters the finish grid or a
/// wall grid, or has travelled the maximum legal distance of "range".
///
/// Note that "distance" in this function (as in the "update_view()" code)
/// is defined as "MAX(dy,dx) + MIN(dy,dx)/2", which means that the player
/// actually has an "octagon of projection" not a "circle of projection".
///
/// The path grids are saved into the grid array pointed to by "gp", and
/// there should be room for at least "range" grids in "gp".  Note that
/// due to the way in which distance is calculated, this function normally
/// uses fewer than "range" grids for the projection path, so the result
/// of this function should never be compared directly to "range".  Note
/// that the initial grid grid1 is never saved into the grid array, not
/// even if the initial grid is also the final grid.  XXX XXX XXX
///
/// The "flg" flags can be used to modify the behavior of this function.
///
/// In particular, the "PROJECT_STOP" and "PROJECT_THRU" flags have the same
/// semantics as they do for the "project" function, namely, that the path
/// will stop as soon as it hits a monster, or that the path will continue
/// through the finish grid, respectively.
///
/// The "PROJECT_JUMP" flag, which for the "project()" function means to
/// start at a special grid (which makes no sense in this function), means
/// that the path should be "angled" slightly if needed to avoid any wall
/// grids, allowing the player to "target" any grid which is in "view".
/// This flag is non-trivial and has not yet been implemented, but could
/// perhaps make use of the "vinfo" array (above).  XXX XXX XXX
///
/// This function returns the number of grids (if any) in the path.  This
/// function will return zero if and only if grid1 and grid2 are equal.
///
/// This algorithm is similar to, but slightly different from, the one used
/// by "update_view_los()", and very different from the one used by "los()".
/// A Rust caller can shorten the result with a smaller buffer. Only stored
/// squares of the queried chunk are returned.
/// Rust ownership signature.
/// Port of `src/project.c:project_path:123-353`.
pub fn project_path(
    game_data: &crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    player: &crate::player::types::Player,
    c: crate::player::types::ChunkId,
    gp: &mut [crate::types::misc::Loc],
    range: i32,
    grid1: crate::types::misc::Loc,
    grid2: crate::types::misc::Loc,
    flg: i32,
) -> i32 {
    let Some(chunk) = game_state.chunk(c) else {
        return 0;
    };
    if grid1 == grid2 || square(chunk, grid1).is_none() {
        return 0;
    }

    let dx = i64::from(grid2.x) - i64::from(grid1.x);
    let dy = i64::from(grid2.y) - i64::from(grid1.y);
    let ax = dx.abs();
    let ay = dy.abs();
    let x_step = Loc {
        x: dx.signum() as i32,
        y: 0,
    };
    let y_step = Loc {
        x: 0,
        y: dy.signum() as i32,
    };
    let (major, minor, major_step, minor_step) = if ay > ax {
        (ay, ax, y_step, x_step)
    } else {
        (ax, ay, x_step, y_step)
    };
    let diagonal = major == minor;
    let mut grid = Loc {
        x: grid1.x + major_step.x,
        y: grid1.y + major_step.y,
    };
    if diagonal {
        grid.x += minor_step.x;
        grid.y += minor_step.y;
    }

    // Divide the C slant's fraction and thresholds by the nonzero minor span.
    let mut fraction = minor;
    let mut minor_steps = i64::from(diagonal);
    let mut count = 0;
    let decoy = cave_find_decoy(chunk);
    for path_grid in gp {
        let Some(cell) = square(chunk, grid) else {
            break;
        };
        *path_grid = grid;
        count += 1;

        if i64::from(count) + minor_steps / 2 >= i64::from(range)
            || (flg & PROJECT_THRU == 0 && grid == grid2)
        {
            break;
        }
        if flg & PROJECT_ROCK == 0 {
            let wall = if flg & PROJECT_INFO != 0 {
                square_isbelievedwall(game_data, game_state, player, c, grid)
            } else {
                !square_isprojectable(game_data, chunk, grid)
            };
            if wall {
                break;
            }
        }
        if flg & PROJECT_STOP != 0 && (cell.mon != 0 || grid == decoy) {
            break;
        }

        fraction += 2 * minor;
        if fraction >= major {
            fraction -= 2 * major;
            minor_steps += 1;
            grid.x += minor_step.x;
            grid.y += minor_step.y;
        }
        grid.x += major_step.x;
        grid.y += major_step.y;
    }
    count
}
/// Determine if a bolt spell cast from grid1 to grid2 will arrive
/// at the final destination, assuming that no monster gets in the way,
/// using the project_path() function to check the projection path.
///
/// Note that no grid is ever projectable() from itself.
///
/// This function is used to determine if the player can (easily) target
/// a given grid, and if a monster can target the player.
/// Rust ownership signature.
/// Port of `src/project.c:projectable:366-391`.
pub fn projectable(
    game_data: &crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    player: &crate::player::types::Player,
    c: crate::player::types::ChunkId,
    grid1: crate::types::misc::Loc,
    grid2: crate::types::misc::Loc,
    flg: i32,
) -> bool {
    let Some(chunk) = game_state.chunk(c) else {
        return false;
    };
    let mut range = i32::from(game_data.constants.max_range);
    if flg & PROJECT_SHORT != 0
        && player
            .timed
            .get(TMD_COVERTRACKS as usize)
            .is_some_and(|&timer| timer != 0)
    {
        range /= 4;
    }
    let mut path = [Loc::default(); 512];
    let count = project_path(
        game_data, game_state, player, c, &mut path, range, grid1, grid2, flg,
    );
    path[..count as usize]
        .last()
        .is_some_and(|&end| square_ispassable(game_data, chunk, end) && end == grid2)
}

/// Find the grid from which the effect originates.
/// Port of `src/project.c:origin_get_loc:406-429`.
pub fn origin_get_loc(
    player: &Player,
    chunk: &Chunk<Object, Monster>,
    origin: &EffectSource<'_>,
) -> Loc {
    let missing = Loc { x: -1, y: -1 };
    match origin {
        EffectSource::Monster(id) if id.0 > 0 && (id.0 as usize) < chunk.monsters.len() => {
            // C stores an empty monster slot as a zeroed record.
            cave_monster(chunk, i32::from(id.0)).map_or_else(Loc::default, |monster| monster.grid)
        }
        EffectSource::Trap(Some(trap)) => trap.grid,
        EffectSource::Player | EffectSource::Object(_) | EffectSource::ChestTrap(_) => player.grid,
        EffectSource::None | EffectSource::Monster(_) | EffectSource::Trap(None) => missing,
    }
}

/// Generic projection of a bolt, beam, ball or arc.
///
/// Returns true if anything was noticed. `obj` is the item in use, which the
/// projection leaves alone.
/// Rust ownership signature.
/// Port of `src/project.c:project:576-1047`.
pub fn project(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    mut rad: i32,
    finish: Loc,
    dam: i32,
    typ: i32,
    mut flg: i32,
    degrees_of_arc: i32,
    diameter_of_source: u8,
    obj: Option<ObjectRef>,
) -> bool {
    let cave_id = runtime.context.state.cave.expect("the active dungeon");
    // Assume the player sees nothing
    let mut notice = false;
    // Notify the UI if it can draw this projection
    let drawing = false;
    let blind = runtime.context.player.timed[TMD_BLIND as usize] != 0;

    // Flush any pending output
    flush_upkeep(runtime);

    // No projection path - jump to target
    let start = if flg & PROJECT_JUMP != 0 {
        flg &= !PROJECT_JUMP;
        finish
    } else {
        let start = origin_get_loc(runtime.context.player, level(runtime, cave_id), origin);
        // Default to finish grid
        if start.y == -1 && start.x == -1 {
            finish
        } else {
            start
        }
    };

    // Default center of explosion (if any)
    let mut centre = start;

    // An arc spell with no width and a non-zero radius is a beam of defined
    // length.
    if flg & PROJECT_ARC != 0 && degrees_of_arc == 0 && rad != 0 {
        flg &= !PROJECT_ARC;
        flg |= PROJECT_BEAM | PROJECT_THRU;
    }

    // Coordinates of the affected grids, and their distances
    let mut blast: Vec<(Loc, i32)> = Vec::with_capacity(256);
    let mut path_grid = [Loc::default(); 512];
    let mut num_path_grids = 0;
    let (mut n1y, mut n1x) = (0, 0);

    // A single grid is stored; otherwise travel along the projection path
    if start == finish {
        blast.push((finish, 0));
        centre = finish;
        mark(runtime, cave_id, finish);
    } else {
        // Start from caster
        let (mut y, mut x) = (start.y, start.x);
        let context = &mut *runtime.context;
        num_path_grids = project_path(
            context.data,
            context.state,
            context.player,
            cave_id,
            &mut path_grid,
            i32::from(context.data.constants.max_range),
            start,
            finish,
            flg,
        );

        // Some beams have limited length
        if flg & PROJECT_BEAM != 0 && rad > 0 && rad < num_path_grids {
            num_path_grids = rad;
        }

        // Project along the path (except for arcs)
        if flg & PROJECT_ARC == 0 {
            for i in 0..num_path_grids {
                let (oy, ox) = (y, x);
                let next = path_grid[i as usize];
                // Balls explode before reaching walls
                if !square_ispassable(runtime.context.data, level(runtime, cave_id), next)
                    && rad > 0
                    && flg & PROJECT_BEAM == 0
                {
                    break;
                }
                (y, x) = (next.y, next.x);

                // Beams collect all grids in the path, all other methods
                // only the final grid
                if flg & PROJECT_BEAM != 0 || i == num_path_grids - 1 {
                    blast.push((next, 0));
                    mark(runtime, cave_id, next);
                }

                // Only do visuals if requested and within range limit
                if !blind && flg & PROJECT_HIDE == 0 {
                    let seen = square_isview(level(runtime, cave_id), next);
                    let beam = flg & PROJECT_BEAM != 0;
                    event_signal_bolt(
                        runtime.context.events,
                        EVENT_BOLT,
                        typ,
                        drawing,
                        seen,
                        beam,
                        oy,
                        ox,
                        y,
                        x,
                    );
                }
            }
        }

        // Save the "blast epicenter"
        if rad > 0 && flg & PROJECT_BEAM == 0 {
            centre = Loc { x, y };
        }
    }

    // Now check for explosions. Beams have already stored all their grids.
    let max_range = i32::from(runtime.context.data.constants.max_range);
    if rad > 0 && flg & PROJECT_BEAM == 0 {
        // Pre-calculate some things for arcs
        if flg & PROJECT_ARC != 0 && num_path_grids != 0 {
            // Explosion centers on the caster
            centre = start;
            // The radius of arcs cannot be more than 20
            rad = rad.min(20);
            // Reorient the grid forming the end of the arc's centerline
            let i = if num_path_grids < 21 {
                num_path_grids - 1
            } else {
                20
            };
            n1y = path_grid[i as usize].y - centre.y + 20;
            n1x = path_grid[i as usize].x - centre.x + 20;
        }
        // The dimension of the damage table limits the maximum radius
        rad = rad.min(max_range);

        // If the explosion centre hasn't been saved already, save it now
        if blast.is_empty() {
            blast.push((centre, 0));
            mark(runtime, cave_id, centre);
        }

        // Scan every grid that might possibly be in the blast radius
        for y in centre.y - rad..=centre.y + rad {
            for x in centre.x - rad..=centre.x + rad {
                let grid = Loc { x, y };
                // Center grid has already been stored
                if grid == centre {
                    continue;
                }
                // Precaution: stay within area limit
                if blast.len() >= 255 {
                    break;
                }
                let data = &*runtime.context.data;
                let chunk = level(runtime, cave_id);
                // Ignore "illegal" locations
                if !square_in_bounds(chunk, grid) {
                    continue;
                }

                // Most explosions are stopped by walls. All explosions can
                // affect one layer of terrain which is passable but not
                // projectable.
                if flg & PROJECT_THRU != 0 || square_ispassable(data, chunk, grid) {
                    // A wall grid needs a neighbor in line of sight
                    if !square_isprojectable(data, chunk, grid)
                        && !DDGRID_DDD.iter().take(8).any(|offset| {
                            let adjacent = Loc {
                                x: grid.x + offset.x,
                                y: grid.y + offset.y,
                            };
                            los(data, chunk, centre, adjacent)
                        })
                    {
                        continue;
                    }
                } else if !square_isprojectable(data, chunk, grid) {
                    continue;
                }

                // Must be within maximum distance
                let dist_from_centre = distance(centre, grid);
                if dist_from_centre > rad {
                    continue;
                }

                // Mark grids which are on the projection path
                let on_path = path_grid[..num_path_grids as usize].contains(&grid);

                // Do we need to consider a restricted angle?
                if flg & PROJECT_ARC != 0 {
                    // Reorient the current grid for table access
                    let n2y = y - start.y + 20;
                    let n2x = x - start.x + 20;
                    // The angular difference (/2) between the lines to the
                    // end of the arc's center line and to the current grid
                    let rotate = 90 - i32::from(ANGLE_TO_GRID[n1y as usize][n1x as usize]);
                    let tmp =
                        (i32::from(ANGLE_TO_GRID[n2y as usize][n2x as usize]) + rotate).abs() % 180;
                    let diff = (90 - tmp).abs();
                    // Skip a larger difference than allowed, unless it is on
                    // the target path
                    if diff >= (degrees_of_arc + 6) / 4 && !on_path {
                        continue;
                    }
                }

                // Accept remaining grids in LOS or on the projection path
                if los(data, chunk, centre, grid) || on_path {
                    blast.push((grid, dist_from_centre));
                    mark(runtime, cave_id, grid);
                }
            }
        }
    }

    // Calculate the actual damage at each distance
    let dam_at_dist: Vec<i32> = (0..=max_range)
        .map(|i| {
            if i > rad {
                // No damage outside the radius
                0
            } else if diameter_of_source == 0 || i == 0 {
                ((dam + i) / (i + 1)) as u32 as i32
            } else {
                // Full strength to the source diameter, then reducing
                let scaled = ((i32::from(diameter_of_source) * dam) / (i + 1)) as u32;
                scaled.min(dam as u32) as i32
            }
        })
        .collect();

    // Sort the blast grids by distance from the centre
    let mut k = 0;
    for i in 0..=rad {
        let from = k;
        for j in from..blast.len() {
            if blast[j].1 == i {
                blast.swap(j, k);
                k += 1;
            }
        }
    }

    // Establish which grids are visible
    let chunk = level(runtime, cave_id);
    let seen: Vec<bool> = blast
        .iter()
        .map(|&(grid, _)| {
            (runtime.panel_contains)(grid)
                && square_isview(chunk, grid)
                && !blind
                && flg & PROJECT_HIDE == 0
        })
        .collect();

    // Tell the UI to display the blast
    let grids: Vec<Loc> = blast.iter().map(|&(grid, _)| grid).collect();
    let distances: Vec<i32> = blast.iter().map(|&(_, distance)| distance).collect();
    event_signal_blast(
        runtime.context.events,
        EVENT_EXPLOSION,
        typ,
        blast.len() as i32,
        &distances,
        drawing,
        &seen,
        &grids,
        centre,
    );

    let damage = |distance: i32| dam_at_dist[distance as usize];

    // Affect objects on every relevant grid
    if flg & PROJECT_ITEM != 0 {
        for &(grid, dist) in &blast {
            if project_o(runtime, origin, centre, dist, grid, damage(dist), typ, obj) {
                notice = true;
            }
        }
    }

    // Check monsters
    if flg & PROJECT_KILL != 0 {
        let mut was_obvious = false;
        let mut did_hit = false;
        let mut num_hit = 0;
        let mut last_hit_grid = Loc::default();

        for &(grid, dist) in &blast {
            let chunk = level(runtime, cave_id);
            // Check this monster hasn't been processed already
            if !square_isproject(chunk, grid) {
                continue;
            }
            // Check there is actually a monster here
            let index = square(chunk, grid).expect("a blast grid").mon;
            if index <= 0 {
                continue;
            }
            project_m(
                runtime,
                origin,
                centre,
                dist,
                grid,
                damage(dist),
                typ,
                flg,
                &mut did_hit,
                &mut was_obvious,
            );
            if was_obvious {
                notice = true;
            }
            if did_hit {
                num_hit += 1;
                // The monster may have moved, or died and left an empty record
                last_hit_grid = cave_monster(level(runtime, cave_id), i32::from(index))
                    .filter(|monster| monster.race.is_some())
                    .map_or_else(Loc::default, |monster| monster.grid);
            }
        }

        // The player affected one monster
        if matches!(origin, EffectSource::Player) && num_hit == 1 && flg & PROJECT_JUMP == 0 {
            // Track if possible
            let chunk = level(runtime, cave_id);
            let index = square(chunk, last_hit_grid).map_or(0, |square| square.mon);
            if index > 0 {
                let monster = cave_monster(chunk, i32::from(index)).expect("a monster on its grid");
                if monster_is_visible(Some(monster)) {
                    let race = monster.race;
                    let upkeep = &mut runtime.context.player.upkeep;
                    monster_race_track(upkeep, race);
                    health_track(upkeep, Some(MonsterId(index)));
                }
            }
        }
    }

    // Look for the player, affect them when found
    if flg & PROJECT_PLAY != 0 {
        let mut power = 0;
        if let EffectSource::Monster(id) = origin {
            let monster = cave_monster(level(runtime, cave_id), i32::from(id.0))
                .expect("the casting monster");
            let races = &runtime.context.data.monsters.records;
            power = races[monster.race.expect("a live caster").0 as usize].spell_power;
            // Breaths from powerful monsters get power effects as well
            if monster_is_powerful(races, Some(monster)) {
                power = power.max(80);
            }
        }
        for &(grid, dist) in &blast {
            if project_p(
                runtime,
                origin,
                centre,
                dist,
                grid,
                damage(dist),
                typ,
                power,
                flg & PROJECT_SELF != 0,
            ) {
                notice = true;
                if runtime.context.player.is_dead {
                    return notice;
                }
                break;
            }
        }
    }

    // Affect features in every relevant grid
    if flg & PROJECT_GRID != 0 {
        for &(grid, dist) in &blast {
            if project_f(runtime, origin, centre, dist, grid, damage(dist), typ) {
                notice = true;
            }
        }
    }

    // Clear all the processing marks
    let chunk = runtime
        .context
        .state
        .chunk_mut(cave_id)
        .expect("the active dungeon");
    for &(grid, _) in &blast {
        flag_off(
            &mut chunk.squares[grid.y as usize][grid.x as usize].info,
            SQUARE_SIZE,
            SQUARE_PROJECT,
        );
    }

    // Update stuff if needed
    if runtime.context.player.upkeep.update != 0 {
        update_player(runtime);
    }

    // Return "something was noticed"
    notice
}

fn level<'a>(runtime: &'a EffectRuntime<'_, '_>, c: ChunkId) -> &'a Chunk<Object, Monster> {
    runtime.context.state.chunk(c).expect("the active dungeon")
}

/// Mark a grid as part of the blast.
fn mark(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc) {
    let chunk = runtime
        .context
        .state
        .chunk_mut(c)
        .expect("the active dungeon");
    flag_on(
        &mut chunk.squares[grid.y as usize][grid.x as usize].info,
        SQUARE_SIZE,
        SQUARE_PROJECT,
    );
}

/// `handle_stuff` before the projection is drawn.
fn flush_upkeep(runtime: &mut EffectRuntime<'_, '_>) {
    let map_is_visible = || true;
    let display = PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    };
    let context = &mut *runtime.context;
    handle_stuff(
        context.data,
        context.state,
        context.rng,
        runtime.messages,
        context.commands,
        context.events,
        &display,
        context.player,
    );
}

/// `update_stuff` after the projection.
fn update_player(runtime: &mut EffectRuntime<'_, '_>) {
    let map_is_visible = || true;
    let display = PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    };
    let context = &mut *runtime.context;
    update_stuff(
        context.data,
        context.state,
        context.rng,
        runtime.messages,
        context.commands,
        context.events,
        &display,
        context.player,
    );
}

pub mod feat;
pub mod mon;
pub mod obj;
pub mod player;

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/project.c:proj_idx_to_name:71-77`.
pub fn proj_idx_to_name<'a>(r#type: i32) -> Option<&'a std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
