#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monster pain messages
/// ------------------------------------------------------------------------
/// Port of `src/mon-init.c:parse_pain_type:492-499`.
pub fn parse_pain_type(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_pain_message:501-514`.
pub fn parse_pain_message(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-init.c:init_parse_pain:516-523`.
pub fn init_parse_pain<'a>() -> Option<&'a mut crate::types::state::OpaqueParser> {
    todo!()
}
/// Port of `src/mon-init.c:run_parse_pain:525-527`.
pub fn run_parse_pain(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-init.c:finish_parse_pain:529-556`.
pub fn finish_parse_pain(
    game_data: &mut crate::types::state::GameData,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-init.c:cleanup_pain:558-567`.
pub fn cleanup_pain(game_data: &mut crate::types::state::GameData) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
