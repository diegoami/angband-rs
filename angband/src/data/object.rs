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
use crate::obj::types::{Brand, Curse, ObjectBase, ObjectKind, Slay};
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, Errr};

/// Item properties referenced by name in object-kind and ego-item directives.
#[derive(Clone, Copy)]
pub struct ItemPropertyLookups<'a> {
    pub brands: &'a [Brand],
    pub slays: &'a [Slay],
    pub curses: &'a [Curse],
}

/// The tables used to resolve an object kind while reading it.
pub struct ObjectKindLookups<'a> {
    pub object_bases: &'a mut [ObjectBase],
    pub colors: &'a Colors,
    pub properties: ItemPropertyLookups<'a>,
}

/// Loaded object kinds and their owned effects.
#[derive(Default)]
pub struct ObjectKindTable {
    pub records: Vec<ObjectKind>,
    pub effects: EffectStore,
}

/// Object kinds under construction and their shared lookups.
pub struct ObjectKindParse<'a> {
    pub table: ObjectKindTable,
    pub lookups: ObjectKindLookups<'a>,
    pub effect_lookup: Option<EffectLookupContext<'a>>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_name:1710-1719`.
pub fn parse_object_name(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_graphics:1721-1736`.
pub fn parse_object_graphics(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_type:1738-1754`.
pub fn parse_object_type(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_level:1756-1764`.
pub fn parse_object_level(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_weight:1766-1774`.
pub fn parse_object_weight(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_cost:1776-1784`.
pub fn parse_object_cost(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_alloc:1786-1801`.
pub fn parse_object_alloc(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_attack:1803-1815`.
pub fn parse_object_attack(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_armor:1817-1826`.
pub fn parse_object_armor(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_charges:1828-1836`.
pub fn parse_object_charges(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_pile:1838-1847`.
pub fn parse_object_pile(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_flags:1849-1876`.
pub fn parse_object_flags(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_power:1878-1886`.
pub fn parse_object_power(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_effect:1888-1906`.
pub fn parse_object_effect(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_effect_yx:1908-1924`.
pub fn parse_object_effect_yx(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_dice:1926-1955`.
pub fn parse_object_dice(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_expr:1957-2000`.
pub fn parse_object_expr(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_msg:2002-2010`.
pub fn parse_object_msg(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_vis_msg:2012-2020`.
pub fn parse_object_vis_msg(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_time:2022-2030`.
pub fn parse_object_time(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_desc:2032-2040`.
pub fn parse_object_desc(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_pval:2042-2050`.
pub fn parse_object_pval(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_values:2052-2081`.
pub fn parse_object_values(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_slay:2083-2102`.
pub fn parse_object_slay(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_brand:2104-2123`.
pub fn parse_object_brand(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_curse:2125-2148`.
pub fn parse_object_curse(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:init_parse_object:2151-2181`.
pub fn init_parse_object<'a>(
    lookups: ObjectKindLookups<'a>,
    effects: EffectLookupContext<'a>,
) -> Option<Parser<ObjectKindParse<'a>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:run_parse_object:2183-2185`.
pub fn run_parse_object(
    p: &mut Parser<ObjectKindParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:finish_parse_object:2187-2224`.
pub fn finish_parse_object(
    p: Parser<ObjectKindParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<ObjectKindTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:cleanup_object:2226-2241`.
pub fn cleanup_object(data: &mut ObjectKindTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
