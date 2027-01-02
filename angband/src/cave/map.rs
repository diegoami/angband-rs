#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_off, flag_on};
use crate::base::rand::Rng;
use crate::base::types::{
    add_to_point_set, loc_sum, point_set_contains, point_set_dispose, point_set_new,
};
use crate::cave::square::{
    square, square_forget, square_in_bounds, square_isbright, square_isfloor, square_islit,
    square_ismemorybad, square_isplayer, square_isprojectable, square_isroom, square_issecrettrap,
    square_isseen, square_know_pile, square_memorize, square_monster, square_object, square_trap,
};
use crate::cave::trap::{square_memorize_traps, square_reveal_trap};
use crate::cave::{object_chain, DDGRID_DDD};
use crate::game::event::event_signal_point;
use crate::list::mon_timed::MON_TMD_SLEEP;
use crate::list::options::OPT_VIEW_YELLOW_LIGHT;
use crate::list::player_flags::PF_UNLIGHT;
use crate::list::player_timed::TMD_IMAGE;
use crate::list::square_flags::*;
use crate::list::terrain::FEAT_MAX;
use crate::list::terrain::FEAT_PERM;
use crate::list::trap_flags::{TRF_GLYPH, TRF_TRAP, TRF_WEB};
use crate::mon::predicate::{monster_is_smart, monster_is_stupid, monster_is_visible};
use crate::mon::types::{Monster, MonsterRace};
use crate::obj::ignore::ignore_known_item_ok;
use crate::obj::types::Object;
use crate::player::types::{ChunkId, Player};
use crate::types::cave::{Chunk, GridData, GridLightLevel, SQUARE_SIZE};
use crate::types::event::GameEventType::EVENT_MAP;
use crate::types::misc::{Loc, PointSet, PF_SIZE, TRF_SIZE};
use crate::types::state::{EventBus, GameData, GameState, Messages};
use crate::types::trap::Trap;

// The update and redraw bits the map sets (`player-calcs.h:41,42,67,74,75`,
// P6.9's).
const PU_UPDATE_VIEW: u32 = 0x0000_0020;
const PU_MONSTERS: u32 = 0x0000_0040;
const PR_MAP: u32 = 0x0001_0000;
const PR_MONLIST: u32 = 0x0080_0000;
const PR_ITEMLIST: u32 = 0x0100_0000;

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

