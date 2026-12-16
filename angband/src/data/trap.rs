#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize traps
/// ------------------------------------------------------------------------
/// Port of `src/init.c:parse_trap_name:1551-1562`.
pub fn parse_trap_name(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_graphics:1564-1581`.
pub fn parse_trap_graphics(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_appear:1583-1592`.
pub fn parse_trap_appear(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_visibility:1594-1609`.
pub fn parse_trap_visibility(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_flags:1611-1631`.
pub fn parse_trap_flags(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_effect:1633-1651`.
pub fn parse_trap_effect(
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_effect_yx:1653-1670`.
pub fn parse_trap_effect_yx(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_dice:1672-1703`.
pub fn parse_trap_dice(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_expr:1705-1751`.
pub fn parse_trap_expr(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_effect_xtra:1753-1771`.
pub fn parse_trap_effect_xtra(
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_effect_yx_xtra:1773-1790`.
pub fn parse_trap_effect_yx_xtra(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_dice_xtra:1792-1823`.
pub fn parse_trap_dice_xtra(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_expr_xtra:1825-1872`.
pub fn parse_trap_expr_xtra(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_save_flags:1874-1891`.
pub fn parse_trap_save_flags(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_desc:1893-1901`.
pub fn parse_trap_desc(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_msg:1903-1911`.
pub fn parse_trap_msg(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_msg_good:1913-1921`.
pub fn parse_trap_msg_good(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_msg_bad:1923-1931`.
pub fn parse_trap_msg_bad(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:parse_trap_msg_xtra:1933-1941`.
pub fn parse_trap_msg_xtra(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/init.c:init_parse_trap:1943-1966`.
pub fn init_parse_trap<'a>() -> Option<&'a mut crate::types::state::OpaqueParser> {
    todo!()
}
/// Port of `src/init.c:run_parse_trap:1968-1970`.
pub fn run_parse_trap(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/init.c:finish_parse_trap:1972-2006`.
pub fn finish_parse_trap(
    game_data: &mut crate::types::state::GameData,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/init.c:cleanup_trap:2008-2023`.
pub fn cleanup_trap(game_data: &mut crate::types::state::GameData) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
