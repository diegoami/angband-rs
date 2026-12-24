#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::obj::types::Object;
use crate::types::state::{GameData, Rng};

// BEGIN GENERATED SIGNATURE STUBS

/// The name of a chest trap
/// Port of `src/obj-chest.c:chest_trap_name:297-321`.
pub fn chest_trap_name<'a>(
    game_data: &'a crate::types::state::GameData,
    obj: Option<&'a crate::obj::types::Object>,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Determine if a chest is trapped
/// Port of `src/obj-chest.c:is_trapped_chest:326-337`.
pub fn is_trapped_chest(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Determine if a chest is locked or trapped
/// Port of `src/obj-chest.c:is_locked_chest:343-350`.
pub fn is_locked_chest(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Pick a set of chest traps
/// Currently this only depends on the level of the chest object
/// Rust ownership signature.
/// Port of `src/obj-chest.c:pick_chest_traps:381-409`.
pub fn pick_chest_traps(game_data: &GameData, rng: &mut Rng, obj: &Object) -> i32 {
    todo!()
}
/// Unlock a chest
/// Port of `src/obj-chest.c:unlock_chest:414-417`.
pub fn unlock_chest(obj: Option<&mut crate::obj::types::Object>) {
    todo!()
}
/// Determine if a grid contains a chest matching the query type, and
/// return a pointer to the first such chest
/// Port of `src/obj-chest.c:chest_check:423-452`.
pub fn chest_check<'a>(
    game_data: &'a crate::types::state::GameData,
    chunk: &'a crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &'a mut crate::types::state::Rng,
    game_state: &'a mut crate::types::state::GameState,
    p: Option<&'a crate::player::types::Player>,
    grid: crate::types::misc::Loc,
    check_type: crate::types::state::OpaqueChestQuery,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Return the number of grids holding a chests around (or under) the character.
/// If requested, count only trapped chests.
/// Port of `src/obj-chest.c:count_chests:459-483`.
pub fn count_chests(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    grid: Option<&mut crate::types::misc::Loc>,
    check_type: crate::types::state::OpaqueChestQuery,
) -> i32 {
    todo!()
}
/// Chests have traps too.
/// Port of `src/obj-chest.c:chest_trap:545-570`.
pub fn chest_trap(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Attempt to open the given chest at the given location
///
/// Assume there is no monster blocking the destination
///
/// Returns true if repeated commands may continue
/// Port of `src/obj-chest.c:do_cmd_open_chest:580-647`.
pub fn do_cmd_open_chest(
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    grid: crate::types::misc::Loc,
    obj: Option<&mut crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Attempt to disarm the chest at the given location
/// Assume there is no monster blocking the destination
///
/// The calculation of difficulty assumes that there are 6 types of chest
/// trap; if more are added, it will need adjusting.
///
/// Returns true if repeated commands may continue
/// Port of `src/obj-chest.c:do_cmd_disarm_chest:659-730`.
pub fn do_cmd_disarm_chest(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    obj: Option<&mut crate::obj::types::Object>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
