#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::mon::types::Monster;
use crate::obj::types::Object;
use crate::player::types::{ChunkId, Player};
use crate::types::cave::Chunk;
use crate::types::misc::Loc;
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng};

/// Find a trap kind based on its short description
/// Port of `src/trap.c:lookup_trap:41-63`.
pub fn lookup_trap<'a>(
    game_data: &'a GameData,
    desc: Option<&std::ffi::CStr>,
) -> Option<&'a crate::types::trap::TrapKind> {
    let description = desc?;
    let count = usize::from(game_data.constants.trap_max);
    let mut closest = None;
    for (index, trap) in game_data.traps.records[..count].iter().enumerate().skip(1) {
        if trap.name.is_none() {
            continue;
        }
        let Some(candidate) = trap.desc.as_deref() else {
            continue;
        };
        if description == candidate {
            closest = Some(index);
            break;
        }
        if closest.is_none() && crate::base::util::my_stristr(candidate, description).is_some() {
            closest = Some(index);
        }
    }
    closest.map(|index| &game_data.traps.records[index])
}

// BEGIN GENERATED SIGNATURE STUBS

/// Is there a specific kind of trap in this square?
/// Rust ownership signature.
/// Port of `src/trap.c:square_trap_specific:68-86`.
pub fn square_trap_specific(c: &Chunk<Object, Monster>, grid: Loc, t_idx: i32) -> bool {
    todo!()
}
/// Is there a trap with a given flag in this square?
/// Rust ownership signature.
/// Port of `src/trap.c:square_trap_flag:91-109`.
pub fn square_trap_flag(c: &Chunk<Object, Monster>, grid: Loc, flag: i32) -> bool {
    todo!()
}
/// Free memory for all traps on a grid
/// Rust ownership signature.
/// Port of `src/trap.c:square_free_trap:114-123`.
pub fn square_free_trap(c: &mut Chunk<Object, Monster>, grid: Loc) {
    todo!()
}
/// Remove one trap from a grid.
///
/// \param c is the chunk to modify.
/// \param grid is the grid to modify.
/// \param trap is the trap to remove.
/// \param memorize will, if true, update the player's memory when necessary.
/// Otherwise, the caller must assume responsibilty for updating the player's
/// memory.
/// \return true if the trap was removed; otherwise return false.
/// Port of `src/trap.c:square_remove_trap:136-172`.
pub fn square_remove_trap(
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    trap: Option<&mut crate::types::trap::Trap>,
    memorize: bool,
) -> bool {
    todo!()
}
/// Remove all traps from a grid.
///
/// Return true if traps were removed.
/// Rust ownership signature.
/// Port of `src/trap.c:square_remove_all_traps:179-200`.
pub fn square_remove_all_traps(
    game_state: &mut GameState,
    player: &mut Player,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
) -> bool {
    todo!()
}
/// Remove all traps with the given index.
///
/// Return true if traps were removed.
/// Rust ownership signature.
/// Port of `src/trap.c:square_remove_all_traps_of_type:207-246`.
pub fn square_remove_all_traps_of_type(
    game_state: &mut GameState,
    player: &mut Player,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    t_idx_remove: i32,
) -> bool {
    todo!()
}
/// Remove all traps with the given flag.
///
/// Return true if traps were removed.
/// Port of `src/trap.c:square_remove_all_traps_with_flag:253-292`.
pub fn square_remove_all_traps_with_flag(
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    flag: i32,
) -> bool {
    todo!()
}
/// Determine if a cave grid is allowed to have player traps in it.
/// Rust ownership signature.
/// Port of `src/trap.c:square_player_trap_allowed:301-316`.
pub fn square_player_trap_allowed(
    game_data: &GameData,
    c: &Chunk<Object, Monster>,
    grid: Loc,
) -> bool {
    todo!()
}
/// Make a new trap of the given type.  Return true if successful.
///
/// We choose a player trap at random if the index is not legal. This means that
/// things which are not player traps must be picked by passing a valid index.
///
/// This should be the only function that places traps in the dungeon
/// except the savefile loading code.
/// Rust ownership signature.
/// Port of `src/trap.c:place_trap:402-440`.
pub fn place_trap(
    game_data: &GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
    t_idx: i32,
    trap_level: i32,
) {
    todo!()
}
/// Reveal some of the player traps in a square
/// Rust ownership signature.
/// Port of `src/trap.c:square_reveal_trap:445-497`.
pub fn square_reveal_trap(
    game_state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    always: bool,
    domsg: bool,
) -> bool {
    todo!()
}
/// Memorize all the visible traps on a square
/// Rust ownership signature.
/// Port of `src/trap.c:square_memorize_traps:502-532`.
pub fn square_memorize_traps(
    game_state: &mut GameState,
    player: &mut Player,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
) {
    todo!()
}
/// Hit a trap.
/// Port of `src/trap.c:hit_trap:537-654`.
pub fn hit_trap(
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
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    grid: crate::types::misc::Loc,
    delayed: i32,
) {
    todo!()
}
/// Disable traps for the specified number of turns in the given location
///
/// \param c is the chunk to modify.
/// \param grid is the square to modify.
/// \param domsg will, if true, cause a message to be displayed when a trap
/// is disabled.
/// \param t_idx will, if non-negative, cause only traps with the given trap
/// index to be disabled.
/// \param time is the number of turns to disable thr trap.
/// \return whether any traps were disabled.
/// Rust ownership signature.
/// Port of `src/trap.c:square_set_trap_timeout:668-711`.
pub fn square_set_trap_timeout(
    game_state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    domsg: bool,
    t_idx: i32,
    time: i32,
) -> bool {
    todo!()
}
/// Give the remaining time for a trap to be disabled; note it chooses the first
/// appropriate trap on the grid
/// Rust ownership signature.
/// Port of `src/trap.c:square_trap_timeout:717-740`.
pub fn square_trap_timeout(c: &Chunk<Object, Monster>, grid: Loc, t_idx: i32) -> i32 {
    todo!()
}
/// Lock a closed door to a given power
/// Rust ownership signature.
/// Port of `src/trap.c:square_set_door_lock:749-769`.
pub fn square_set_door_lock(
    game_data: &GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: ChunkId,
    grid: Loc,
    power: i32,
) {
    todo!()
}
/// Return the power of the lock on a door
/// Rust ownership signature.
/// Port of `src/trap.c:square_door_power:774-796`.
pub fn square_door_power(game_data: &GameData, c: &Chunk<Object, Monster>, grid: Loc) -> i32 {
    todo!()
}
/// Port of `src/trap.h:wipe_trap_list:106-106`.
pub fn wipe_trap_list(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
