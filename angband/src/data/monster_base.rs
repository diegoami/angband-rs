#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::mon::types::MonsterBase;
use crate::types::misc::{AngbandConstants, Errr};

/// Base records under construction and the initialized pain table bound.
#[derive(Default)]
pub struct MonsterBaseParse {
    pub records: Vec<MonsterBase>,
    pain_max: u16,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monster bases
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_base_name:1000-1007`.
pub fn parse_mon_base_name(
    p: &mut Parser<MonsterBaseParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_base_glyph:1009-1017`.
pub fn parse_mon_base_glyph(
    p: &mut Parser<MonsterBaseParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_base_pain:1019-1033`.
pub fn parse_mon_base_pain(
    p: &mut Parser<MonsterBaseParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_base_flags:1035-1057`.
pub fn parse_mon_base_flags(
    p: &mut Parser<MonsterBaseParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_base_desc:1059-1066`.
pub fn parse_mon_base_desc(
    p: &mut Parser<MonsterBaseParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:init_parse_mon_base:1069-1079`.
pub fn init_parse_mon_base(constants: &AngbandConstants) -> Option<Parser<MonsterBaseParse>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:run_parse_mon_base:1081-1083`.
pub fn run_parse_mon_base(
    p: &mut Parser<MonsterBaseParse>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:finish_parse_mon_base:1085-1089`.
pub fn finish_parse_mon_base(p: Parser<MonsterBaseParse>) -> Result<Vec<MonsterBase>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:cleanup_mon_base:1091-1103`.
pub fn cleanup_mon_base(data: &mut Vec<MonsterBase>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
