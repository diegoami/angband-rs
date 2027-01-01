#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_off, flag_on};
use crate::cave::map::expose_to_sun;
use crate::cave::square::{
    square_add_door, square_add_trap, square_destroy_door, square_destroy_rubble,
    square_destroy_wall, square_disable_trap, square_forget, square_hasgoldvein, square_isbright,
    square_isdisarmabletrap, square_isdoor, square_isempty, square_isfiery, square_isfloor,
    square_isgranite, square_islockeddoor, square_ismagma, square_isoccupied, square_ispassable,
    square_isperm, square_isplayer, square_isquartz, square_isrubble, square_issecretdoor,
    square_isseen, square_istrap, square_isview, square_iswebbed, square_monster, square_object,
    square_seemslikewall, square_set_feat, square_unlock_door, square_unmark,
};
use crate::cave::trap::{lookup_trap, square_remove_all_traps_of_type, square_reveal_trap};
use crate::game::message::msg;
use crate::game::world::is_daytime;
use crate::gen::util::{place_closed_door, place_gold, place_object};
use crate::list::origins::{ORIGIN_FLOOR, ORIGIN_RUBBLE};
use crate::list::player_timed::TMD_BLIND;
use crate::list::projections::*;
use crate::list::square_flags::SQUARE_GLOW;
use crate::list::terrain::{FEAT_FLOOR, FEAT_LAVA, FEAT_PASS_RUBBLE, FEAT_RUBBLE};
use crate::mon::types::Monster;
use crate::obj::ignore::ignore_item_ok;
use crate::obj::pile::push_object;
use crate::obj::source::EffectSource;
use crate::obj::types::Object;
use crate::player::types::ChunkId;
use crate::rules::effects::EffectRuntime;
use crate::types::cave::{Chunk, SQUARE_SIZE};
use crate::types::misc::Loc;

// `src/player-calcs.h`.
const PU_UPDATE_VIEW: u32 = 0x0000_0020;
const PU_MONSTERS: u32 = 0x0000_0040;

fn level<'a>(runtime: &'a EffectRuntime<'_, '_>, c: ChunkId) -> &'a Chunk<Object, Monster> {
    runtime.context.state.chunk(c).expect("the active dungeon")
}

fn level_mut<'a>(
    runtime: &'a mut EffectRuntime<'_, '_>,
    c: ChunkId,
) -> &'a mut Chunk<Object, Monster> {
    runtime
        .context
        .state
        .chunk_mut(c)
        .expect("the active dungeon")
}

fn blind(runtime: &EffectRuntime<'_, '_>) -> bool {
    runtime.context.player.timed[TMD_BLIND as usize] != 0
}

/// Fully update the visuals.
fn update_visuals(runtime: &mut EffectRuntime<'_, '_>) {
    runtime.context.player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
}

fn forget(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc) {
    square_forget(runtime.context.state, runtime.context.player, c, grid);
}

/// Print one of the handlers' messages.
fn say(runtime: &mut EffectRuntime<'_, '_>, text: &std::ffi::CStr) {
    msg(runtime.messages, runtime.context.events, Some(text), &[]);
}

/// `expose_to_sun` on the surface only.
fn sunlight(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc) {
    if level(runtime, c).depth == 0 {
        let daytime = is_daytime(runtime.context.data, runtime.context.state);
        let chunk = runtime
            .context
            .state
            .chunk_mut(c)
            .expect("the active dungeon");
        expose_to_sun(runtime.context.data, chunk, grid, daytime);
    }
}

fn set_feat(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc, feat: i32) {
    let context = &mut *runtime.context;
    square_set_feat(
        context.data,
        context.player,
        context.rng,
        runtime.messages,
        context.events,
        context.state,
        c,
        grid,
        feat,
    );
}

/// Move the objects of a grid elsewhere.
fn push(runtime: &mut EffectRuntime<'_, '_>, grid: Loc) {
    let context = &mut *runtime.context;
    push_object(
        context.data,
        context.state,
        context.player,
        context.rng,
        runtime.messages,
        context.events,
        grid,
    );
}

/// Whether an unblinded player has the grid in view.
fn observed(runtime: &EffectRuntime<'_, '_>, c: ChunkId, grid: Loc) -> bool {
    square_isview(level(runtime, c), grid) && !blind(runtime)
}

