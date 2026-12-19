#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{Parser, ParserError};
use crate::base::util::{Log, Quit};
use crate::player::types::MagicRealm;
use crate::types::misc::Errr;

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize player magic realms
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/init.c:parse_realm_name:2909-2918`.
pub fn parse_realm_name(
    p: &mut Parser<Vec<MagicRealm>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_realm_stat:2920-2931`.
pub fn parse_realm_stat(
    p: &mut Parser<Vec<MagicRealm>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_realm_verb:2933-2943`.
pub fn parse_realm_verb(
    p: &mut Parser<Vec<MagicRealm>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_realm_spell_noun:2945-2955`.
pub fn parse_realm_spell_noun(
    p: &mut Parser<Vec<MagicRealm>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:parse_realm_book_noun:2957-2967`.
pub fn parse_realm_book_noun(
    p: &mut Parser<Vec<MagicRealm>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:init_parse_realm:2969-2978`.
pub fn init_parse_realm() -> Option<Parser<Vec<MagicRealm>>> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:run_parse_realm:2980-2982`.
pub fn run_parse_realm(
    p: &mut Parser<Vec<MagicRealm>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:finish_parse_realm:2984-2988`.
pub fn finish_parse_realm(p: Parser<Vec<MagicRealm>>) -> Result<Vec<MagicRealm>, Errr> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_realm:2990-3004`.
pub fn cleanup_realm(data: &mut Vec<MagicRealm>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
