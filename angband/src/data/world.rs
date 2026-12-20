#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::parser::{
    parser_destroy, parser_getint, parser_getsym, parser_new, parser_priv, parser_reg,
    parser_setpriv, Parser, ParserError,
};
use crate::base::form::{format, FormatBuffer};
use crate::base::util::{plog, Log, Quit};
use crate::types::misc::Errr;
use crate::types::state::VariadicArg;
use std::ffi::CString;

/// A world-map entry from `src/game-world.h:24-30`. The enclosing table
/// retains the order of the C's `next` links.
#[derive(Debug, PartialEq, Eq)]
pub struct WorldLevel {
    pub depth: i32,
    pub name: CString,
    pub up: Option<CString>,
    pub down: Option<CString>,
}

/// Load and validate the world table through the shared file driver.
pub fn load_world(context: &mut FileParserContext<'_>) -> Result<Vec<WorldLevel>, FileParseError> {
    run_parser_with_contextual_finish(
        c"world",
        init_parse_world,
        run_parse_world,
        context,
        finish_parse_world,
    )
}

/// Port of `src/init.c:parse_world_level:1095-1114`.
pub fn parse_world_level(
    p: &mut Parser<Vec<WorldLevel>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let depth = parser_getint(p, log, c"depth")?;
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let up = parser_getsym(p, log, c"up")?;
    let up = (up != c"None").then(|| up.to_owned());
    let down = parser_getsym(p, log, c"down")?;
    let down = (down != c"None").then(|| down.to_owned());
    parser_priv(p)
        .expect("world parser state")
        .push(WorldLevel {
            depth,
            name,
            up,
            down,
        });
    Ok(ParserError::None)
}

/// Port of `src/init.c:init_parse_world:1116-1122`.
pub fn init_parse_world() -> Option<Parser<Vec<WorldLevel>>> {
    let mut parser = parser_new();
    parser_setpriv(&mut parser, Some(Vec::new()));
    parser_reg(
        &mut parser,
        c"level int depth sym name sym up sym down",
        parse_world_level,
    );
    Some(parser)
}

/// Port of `src/init.c:run_parse_world:1124-1126`.
pub fn run_parse_world(
    p: &mut Parser<Vec<WorldLevel>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"world")
}

/// Port of `src/init.c:finish_parse_world:1128-1183`.
pub fn finish_parse_world(
    p: Parser<Vec<WorldLevel>>,
    context: &mut FileParserContext<'_>,
) -> Result<Vec<WorldLevel>, Errr> {
    let mut p = p;
    let levels = std::mem::take(parser_priv(&mut p).expect("world parser state"));
    let mut invalid = false;
    let mut errors = 0;
    let mut buffer = FormatBuffer::default();
    'levels: for level in &levels {
        for (reference, message) in [
            (&level.up, c"Invalid up level reference, %s, for level %s"),
            (
                &level.down,
                c"Invalid down level reference, %s, for level %s",
            ),
        ] {
            let Some(name) = reference else {
                continue;
            };
            if levels.iter().any(|candidate| candidate.name == *name) {
                continue;
            }
            let args = [
                VariadicArg::Text(name.clone()),
                VariadicArg::Text(level.name.clone()),
            ];
            plog(context.log, format(&mut buffer, Some(message), &args));
            invalid = true;
            if context.error_limit != 0 {
                errors += 1;
                if errors >= context.error_limit {
                    break 'levels;
                }
            }
        }
    }
    parser_destroy(p);
    if invalid {
        return Err(ParserError::InvalidValue as Errr);
    }
    Ok(levels)
}

/// Port of `src/init.c:cleanup_world:1185-1196`.
pub fn cleanup_world(data: &mut Vec<WorldLevel>) {
    *data = Vec::new();
}