/// This function takes a grid location and extracts information the
/// player is allowed to know about it, filling in the grid_data structure
/// passed in 'g'.
///
/// The information filled in is as follows:
/// - g->f_idx is filled in with the terrain's feature type, or FEAT_NONE
/// if the player doesn't know anything about the grid.  The function
/// makes use of the "mimic" field in terrain in order to allow one
/// feature to look like another (hiding secret doors, invisible traps,
/// etc).  This will return the terrain type the player "Knows" about,
/// not necessarily the real terrain.
/// - g->m_idx is set to the monster index, or 0 if there is none (or the
/// player doesn't know it).
/// - g->first_kind is set to the object_kind of the first object in a grid
/// that the player knows about, or NULL for no objects.
/// - g->muliple_objects is true if there is more than one object in the
/// grid that the player knows and cares about (to facilitate any special
/// floor stack symbol that might be used).
/// - g->in_view is true if the player can currently see the grid - this can
/// be used to indicate field-of-view, such as through the
/// OPT(player, view_bright_light) option.
/// - g->lighting is set to indicate the lighting level for the grid:
/// LIGHTING_LIT by default, LIGHTING_DARK for unlit but seen grids within the
/// detection radius of a player with the UNLIGHT ability and a light source
/// with an intensity of one or less, LIGHTING_TORCH for seen and lit grids
/// within the radius of the player's light source when the view_yellow_light
/// option is on, and LIGHTING_LOS for seen and lit grids that don't qualify
/// for LIGHTING_TORCH.
/// - g->is_player is true if the player is on the given grid.
/// - g->hallucinate is true if the player is hallucinating something "strange"
/// for this grid - this should pick a random monster to show if the m_idx
/// is non-zero, and a random object if first_kind is non-zero.
///
/// NOTES:
/// This is called pretty frequently, whenever a grid on the map display
/// needs updating, so don't overcomplicate it.
///
/// Terrain is remembered separately from objects and monsters, so can be
/// shown even when the player can't "see" it.  This leads to things like
/// doors out of the player's view still change from closed to open and so on.
///
/// TODO:
/// Hallucination is a display-level hack (mostly in ui-map.c's
/// grid_data_as_text(); some here) and we need it to be a knowledge-level
/// hack.  The idea is that objects may turn into different objects, monsters
/// into different monsters, and terrain may be objects, monsters, or stay the
/// same.
/// Port of `src/cave-map.c:map_info:82-190`.
pub fn map_info(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &Player,
    rng: &mut Rng,
    grid: Loc,
    g: &mut GridData,
) {
    let cave_id = game_state.cave.expect("a level in play");
    {
        let cave = level(game_state, cave_id);
        assert!(grid.x < cave.width && grid.y < cave.height);
    }

    /* Default "clear" values, others will be set later where appropriate. */
    g.first_kind = None;
    g.trap = None;
    g.multiple_objects = false;
    g.lighting = GridLightLevel::LIGHTING_LIT;
    g.unseen_object = false;
    g.unseen_money = false;

    g.hallucinate = player.timed[TMD_IMAGE as usize] != 0;

    /* Use known feature */
    let known_id = player.cave.expect("the player's chunk");
    let known_feat = i32::from(
        square(level(game_state, known_id), grid)
            .expect("a stored square")
            .feat,
    );
    g.f_idx = match game_data.features[known_feat as usize].mimic {
        Some(mimic) => u32::from(mimic.0),
        None => known_feat as u32,
    };

    /* Monsters and player */
    let m_idx = square(level(game_state, cave_id), grid)
        .expect("a stored square")
        .mon;
    if m_idx > 0 {
        /* If the monster isn't "visible", make sure we don't list it.*/
        let mon = crate::cave::cave_monster(level(game_state, cave_id), i32::from(m_idx))
            .expect("a monster slot");

        g.m_idx = if monster_is_visible(Some(mon)) {
            m_idx as u32
        } else {
            0
        };
        g.is_player = false;
    } else {
        g.m_idx = 0;
        g.is_player = m_idx < 0;
    }

    /* Visiblity and lighting */
    let seen = square_isseen(level(game_state, cave_id), grid);
    if seen {
        let cave = level(game_state, cave_id);
        let lit = square_islit(cave, grid);

        g.in_view = true;
        if flag_has(
            &square(cave, grid).expect("a stored square").info,
            SQUARE_SIZE,
            SQUARE_CLOSE_PLAYER,
        ) {
            if player_has(player, PF_UNLIGHT) && player.state.cur_light <= 1 {
                g.lighting = if lit {
                    GridLightLevel::LIGHTING_LOS
                } else {
                    GridLightLevel::LIGHTING_DARK
                };
            } else if lit {
                g.lighting = if player.opts.opt[OPT_VIEW_YELLOW_LIGHT as usize] {
                    GridLightLevel::LIGHTING_TORCH
                } else {
                    GridLightLevel::LIGHTING_LOS
                };
            }
        } else if lit {
            g.lighting = GridLightLevel::LIGHTING_LOS;
        }

        /* Remember seen feature */
        square_memorize(game_state, player, cave_id, grid);
    } else {
        g.in_view = false;
    }

    let known = level(game_state, known_id);
    /* There is a known trap in this square */
    if square_trap(known, grid).is_some() {
        /* Scan the square trap list */
        let mut trap = square_trap(known, grid);
        while let Some(found) = trap {
            /* Accept the trap - only if not disabled, maybe we need
             * a special graphic for this */
            if found.timeout == 0
                && (flag_has(&found.flags, TRF_SIZE, TRF_TRAP)
                    || flag_has(&found.flags, TRF_SIZE, TRF_GLYPH)
                    || flag_has(&found.flags, TRF_SIZE, TRF_WEB))
            {
                g.trap = Some(Trap {
                    next: None,
                    ..found.clone()
                });
                break;
            }
            trap = found.next.as_deref();
        }
    }

    /* Objects */
    let cave = level(game_state, cave_id);
    for object in object_chain(known, square_object(known, grid)) {
        let object = object.expect("a listed known object");
        if object.kind == game_data.artifacts.unknown_gold_kind {
            g.unseen_money = true;
        } else if object.kind == game_data.artifacts.unknown_item_kind {
            g.unseen_object = true;
        } else if !ignore_known_item_ok(game_data, cave, game_state, Some(player), Some(object)) {
            if g.first_kind.is_some() {
                g.multiple_objects = true;
                break;
            }
            g.first_kind = object.kind;
        }
    }

    /* Rare random hallucination on non-outer walls */
    if g.hallucinate && g.m_idx == 0 && g.first_kind.is_none() {
        if rng.one_in_(128) && g.f_idx != FEAT_PERM as u32 {
            g.m_idx = 1;
        } else if rng.one_in_(128) && g.f_idx != FEAT_PERM as u32 {
            /* if hallucinating, we just need first_kind to not be NULL */
            g.first_kind = game_data
                .object_kinds
                .records
                .first()
                .map(|kind| crate::types::misc::ObjectKindId(kind.kidx));
        } else {
            g.hallucinate = false;
        }
    }

    debug_assert!((g.f_idx as i32) < FEAT_MAX);
    debug_assert!(
        (g.lighting as i32) >= 0 && (g.lighting as i32) < GridLightLevel::LIGHTING_MAX as i32
    );
    debug_assert!(
        g.hallucinate || (g.m_idx as i32) < i32::from(level(game_state, cave_id).mon_max)
    );
}

