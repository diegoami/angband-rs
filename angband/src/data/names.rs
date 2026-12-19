#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{FileParser, FileParserContext};
use super::parser::{Parser, ParserError};
use super::randname::NameSections;
use crate::base::util::{Log, Quit};
use crate::types::misc::Errr;

/// Private parser data from `src/init.c:1460-1464`.
#[derive(Default)]
pub struct NamesParse {
    section: u32,
    names: NameSections,
}

/// The `names_parser` descriptor in `src/init.c:1538-1544`.
pub const NAMES_PARSER: FileParser<NamesParse, NameSections> = FileParser {
    name: c"names",
    init: init_parse_names,
    run: run_parse_names,
    finish: finish_parse_names,
    cleanup: cleanup_names,
};

// BEGIN GENERATED SIGNATURE STUBS

/// Rust ownership signature.
/// Port of `src/init.c:parse_names_section:1466-1475`.
pub fn parse_names_section(
    p: &mut Parser<NamesParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_names_word:1477-1487`.
pub fn parse_names_word(
    p: &mut Parser<NamesParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_names:1489-1497`.
pub fn init_parse_names() -> Option<Parser<NamesParse>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_names:1499-1501`.
pub fn run_parse_names(
    p: &mut Parser<NamesParse>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_names:1503-1524`.
pub fn finish_parse_names(p: Parser<NamesParse>) -> Result<NameSections, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_names:1526-1536`.
pub fn cleanup_names(sections: &mut NameSections) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
