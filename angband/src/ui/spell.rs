#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Browse a given book.
/// Port of `src/ui-spell.c:textui_book_browse:317-329`.
pub fn textui_book_browse(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    obj: Option<&crate::obj::types::Object>,
) {
    todo!()
}
/// Browse the given book.
/// Port of `src/ui-spell.c:textui_spell_browse:334-349`.
pub fn textui_spell_browse(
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
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Get a spell from specified book.
/// Port of `src/ui-spell.c:textui_get_spell_from_book:354-374`.
pub fn textui_get_spell_from_book(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    verb: Option<&std::ffi::CStr>,
    book: Option<&mut crate::obj::types::Object>,
    error: Option<&std::ffi::CStr>,
    spell_filter: Option<&dyn Fn(Option<&crate::player::types::Player>, i32) -> bool>,
) -> i32 {
    todo!()
}
/// Get a spell from the player.
/// Port of `src/ui-spell.c:textui_get_spell:379-401`.
pub fn textui_get_spell(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    verb: Option<&std::ffi::CStr>,
    book_filter: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
    cmd: crate::types::state::OpaqueCmdCode,
    book_error: Option<&std::ffi::CStr>,
    spell_filter: Option<&dyn Fn(Option<&crate::player::types::Player>, i32) -> bool>,
    spell_error: Option<&std::ffi::CStr>,
    rtn_book: Option<&mut Option<&mut crate::obj::types::Object>>,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
