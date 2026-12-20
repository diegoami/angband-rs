#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::player::types::{PlayerAbility, PlayerAbilityId};
use crate::types::misc::Errr;
use crate::types::projection::Projection;
use std::ffi::CString;

/// A `bindui` directive as read by `src/init.c:1298-1339`.
pub struct PlayerPropertyBinding {
    pub name: CString,
    pub value: i32,
    pub is_special: bool,
    pub is_aux: bool,
}

/// A prototype before the finalization hook expands element properties.
pub struct PlayerPropertyPrototype {
    pub ability: PlayerAbility,
    pub bindings: Vec<PlayerPropertyBinding>,
}

/// The owned abilities and their UI binding requests in application order.
#[derive(Default)]
pub struct PlayerPropertyTable {
    pub records: Vec<PlayerAbility>,
    pub bindings: Vec<(PlayerAbilityId, PlayerPropertyBinding)>,
}

/// The prototypes and the loaded projections used to name element abilities.
pub struct PlayerPropertyParse<'a> {
    pub prototypes: Vec<PlayerPropertyPrototype>,
    pub projections: &'a [Projection],
}

// BEGIN GENERATED SIGNATURE STUBS

/// Rust ownership signature.
/// Port of `src/init.c:parse_player_prop_type:1230-1243`.
pub fn parse_player_prop_type(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_player_prop_code:1245-1266`.
pub fn parse_player_prop_code(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_player_prop_desc:1268-1275`.
pub fn parse_player_prop_desc(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_player_prop_name:1277-1287`.
pub fn parse_player_prop_name(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_player_prop_value:1289-1296`.
pub fn parse_player_prop_value(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_player_prop_bindui:1298-1339`.
pub fn parse_player_prop_bindui(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_player_prop:1341-1351`.
pub fn init_parse_player_prop(
    projections: &[Projection],
) -> Option<Parser<PlayerPropertyParse<'_>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_player_prop:1353-1355`.
pub fn run_parse_player_prop(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_player_prop:1357-1427`.
pub fn finish_parse_player_prop(
    p: Parser<PlayerPropertyParse<'_>>,
) -> Result<PlayerPropertyTable, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_player_prop:1429-1440`.
pub fn cleanup_player_prop(data: &mut PlayerPropertyTable) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
