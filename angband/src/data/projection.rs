#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{parse_file_quit_not_found, FileParserContext};
use super::parser::{
    parser_destroy, parser_getrand, parser_getstr, parser_getsym, parser_getuint, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors};
use crate::base::form::{format, FormatBuffer};
use crate::base::util::{plog, Log, Quit};
use crate::game::message::message_lookup_by_name;
use crate::list::elements::ELEM_COUNT;
use crate::types::misc::{AngbandConstants, Errr};
use crate::types::projection::{Projection, ProjectionId};
use crate::types::state::VariadicArg;
use std::cmp::Ordering;
use std::ffi::{CStr, CString};

/// Parser state for `src/obj-init.c:init_parse_projection:397-416`.
/// The projection color directive reads the caller's color table.
pub struct ProjectionParse<'a> {
    pub records: Vec<Projection>,
    pub colors: &'a Colors,
}

// Element codes from src/obj-init.c:81-86.
const ELEMENT_NAMES: [&str; ELEM_COUNT] = {
    let mut names = [""; ELEM_COUNT];
    let mut index = 0;
    macro_rules! add_name {
        ($name:ident) => {
            names[index] = stringify!($name);
            index += 1;
        };
    }
    crate::list_elements_entries!(add_name);
    assert!(index == ELEM_COUNT);
    names
};

fn current_projection<'p>(p: &'p mut Parser<ProjectionParse<'_>>) -> Option<&'p mut Projection> {
    parser_priv(p)?.records.last_mut()
}

