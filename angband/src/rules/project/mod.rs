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

use crate::cave::square::{square, square_isbelievedwall, square_ispassable, square_isprojectable};
use crate::cave::{cave_find_decoy, cave_monster};
use crate::list::player_timed::TMD_COVERTRACKS;
use crate::mon::types::Monster;
use crate::obj::source::EffectSource;
use crate::obj::types::Object;
use crate::player::types::Player;
use crate::types::cave::Chunk;
use crate::types::misc::Loc;

// Flags used by the path and reachability queries (`src/project.h:83-99`).
pub const PROJECT_NONE: i32 = 0x0000;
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

pub mod feat;
pub mod mon;
pub mod obj;
pub mod player;

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/project.c:proj_idx_to_name:71-77`.
pub fn proj_idx_to_name<'a>(r#type: i32) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Generic "beam"/"bolt"/"ball" projection routine.
/// -BEN-, some changes by -LM-
///
/// \param origin Origin of the projection
/// \param rad Radius of explosion (0 = beam/bolt, 1 to 20 = ball), or maximum
/// length of arc from the source.
/// \param finish Target location (or location to travel towards)
/// \param dam Base damage to apply to monsters, terrain, objects, or player
/// \param typ Type of projection (fire, frost, dispel demons etc.)
/// \param flg Extra bit flags that control projection behavior
/// \param degrees_of_arc How wide an arc spell is (in degrees).
/// \param diameter_of_source how wide the source diameter is.
/// \param obj An object that the projection ignores
///
/// \return true if any effects of the projection were observed, else false
///
///
/// At present, there are five major types of projections:
///
/// Point-effect projection:  (no PROJECT_BEAM flag, radius of zero, and either
/// jumps directly to target or has a single source and target grid)
/// A point-effect projection has no line of projection, and only affects one
/// grid.  It is used for most area-effect spells (like dispel evil) and
/// pinpoint strikes like the monster Holding prayer.
///
/// Bolt:  (no PROJECT_BEAM flag, radius of zero, has to travel from source to
/// target)
/// A bolt travels from source to target and affects only the final grid in its
/// projection path.  If given the PROJECT_STOP flag, it is stopped by any
/// monster or character in its path (at present, all bolts use this flag).
///
/// Beam:  (PROJECT_BEAM)
/// A beam travels from source to target, affecting all grids passed through
/// with full damage.  It is never stopped by monsters in its path.  Beams
/// may never be combined with any other projection type.
///
/// Ball:  (positive radius, unless the PROJECT_ARC flag is set)
/// A ball travels from source towards the target, and always explodes.  Unless
/// specified, it does not affect wall grids, but otherwise affects any grids
/// in LOS from the center of the explosion.
/// If used with a direction, a ball will explode on the first occupied grid in
/// its path.  If given a target, it will explode on that target.  If a
/// wall is in the way, it will explode against the wall.  If a ball reaches
/// z_info->max_range without hitting anything or reaching its target, it will
/// explode at that point.
///
/// Arc:  (positive radius, with the PROJECT_ARC flag set)
/// An arc is a portion of a source-centered ball that explodes outwards
/// towards the target grid.  Like a ball, it affects all non-wall grids in
/// LOS of the source in the explosion area.  The width of arc spells is con-
/// trolled by degrees_of_arc.
/// An arc is created by rejecting all grids that form the endpoints of lines
/// whose angular difference (in degrees) from the centerline of the arc is
/// greater than one-half the input "degrees_of_arc".  See the table "get_
/// angle_to_grid" in "util.c" for more information.
/// Note:  An arc with a value for degrees_of_arc of zero is actually a beam of
/// defined length.
///
/// Projections that effect all monsters in LOS are handled through the use
/// of the PROJECT_LOS effect, which applies a single-grid projection to
/// individual monsters.  Projections that light up rooms or affect all
/// monsters on the level are more efficiently handled through special
/// functions.
///
///
/// Variations:
///
/// PROJECT_STOP forces a path of projection to stop at the first occupied grid
/// it hits.  This is used with bolts, and also by ball spells travelling in
/// a specific direction rather than towards a target.
///
/// PROJECT_THRU allows a path of projection towards a target to continue
/// past that target.  It also allows a spell to affect wall grids adjacent
/// to a grid in LOS of the center of the explosion.
///
/// PROJECT_JUMP allows a projection to immediately set the source of the pro-
/// jection to the target.  This is used for all area effect spells (like
/// dispel evil), and can also be used for bombardments.
///
/// PROJECT_HIDE erases all graphical effects, making the projection invisible.
///
/// PROJECT_GRID allows projections to affect terrain features.
///
/// PROJECT_ITEM allows projections to affect objects on the ground.
///
/// PROJECT_KILL allows projections to affect monsters.
///
/// PROJECT_PLAY allows projections to affect the player.
///
/// degrees_of_arc controls the width of arc spells.  With a value for
/// degrees_of_arc of zero, arcs act like beams of defined length.
///
/// diameter_of_source controls how quickly explosions lose strength with dis-
/// tance from the target.  Most ball spells have a source diameter of 10,
/// which means that they do 1/2 damage at range 1, 1/3 damage at range 2,
/// and so on.   Caster-centered balls usually have a source diameter of 20,
/// which allows them to do full damage to all adjacent grids.   Arcs have
/// source diameters ranging up from 20, which allows the spell designer to
/// fine-tune how quickly a breath loses strength outwards from the breather.
///
///
/// Implementation notes:
///
/// If the source grid is not the same as the target, we project along the path
/// between them.  Bolts stop if they hit anything, beams stop if they hit a
/// wall, and balls and arcs may exhibit either bahavior.  When they reach
/// the final grid in the path, balls and arcs explode.  We do not allow
/// beams to be combined with explosions.
/// Balls affect all floor grids in LOS (optionally, also wall grids adjacent
/// to a grid in LOS) within their radius.  Arcs do the same, but only within
/// their cone of projection.
/// Because affected grids are only scanned once, and it is really helpful to
/// have explosions that travel outwards from the source, they are sorted by
/// distance.  For each distance, an adjusted damage is calculated.
/// In successive passes, the code then displays explosion graphics, erases
/// these graphics, marks terrain for possible later changes, affects
/// objects, monsters, the character, and finally changes features and
/// teleports monsters and characters in marked grids.
///
///
/// Usage and graphics notes:
///
/// Only 256 grids can be affected per projection, limiting the effective
/// radius of standard ball attacks to nine units (diameter nineteen).  Arcs
/// can have larger radii; an arc capable of going out to range 20 should not
/// be wider than 70 degrees.
///
/// Balls must explode BEFORE hitting walls, or they would affect monsters on
/// both sides of a wall.
///
/// Note that for consistency, we pretend that the bolt actually takes time
/// to move from point A to point B, even if the player cannot see part of the
/// projection path.  Note that in general, the player will *always* see part
/// of the path, since it either starts at the player or ends on the player.
///
/// We assume that every "projection" is "self-illuminating".
///
/// When only a single monster is affected, we automatically track
/// (and recall) that monster, unless "PROJECT_JUMP" is used.
///
/// Note that we must call "handle_stuff()" after affecting terrain features
/// in the blast radius, in case the illumination of the grid was changed,
/// and "update_view()" and "update_monsters()" need to be called.
/// Port of `src/project.c:project:576-1047`.
pub fn project(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    origin: crate::types::state::OpaqueSource,
    rad: i32,
    finish: crate::types::misc::Loc,
    dam: i32,
    typ: i32,
    flg: i32,
    degrees_of_arc: i32,
    diameter_of_source: u8,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
