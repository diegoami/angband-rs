#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::mon::types::{BlowMessage, BlowMethod};
use crate::types::misc::{AngbandConstants, Errr};

/// Loaded blow methods and their owned action messages.
#[derive(Default)]
pub struct BlowMethodTable {
    pub records: Vec<BlowMethod>,
    pub messages: Vec<BlowMessage>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_meth_name:102-112`.
pub fn parse_meth_name(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_meth_cut:114-122`.
pub fn parse_meth_cut(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_meth_stun:124-132`.
pub fn parse_meth_stun(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_meth_miss:134-142`.
pub fn parse_meth_miss(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_meth_phys:144-152`.
pub fn parse_meth_phys(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_meth_message_type:154-172`.
pub fn parse_meth_message_type(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_meth_act_msg:174-188`.
pub fn parse_meth_act_msg(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_meth_desc:190-196`.
pub fn parse_meth_desc(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:init_parse_meth:198-210`.
pub fn init_parse_meth() -> Option<Parser<BlowMethodTable>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:run_parse_meth:212-214`.
pub fn run_parse_meth(
    p: &mut Parser<BlowMethodTable>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:finish_parse_meth:216-244`.
pub fn finish_parse_meth(
    p: Parser<BlowMethodTable>,
    constants: &mut AngbandConstants,
) -> Result<BlowMethodTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:cleanup_meth:246-263`.
pub fn cleanup_meth(data: &mut BlowMethodTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
