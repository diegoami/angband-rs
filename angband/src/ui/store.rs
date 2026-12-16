#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Display contents of a store from knowledge menu
///
/// The only allowed actions are 'I' to inspect an item
/// Port of `src/ui-store.c:textui_store_knowledge:1217-1233`.
pub fn textui_store_knowledge(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    n: i32,
) {
    todo!()
}
/// Enter a store.
/// Port of `src/ui-store.c:enter_store:1255-1269`.
pub fn enter_store(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    data: Option<&mut crate::types::event::GameEventData>,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Interact with a store.
/// Port of `src/ui-store.c:use_store:1274-1312`.
pub fn use_store(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    r#type: crate::types::event::GameEventType,
    data: Option<&mut crate::types::event::GameEventData>,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Port of `src/ui-store.c:leave_store:1314-1332`.
pub fn leave_store(
    player: &mut crate::player::types::Player,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    data: Option<&mut crate::types::event::GameEventData>,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
