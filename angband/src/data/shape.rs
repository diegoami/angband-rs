#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::player::types::{PlayerBlow, PlayerShape};
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, Errr};

/// Player shapes and their owned blow and effect chains.
#[derive(Default)]
pub struct ShapeTable {
    pub records: Vec<PlayerShape>,
    pub shape_max: u16,
    pub blows: Vec<PlayerBlow>,
    pub effects: EffectStore,
}

/// The table being read, with the context for resolving effect subtypes.
pub struct ShapeParse<'a> {
    pub table: ShapeTable,
    pub lookup: Option<EffectLookupContext<'a>>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize player shapechange shapes
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_name:3019-3028`.
pub fn parse_shape_name(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_combat:3030-3039`.
pub fn parse_shape_combat(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_skill_disarm_phys:3041-3047`.
pub fn parse_shape_skill_disarm_phys(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_skill_disarm_magic:3049-3055`.
pub fn parse_shape_skill_disarm_magic(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_skill_save:3057-3063`.
pub fn parse_shape_skill_save(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_skill_stealth:3065-3071`.
pub fn parse_shape_skill_stealth(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_skill_search:3073-3079`.
pub fn parse_shape_skill_search(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_skill_melee:3081-3087`.
pub fn parse_shape_skill_melee(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_skill_throw:3089-3095`.
pub fn parse_shape_skill_throw(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_skill_dig:3097-3103`.
pub fn parse_shape_skill_dig(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_obj_flags:3105-3123`.
pub fn parse_shape_obj_flags(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_play_flags:3125-3143`.
pub fn parse_shape_play_flags(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_values:3145-3173`.
pub fn parse_shape_values(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_effect:3175-3193`.
pub fn parse_shape_effect(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_effect_yx:3195-3212`.
pub fn parse_shape_effect_yx(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_dice:3214-3245`.
pub fn parse_shape_dice(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_expr:3247-3293`.
pub fn parse_shape_expr(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_effect_msg:3295-3311`.
pub fn parse_shape_effect_msg(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_shape_blow:3313-3326`.
pub fn parse_shape_blow(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_shape:3328-3352`.
pub fn init_parse_shape(lookup: EffectLookupContext<'_>) -> Option<Parser<ShapeParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_shape:3354-3356`.
pub fn run_parse_shape(
    p: &mut Parser<ShapeParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_shape:3358-3362`.
pub fn finish_parse_shape(
    p: Parser<ShapeParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<ShapeTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_shape:3364-3383`.
pub fn cleanup_shape(data: &mut ShapeTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
