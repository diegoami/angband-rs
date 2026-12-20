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
use crate::obj::types::{Flavor, FlavorId, ObjectKind};
use crate::types::misc::{Errr, Wchar};

/// Loaded flavor records and the head of the parser's list.
#[derive(Default)]
pub struct FlavorTable {
    pub records: Vec<Flavor>,
    pub head: Option<FlavorId>,
}

/// Flavor records under construction and the preceding kind directive.
pub struct FlavorParse<'a> {
    pub table: FlavorTable,
    pub tval: u32,
    pub glyph: Wchar,
    pub object_kinds: &'a [ObjectKind],
    pub colors: &'a Colors,
}

// BEGIN GENERATED SIGNATURE STUBS

/// Rust ownership signature.
/// Port of `src/init.c:parse_flavor_flavor:4268-4302`.
pub fn parse_flavor_flavor(
    p: &mut Parser<FlavorParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_flavor_kind:4304-4313`.
pub fn parse_flavor_kind(
    p: &mut Parser<FlavorParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_flavor:4315-4324`.
pub fn init_parse_flavor<'a>(
    object_kinds: &'a [ObjectKind],
    colors: &'a Colors,
) -> Option<Parser<FlavorParse<'a>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_flavor:4326-4328`.
pub fn run_parse_flavor(
    p: &mut Parser<FlavorParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_flavor:4330-4334`.
pub fn finish_parse_flavor(p: Parser<FlavorParse<'_>>) -> Result<FlavorTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_flavor:4336-4349`.
pub fn cleanup_flavor(data: &mut FlavorTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