/// Light up the grid.
/// Port of `src/project-feat.c:project_feature_handler_LIGHT_WEAK:54-72`.
fn light_weak(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc, obvious: &mut bool) {
    // Turn on the light
    let info = &mut level_mut(runtime, c).squares[grid.y as usize][grid.x as usize].info;
    flag_on(info, SQUARE_SIZE, SQUARE_GLOW);

    // Grid is in line of sight
    if square_isview(level(runtime, c), grid) {
        if !blind(runtime) {
            *obvious = true;
        }
        update_visuals(runtime);
    }
}

/// Darken the grid.
/// Port of `src/project-feat.c:project_feature_handler_DARK_WEAK:75-92`.
fn dark_weak(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc, obvious: &mut bool) {
    if (runtime.context.player.depth != 0
        || !is_daytime(runtime.context.data, runtime.context.state))
        && !square_isbright(runtime.context.data, level(runtime, c), grid)
    {
        // Turn off the light
        let chunk = runtime
            .context
            .state
            .chunk_mut(c)
            .expect("the active dungeon");
        let info = &mut chunk.squares[grid.y as usize][grid.x as usize].info;
        flag_off(info, SQUARE_SIZE, SQUARE_GLOW);
    }

    // Grid is in line of sight
    if square_isview(level(runtime, c), grid) {
        *obvious = true;
        update_visuals(runtime);
    }
}

/// Destroy walls (and doors).
/// Port of `src/project-feat.c:project_feature_handler_KILL_WALL:95-186`.
fn kill_wall(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc, obvious: &mut bool) {
    let data = &*runtime.context.data;
    let chunk = level(runtime, c);

    // Non-walls (etc)
    if square_ispassable(data, chunk, grid) && !square_seemslikewall(data, chunk, grid) {
        return;
    }
    // Permanent walls
    if square_isperm(data, chunk, grid) {
        return;
    }

    let seen = square_isseen(chunk, grid);
    let rubble = square_isrubble(data, chunk, grid);
    let door = square_isdoor(data, chunk, grid);
    let gold = square_hasgoldvein(data, chunk, grid);
    let vein = square_ismagma(data, chunk, grid) || square_isquartz(data, chunk, grid);
    let granite = square_isgranite(data, chunk, grid);

    // Different treatment for different walls
    if rubble {
        if seen {
            say(runtime, c"The rubble turns into mud!");
            *obvious = true;
            forget(runtime, c, grid);
        }

        // Destroy the rubble
        let context = &mut *runtime.context;
        square_destroy_rubble(
            context.data,
            context.player,
            context.rng,
            runtime.messages,
            context.events,
            context.state,
            c,
            grid,
        );

        // Place an object
        if runtime.context.rng.randint0(100) < 10 {
            let depth = i32::from(runtime.context.player.depth);
            let context = &mut *runtime.context;
            place_object(
                context.data,
                context.state,
                context.player,
                context.rng,
                runtime.messages,
                context.events,
                c,
                grid,
                depth,
                false,
                false,
                ORIGIN_RUBBLE as u8,
                0,
            );
            if buried_item_shows(runtime, c, grid) {
                say(runtime, c"There was something buried in the rubble!");
                *obvious = true;
            }
        }
    } else if door {
        if seen {
            say(runtime, c"The door turns into mud!");
            *obvious = true;
            forget(runtime, c, grid);
        }

        // Destroy the feature
        destroy_door(runtime, c, grid);
    } else if gold {
        if seen {
            say(runtime, c"The vein turns into mud!");
            say(runtime, c"You have found something!");
            *obvious = true;
            forget(runtime, c, grid);
        }

        // Destroy the wall
        destroy_wall(runtime, c, grid);

        // Place some gold
        let depth = i32::from(runtime.context.player.depth);
        let context = &mut *runtime.context;
        place_gold(
            context.data,
            context.state,
            context.player,
            context.rng,
            runtime.messages,
            context.events,
            c,
            grid,
            depth,
            ORIGIN_FLOOR as u8,
        );
    } else if vein {
        if seen {
            say(runtime, c"The vein turns into mud!");
            *obvious = true;
            forget(runtime, c, grid);
        }

        destroy_wall(runtime, c, grid);
    } else if granite {
        if seen {
            say(runtime, c"The wall turns into mud!");
            *obvious = true;
            forget(runtime, c, grid);
        }

        destroy_wall(runtime, c, grid);
    }

    // On the surface, new terrain may be exposed to the sun.
    sunlight(runtime, c, grid);

    // Update the visuals
    update_visuals(runtime);
}

