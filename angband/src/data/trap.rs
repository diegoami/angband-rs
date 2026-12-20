#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::color::Colors;
use crate::base::util::{Log, Quit};
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, Errr};
use crate::types::trap::TrapKind;

/// Loaded trap kinds and their two kinds of owned effect chains.
#[derive(Default)]
pub struct TrapTable {
    pub records: Vec<TrapKind>,
    pub effects: EffectStore,
}

/// The trap data being read and shared color and subtype lookups.
pub struct TrapParse<'a> {
    pub table: TrapTable,
    pub colors: &'a Colors,
    pub lookup: Option<EffectLookupContext<'a>>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize traps
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_name:1551-1562`.
pub fn parse_trap_name(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_graphics:1564-1581`.
pub fn parse_trap_graphics(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_appear:1583-1592`.
pub fn parse_trap_appear(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_visibility:1594-1609`.
pub fn parse_trap_visibility(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_flags:1611-1631`.
pub fn parse_trap_flags(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_effect:1633-1651`.
pub fn parse_trap_effect(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_effect_yx:1653-1670`.
pub fn parse_trap_effect_yx(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_dice:1672-1703`.
pub fn parse_trap_dice(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_expr:1705-1751`.
pub fn parse_trap_expr(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_effect_xtra:1753-1771`.
pub fn parse_trap_effect_xtra(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_effect_yx_xtra:1773-1790`.
pub fn parse_trap_effect_yx_xtra(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_dice_xtra:1792-1823`.
pub fn parse_trap_dice_xtra(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_expr_xtra:1825-1872`.
pub fn parse_trap_expr_xtra(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_save_flags:1874-1891`.
pub fn parse_trap_save_flags(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_desc:1893-1901`.
pub fn parse_trap_desc(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_msg:1903-1911`.
pub fn parse_trap_msg(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_msg_good:1913-1921`.
pub fn parse_trap_msg_good(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_msg_bad:1923-1931`.
pub fn parse_trap_msg_bad(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_trap_msg_xtra:1933-1941`.
pub fn parse_trap_msg_xtra(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_trap:1943-1966`.
pub fn init_parse_trap<'a>(
    colors: &'a Colors,
    lookup: EffectLookupContext<'a>,
) -> Option<Parser<TrapParse<'a>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_trap:1968-1970`.
pub fn run_parse_trap(
    p: &mut Parser<TrapParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_trap:1972-2006`.
pub fn finish_parse_trap(
    p: Parser<TrapParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<TrapTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_trap:2008-2023`.
pub fn cleanup_trap(data: &mut TrapTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
