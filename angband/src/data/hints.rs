#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{parse_file_quit_not_found, FileParserContext};
use super::parser::{
    parser_destroy, parser_getstr, parser_new, parser_priv, parser_reg, parser_setpriv, Parser,
    ParserError,
};
use crate::base::util::{Log, Quit};
use crate::types::misc::Errr;
use crate::types::misc::Hint;

/// The owned hint chain from `src/init.c:4365-4390`.
pub type HintList = Option<Box<Hint>>;

/// ------------------------------------------------------------------------
/// Initialize hints
/// ------------------------------------------------------------------------
/// Port of `src/init.c:parse_hint:4365-4374`.
pub fn parse_hint(p: &mut Parser<HintList>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    let hint = parser_getstr(p, log, c"text")?.to_owned();
    let records = parser_priv(p).expect("hint parser state");
    *records = Some(Box::new(Hint {
        hint: Some(hint),
        next: records.take(),
    }));
    Ok(ParserError::None)
}
/// Port of `src/init.c:init_parse_hints:4376-4380`.
pub fn init_parse_hints() -> Option<Parser<HintList>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(None));
    parser_reg(&mut p, c"H str text", parse_hint);
    Some(p)
}
/// Port of `src/init.c:run_parse_hints:4382-4384`.
pub fn run_parse_hints(
    p: &mut Parser<HintList>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"hints")
}
/// Port of `src/init.c:finish_parse_hints:4386-4390`.
pub fn finish_parse_hints(p: Parser<HintList>) -> Result<HintList, Errr> {
    let mut p = p;
    let hints = parser_priv(&mut p).expect("hint parser state").take();
    parser_destroy(p);
    Ok(hints)
}
/// Port of `src/init.c:cleanup_hints:4392-4403`.
pub fn cleanup_hints(data: &mut HintList) {
    while let Some(mut hint) = data.take() {
        *data = hint.next.take();
    }
}
