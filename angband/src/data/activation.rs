#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::obj::types::Activation;
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, Errr};

/// The loaded activations and their owned effect and dice records
/// (`src/obj-init.c:1648-1689`).
#[derive(Default)]
pub struct ActivationTable {
    pub records: Vec<Activation>,
    pub effects: EffectStore,
}

/// The table under construction and the context for resolving effect names.
pub struct ActivationParse<'a> {
    pub table: ActivationTable,
    // The effect hook takes this while reading the directive fields.
    lookup: Option<EffectLookupContext<'a>>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize activations
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_act_name:1447-1457`.
pub fn parse_act_name(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_act_aim:1459-1469`.
pub fn parse_act_aim(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_act_level:1471-1479`.
pub fn parse_act_level(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_act_power:1481-1489`.
pub fn parse_act_power(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_act_effect:1491-1509`.
pub fn parse_act_effect(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_act_effect_yx:1511-1527`.
pub fn parse_act_effect_yx(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_act_dice:1529-1559`.
pub fn parse_act_dice(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_act_expr:1561-1605`.
pub fn parse_act_expr(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_act_msg:1607-1615`.
pub fn parse_act_msg(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_act_desc:1618-1626`.
pub fn parse_act_desc(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:init_parse_act:1628-1642`.
pub fn init_parse_act(lookup: EffectLookupContext<'_>) -> Option<Parser<ActivationParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:run_parse_act:1644-1646`.
pub fn run_parse_act(
    p: &mut Parser<ActivationParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:finish_parse_act:1648-1677`.
pub fn finish_parse_act(
    p: Parser<ActivationParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<ActivationTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:cleanup_act:1679-1689`.
pub fn cleanup_act(table: &mut ActivationTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
