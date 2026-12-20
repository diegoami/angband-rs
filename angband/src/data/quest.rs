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
use crate::mon::types::MonsterRace;
use crate::player::types::Quest;
use crate::types::misc::AngbandConstants;
use crate::types::misc::Errr;

/// Quest records under construction and their previously loaded races.
pub struct QuestParse<'a> {
    pub records: Vec<Quest>,
    pub races: &'a [MonsterRace],
}

// BEGIN GENERATED SIGNATURE STUBS

/// Parsing functions for quest.txt
/// Rust ownership signature.
/// Port of `src/player-quest.c:parse_quest_name:36-46`.
pub fn parse_quest_name(
    p: &mut Parser<QuestParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/player-quest.c:parse_quest_level:48-54`.
pub fn parse_quest_level(
    p: &mut Parser<QuestParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/player-quest.c:parse_quest_race:56-66`.
pub fn parse_quest_race(
    p: &mut Parser<QuestParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/player-quest.c:parse_quest_number:68-74`.
pub fn parse_quest_number(
    p: &mut Parser<QuestParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/player-quest.c:init_parse_quest:76-84`.
pub fn init_parse_quest(races: &[MonsterRace]) -> Option<Parser<QuestParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/player-quest.c:run_parse_quest:86-88`.
pub fn run_parse_quest(
    p: &mut Parser<QuestParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/player-quest.c:finish_parse_quest:90-119`.
pub fn finish_parse_quest(
    p: Parser<QuestParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<Quest>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/player-quest.c:cleanup_quest:121-127`.
pub fn cleanup_quest(data: &mut Vec<Quest>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
