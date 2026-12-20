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
use crate::mon::types::{MonsterSpell, MonsterSpellId, MonsterSpellLevel};
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::Errr;

/// Loaded spells, their ordered messages at each power and their effects.
#[derive(Default)]
pub struct MonsterSpellTable {
    pub records: Vec<MonsterSpell>,
    pub head: Option<MonsterSpellId>,
    pub levels: Vec<MonsterSpellLevel>,
    pub effects: EffectStore,
}

/// Spell data under construction and the shared color and effect lookups.
pub struct MonsterSpellParse<'a> {
    pub table: MonsterSpellTable,
    pub colors: &'a Colors,
    pub lookup: Option<EffectLookupContext<'a>>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monster spells
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_name:583-599`.
pub fn parse_mon_spell_name(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_message_type:602-616`.
pub fn parse_mon_spell_message_type(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_hit:618-626`.
pub fn parse_mon_spell_hit(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_effect:628-649`.
pub fn parse_mon_spell_effect(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_effect_yx:651-669`.
pub fn parse_mon_spell_effect_yx(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_dice:671-701`.
pub fn parse_mon_spell_dice(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_expr:703-749`.
pub fn parse_mon_spell_expr(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_power_cutoff:751-767`.
pub fn parse_mon_spell_power_cutoff(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_lore_desc:769-783`.
pub fn parse_mon_spell_lore_desc(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_lore_color:785-810`.
pub fn parse_mon_spell_lore_color(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_lore_color_resist:812-837`.
pub fn parse_mon_spell_lore_color_resist(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_lore_color_immune:839-864`.
pub fn parse_mon_spell_lore_color_immune(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_message:866-880`.
pub fn parse_mon_spell_message(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_blind_message:882-896`.
pub fn parse_mon_spell_blind_message(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_miss_message:898-912`.
pub fn parse_mon_spell_miss_message(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_mon_spell_save_message:914-928`.
pub fn parse_mon_spell_save_message(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:init_parse_mon_spell:930-950`.
pub fn init_parse_mon_spell<'a>(
    colors: &'a Colors,
    lookup: EffectLookupContext<'a>,
) -> Option<Parser<MonsterSpellParse<'a>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:run_parse_mon_spell:952-954`.
pub fn run_parse_mon_spell(
    p: &mut Parser<MonsterSpellParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:finish_parse_mon_spell:956-960`.
pub fn finish_parse_mon_spell(p: Parser<MonsterSpellParse<'_>>) -> Result<MonsterSpellTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:cleanup_mon_spell:962-985`.
pub fn cleanup_mon_spell(data: &mut MonsterSpellTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
