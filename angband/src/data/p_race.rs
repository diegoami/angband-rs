#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::history::HistoryTable;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::player::types::PlayerRace;
use crate::types::misc::Errr;

/// Player races under construction and their previously loaded history graph.
pub struct RaceParse<'a> {
    pub records: Vec<PlayerRace>,
    pub histories: &'a HistoryTable,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize player races
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_name:2608-2618`.
pub fn parse_p_race_name(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_stats:2620-2630`.
pub fn parse_p_race_stats(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_skill_disarm_phys:2632-2638`.
pub fn parse_p_race_skill_disarm_phys(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_skill_disarm_magic:2640-2646`.
pub fn parse_p_race_skill_disarm_magic(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_skill_device:2648-2654`.
pub fn parse_p_race_skill_device(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_skill_save:2656-2662`.
pub fn parse_p_race_skill_save(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_skill_stealth:2664-2670`.
pub fn parse_p_race_skill_stealth(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_skill_search:2672-2678`.
pub fn parse_p_race_skill_search(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_skill_melee:2680-2686`.
pub fn parse_p_race_skill_melee(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_skill_shoot:2688-2694`.
pub fn parse_p_race_skill_shoot(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_skill_throw:2696-2702`.
pub fn parse_p_race_skill_throw(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_skill_dig:2704-2710`.
pub fn parse_p_race_skill_dig(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_hitdie:2712-2718`.
pub fn parse_p_race_hitdie(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_exp:2720-2726`.
pub fn parse_p_race_exp(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_infravision:2728-2734`.
pub fn parse_p_race_infravision(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_history:2736-2742`.
pub fn parse_p_race_history(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_age:2744-2751`.
pub fn parse_p_race_age(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_height:2753-2760`.
pub fn parse_p_race_height(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_weight:2762-2769`.
pub fn parse_p_race_weight(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_obj_flags:2771-2789`.
pub fn parse_p_race_obj_flags(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_play_flags:2791-2809`.
pub fn parse_p_race_play_flags(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_p_race_values:2811-2837`.
pub fn parse_p_race_values(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_p_race:2839-2865`.
pub fn init_parse_p_race(histories: &HistoryTable) -> Option<Parser<RaceParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_p_race:2867-2869`.
pub fn run_parse_p_race(
    p: &mut Parser<RaceParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_p_race:2871-2882`.
pub fn finish_parse_p_race(p: Parser<RaceParse<'_>>) -> Result<Vec<PlayerRace>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_p_race:2884-2895`.
pub fn cleanup_p_race(data: &mut Vec<PlayerRace>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