/// Memorize interesting viewable object/features in the given grid
///
/// This function should only be called on "legal" grids.
///
/// This function will memorize the object and/or feature in the given grid,
/// if they are (1) see-able and (2) interesting.  Note that all objects are
/// interesting, all terrain features except floors (and invisible traps) are
/// interesting, and floors (and invisible traps) are interesting sometimes
/// (depending on various options involving the illumination of floor grids).
///
/// The automatic memorization of all objects and non-floor terrain features
/// as soon as they are displayed allows incredible amounts of optimization
/// in various places, especially "map_info()" and this function itself.
///
/// Note that the memorization of objects is completely separate from the
/// memorization of terrain features, preventing annoying floor memorization
/// when a detected object is picked up from a dark floor, and object
/// memorization when an object is dropped into a floor grid which is
/// memorized but out-of-sight.
///
/// This function should be called every time the "memorization" of a grid
/// (or the object in a grid) is called into question, such as when an object
/// is created in a grid, when a terrain feature "changes" from "floor" to
/// "non-floor", and when any grid becomes "see-able" for any reason.
///
/// This function is called primarily from the "update_view()" function, for
/// each grid which becomes newly "see-able".
/// Rust ownership signature.
/// Port of `src/cave-map.c:square_note_spot:222-242`.
pub fn square_note_spot(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
) {
    /* Require "seen" flag and the current level */
    if Some(c) != game_state.cave {
        return;
    }
    if !square_isseen(level(game_state, c), grid) && !square_isplayer(level(game_state, c), grid) {
        return;
    }

    /* Make the player know precisely what is on this grid */
    square_know_pile(
        game_data, game_state, player, rng, messages, event_bus, c, grid, None,
    );

    /* Notice traps, memorize those we can see */
    if square_issecrettrap(level(game_state, c), grid) {
        square_reveal_trap(
            game_state, player, messages, event_bus, c, grid, false, true,
        );
    }
    square_memorize_traps(game_state, player, event_bus, c, grid);

    if !square_ismemorybad(game_state, player, c, grid) {
        return;
    }

    /* Memorize this grid */
    square_memorize(game_state, player, c, grid);
}

/// Tell the UI that a given map location has been updated
///
/// This function should only be called on "legal" grids.
/// Port of `src/cave-map.c:square_light_spot:251-257`.
pub fn square_light_spot(
    game_state: &mut GameState,
    player: &mut Player,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
) {
    if Some(c) == game_state.cave && player.cave.is_some() {
        player.upkeep.redraw |= PR_ITEMLIST;
        event_signal_point(event_bus, EVENT_MAP, grid.x, grid.y);
    }
}

