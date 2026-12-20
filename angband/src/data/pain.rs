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
use crate::mon::types::MonsterPain;
use crate::types::misc::{AngbandConstants, Errr};

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monster pain messages
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pain_type:492-499`.
pub fn parse_pain_type(
    p: &mut Parser<Vec<MonsterPain>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pain_message:501-514`.
pub fn parse_pain_message(
    p: &mut Parser<Vec<MonsterPain>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:init_parse_pain:516-523`.
pub fn init_parse_pain() -> Option<Parser<Vec<MonsterPain>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:run_parse_pain:525-527`.
pub fn run_parse_pain(
    p: &mut Parser<Vec<MonsterPain>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:finish_parse_pain:529-556`.
pub fn finish_parse_pain(
    p: Parser<Vec<MonsterPain>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<MonsterPain>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:cleanup_pain:558-567`.
pub fn cleanup_pain(data: &mut Vec<MonsterPain>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
