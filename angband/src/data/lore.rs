#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::monster::MonsterLookups;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::mon::types::{
    MonsterDrop, MonsterFriends, MonsterFriendsBase, MonsterLore, MonsterMimic, MonsterRace,
};
use crate::types::misc::{AngbandConstants, Errr, MonsterRaceId};

/// Observed monster records and their owned auxiliary lists.
#[derive(Default)]
pub struct LoreTable {
    pub records: Vec<MonsterLore>,
    pub drops: Vec<MonsterDrop>,
    pub friends: Vec<MonsterFriends>,
    pub friends_bases: Vec<MonsterFriendsBase>,
    pub mimics: Vec<MonsterMimic>,
}

/// Lore being loaded and the data it refers to.
pub struct LoreParse<'a> {
    pub table: LoreTable,
    pub races: &'a [MonsterRace],
    pub current: Option<MonsterRaceId>,
    pub lookups: MonsterLookups<'a>,
    pub max_blows: u16,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monster lore
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_name:2300-2315`.
pub fn parse_lore_name(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_base:2317-2331`.
pub fn parse_lore_base(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_counts:2333-2355`.
pub fn parse_lore_counts(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_blow:2357-2395`.
pub fn parse_lore_blow(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_flags:2397-2415`.
pub fn parse_lore_flags(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_spells:2417-2434`.
pub fn parse_lore_spells(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_drop:2436-2466`.
pub fn parse_lore_drop(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_drop_base:2468-2490`.
pub fn parse_lore_drop_base(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_friends:2491-2520`.
pub fn parse_lore_friends(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_friends_base:2522-2553`.
pub fn parse_lore_friends_base(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_lore_mimic:2555-2578`.
pub fn parse_lore_mimic(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:init_parse_lore:2580-2620`.
pub fn init_parse_lore<'a>(
    races: &'a [MonsterRace],
    records: Vec<MonsterLore>,
    lookups: MonsterLookups<'a>,
    max_blows: u16,
) -> Option<Parser<LoreParse<'a>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:run_parse_lore:2622-2628`.
pub fn run_parse_lore(
    p: &mut Parser<LoreParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:finish_parse_lore:2630-2668`.
pub fn finish_parse_lore(
    p: Parser<LoreParse<'_>>,
    constants: &AngbandConstants,
) -> Result<LoreTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:cleanup_lore:2670-2710`.
pub fn cleanup_lore(data: &mut LoreTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
