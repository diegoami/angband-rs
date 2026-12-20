#![allow(clippy::ptr_arg)]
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
use crate::mon::types::BlowEffect;
use crate::types::misc::{AngbandConstants, Errr};

/// Blow effects under construction and their shared color table.
pub struct BlowEffectParse<'a> {
    pub records: Vec<BlowEffect>,
    pub colors: &'a Colors,
}

// BEGIN GENERATED SIGNATURE STUBS

/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_eff_name:289-299`.
pub fn parse_eff_name(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_eff_power:301-306`.
pub fn parse_eff_power(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_eff_eval:308-313`.
pub fn parse_eff_eval(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_eff_desc:315-321`.
pub fn parse_eff_desc(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_eff_lore_color:323-340`.
pub fn parse_eff_lore_color(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_eff_lore_color_resist:342-359`.
pub fn parse_eff_lore_color_resist(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_eff_lore_color_immune:361-378`.
pub fn parse_eff_lore_color_immune(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_eff_effect_type:380-386`.
pub fn parse_eff_effect_type(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_eff_resist:388-401`.
pub fn parse_eff_resist(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:parse_eff_lash_type:403-411`.
pub fn parse_eff_lash_type(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:init_parse_eff:413-427`.
pub fn init_parse_eff(colors: &Colors) -> Option<Parser<BlowEffectParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:run_parse_eff:429-431`.
pub fn run_parse_eff(
    p: &mut Parser<BlowEffectParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:finish_parse_eff:433-462`.
pub fn finish_parse_eff(
    p: Parser<BlowEffectParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<BlowEffect>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-init.c:cleanup_eff:464-477`.
pub fn cleanup_eff(data: &mut Vec<BlowEffect>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
