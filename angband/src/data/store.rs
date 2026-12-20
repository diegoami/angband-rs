#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::obj::types::{ObjectBase, ObjectKind};
use crate::player::types::PlayerClass;
use crate::types::cave::Feature;
use crate::types::misc::AngbandConstants;
use crate::types::misc::Errr;
use crate::types::state::{EventBus, Messages};
use crate::types::store::Store;

/// The earlier data tables the store parser uses for shop identities and stock.
pub struct StoreLookups<'a> {
    pub features: &'a [Feature],
    pub bases: &'a [ObjectBase],
    pub kinds: &'a [ObjectKind],
    pub classes: &'a [PlayerClass],
    pub messages: &'a mut Messages,
    pub event_bus: &'a mut EventBus,
}

/// Store records under construction and the selected shop.
pub struct StoreParse<'a> {
    pub records: Vec<Store>,
    pub shop: Option<usize>,
    pub stock_size: u16,
    pub ordinary_kind_max: u16,
    pub lookups: StoreLookups<'a>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// store.txt *
/// Rust ownership signature.
/// Port of `src/store.c:parse_store:132-147`.
pub fn parse_store(p: &mut Parser<StoreParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/store.c:parse_slots:149-154`.
pub fn parse_slots(p: &mut Parser<StoreParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/store.c:parse_turnover:156-160`.
pub fn parse_turnover(
    p: &mut Parser<StoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/store.c:parse_normal:162-183`.
pub fn parse_normal(
    p: &mut Parser<StoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/store.c:parse_always:185-234`.
pub fn parse_always(
    p: &mut Parser<StoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/store.c:parse_owner:236-252`.
pub fn parse_owner(p: &mut Parser<StoreParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/store.c:parse_buy:254-266`.
pub fn parse_buy(p: &mut Parser<StoreParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/store.c:parse_buy_flag:268-289`.
pub fn parse_buy_flag(
    p: &mut Parser<StoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/store.c:init_parse_stores:291-308`.
pub fn init_parse_stores<'a>(
    constants: &AngbandConstants,
    lookups: StoreLookups<'a>,
) -> Option<Parser<StoreParse<'a>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/store.c:run_parse_stores:310-312`.
pub fn run_parse_stores(
    p: &mut Parser<StoreParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/store.c:finish_parse_stores:314-317`.
pub fn finish_parse_stores(p: Parser<StoreParse<'_>>) -> Result<Vec<Store>, Errr> {
    todo!()
}
/// Port of `src/store.h:store_parser_new:109-109`.
pub fn store_parser_new<'a>() -> Option<&'a mut crate::data::parser::Parser> {
    todo!()
}
/// Port of `src/store.h:store_owner_parser_new:110-110`.
pub fn store_owner_parser_new(
    stores: Option<&mut crate::types::store::Store>,
) -> Option<&mut crate::data::parser::Parser> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
