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
use crate::mon::types::{MonsterBase, MonsterRace};
use crate::types::misc::{AngbandConstants, Errr, PitProfile};

/// Pit profiles under construction and the tables referenced by their filters.
pub struct PitParse<'a> {
    pub records: Vec<PitProfile>,
    pub colors: &'a Colors,
    pub bases: &'a [MonsterBase],
    pub races: &'a [MonsterRace],
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monster pits
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_name:1995-2004`.
pub fn parse_pit_name(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_room:2006-2014`.
pub fn parse_pit_room(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_alloc:2015-2024`.
pub fn parse_pit_alloc(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_obj_rarity:2026-2034`.
pub fn parse_pit_obj_rarity(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_mon_base:2036-2051`.
pub fn parse_pit_mon_base(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_mon_ban:2053-2066`.
pub fn parse_pit_mon_ban(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_color:2068-2089`.
pub fn parse_pit_color(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_flags_req:2091-2112`.
pub fn parse_pit_flags_req(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_flags_ban:2114-2135`.
pub fn parse_pit_flags_ban(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_innate_freq:2137-2148`.
pub fn parse_pit_innate_freq(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_spell_req:2149-2170`.
pub fn parse_pit_spell_req(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_pit_spell_ban:2172-2193`.
pub fn parse_pit_spell_ban(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:init_parse_pit:2195-2212`.
pub fn init_parse_pit<'a>(
    colors: &'a Colors,
    bases: &'a [MonsterBase],
    races: &'a [MonsterRace],
) -> Option<Parser<PitParse<'a>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:run_parse_pit:2214-2216`.
pub fn run_parse_pit(
    p: &mut Parser<PitParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:finish_parse_pit:2218-2250`.
pub fn finish_parse_pit(
    p: Parser<PitParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<PitProfile>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:cleanup_pits:2252-2284`.
pub fn cleanup_pits(data: &mut Vec<PitProfile>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
