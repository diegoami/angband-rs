#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Parsing functions for quest.txt
/// Port of `src/player-quest.c:parse_quest_name:36-46`.
pub fn parse_quest_name(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-quest.c:parse_quest_level:48-54`.
pub fn parse_quest_level(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-quest.c:parse_quest_race:56-66`.
pub fn parse_quest_race(
    game_data: &mut crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-quest.c:parse_quest_number:68-74`.
pub fn parse_quest_number(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-quest.c:init_parse_quest:76-84`.
pub fn init_parse_quest<'a>() -> Option<&'a mut crate::types::state::OpaqueParser> {
    todo!()
}
/// Port of `src/player-quest.c:run_parse_quest:86-88`.
pub fn run_parse_quest(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/player-quest.c:finish_parse_quest:90-119`.
pub fn finish_parse_quest(
    game_data: &mut crate::types::state::GameData,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/player-quest.c:cleanup_quest:121-127`.
pub fn cleanup_quest(game_data: &mut crate::types::state::GameData) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
