#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::mon::types::{MonsterBase, MonsterBaseList, Summon};
use crate::types::misc::Errr;

/// Loaded summon descriptors and their base-filter nodes.
#[derive(Default)]
pub struct SummonTable {
    pub records: Vec<Summon>,
    pub bases: Vec<MonsterBaseList>,
}

/// Summon descriptors under construction and their base lookup table.
pub struct SummonParse<'a> {
    pub table: SummonTable,
    pub monster_bases: &'a [MonsterBase],
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monster summon types
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/mon-summon.c:parse_summon_name:63-71`.
pub fn parse_summon_name(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-summon.c:parse_summon_message_type:73-86`.
pub fn parse_summon_message_type(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-summon.c:parse_summon_unique:88-97`.
pub fn parse_summon_unique(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-summon.c:parse_summon_base:99-113`.
pub fn parse_summon_base(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-summon.c:parse_summon_race_flag:115-128`.
pub fn parse_summon_race_flag(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-summon.c:parse_summon_fallback:130-135`.
pub fn parse_summon_fallback(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-summon.c:parse_summon_desc:137-142`.
pub fn parse_summon_desc(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-summon.c:init_parse_summon:146-158`.
pub fn init_parse_summon(monster_bases: &[MonsterBase]) -> Option<Parser<SummonParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-summon.c:run_parse_summon:160-162`.
pub fn run_parse_summon(
    p: &mut Parser<SummonParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-summon.c:finish_parse_summon:164-196`.
pub fn finish_parse_summon(p: Parser<SummonParse<'_>>) -> Result<SummonTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-summon.c:cleanup_summon:198-213`.
pub fn cleanup_summon(data: &mut SummonTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
