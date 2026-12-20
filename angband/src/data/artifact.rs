#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::curse::CurseTable;
use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::color::Colors;
use crate::base::util::{Log, Quit};
use crate::game::event::EventBus;
use crate::game::message::Messages;
use crate::obj::types::{
    Activation, Artifact, ArtifactUpkeep, Brand, ObjectBase, ObjectKind, Slay,
};
use crate::types::misc::{AngbandConstants, Errr, ObjectKindId};

/// Tables and diagnostics used by the artifact directives and finish hook.
pub struct ArtifactLookups<'a> {
    pub constants: &'a mut AngbandConstants,
    pub object_bases: &'a mut [ObjectBase],
    pub object_kinds: &'a mut Vec<ObjectKind>,
    pub activations: &'a [Activation],
    pub brands: &'a [Brand],
    pub slays: &'a [Slay],
    pub curses: &'a mut CurseTable,
    pub colors: &'a Colors,
    pub messages: &'a mut Messages,
    pub event_bus: &'a mut EventBus,
}

/// Loaded artifacts and the object kinds resolved after the final directive.
#[derive(Default)]
pub struct ArtifactTable {
    pub records: Vec<Artifact>,
    pub upkeep: Vec<ArtifactUpkeep>,
    pub unknown_item_kind: Option<ObjectKindId>,
    pub unknown_gold_kind: Option<ObjectKindId>,
    pub pile_kind: Option<ObjectKindId>,
    pub curse_object_kind: Option<ObjectKindId>,
}

/// Artifact data under construction, including mutable object-kind lookups.
pub struct ArtifactParse<'a> {
    pub table: ArtifactTable,
    pub lookups: ArtifactLookups<'a>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize artifacts
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_name:2701-2717`.
pub fn parse_artifact_name(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_base_object:2719-2742`.
pub fn parse_artifact_base_object(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_graphics:2744-2765`.
pub fn parse_artifact_graphics(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_level:2767-2775`.
pub fn parse_artifact_level(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_weight:2777-2792`.
pub fn parse_artifact_weight(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_cost:2794-2809`.
pub fn parse_artifact_cost(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_alloc:2811-2829`.
pub fn parse_artifact_alloc(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_attack:2831-2843`.
pub fn parse_artifact_attack(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_armor:2845-2854`.
pub fn parse_artifact_armor(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_flags:2856-2883`.
pub fn parse_artifact_flags(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_act:2885-2901`.
pub fn parse_artifact_act(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_time:2903-2918`.
pub fn parse_artifact_time(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_msg:2920-2928`.
pub fn parse_artifact_msg(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_values:2930-2960`.
pub fn parse_artifact_values(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_desc:2962-2970`.
pub fn parse_artifact_desc(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_slay:2972-2991`.
pub fn parse_artifact_slay(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_brand:2993-3012`.
pub fn parse_artifact_brand(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:parse_artifact_curse:3014-3037`.
pub fn parse_artifact_curse(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:init_parse_artifact:3039-3061`.
pub fn init_parse_artifact(lookups: ArtifactLookups<'_>) -> Option<Parser<ArtifactParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:run_parse_artifact:3063-3065`.
pub fn run_parse_artifact(
    p: &mut Parser<ArtifactParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:finish_parse_artifact:3067-3107`.
pub fn finish_parse_artifact(p: Parser<ArtifactParse<'_>>) -> Result<ArtifactTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/obj-init.c:cleanup_artifact:3109-3123`.
pub fn cleanup_artifact(data: &mut ArtifactTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
