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
use crate::obj::types::{ObjectBase, TV_MAX};
use crate::types::misc::Errr;

/// Defaults, object bases under construction and the shared color table.
pub struct ObjectBaseParse<'a> {
    pub defaults: ObjectBase,
    pub records: Vec<ObjectBase>,
    pub colors: &'a Colors,
}

/// Final object-base slots indexed by tval.
pub type ObjectBaseTable = [ObjectBase; TV_MAX];

// BEGIN GENERATED SIGNATURE STUBS

/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_base_defaults:496-512`.
pub fn parse_object_base_defaults(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_base_name:514-533`.
pub fn parse_object_base_name(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_base_graphics:535-552`.
pub fn parse_object_base_graphics(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_base_break:554-565`.
pub fn parse_object_base_break(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_base_max_stack:567-579`.
pub fn parse_object_base_max_stack(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_object_base_flags:581-611`.
pub fn parse_object_base_flags(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:init_parse_object_base:613-626`.
pub fn init_parse_object_base(colors: &Colors) -> Option<Parser<ObjectBaseParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:run_parse_object_base:628-630`.
pub fn run_parse_object_base(
    p: &mut Parser<ObjectBaseParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:finish_parse_object_base:632-654`.
pub fn finish_parse_object_base(p: Parser<ObjectBaseParse<'_>>) -> Result<ObjectBaseTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:cleanup_object_base:656-663`.
pub fn cleanup_object_base(data: &mut ObjectBaseTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
