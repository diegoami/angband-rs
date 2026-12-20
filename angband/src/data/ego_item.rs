#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::object::ItemPropertyLookups;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::obj::types::{Activation, EgoItem, ObjectKind, PossItem};
use crate::types::misc::{AngbandConstants, Errr};

/// Lookups used by the ego-item directives.
pub struct EgoLookups<'a> {
    pub object_kinds: &'a [ObjectKind],
    pub activations: &'a [Activation],
    pub properties: ItemPropertyLookups<'a>,
}

/// Loaded ego items and their owned links to possible object kinds.
#[derive(Default)]
pub struct EgoTable {
    pub records: Vec<EgoItem>,
    pub possible_items: Vec<PossItem>,
}

/// Ego items under construction and their lookup tables.
pub struct EgoParse<'a> {
    pub table: EgoTable,
    pub lookups: EgoLookups<'a>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize ego items
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_name:2256-2270`.
pub fn parse_ego_name(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_info:2272-2282`.
pub fn parse_ego_info(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_alloc:2284-2302`.
pub fn parse_ego_alloc(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_type:2304-2331`.
pub fn parse_ego_type(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_item:2333-2354`.
pub fn parse_ego_item(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_combat:2356-2369`.
pub fn parse_ego_combat(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_min:2371-2384`.
pub fn parse_ego_min(p: &mut Parser<EgoParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_act:2386-2395`.
pub fn parse_ego_act(p: &mut Parser<EgoParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_time:2397-2405`.
pub fn parse_ego_time(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_flags:2407-2438`.
pub fn parse_ego_flags(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_flags_off:2440-2462`.
pub fn parse_ego_flags_off(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_values:2464-2496`.
pub fn parse_ego_values(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_min_val:2498-2525`.
pub fn parse_ego_min_val(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_desc:2527-2535`.
pub fn parse_ego_desc(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_slay:2537-2556`.
pub fn parse_ego_slay(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_brand:2558-2577`.
pub fn parse_ego_brand(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_ego_curse:2579-2602`.
pub fn parse_ego_curse(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:init_parse_ego:2604-2625`.
pub fn init_parse_ego(lookups: EgoLookups<'_>) -> Option<Parser<EgoParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:run_parse_ego:2627-2629`.
pub fn run_parse_ego(
    p: &mut Parser<EgoParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:finish_parse_ego:2631-2663`.
pub fn finish_parse_ego(
    p: Parser<EgoParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<EgoTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:cleanup_ego:2665-2686`.
pub fn cleanup_ego(data: &mut EgoTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
