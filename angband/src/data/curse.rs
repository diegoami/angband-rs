#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::obj::types::{Curse, Object};
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, Errr};

/// Loaded curses, their owned object templates, and their effect chains.
#[derive(Default)]
pub struct CurseTable {
    pub records: Vec<Curse>,
    pub objects: Vec<Object>,
    pub effects: EffectStore,
}

/// The curse table being read and its subtype lookup data.
pub struct CurseParse<'a> {
    pub table: CurseTable,
    pub lookup: Option<EffectLookupContext<'a>>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize object curses
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_name:1047-1059`.
pub fn parse_curse_name(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_type:1061-1073`.
pub fn parse_curse_type(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_weight:1075-1092`.
pub fn parse_curse_weight(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_combat:1094-1104`.
pub fn parse_curse_combat(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_flags:1106-1130`.
pub fn parse_curse_flags(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_values:1132-1162`.
pub fn parse_curse_values(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_effect:1164-1182`.
pub fn parse_curse_effect(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_effect_yx:1184-1200`.
pub fn parse_curse_effect_yx(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_dice:1202-1232`.
pub fn parse_curse_dice(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_expr:1234-1278`.
pub fn parse_curse_expr(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_msg:1280-1289`.
pub fn parse_curse_msg(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_time:1291-1299`.
pub fn parse_curse_time(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_desc:1301-1309`.
pub fn parse_curse_desc(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_conflict:1311-1321`.
pub fn parse_curse_conflict(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_curse_conflict_flags:1323-1344`.
pub fn parse_curse_conflict_flags(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:init_parse_curse:1346-1365`.
pub fn init_parse_curse(lookup: EffectLookupContext<'_>) -> Option<Parser<CurseParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:run_parse_curse:1367-1369`.
pub fn run_parse_curse(
    p: &mut Parser<CurseParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:finish_parse_curse:1371-1412`.
pub fn finish_parse_curse(
    p: Parser<CurseParse<'_>>,
    constants: &mut AngbandConstants,
    log: &mut dyn Log,
) -> Result<CurseTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:cleanup_curse:1414-1432`.
pub fn cleanup_curse(data: &mut CurseTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
