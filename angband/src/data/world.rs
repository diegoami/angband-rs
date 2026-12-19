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
use crate::types::misc::Errr;
use std::ffi::CString;

/// A world-map entry from `src/game-world.h:24-30`. The enclosing table
/// retains the order of the C's `next` links.
#[derive(Debug, PartialEq, Eq)]
pub struct WorldLevel {
    pub depth: i32,
    pub name: CString,
    pub up: Option<CString>,
    pub down: Option<CString>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize world map
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/init.c:parse_world_level:1095-1114`.
pub fn parse_world_level(
    p: &mut Parser<Vec<WorldLevel>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_world:1116-1122`.
pub fn init_parse_world() -> Option<Parser<Vec<WorldLevel>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_world:1124-1126`.
pub fn run_parse_world(
    p: &mut Parser<Vec<WorldLevel>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_world:1128-1183`.
pub fn finish_parse_world(
    p: Parser<Vec<WorldLevel>>,
    context: &mut FileParserContext<'_>,
) -> Result<Vec<WorldLevel>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_world:1185-1196`.
pub fn cleanup_world(data: &mut Vec<WorldLevel>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
