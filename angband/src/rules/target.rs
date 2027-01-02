#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::cave::cave_monster;
use crate::cave::square::{square_in_bounds_fully, square_isseen};
use crate::game::input::panel_contains;
use crate::list::player_timed::TMD_IMAGE;
use crate::mon::predicate::{monster_is_in_view, monster_is_obvious, monster_is_visible};
use crate::rules::project::{projectable, PROJECT_NONE};
use crate::types::misc::Loc;
use crate::types::target::TargetLocation;

/// Determine if a monster makes a reasonable target
///
/// The concept of "targetting" was stolen from "Morgul" (?)
///
/// The player can target any location, or any "target-able" monster.
///
/// Currently, a monster is "target_able" if it is visible, and if
/// the player can hit it with a projection, and the player is not
/// hallucinating.  This allows use of "use closest target" macros.
/// Rust ownership signature.
/// Port of `src/target.c:target_able:110-115`.
pub fn target_able(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    c: crate::player::types::ChunkId,
    m: Option<&crate::mon::types::Monster>,
) -> bool {
    let Some(monster) = m else {
        return false;
    };
    monster.race.is_some()
        && monster_is_obvious(Some(monster))
        && projectable(
            game_data,
            game_state,
            player,
            c,
            player.grid,
            monster.grid,
            PROJECT_NONE,
        )
        && player.timed.get(TMD_IMAGE as usize).copied().unwrap_or(0) == 0
}

/// Update (if necessary) and verify (if possible) the target.
///
/// We return true if the target is "okay" and false otherwise.
/// Rust ownership signature.
/// Port of `src/target.c:target_okay:124-146`.
pub fn target_okay(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    c: crate::player::types::ChunkId,
    target: &mut crate::types::target::Target,
) -> bool {
    if !target.set {
        return false;
    }
    if target.midx <= 0 {
        return target.grid.x != 0 && target.grid.y != 0;
    }

    let monster = game_state
        .chunk(c)
        .and_then(|chunk| target_get_monster(chunk, target));
    if let Some(monster) =
        monster.filter(|monster| target_able(game_data, player, game_state, c, Some(monster)))
    {
        target.grid = monster.grid;
        return true;
    }
    false
}

/// Set the target to a monster (or nobody); if target is fixed, don't unset
/// Rust ownership signature.
/// Port of `src/target.c:target_set_monster:152-174`.
pub fn target_set_monster(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    c: crate::player::types::ChunkId,
    target: &mut crate::types::target::Target,
    mon: Option<&crate::mon::types::Monster>,
) -> bool {
    if let Some(monster) =
        mon.filter(|monster| target_able(game_data, player, game_state, c, Some(monster)))
    {
        target.set = true;
        target.midx = monster.midx;
        target.grid = monster.grid;
        return true;
    }
    if target.fixed {
        target.midx = 0;
        return true;
    }
    target.set = false;
    target.midx = 0;
    target.grid = Loc::default();
    false
}

/// Set the target to a location
/// Port of `src/target.c:target_set_location:180-198`.
pub fn target_set_location(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    target: &mut crate::types::target::Target,
    y: i32,
    x: i32,
) {
    let grid = Loc { x, y };
    target.set = square_in_bounds_fully(chunk, grid);
    target.midx = 0;
    target.grid = if target.set { grid } else { Loc::default() };
}

/// Tell the UI the target is set
/// Rust ownership signature.
/// Port of `src/target.c:target_is_set:203-206`.
pub fn target_is_set(target: &crate::types::target::Target) -> bool {
    target.set
}

/// Fix the target
/// Port of `src/target.c:target_fix:211-215`.
pub fn target_fix(target: &mut crate::types::target::Target) {
    target.old = TargetLocation {
        grid: target.grid,
        midx: target.midx,
    };
    target.fixed = true;
}

/// Release the target
/// Port of `src/target.c:target_release:220-232`.
pub fn target_release(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    target: &mut crate::types::target::Target,
) {
    target.fixed = false;
    if target.old.midx != 0
        && !cave_monster(chunk, target.old.midx)
            .is_some_and(|monster| monster.race.is_some() && monster_is_in_view(Some(monster)))
    {
        target.grid = Loc::default();
    }
}