/// This routine will Perma-Light all grids in the set passed in.
///
/// This routine is used (only) by "light_room()"
///
/// Dark grids are illuminated.
///
/// Also, process all affected monsters.
///
/// SMART monsters always wake up when illuminated
/// NORMAL monsters wake up 1/4 the time when illuminated
/// STUPID monsters wake up 1/10 the time when illuminated
/// (`src/cave-map.c:cave_light:273-306`, static.)
fn cave_light(
    races: &[MonsterRace],
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    event_bus: &mut EventBus,
    ps: &PointSet,
) {
    let cave_id = game_state.cave.expect("a level in play");

    /* Apply flag changes */
    for &point in &ps.pts[..ps.n as usize] {
        /* Perma-Light */
        sqinfo_on(level_mut(game_state, cave_id), point, SQUARE_GLOW);
    }

    /* Process the grids */
    for &point in &ps.pts[..ps.n as usize] {
        /* Redraw the grid */
        square_light_spot(game_state, player, event_bus, cave_id, point);

        /* Process affected monsters */
        if square(level(game_state, cave_id), point)
            .expect("a stored square")
            .mon
            > 0
        {
            let mut chance = 25;

            let mon = square_monster(level(game_state, cave_id), point).expect("a monster");

            /* Stupid monsters rarely wake up */
            if monster_is_stupid(races, Some(mon)) {
                chance = 10;
            }

            /* Smart monsters always wake up */
            if monster_is_smart(races, Some(mon)) {
                chance = 100;
            }

            /* Sometimes monsters wake up, and become aware if they do */
            if mon.m_timed[MON_TMD_SLEEP as usize] != 0 && rng.randint0(100) < chance {
                // monster_wake(mon, true, 100): P6.2's.
                todo!("monster_wake is P6.2's (cave-map.c:302)")
            }
        }
    }
}

/// This routine will "darken" all grids in the set passed in.
///
/// In addition, some of these grids will be "unmarked".
///
/// This routine is used (only) by "light_room()"
/// (`src/cave-map.c:cave_unlight:317-345`, static.)
fn cave_unlight(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &mut Player,
    event_bus: &mut EventBus,
    ps: &PointSet,
) {
    let cave_id = game_state.cave.expect("a level in play");

    /* Apply flag changes */
    for &point in &ps.pts[..ps.n as usize] {
        let grid = point;

        /* Darken the grid... */
        if !square_isbright(game_data, level(game_state, cave_id), point) {
            sqinfo_off(level_mut(game_state, cave_id), point, SQUARE_GLOW);
        }

        /* ...but dark-loving characters remember them */
        if player_has(player, PF_UNLIGHT) {
            square_memorize(game_state, player, cave_id, grid);
        }

        /* Forget "boring" grids */
        if square_isfloor(game_data, level(game_state, cave_id), grid) {
            square_forget(game_state, player, cave_id, grid);
        }
    }

    /* Process the grids */
    for &point in &ps.pts[..ps.n as usize] {
        /* Redraw the grid */
        square_light_spot(game_state, player, event_bus, cave_id, point);
    }
}

/*
 * Aux function -- see below
 * (`src/cave-map.c:cave_room_aux:350-363`, static.)
 */
fn cave_room_aux(game_state: &GameState, seen: &mut PointSet, grid: Loc) {
    if point_set_contains(seen, grid) != 0 {
        return;
    }

    let cave = level(game_state, game_state.cave.expect("a level in play"));

    if !square_in_bounds(cave, grid) {
        return;
    }

    if !square_isroom(cave, grid) {
        return;
    }

    /* Add it to the "seen" set */
    add_to_point_set(seen, grid);
}

/// Illuminate or darken any room containing the given location.
///
/// The character's update that follows (`update_stuff`, cave-map.c:401) is
/// P6.9's: the flags are set here and the scenarios of M8 check the rest.
/// Port of `src/cave-map.c:light_room:368-402`.
pub fn light_room(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    event_bus: &mut EventBus,
    grid: Loc,
    light: bool,
) {
    let mut ps = point_set_new(200);

    /* Add the initial grid */
    cave_room_aux(game_state, &mut ps, grid);

    /* While grids are in the queue, add their neighbors */
    let mut i = 0;
    while i < ps.n {
        /* Walls get lit, but stop light */
        let at = ps.pts[i as usize];
        if !square_isprojectable(
            game_data,
            level(game_state, game_state.cave.expect("a level in play")),
            at,
        ) {
            i += 1;
            continue;
        }

        /* Spread to the adjacent grids */
        for step in DDGRID_DDD.iter().take(8) {
            cave_room_aux(game_state, &mut ps, loc_sum(at, *step));
        }
        i += 1;
    }

    /* Now, lighten or darken them all at once */
    if light {
        cave_light(
            &game_data.monsters.records,
            game_state,
            player,
            rng,
            event_bus,
            &ps,
        );
    } else {
        cave_unlight(game_data, game_state, player, event_bus, &ps);
    }
    point_set_dispose(ps);

    /* Fully update the visuals */
    player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;

    /* Update stuff */
    // update_stuff(player): P6.9's.
    todo!("light_room ends in update_stuff, P6.9's (cave-map.c:401)")
}

