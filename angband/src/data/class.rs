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
use crate::obj::types::{ObjectBase, ObjectKind};
use crate::player::types::{MagicRealm, PlayerClass, StartItem};
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, Errr};

/// The loaded classes and their owned equipment lists and spell effects.
#[derive(Default)]
pub struct ClassTable {
    pub records: Vec<PlayerClass>,
    pub start_items: Vec<StartItem>,
    pub effects: EffectStore,
}

/// The loaded tables and constants used to resolve and register books.
pub struct ClassLookups<'a> {
    pub constants: &'a mut AngbandConstants,
    pub object_bases: &'a mut [ObjectBase],
    pub object_kinds: &'a mut Vec<ObjectKind>,
    pub realms: &'a [MagicRealm],
    pub colors: &'a Colors,
}

/// The class records under construction, including the directive limits.
pub struct ClassParse<'a> {
    pub table: ClassTable,
    pub lookups: ClassLookups<'a>,
    pub effect_lookup: Option<EffectLookupContext<'a>>,
    pub class_max_books: i32,
    pub book_max_spells: i32,
}

// BEGIN GENERATED SIGNATURE STUBS

/// Rust ownership signature.
/// Port of `src/init.c:parse_class_name:3406-3413`.
pub fn parse_class_name(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_stats:3415-3427`.
pub fn parse_class_stats(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_skill_disarm_phys:3429-3436`.
pub fn parse_class_skill_disarm_phys(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_skill_disarm_magic:3438-3445`.
pub fn parse_class_skill_disarm_magic(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_skill_device:3447-3454`.
pub fn parse_class_skill_device(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_skill_save:3456-3463`.
pub fn parse_class_skill_save(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_skill_stealth:3465-3472`.
pub fn parse_class_skill_stealth(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_skill_search:3474-3481`.
pub fn parse_class_skill_search(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_skill_melee:3483-3490`.
pub fn parse_class_skill_melee(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_skill_shoot:3492-3499`.
pub fn parse_class_skill_shoot(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_skill_throw:3501-3508`.
pub fn parse_class_skill_throw(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_skill_dig:3510-3517`.
pub fn parse_class_skill_dig(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_hitdie:3519-3526`.
pub fn parse_class_hitdie(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_exp:3528-3535`.
pub fn parse_class_exp(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_max_attacks:3537-3544`.
pub fn parse_class_max_attacks(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_min_weight:3546-3553`.
pub fn parse_class_min_weight(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_str_mult:3555-3562`.
pub fn parse_class_str_mult(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_title:3564-3579`.
pub fn parse_class_title(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_equip:3596-3669`.
pub fn parse_class_equip(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_obj_flags:3671-3690`.
pub fn parse_class_obj_flags(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_play_flags:3692-3711`.
pub fn parse_class_play_flags(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_magic:3713-3730`.
pub fn parse_class_magic(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_book:3732-3772`.
pub fn parse_class_book(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_book_graphics:3774-3803`.
pub fn parse_class_book_graphics(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_book_properties:3805-3838`.
pub fn parse_class_book_properties(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_spell:3840-3898`.
pub fn parse_class_spell(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_effect:3900-3935`.
pub fn parse_class_effect(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_effect_yx:3937-3971`.
pub fn parse_class_effect_yx(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_dice:3973-4021`.
pub fn parse_class_dice(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_expr:4023-4087`.
pub fn parse_class_expr(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_effect_msg:4089-4122`.
pub fn parse_class_effect_msg(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_class_desc:4124-4149`.
pub fn parse_class_desc(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_class:4151-4195`.
pub fn init_parse_class<'a>(
    lookups: ClassLookups<'a>,
    effect_lookup: EffectLookupContext<'a>,
) -> Option<Parser<ClassParse<'a>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_class:4197-4199`.
pub fn run_parse_class(
    p: &mut Parser<ClassParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_class:4201-4212`.
pub fn finish_parse_class(p: Parser<ClassParse<'_>>) -> Result<ClassTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_class:4214-4250`.
pub fn cleanup_class(data: &mut ClassTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
