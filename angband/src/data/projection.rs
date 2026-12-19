#![allow(clippy::ptr_arg)]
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
use crate::types::misc::{AngbandConstants, Errr};
use crate::types::projection::Projection;

/// Parser state for `src/obj-init.c:init_parse_projection:397-416`.
/// The projection color directive reads the caller's color table.
pub struct ProjectionParse<'a> {
    pub records: Vec<Projection>,
    pub colors: &'a Colors,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize projections
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_code:214-227`.
pub fn parse_projection_code(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_name:229-239`.
pub fn parse_projection_name(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_type:241-251`.
pub fn parse_projection_type(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_desc:253-263`.
pub fn parse_projection_desc(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_player_desc:265-275`.
pub fn parse_projection_player_desc(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_blind_desc:277-287`.
pub fn parse_projection_blind_desc(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_lash_desc:289-299`.
pub fn parse_projection_lash_desc(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_numerator:301-309`.
pub fn parse_projection_numerator(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_denominator:311-319`.
pub fn parse_projection_denominator(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_divisor:321-329`.
pub fn parse_projection_divisor(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_damage_cap:331-339`.
pub fn parse_projection_damage_cap(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_message_type:341-357`.
pub fn parse_projection_message_type(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_obvious:359-368`.
pub fn parse_projection_obvious(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_wake:370-379`.
pub fn parse_projection_wake(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_projection_color:381-395`.
pub fn parse_projection_color(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:init_parse_projection:397-416`.
pub fn init_parse_projection(colors: &Colors) -> Option<Parser<ProjectionParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:run_parse_projection:418-420`.
pub fn run_parse_projection(
    p: &mut Parser<ProjectionParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:finish_parse_projection:422-462`.
pub fn finish_parse_projection(
    p: Parser<ProjectionParse<'_>>,
    constants: &mut AngbandConstants,
    log: &mut dyn Log,
) -> Result<Vec<Projection>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:cleanup_projection:464-476`.
pub fn cleanup_projection(table: &mut Vec<Projection>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
