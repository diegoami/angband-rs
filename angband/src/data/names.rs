#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{parse_file_quit_not_found, FileParser, FileParserContext};
use super::parser::{
    parser_destroy, parser_getstr, parser_getuint, parser_new, parser_priv, parser_reg,
    parser_setpriv, Parser, ParserError,
};
use super::randname::{NameSections, RANDNAME_NUM_TYPES};
use crate::base::util::{Log, Quit};
use crate::types::misc::Errr;

/// Private parser data from `src/init.c:1460-1464`.
#[derive(Default)]
pub struct NamesParse {
    section: u32,
    names: NameSections,
}

/// The `names_parser` descriptor in `src/init.c:1538-1544`.
pub const NAMES_PARSER: FileParser<NamesParse, NameSections> = FileParser {
    name: c"names",
    init: init_parse_names,
    run: run_parse_names,
    finish: finish_parse_names,
    cleanup: cleanup_names,
};

/// Port of `src/init.c:parse_names_section:1466-1475`.
pub fn parse_names_section(
    p: &mut Parser<NamesParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let section = parser_getuint(p, log, c"section")?;
    if section >= RANDNAME_NUM_TYPES as u32 {
        return Ok(ParserError::OutOfBounds);
    }
    parser_priv(p).expect("names parser state").section = section;
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_names_word:1477-1487`.
pub fn parse_names_word(
    p: &mut Parser<NamesParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let state = parser_priv(p).expect("names parser state");
    state.names[state.section as usize].push(name);
    Ok(ParserError::None)
}

/// Port of `src/init.c:init_parse_names:1489-1497`.
pub fn init_parse_names() -> Option<Parser<NamesParse>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(NamesParse::default()));
    parser_reg(&mut p, c"section uint section", parse_names_section);
    parser_reg(&mut p, c"word str name", parse_names_word);
    Some(p)
}

/// Port of `src/init.c:run_parse_names:1499-1501`.
pub fn run_parse_names(
    p: &mut Parser<NamesParse>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"names")
}

/// Port of `src/init.c:finish_parse_names:1503-1524`.
pub fn finish_parse_names(p: Parser<NamesParse>) -> Result<NameSections, Errr> {
    let mut parser = p;
    let state = parser_priv(&mut parser).expect("names parser state");
    let mut sections = std::mem::take(&mut state.names);
    for names in &mut sections {
        // The C prepends each parsed word and walks the resulting list in order.
        names.reverse();
    }
    parser_destroy(parser);
    Ok(sections)
}

/// Port of `src/init.c:cleanup_names:1526-1536`.
pub fn cleanup_names(sections: &mut NameSections) {
    *sections = NameSections::default();
}
