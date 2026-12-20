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
use crate::game::event::EventBus;
use crate::game::message::Messages;
use crate::mon::types::{
    BlowEffect, BlowMethod, MonsterAltmsg, MonsterBase, MonsterDrop, MonsterFriends,
    MonsterFriendsBase, MonsterLore, MonsterMimic, MonsterRace, MonsterShape,
};
use crate::obj::types::ObjectKind;
use crate::types::misc::{AngbandConstants, Errr};

/// Data and diagnostics used by monster directives.
pub struct MonsterLookups<'a> {
    pub bases: &'a [MonsterBase],
    pub kinds: &'a [ObjectKind],
    pub methods: &'a [BlowMethod],
    pub effects: &'a [BlowEffect],
    pub colors: &'a Colors,
    pub messages: &'a mut Messages,
    pub event_bus: &'a mut EventBus,
}

/// Loaded races, their linked records and the initial lore slots.
#[derive(Default)]
pub struct MonsterTable {
    pub records: Vec<MonsterRace>,
    pub spell_messages: Vec<MonsterAltmsg>,
    pub drops: Vec<MonsterDrop>,
    pub friends: Vec<MonsterFriends>,
    pub friends_bases: Vec<MonsterFriendsBase>,
    pub mimics: Vec<MonsterMimic>,
    pub shapes: Vec<MonsterShape>,
    pub lore: Vec<MonsterLore>,
}

/// Monster records under construction and the inputs to their directives.
pub struct MonsterParse<'a> {
    pub table: MonsterTable,
    pub lookups: MonsterLookups<'a>,
    pub max_depth: i32,
    pub max_sight: i32,
    pub max_hearing: i32,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monsters
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_name:1119-1126`.
pub fn parse_monster_name(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_base:1128-1145`.
pub fn parse_monster_base(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_glyph:1147-1157`.
pub fn parse_monster_glyph(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_color:1159-1176`.
pub fn parse_monster_color(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_speed:1178-1185`.
pub fn parse_monster_speed(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_hit_points:1187-1194`.
pub fn parse_monster_hit_points(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_light:1196-1203`.
pub fn parse_monster_light(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_hearing:1205-1217`.
pub fn parse_monster_hearing(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_smell:1219-1227`.
pub fn parse_monster_smell(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_armor_class:1229-1236`.
pub fn parse_monster_armor_class(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_sleepiness:1238-1245`.
pub fn parse_monster_sleepiness(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_depth:1247-1263`.
pub fn parse_monster_depth(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_rarity:1265-1272`.
pub fn parse_monster_rarity(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_experience:1274-1288`.
pub fn parse_monster_experience(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_blow:1290-1324`.
pub fn parse_monster_blow(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_flags:1326-1348`.
pub fn parse_monster_flags(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_flags_off:1350-1372`.
pub fn parse_monster_flags_off(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_desc:1374-1381`.
pub fn parse_monster_desc(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_innate_freq:1383-1394`.
pub fn parse_monster_innate_freq(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_spell_freq:1396-1407`.
pub fn parse_monster_spell_freq(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_spell_power:1409-1416`.
pub fn parse_monster_spell_power(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_spells:1418-1468`.
pub fn parse_monster_spells(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_msg_vis:1487-1501`.
pub fn parse_monster_msg_vis(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_msg_invis:1503-1517`.
pub fn parse_monster_msg_invis(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_msg_miss:1519-1533`.
pub fn parse_monster_msg_miss(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_drop:1535-1565`.
pub fn parse_monster_drop(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_drop_base:1567-1589`.
pub fn parse_monster_drop_base(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_friends:1591-1621`.
pub fn parse_monster_friends(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_friends_base:1623-1658`.
pub fn parse_monster_friends_base(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_mimic:1660-1683`.
pub fn parse_monster_mimic(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_shape:1685-1699`.
pub fn parse_monster_shape(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_plural:1701-1718`.
pub fn parse_monster_plural(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_monster_color_cycle:1720-1738`.
pub fn parse_monster_color_cycle(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:init_parse_monster:1740-1778`.
pub fn init_parse_monster<'a>(
    lookups: MonsterLookups<'a>,
    constants: &AngbandConstants,
) -> Option<Parser<MonsterParse<'a>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:run_parse_monster:1780-1782`.
pub fn run_parse_monster(
    p: &mut Parser<MonsterParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:finish_parse_monster:1784-1920`.
pub fn finish_parse_monster(
    p: Parser<MonsterParse<'_>>,
    constants: &mut AngbandConstants,
    error_limit: i32,
    log: &mut dyn Log,
) -> Result<MonsterTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:cleanup_monster:1922-1980`.
pub fn cleanup_monster(data: &mut MonsterTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
