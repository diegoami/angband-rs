#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::obj::types::ObjProperty;
use crate::types::misc::{AngbandConstants, Errr};
use std::ffi::CString;

/// A `bindui` request for the property type and index at the directive.
pub struct ObjectPropertyBinding {
    pub name: CString,
    pub property_type: i32,
    pub property_index: i32,
    pub value: Option<i32>,
    pub is_aux: bool,
}

/// Loaded object properties and their pending UI bindings in file order.
#[derive(Default)]
pub struct ObjectPropertyTable {
    pub records: Vec<ObjProperty>,
    pub bindings: Vec<ObjectPropertyBinding>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize object properties
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_name:3189-3204`.
pub fn parse_object_property_name(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_type:3206-3231`.
pub fn parse_object_property_type(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_subtype:3233-3262`.
pub fn parse_object_property_subtype(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_id_type:3264-3281`.
pub fn parse_object_property_id_type(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_code:3283-3315`.
pub fn parse_object_property_code(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_power:3317-3325`.
pub fn parse_object_property_power(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_mult:3327-3335`.
pub fn parse_object_property_mult(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_type_mult:3337-3351`.
pub fn parse_object_property_type_mult(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_adjective:3353-3363`.
pub fn parse_object_property_adjective(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_neg_adj:3365-3375`.
pub fn parse_object_property_neg_adj(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_msg:3377-3387`.
pub fn parse_object_property_msg(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_desc:3389-3399`.
pub fn parse_object_property_desc(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_property_bindui:3401-3417`.
pub fn parse_object_property_bindui(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:init_parse_object_property:3419-3436`.
pub fn init_parse_object_property() -> Option<Parser<ObjectPropertyTable>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:run_parse_object_property:3438-3440`.
pub fn run_parse_object_property(
    p: &mut Parser<ObjectPropertyTable>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:finish_parse_object_property:3442-3469`.
pub fn finish_parse_object_property(
    p: Parser<ObjectPropertyTable>,
    constants: &mut AngbandConstants,
) -> Result<ObjectPropertyTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:cleanup_object_property:3471-3484`.
pub fn cleanup_object_property(data: &mut ObjectPropertyTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
