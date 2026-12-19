#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::player::types::{EquipSlot, PlayerBody, PlayerBodyId};
use crate::types::misc::AngbandConstants;
use crate::types::misc::Errr;

/// The body chain and its equipment slots from `src/player.h:147-167`.
#[derive(Default)]
pub struct BodyTable {
    pub head: Option<PlayerBodyId>,
    pub bodies: Vec<PlayerBody>,
    pub slots: Vec<EquipSlot>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize player bodies
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/init.c:parse_body_body:2346-2354`.
pub fn parse_body_body(p: &mut Parser<BodyTable>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_body_slot:2356-2383`.
pub fn parse_body_slot(p: &mut Parser<BodyTable>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_body:2385-2391`.
pub fn init_parse_body() -> Option<Parser<BodyTable>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_body:2393-2395`.
pub fn run_parse_body(
    p: &mut Parser<BodyTable>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_body:2397-2442`.
pub fn finish_parse_body(
    p: Parser<BodyTable>,
    constants: &mut AngbandConstants,
) -> Result<BodyTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_body:2444-2459`.
pub fn cleanup_body(data: &mut BodyTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
