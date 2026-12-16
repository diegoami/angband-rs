#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monster lore
/// ------------------------------------------------------------------------
/// Port of `src/mon-init.c:parse_lore_name:2300-2315`.
pub fn parse_lore_name(
    game_data: &mut crate::types::state::GameData,
    lore: &mut crate::types::state::Lore,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_lore_base:2317-2331`.
pub fn parse_lore_base(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_lore_counts:2333-2355`.
pub fn parse_lore_counts(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_lore_blow:2357-2395`.
pub fn parse_lore_blow(
    game_data: &mut crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_lore_flags:2397-2415`.
pub fn parse_lore_flags(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_lore_spells:2417-2434`.
pub fn parse_lore_spells(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_lore_drop:2436-2466`.
pub fn parse_lore_drop(
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_lore_drop_base:2468-2490`.
pub fn parse_lore_drop_base(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_lore_friends:2491-2520`.
pub fn parse_lore_friends(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_lore_friends_base:2522-2553`.
pub fn parse_lore_friends_base(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_lore_mimic:2555-2578`.
pub fn parse_lore_mimic(
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:init_parse_lore:2580-2620`.
pub fn init_parse_lore<'a>() -> Option<&'a mut crate::types::state::OpaqueParser> {
    todo!()
}
/// Port of `src/mon-init.c:run_parse_lore:2622-2628`.
pub fn run_parse_lore(
    paths: &crate::types::state::Paths,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-init.c:finish_parse_lore:2630-2668`.
pub fn finish_parse_lore(
    game_data: &mut crate::types::state::GameData,
    lore: &mut crate::types::state::Lore,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-init.c:cleanup_lore:2670-2710`.
pub fn cleanup_lore(
    game_data: &crate::types::state::GameData,
    lore: &mut crate::types::state::Lore,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