/// Light or Darken the town
/// Port of `src/cave-map.c:cave_illuminate:551-609`.
pub fn cave_illuminate(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &mut Player,
    c: ChunkId,
    daytime: bool,
) {
    let (height, width) = {
        let chunk = level(game_state, c);
        (chunk.height, chunk.width)
    };

    /* Apply light or darkness */
    for y in 0..height {
        for x in 0..width {
            let mut light = false;
            let grid = Loc { x, y };

            /* Skip grids with no surrounding floors or stairs */
            for step in DDGRID_DDD.iter().take(9) {
                /* Extract adjacent (legal) location */
                let a_grid = loc_sum(grid, *step);

                /* Paranoia */
                if !crate::cave::square::square_in_bounds_fully(level(game_state, c), a_grid) {
                    continue;
                }

                /* Test */
                if square_isfloor(game_data, level(game_state, c), a_grid)
                    || crate::cave::square::square_isstairs(game_data, level(game_state, c), a_grid)
                {
                    light = true;
                }
            }

            /* Only interesting grids at night */
            if daytime || !square_isfloor(game_data, level(game_state, c), grid) {
                sqinfo_on(level_mut(game_state, c), grid, SQUARE_GLOW);
                if light {
                    square_memorize(game_state, player, c, grid);
                }
            } else if !square_isbright(game_data, level(game_state, c), grid) {
                sqinfo_off(level_mut(game_state, c), grid, SQUARE_GLOW);
                /* Like cave_unlight(), forget "boring" grids */
                if square_isfloor(game_data, level(game_state, c), grid) {
                    square_forget(game_state, player, c, grid);
                }
            }
        }
    }

    /* Light shop doorways */
    for y in 0..height {
        for x in 0..width {
            let grid = Loc { x, y };
            if !crate::cave::square::square_isshop(game_data, level(game_state, c), grid) {
                continue;
            }
            for step in DDGRID_DDD.iter().take(8) {
                let a_grid = loc_sum(grid, *step);
                sqinfo_on(level_mut(game_state, c), a_grid, SQUARE_GLOW);
                square_memorize(game_state, player, c, a_grid);
            }
        }
    }

    /* Fully update the visuals */
    player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;

    /* Redraw map, monster list */
    player.upkeep.redraw |= PR_MAP | PR_MONLIST | PR_ITEMLIST;
}

/// Expose one grid on the surface to the sun.
///
/// Update the SQUARE_GLOW flag for one grid as cave_illuminate() would do based
/// on the new terrain in the grid.
/// Port of `src/cave-map.c:expose_to_sun:617-624`.
pub fn expose_to_sun(
    game_data: &GameData,
    c: &mut Chunk<Object, Monster>,
    grid: Loc,
    daytime: bool,
) {
    if daytime || !square_isfloor(game_data, c, grid) {
        sqinfo_on(c, grid, SQUARE_GLOW);
    } else if !square_isbright(game_data, c, grid) {
        sqinfo_off(c, grid, SQUARE_GLOW);
    }
}

/// Make map features known, except wall/lava surrounded by wall/lava
/// Port of `src/cave-map.c:cave_known:629-655`.
pub fn cave_known(game_data: &GameData, game_state: &mut GameState, p: &Player) {
    let cave_id = game_state.cave.expect("a level in play");
    let known_id = p.cave.expect("the player's chunk");
    let (height, width) = {
        let chunk = level(game_state, cave_id);
        (chunk.height, chunk.width)
    };
    for y in 0..height {
        for x in 0..width {
            let grid = Loc { x, y };
            let mut count = 0;

            /* Check around the grid */
            for step in DDGRID_DDD.iter().take(8) {
                /* Extract adjacent location */
                let adj_grid = loc_sum(grid, *step);

                /* Don't count projectable or lava squares */
                if !square_isprojectable(game_data, level(game_state, cave_id), adj_grid)
                    || square_isbright(game_data, level(game_state, cave_id), adj_grid)
                {
                    count += 1;
                }
            }

            /* Internal walls not known */
            if count < 8 {
                level_mut(game_state, known_id).squares[y as usize][x as usize].feat =
                    square(level(game_state, cave_id), grid)
                        .expect("a stored square")
                        .feat;
            }
        }
    }
}