/// Whether an object uncovered on the grid is seen and not ignored.
fn buried_item_shows(runtime: &EffectRuntime<'_, '_>, c: ChunkId, grid: Loc) -> bool {
    let chunk = level(runtime, c);
    let Some(object) = square_object(chunk, grid).and_then(|id| chunk.object(id)) else {
        return false;
    };
    let player = &*runtime.context.player;
    let known = object.known.and_then(|id| {
        player
            .cave
            .and_then(|known| runtime.context.state.chunk(known))
            .and_then(|known| known.object(id))
    });
    !ignore_item_ok(
        runtime.context.data,
        runtime.context.state,
        Some(player),
        Some(object),
        known,
    ) && square_isseen(chunk, grid)
}

fn destroy_door(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc) {
    let context = &mut *runtime.context;
    square_destroy_door(
        context.data,
        context.player,
        context.rng,
        runtime.messages,
        context.events,
        context.state,
        c,
        grid,
    );
}

fn destroy_wall(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc) {
    let context = &mut *runtime.context;
    square_destroy_wall(
        context.data,
        context.player,
        context.rng,
        runtime.messages,
        context.events,
        context.state,
        c,
        grid,
    );
}

/// Destroy doors.
/// Port of `src/project-feat.c:project_feature_handler_KILL_DOOR:189-212`.
fn kill_door(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc, obvious: &mut bool) {
    if !square_isdoor(runtime.context.data, level(runtime, c), grid) {
        return;
    }
    // Check line of sight
    if square_isview(level(runtime, c), grid) {
        say(runtime, c"There is a bright flash of light!");
        *obvious = true;

        // Visibility change
        update_visuals(runtime);

        // Forget the door
        forget(runtime, c, grid);
    }

    // Destroy the feature
    destroy_door(runtime, c, grid);

    // On the surface, new terrain may be exposed to the sun.
    sunlight(runtime, c, grid);
}

/// Disable traps, unlock doors.
/// Port of `src/project-feat.c:project_feature_handler_KILL_TRAP:215-248`.
fn kill_trap(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc, obvious: &mut bool) {
    // Reveal secret doors
    if square_issecretdoor(runtime.context.data, level(runtime, c), grid) {
        let context = &mut *runtime.context;
        place_closed_door(
            context.data,
            context.player,
            context.rng,
            runtime.messages,
            context.events,
            context.state,
            c,
            grid,
        );

        // Check if visible
        if square_isseen(level(runtime, c), grid) {
            *obvious = true;
        }
    }

    // Disable traps, unlock doors
    if square_isdisarmabletrap(level(runtime, c), grid) {
        if square_isseen(level(runtime, c), grid) {
            say(runtime, c"The trap seizes up.");
            *obvious = true;
        }

        // Disable the trap
        let context = &mut *runtime.context;
        square_disable_trap(
            context.data,
            context.state,
            context.player,
            runtime.messages,
            context.events,
            c,
            grid,
        );
    } else if square_islockeddoor(runtime.context.data, level(runtime, c), grid) {
        // Unlock the door
        let context = &mut *runtime.context;
        square_unlock_door(
            context.data,
            context.player,
            context.rng,
            runtime.messages,
            context.events,
            context.state,
            c,
            grid,
        );

        // Check line of sound; approximated with square_isview()
        if square_isview(level(runtime, c), grid) {
            say(runtime, c"Click!");
            *obvious = true;
        }
    }
}

/// Make doors.
/// Port of `src/project-feat.c:project_feature_handler_MAKE_DOOR:251-274`.
fn make_door(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc, obvious: &mut bool) {
    let chunk = level(runtime, c);
    // Require a grid without monsters
    if square_monster(chunk, grid).is_some() || square_isplayer(chunk, grid) {
        return;
    }
    // Require a floor grid
    if !square_isfloor(runtime.context.data, chunk, grid) {
        return;
    }

    // Push objects off the grid
    if square_object(chunk, grid).is_some() {
        push(runtime, grid);
    }

    // Create closed door
    let context = &mut *runtime.context;
    square_add_door(
        context.data,
        context.player,
        context.rng,
        runtime.messages,
        context.events,
        context.state,
        c,
        grid,
        true,
    );

    // Observe
    if square_isseen(level(runtime, c), grid) {
        *obvious = true;
    }

    // Update the visuals
    update_visuals(runtime);
}

