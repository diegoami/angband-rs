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
use crate::types::cave::Feature;
use crate::types::misc::{AngbandConstants, Errr};

/// Fixed terrain slots and the currently selected feature.
pub struct TerrainParse<'a> {
    pub features: Vec<Feature>,
    pub current: Option<usize>,
    pub colors: &'a Colors,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize terrain
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_code:2038-2056`.
pub fn parse_feat_code(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_name:2058-2070`.
pub fn parse_feat_name(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_graphics:2072-2089`.
pub fn parse_feat_graphics(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_mimic:2091-2106`.
pub fn parse_feat_mimic(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_priority:2108-2116`.
pub fn parse_feat_priority(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_flags:2118-2138`.
pub fn parse_feat_flags(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_digging:2140-2151`.
pub fn parse_feat_digging(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_desc:2153-2161`.
pub fn parse_feat_desc(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_walk_msg:2163-2171`.
pub fn parse_feat_walk_msg(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_run_msg:2173-2181`.
pub fn parse_feat_run_msg(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_hurt_msg:2183-2191`.
pub fn parse_feat_hurt_msg(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_die_msg:2193-2201`.
pub fn parse_feat_die_msg(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_confused_msg:2203-2212`.
pub fn parse_feat_confused_msg(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_look_prefix:2214-2223`.
pub fn parse_feat_look_prefix(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_look_in_preposition:2225-2234`.
pub fn parse_feat_look_in_preposition(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_feat_resist_flag:2236-2248`.
pub fn parse_feat_resist_flag(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_feat:2250-2278`.
pub fn init_parse_feat(colors: &Colors) -> Option<Parser<TerrainParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_feat:2280-2282`.
pub fn run_parse_feat(
    p: &mut Parser<TerrainParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_feat:2284-2315`.
pub fn finish_parse_feat(
    p: Parser<TerrainParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<Feature>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_feat:2317-2331`.
pub fn cleanup_feat(data: &mut Vec<Feature>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