/// Apply the map lighting mode, updating remembered terrain and floor items.
fn wiz_map_light(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    chunk: ChunkId,
    player: &mut Player,
    full: bool,
    glow: bool,
) {
    use crate::cave::square::{
        square_ismark, square_isvisibletrap, square_mark, square_seemslikewall, square_sense_pile,
        square_unmark,
    };

    let (height, width) = {
        let level = level(game_state, chunk);
        (level.height, level.width)
    };
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let grid = Loc { x, y };
            if !square_seemslikewall(game_data, level(game_state, chunk), grid) {
                for step in DDGRID_DDD.iter().take(9) {
                    let neighbor = loc_sum(grid, *step);
                    if glow {
                        sqinfo_on(level_mut(game_state, chunk), neighbor, SQUARE_GLOW);
                    } else {
                        sqinfo_off(level_mut(game_state, chunk), neighbor, SQUARE_GLOW);
                    }
                    let current = level(game_state, chunk);
                    if !square_isfloor(game_data, current, neighbor)
                        || square_isvisibletrap(current, neighbor)
                    {
                        square_memorize(game_state, player, chunk, neighbor);
                        square_mark(level_mut(game_state, chunk), neighbor);
                    }
                }
            }
            if full {
                square_know_pile(
                    game_data, game_state, player, rng, messages, event_bus, chunk, grid, None,
                );
            } else {
                square_sense_pile(game_data, game_state, player, chunk, grid, None);
            }
            if !square_ismark(level(game_state, chunk), grid)
                && square_ismemorybad(game_state, player, chunk, grid)
            {
                square_forget(game_state, player, chunk, grid);
            }
        }
    }
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            square_unmark(level_mut(game_state, chunk), Loc { x, y });
        }
    }
    player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
    player.upkeep.redraw |= PR_MAP | PR_MONLIST | PR_ITEMLIST;
}

/// Illuminate a level and update remembered terrain and floor items.
/// Port of `src/cave-map.c:wiz_light:413-474`.
pub fn wiz_light(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    p: &mut Player,
    full: bool,
) {
    wiz_map_light(
        game_data, game_state, rng, messages, event_bus, c, p, full, true,
    );
}