fn parse_projection_text(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
    field: &CStr,
    output: fn(&mut Projection) -> &mut Option<CString>,
) -> Result<ParserError, Quit> {
    let text = parser_getstr(p, log, field)?.to_owned();
    let Some(projection) = current_projection(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    *output(projection) = Some(text);
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_projection_code:214-227`.
pub fn parse_projection_code(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let records = &mut parser_priv(p).expect("projection parser state").records;
    let next = records
        .last()
        .map(|projection| ProjectionId(projection.index as u32));
    let index = records.last().map_or(0, |projection| projection.index + 1);
    records.push(Projection {
        index,
        next,
        ..Projection::default()
    });
    if ELEMENT_NAMES
        .get(index as usize)
        .is_some_and(|expected| code.to_bytes() != expected.as_bytes())
    {
        return Ok(ParserError::ElementNameMismatch);
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_projection_name:229-239`.
pub fn parse_projection_name(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_projection_text(p, log, c"name", |projection| &mut projection.name)
}

/// Port of `src/obj-init.c:parse_projection_type:241-251`.
pub fn parse_projection_type(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_projection_text(p, log, c"type", |projection| &mut projection.r#type)
}

/// Port of `src/obj-init.c:parse_projection_desc:253-263`.
pub fn parse_projection_desc(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_projection_text(p, log, c"desc", |projection| &mut projection.desc)
}

/// Port of `src/obj-init.c:parse_projection_player_desc:265-275`.
pub fn parse_projection_player_desc(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_projection_text(p, log, c"desc", |projection| &mut projection.player_desc)
}

/// Port of `src/obj-init.c:parse_projection_blind_desc:277-287`.
pub fn parse_projection_blind_desc(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_projection_text(p, log, c"desc", |projection| &mut projection.blind_desc)
}

/// Port of `src/obj-init.c:parse_projection_lash_desc:289-299`.
pub fn parse_projection_lash_desc(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_projection_text(p, log, c"desc", |projection| &mut projection.lash_desc)
}

/// Port of `src/obj-init.c:parse_projection_numerator:301-309`.
pub fn parse_projection_numerator(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_projection(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let numerator = parser_getuint(p, log, c"num")? as i32;
    current_projection(p)
        .expect("projection parser header")
        .numerator = numerator;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_projection_denominator:311-319`.
pub fn parse_projection_denominator(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_projection(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let denominator = parser_getrand(p, log, c"denom")?;
    current_projection(p)
        .expect("projection parser header")
        .denominator = denominator;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_projection_divisor:321-329`.
pub fn parse_projection_divisor(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_projection(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let divisor = parser_getuint(p, log, c"div")? as i32;
    current_projection(p)
        .expect("projection parser header")
        .divisor = divisor;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_projection_damage_cap:331-339`.
pub fn parse_projection_damage_cap(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_projection(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let damage_cap = parser_getuint(p, log, c"cap")? as i32;
    current_projection(p)
        .expect("projection parser header")
        .damage_cap = damage_cap;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_projection_message_type:341-357`.
pub fn parse_projection_message_type(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_projection(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let message = message_lookup_by_name(parser_getsym(p, log, c"type")?);
    if message < 0 {
        return Ok(ParserError::InvalidMessage);
    }
    current_projection(p)
        .expect("projection parser header")
        .msgt = message;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_projection_obvious:359-368`.
pub fn parse_projection_obvious(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let obvious = parser_getuint(p, log, c"answer")? == 1;
    let Some(projection) = current_projection(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    projection.obvious = obvious;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_projection_wake:370-379`.
pub fn parse_projection_wake(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let wake = parser_getuint(p, log, c"answer")? == 1;
    let Some(projection) = current_projection(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    projection.wake = wake;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_projection_color:381-395`.
pub fn parse_projection_color(
    p: &mut Parser<ProjectionParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_projection(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let colors = parser_priv(p).expect("projection parser state").colors;
    let color = parser_getsym(p, log, c"color")?;
    let attr = if color.to_bytes().len() > 1 {
        color_text_to_attr(colors, color)
    } else {
        color_char_to_attr(colors, color.to_bytes_with_nul()[0] as i8)
    };
    current_projection(p)
        .expect("projection parser header")
        .color = attr;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:init_parse_projection:397-416`.
pub fn init_parse_projection(colors: &Colors) -> Option<Parser<ProjectionParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(ProjectionParse {
            records: Vec::new(),
            colors,
        }),
    );
    parser_reg(&mut p, c"code str code", parse_projection_code);
    parser_reg(&mut p, c"name str name", parse_projection_name);
    parser_reg(&mut p, c"type str type", parse_projection_type);
    parser_reg(&mut p, c"desc str desc", parse_projection_desc);
    parser_reg(
        &mut p,
        c"player-desc str desc",
        parse_projection_player_desc,
    );
    parser_reg(&mut p, c"blind-desc str desc", parse_projection_blind_desc);
    parser_reg(&mut p, c"lash-desc str desc", parse_projection_lash_desc);
    parser_reg(&mut p, c"numerator uint num", parse_projection_numerator);
    parser_reg(
        &mut p,
        c"denominator rand denom",
        parse_projection_denominator,
    );
    parser_reg(&mut p, c"divisor uint div", parse_projection_divisor);
    parser_reg(&mut p, c"damage-cap uint cap", parse_projection_damage_cap);
    parser_reg(&mut p, c"msgt sym type", parse_projection_message_type);
    parser_reg(&mut p, c"obvious uint answer", parse_projection_obvious);
    parser_reg(&mut p, c"wake uint answer", parse_projection_wake);
    parser_reg(&mut p, c"color sym color", parse_projection_color);
    Some(p)
}

/// Port of `src/obj-init.c:run_parse_projection:418-420`.
pub fn run_parse_projection(
    p: &mut Parser<ProjectionParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"projection")
}

/// Port of `src/obj-init.c:finish_parse_projection:422-462`.
pub fn finish_parse_projection(
    p: Parser<ProjectionParse<'_>>,
    constants: &mut AngbandConstants,
    log: &mut dyn Log,
) -> Result<Vec<Projection>, Errr> {
    let mut p = p;
    let records = std::mem::take(
        &mut parser_priv(&mut p)
            .expect("projection parser state")
            .records,
    );
    constants.projection_max = records.len() as u16;
    let elements = records
        .iter()
        .filter(|projection| projection.r#type.as_deref() == Some(c"element"))
        .count();
    parser_destroy(p);
    let (message, error) = match elements.cmp(&ELEM_COUNT) {
        Ordering::Less => (
            c"Too few elements in projection.txt!  Expected %d and got %d.",
            ParserError::TooFewEntries,
        ),
        Ordering::Greater => (
            c"Too many elements in projection.txt!  Expected %d and got %d.",
            ParserError::TooManyEntries,
        ),
        Ordering::Equal => return Ok(records),
    };
    let args = [
        VariadicArg::Signed((ELEM_COUNT + 1) as i64),
        VariadicArg::Signed((elements + 1) as i64),
    ];
    let mut buffer = FormatBuffer::default();
    plog(log, format(&mut buffer, Some(message), &args));
    Err(error as Errr)
}

/// Port of `src/obj-init.c:cleanup_projection:464-476`.
pub fn cleanup_projection(table: &mut Vec<Projection>) {
    *table = Vec::new();
}
