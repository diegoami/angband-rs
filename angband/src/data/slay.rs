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
use crate::obj::types::Slay;
use crate::types::misc::{AngbandConstants, Errr};

/// Slay records under construction and their monster base lookup table.
pub struct SlayParse<'a> {
    pub records: Vec<Slay>,
    bases: &'a [MonsterBase],
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize object slays
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_slay_code:680-689`.
pub fn parse_slay_code(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_slay_name:691-701`.
pub fn parse_slay_name(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_slay_race_flag:703-720`.
pub fn parse_slay_race_flag(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_slay_base:722-738`.
pub fn parse_slay_base(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_slay_multiplier:740-748`.
pub fn parse_slay_multiplier(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_slay_o_multiplier:750-758`.
pub fn parse_slay_o_multiplier(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_slay_power:760-768`.
pub fn parse_slay_power(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_slay_melee_verb:770-780`.
pub fn parse_slay_melee_verb(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_slay_range_verb:782-792`.
pub fn parse_slay_range_verb(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:init_parse_slay:794-807`.
pub fn init_parse_slay(bases: &[MonsterBase]) -> Option<Parser<SlayParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:run_parse_slay:809-811`.
pub fn run_parse_slay(
    p: &mut Parser<SlayParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:finish_parse_slay:813-845`.
pub fn finish_parse_slay(
    p: Parser<SlayParse<'_>>,
    constants: &mut AngbandConstants,
    log: &mut dyn Log,
) -> Result<Vec<Slay>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:cleanup_slay:847-858`.
pub fn cleanup_slay(data: &mut Vec<Slay>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
