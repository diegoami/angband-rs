#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::game::event::event_add_handler;
use crate::game::event::EventHandler;
use crate::types::event::GameEventType::{EVENT_ENTER_BIRTH, EVENT_LEAVE_BIRTH};
use crate::types::misc::HostDataId;
use crate::types::state::EventBus;

/// Frontend transitions into and out of character birth.
pub struct BirthStateHandlers {
    pub enter: EventHandler,
    pub leave: EventHandler,
}

/// Register the frontend's transitions into and out of character birth.
/// Rust ownership signature.
/// Port of `src/ui-birth.c:ui_init_birthstate_handlers:1785-1789`.
pub fn ui_init_birthstate_handlers(
    event_bus: &mut EventBus,
    handlers: &BirthStateHandlers,
    user: Option<HostDataId>,
) {
    event_add_handler(event_bus, EVENT_ENTER_BIRTH, handlers.enter, user);
    event_add_handler(event_bus, EVENT_LEAVE_BIRTH, handlers.leave, user);
}

// BEGIN GENERATED SIGNATURE STUBS

/// This is called when we receive a request for a command in the birth
/// process.
///
/// The birth process continues until we send a final character confirmation
/// command (or quit), so this is effectively called in a loop by the main
/// game.
///
/// We're imposing a step-based system onto the main game here, so we need
/// to keep track of where we're up to, where each step moves on to, etc.
/// Port of `src/ui-birth.c:textui_do_birth:1599-1759`.
pub fn textui_do_birth(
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
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
