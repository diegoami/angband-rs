#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Lets the given monster attempt to reproduce.
///
/// Note that "reproduction" REQUIRES empty space.
///
/// Returns true if the monster successfully reproduced.
/// Port of `src/mon-move.c:multiply_monster:983-1019`.
pub fn multiply_monster(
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
    mon: Option<&crate::mon::types::Monster>,
) -> bool {
    todo!()
}
/// Process all the "live" monsters, once per game turn.
///
/// During each game turn, we scan through the list of all the "live" monsters,
/// (backwards, so we can excise any "freshly dead" monsters), energizing each
/// monster, and allowing fully energized monsters to move, attack, pass, etc.
///
/// This function and its children are responsible for a considerable fraction
/// of the processor time in normal situations, greater if the character is
/// resting.
/// Port of `src/mon-move.c:process_monsters:1877-1978`.
pub fn process_monsters(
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
    minimum_energy: i32,
) {
    todo!()
}
/// Clear 'moved' status from all monsters.
///
/// Clear noise if appropriate.
/// Port of `src/mon-move.c:reset_monsters:1985-1998`.
pub fn reset_monsters(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
) {
    todo!()
}
/// Allow monsters on a frozen persistent level to recover
/// Port of `src/mon-move.c:restore_monsters:2003-2031`.
pub fn restore_monsters(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