/// Make traps.
/// Port of `src/project-feat.c:project_feature_handler_MAKE_TRAP:277-291`.
fn make_trap(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc, obvious: &mut bool) {
    // Require an "empty" floor grid with no existing traps or glyphs
    if !square_isempty(runtime.context.data, level(runtime, c), grid)
        || square_istrap(level(runtime, c), grid)
    {
        return;
    }

    // Create a trap, try to notice it
    if runtime.context.rng.one_in_(4) {
        let context = &mut *runtime.context;
        square_add_trap(
            context.data,
            context.player,
            context.rng,
            runtime.messages,
            context.events,
            context.state,
            c,
            grid,
        );
        square_reveal_trap(
            context.state,
            context.player,
            runtime.messages,
            context.events,
            c,
            grid,
            false,
            false,
        );
    }
    *obvious = true;
}

/// Burn away webs.
fn remove_webs(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc) {
    if !square_iswebbed(runtime.context.data, level(runtime, c), grid) {
        return;
    }
    let web = lookup_trap(runtime.context.data, Some(c"web"))
        .expect("the web trap kind")
        .tidx;
    square_remove_all_traps_of_type(
        runtime.context.state,
        runtime.context.player,
        runtime.context.events,
        c,
        grid,
        web,
    );
}

/// An extremely powerful blast can turn floor into lava.
/// Port of `src/project-feat.c:project_feature_handler_FIRE:310-343` (lava).
fn make_lava(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc, dam: i32) {
    if dam > runtime.context.rng.randint1(1800) + 600
        && square_isfloor(runtime.context.data, level(runtime, c), grid)
    {
        // Forget the floor, make lava.
        square_unmark(level_mut(runtime, c), grid);
        set_feat(runtime, c, grid, FEAT_LAVA);
        sunlight(runtime, c, grid);

        // Objects that have survived should move
        push(runtime, grid);
    }
}

/// Sufficiently intense cold can solidify lava.
/// Port of `src/project-feat.c:project_feature_handler_COLD:345-372` (lava).
fn freeze_lava(runtime: &mut EffectRuntime<'_, '_>, c: ChunkId, grid: Loc, dam: i32) {
    if dam > runtime.context.rng.randint1(900) + 300
        && square_isfiery(runtime.context.data, level(runtime, c), grid)
    {
        let occupied = square_isoccupied(level(runtime, c), grid);

        square_unmark(level_mut(runtime, c), grid);
        let feat = if runtime.context.rng.one_in_(2) {
            FEAT_FLOOR
        } else if runtime.context.rng.one_in_(2) && !occupied {
            FEAT_RUBBLE
        } else {
            FEAT_PASS_RUBBLE
        };
        set_feat(runtime, c, grid, feat);
        sunlight(runtime, c, grid);
    }
}

/// Affect terrain features.
///
/// Called for projections with the PROJECT_GRID flag set, which includes beam,
/// ball and breath effects. `typ` is the projection (PROJ_) type, `dam` the
/// damage at this distance from the centre. Returns whether the effects were
/// obvious. No handler reads the origin, centre or distance.
/// Rust ownership signature.
/// Port of `src/project-feat.c:project_f:708-729`.
pub fn project_f(
    runtime: &mut EffectRuntime<'_, '_>,
    _origin: &EffectSource<'_>,
    _centre: Loc,
    _r: i32,
    grid: Loc,
    dam: i32,
    typ: i32,
) -> bool {
    let mut obvious = false;
    let c = runtime.context.state.cave.expect("the active dungeon");

    match typ {
        PROJ_LIGHT_WEAK | PROJ_LIGHT => light_weak(runtime, c, grid, &mut obvious),
        PROJ_DARK_WEAK | PROJ_DARK => dark_weak(runtime, c, grid, &mut obvious),
        PROJ_KILL_WALL => kill_wall(runtime, c, grid, &mut obvious),
        PROJ_KILL_DOOR => kill_door(runtime, c, grid, &mut obvious),
        PROJ_KILL_TRAP => kill_trap(runtime, c, grid, &mut obvious),
        PROJ_MAKE_DOOR => make_door(runtime, c, grid, &mut obvious),
        PROJ_MAKE_TRAP => make_trap(runtime, c, grid, &mut obvious),
        // Every other element only reports whether it was observed.
        PROJ_ACID..=PROJ_ARROW => {
            if observed(runtime, c, grid) {
                obvious = true;
            }
            if typ == PROJ_FIRE {
                remove_webs(runtime, c, grid);
                make_lava(runtime, c, grid, dam);
            } else if typ == PROJ_PLASMA {
                make_lava(runtime, c, grid, dam);
            } else if typ == PROJ_COLD || typ == PROJ_ICE {
                freeze_lava(runtime, c, grid, dam);
            }
        }
        // The monster projections leave the terrain alone.
        _ => {}
    }

    // Return "Anything seen?"
    obvious
}
