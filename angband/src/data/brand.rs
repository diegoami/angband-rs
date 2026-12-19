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
use crate::obj::types::Brand;
use crate::types::misc::{AngbandConstants, Errr};

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize object brands
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_brand_code:873-882`.
pub fn parse_brand_code(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_brand_name:884-894`.
pub fn parse_brand_name(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_brand_verb:896-906`.
pub fn parse_brand_verb(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_brand_multiplier:908-916`.
pub fn parse_brand_multiplier(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_brand_o_multiplier:918-926`.
pub fn parse_brand_o_multiplier(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_brand_power:928-936`.
pub fn parse_brand_power(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_brand_resist_flag:938-951`.
pub fn parse_brand_resist_flag(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_brand_vuln_flag:953-966`.
pub fn parse_brand_vuln_flag(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:init_parse_brand:968-980`.
pub fn init_parse_brand() -> Option<Parser<Vec<Brand>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:run_parse_brand:982-984`.
pub fn run_parse_brand(
    p: &mut Parser<Vec<Brand>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:finish_parse_brand:986-1019`.
pub fn finish_parse_brand(
    p: Parser<Vec<Brand>>,
    constants: &mut AngbandConstants,
    log: &mut dyn Log,
) -> Result<Vec<Brand>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:cleanup_brand:1021-1030`.
pub fn cleanup_brand(table: &mut Vec<Brand>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