/// Obtains the location the player currently targets.
/// Rust ownership signature.
/// Port of `src/target.c:target_get:395-399`.
pub fn target_get(
    target: &crate::types::target::Target,
    grid: Option<&mut crate::types::misc::Loc>,
) {
    *grid.expect("a target location destination") = target.grid;
}

/// Returns the currently targeted monster index.
/// Rust ownership signature.
/// Port of `src/target.c:target_get_monster:405-408`.
pub fn target_get_monster<'a>(
    chunk: &'a crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    target: &crate::types::target::Target,
) -> Option<&'a crate::mon::types::Monster> {
    cave_monster(chunk, target.midx)
}

/// True if the player's current target is in LOS.
/// Rust ownership signature.
/// Port of `src/target.c:target_sighted:414-422`.
pub fn target_sighted(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    c: crate::player::types::ChunkId,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
) -> bool {
    if !target_okay(game_data, player, game_state, c, target)
        || !panel_contains(ui, target.grid.y as u32, target.grid.x as u32)
    {
        return false;
    }

    let Some(chunk) = game_state.chunk(c) else {
        return false;
    };
    if target.midx == 0 {
        square_isseen(chunk, target.grid)
    } else {
        monster_is_visible(target_get_monster(chunk, target))
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Monster health description
/// Port of `src/target.c:look_mon_desc:56-95`.
pub fn look_mon_desc(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    buf: &mut [u8],
    max: usize,
    m_idx: i32,
) {
    todo!()
}
/// Sorting hook -- comp function -- by "distance to player"
///
/// We use "u" and "v" to point to arrays of "x" and "y" positions,
/// and sort the arrays by double-distance to the player.
/// Port of `src/target.c:cmp_distance:240-270`.
pub fn cmp_distance(
    player: &crate::player::types::Player,
    a: Option<&dyn std::any::Any>,
    b: Option<&dyn std::any::Any>,
) -> i32 {
    todo!()
}
/// Help select a location.  This function picks the closest from a set in
/// (roughly) a given direction.
/// Port of `src/target.c:target_pick:276-319`.
pub fn target_pick(
    y1: i32,
    x1: i32,
    dy: i32,
    dx: i32,
    targets: Option<&mut crate::types::misc::PointSet>,
) -> i16 {
    todo!()
}
/// Determine if a given location is "interesting"
/// Port of `src/target.c:target_accept:325-364`.
pub fn target_accept(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    y: i32,
    x: i32,
) -> bool {
    todo!()
}
/// Describe a location relative to the player position.
/// e.g. "12 S 35 W" or "0 N, 33 E" or "0 N, 0 E"
/// Port of `src/target.c:coords_desc:370-390`.
pub fn coords_desc(
    player: &crate::player::types::Player,
    buf: &mut [u8],
    size: i32,
    y: i32,
    x: i32,
) {
    todo!()
}
/// Return a target set of interesting locations including monsters, objects,
/// traps, and features.
///
/// \param mode If mode includes TARGET_KILL, only target_able monsters matching
/// pred are included
/// \param pred The monster predicate used to filter monsters (optional)
/// \param restrict_to_panel Restricts the interesting points to the current
/// panel
/// Port of `src/target.c:target_get_monsters:437-487`.
pub fn target_get_monsters<'a>(
    game_data: &'a crate::types::state::GameData,
    player: &'a mut crate::player::types::Player,
    chunk: &'a crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &'a mut crate::types::state::Rng,
    game_state: &'a mut crate::types::state::GameState,
    ui: &'a mut dyn crate::types::state::Ui,
    mode: i32,
    pred: Option<&'a dyn Fn(Option<&'a crate::mon::types::Monster>) -> bool>,
    restrict_to_panel: bool,
) -> Option<&'a mut crate::types::misc::PointSet> {
    todo!()
}
/// Set target to closest monster.
/// Port of `src/target.c:target_set_closest:493-534`.
pub fn target_set_closest(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    mode: i32,
    pred: Option<&dyn Fn(Option<&crate::mon::types::Monster>) -> bool>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
