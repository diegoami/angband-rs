#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// store.txt *
/// Port of `src/store.c:parse_store:132-147`.
pub fn parse_store(
    game_data: &mut crate::types::state::GameData,
    stores: &mut crate::types::state::Stores,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/store.c:parse_slots:149-154`.
pub fn parse_slots(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/store.c:parse_turnover:156-160`.
pub fn parse_turnover(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/store.c:parse_normal:162-183`.
pub fn parse_normal(
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/store.c:parse_always:185-234`.
pub fn parse_always(
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/store.c:parse_owner:236-252`.
pub fn parse_owner(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/store.c:parse_buy:254-266`.
pub fn parse_buy(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/store.c:parse_buy_flag:268-289`.
pub fn parse_buy_flag(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/store.c:init_parse_stores:291-308`.
pub fn init_parse_stores<'a>(
    game_data: &'a crate::types::state::GameData,
    stores: &'a mut crate::types::state::Stores,
) -> Option<&'a mut crate::types::state::OpaqueParser> {
    todo!()
}
/// Port of `src/store.c:run_parse_stores:310-312`.
pub fn run_parse_stores(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/store.c:finish_parse_stores:314-317`.
pub fn finish_parse_stores(
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/store.h:store_parser_new:109-109`.
pub fn store_parser_new<'a>() -> Option<&'a mut crate::types::state::OpaqueParser> {
    todo!()
}
/// Port of `src/store.h:store_owner_parser_new:110-110`.
pub fn store_owner_parser_new(
    stores: Option<&mut crate::types::store::Store>,
) -> Option<&mut crate::types::state::OpaqueParser> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