/// Darken a level and update remembered terrain and floor items.
/// Port of `src/cave-map.c:wiz_dark:484-545`.
pub fn wiz_dark(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    p: &mut Player,
    full: bool,
) {
    wiz_map_light(
        game_data, game_state, rng, messages, event_bus, c, p, full, false,
    );
}
#[test]
fn map_light_modes_match_pinned_c() {
    use std::fmt::Write as _;

    use crate::cave::cave_new;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_GRANITE, FEAT_MORE};
    use crate::list::terrain_flags::{TF_FLOOR, TF_ROCK};
    use crate::list::trap_flags::TRF_VISIBLE;
    use crate::list::tvals::TV_LIGHT;
    use crate::obj::types::{ObjectBase, ObjectBaseId, ObjectKind};
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::misc::{ObjectId, ObjectKindId};

    let cases = include_str!("../../../parity/tests/fixtures/map-light-modes.tsv");
    assert_eq!(cases.lines().count(), 5);
    for row in cases.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let glow = fields[0] == "1";
        let full = fields[1] == "1";
        let mut data = GameData {
            features: vec![Feature::default(); FEAT_MAX as usize],
            ..GameData::default()
        };
        data.constants.level_monster_max = 1;
        data.constants.k_max = 3;
        data.constants.ordinary_kind_max = 3;
        flag_on(
            &mut data.features[FEAT_FLOOR as usize].flags,
            TF_SIZE,
            TF_FLOOR,
        );
        flag_on(
            &mut data.features[FEAT_GRANITE as usize].flags,
            TF_SIZE,
            TF_ROCK,
        );
        data.object_bases.push(ObjectBase {
            max_stack: 8,
            ..ObjectBase::default()
        });
        data.object_kinds.records = vec![
            ObjectKind::default(),
            ObjectKind {
                kidx: 1,
                sval: 1,
                name: Some(c"<unknown item>".to_owned()),
                base: Some(ObjectBaseId(0)),
                ..ObjectKind::default()
            },
            ObjectKind {
                kidx: 2,
                tval: TV_LIGHT,
                sval: 1,
                name: Some(c"& Test light~".to_owned()),
                base: Some(ObjectBaseId(0)),
                aware: true,
                ..ObjectKind::default()
            },
        ];
        data.artifacts.unknown_item_kind = Some(ObjectKindId(1));
        let mut state = GameState::default();
        let chunk = cave_new(&data, &mut state, 6, 6).unwrap();
        let memory = cave_new(&data, &mut state, 6, 6).unwrap();
        state.cave = Some(chunk);
        let mut player = Player {
            grid: Loc { x: 1, y: 1 },
            cave: Some(memory),
            obj_k: Some(Box::default()),
            ..Player::default()
        };
        let arena = level_mut(&mut state, chunk);
        for tile in arena.squares.iter_mut().flatten() {
            tile.feat = FEAT_GRANITE as u8;
            if !glow {
                flag_on(&mut tile.info, SQUARE_SIZE, SQUARE_GLOW);
            }
        }
        arena.squares[1][1].feat = FEAT_FLOOR as u8;
        arena.squares[1][2].feat = FEAT_FLOOR as u8;
        arena.squares[3][3].feat = FEAT_FLOOR as u8;
        arena.squares[3][4].feat = FEAT_MORE as u8;
        let mut trap = Trap {
            t_idx: 0,
            kind: None,
            next: None,
            grid: Loc { x: 2, y: 1 },
            power: 0,
            timeout: 0,
            flags: [0; TRF_SIZE],
        };
        flag_on(&mut trap.flags, TRF_SIZE, TRF_VISIBLE);
        arena.squares[1][2].trap = Some(Box::new(trap));
        sqinfo_on(arena, Loc { x: 4, y: 1 }, SQUARE_MARK);
        let object = ObjectId(1);
        arena.objects[1] = Some(Object {
            oidx: object.0,
            kind: Some(ObjectKindId(2)),
            number: 2,
            grid: Loc { x: 3, y: 3 },
            tval: TV_LIGHT as u8,
            sval: 1,
            ..Object::default()
        });
        arena.squares[3][3].obj = Some(object);
        let remembered = level_mut(&mut state, memory);
        remembered.squares[4][1].feat = FEAT_FLOOR as u8;
        remembered.squares[1][4].feat = FEAT_FLOOR as u8;

        let mode = if glow { wiz_light } else { wiz_dark };
        mode(
            &mut data,
            &mut state,
            &mut Rng::default(),
            &mut Messages::default(),
            &mut EventBus::default(),
            chunk,
            &mut player,
            full,
        );

        let known = level(&state, memory);
        let mut cells = String::new();
        for (tile, known_tile) in level(&state, chunk)
            .squares
            .iter()
            .flatten()
            .zip(known.squares.iter().flatten())
        {
            let glows = i32::from(flag_has(&tile.info, SQUARE_SIZE, SQUARE_GLOW));
            let marked = i32::from(flag_has(&tile.info, SQUARE_SIZE, SQUARE_MARK));
            write!(cells, "{:02x}{glows}{marked}", known_tile.feat).unwrap();
        }
        assert_eq!(cells, fields[2], "{row}");
        let known_obj = known.squares[3][3].obj.and_then(|id| known.object(id));
        let observed = [
            u32::from(known_obj.is_some()),
            known_obj.and_then(|item| item.kind).map_or(0, |id| id.0),
            known_obj.map_or(0, |item| u32::from(item.number)),
            known_obj.map_or(0, |item| u32::from(item.sval)),
            player.upkeep.update,
            player.upkeep.redraw,
        ];
        let expected: Vec<u32> = fields[3..]
            .iter()
            .map(|value| value.parse().unwrap())
            .collect();
        assert_eq!(observed, expected.as_slice(), "{row}");
    }
}
