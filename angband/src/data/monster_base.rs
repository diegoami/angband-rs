#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::brand::RACE_FLAGS;
use super::datafile::{grab_flag, parse_file_quit_not_found, FileParserContext};
use super::parser::{
    parser_destroy, parser_getchar, parser_getstr, parser_getuint, parser_hasval, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::form::{format, FormatBuffer};
use crate::base::util::{plog, string_append, Log, Quit};
use crate::mon::types::{MonsterBase, MonsterPainId};
use crate::types::misc::{AngbandConstants, Errr, MonsterBaseId, RF_SIZE};
use crate::types::state::VariadicArg;
use std::ffi::CString;

/// Base records under construction and the initialized pain table bound.
#[derive(Default)]
pub struct MonsterBaseParse {
    pub records: Vec<MonsterBase>,
    pain_max: u16,
}

fn state(p: &mut Parser<MonsterBaseParse>) -> &mut MonsterBaseParse {
    parser_priv(p).expect("monster base parser state")
}

/// ------------------------------------------------------------------------
/// Initialize monster bases
/// ------------------------------------------------------------------------
/// Port of `src/mon-init.c:parse_mon_base_name:1000-1007`.
pub fn parse_mon_base_name(
    p: &mut Parser<MonsterBaseParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|id| MonsterBaseId(id as u32));
    records.push(MonsterBase {
        name: Some(name),
        next,
        ..MonsterBase::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/mon-init.c:parse_mon_base_glyph:1009-1017`.
pub fn parse_mon_base_glyph(
    p: &mut Parser<MonsterBaseParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let glyph = parser_getchar(p, log, c"glyph")?;
    state(p).records.last_mut().unwrap().d_char = glyph;
    Ok(ParserError::None)
}
/// Port of `src/mon-init.c:parse_mon_base_pain:1019-1033`.
pub fn parse_mon_base_pain(
    p: &mut Parser<MonsterBaseParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let index = parser_getuint(p, log, c"pain")? as i32;
    let data = state(p);
    if index >= i32::from(data.pain_max) {
        return Ok(ParserError::OutOfBounds);
    }
    let index = u16::try_from(index).expect("valid pain table index");
    data.records.last_mut().unwrap().pain = Some(MonsterPainId(index));
    Ok(ParserError::None)
}
/// Port of `src/mon-init.c:parse_mon_base_flags:1035-1057`.
pub fn parse_mon_base_flags(
    p: &mut Parser<MonsterBaseParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let flags = parser_getstr(p, log, c"flags")?.to_owned();
    let record = state(p).records.last_mut().unwrap();
    for flag in flags
        .to_bytes()
        .split(|&byte| matches!(byte, b' ' | b'|'))
        .filter(|token| !token.is_empty())
    {
        let flag = CString::new(flag).expect("token from a C string");
        if grab_flag(&mut record.flags, RF_SIZE, &RACE_FLAGS, &flag) != ParserError::None {
            let mut buffer = FormatBuffer::default();
            plog(
                log,
                format(
                    &mut buffer,
                    Some(c"bad monster base flag: %s"),
                    &[VariadicArg::Text(flag)],
                ),
            );
            return Ok(ParserError::InvalidFlag);
        }
    }
    Ok(ParserError::None)
}
/// Port of `src/mon-init.c:parse_mon_base_desc:1059-1066`.
pub fn parse_mon_base_desc(
    p: &mut Parser<MonsterBaseParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"desc")?.to_owned();
    let record = state(p).records.last_mut().unwrap();
    record.text = string_append(record.text.take(), Some(&text));
    Ok(ParserError::None)
}
/// Port of `src/mon-init.c:init_parse_mon_base:1069-1079`.
pub fn init_parse_mon_base(constants: &AngbandConstants) -> Option<Parser<MonsterBaseParse>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(MonsterBaseParse {
            records: Vec::new(),
            pain_max: constants.mp_max,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_mon_base_name);
    parser_reg(&mut p, c"glyph char glyph", parse_mon_base_glyph);
    parser_reg(&mut p, c"pain uint pain", parse_mon_base_pain);
    parser_reg(&mut p, c"flags ?str flags", parse_mon_base_flags);
    parser_reg(&mut p, c"desc str desc", parse_mon_base_desc);
    Some(p)
}
/// Port of `src/mon-init.c:run_parse_mon_base:1081-1083`.
pub fn run_parse_mon_base(
    p: &mut Parser<MonsterBaseParse>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"monster_base")
}
/// Port of `src/mon-init.c:finish_parse_mon_base:1085-1089`.
pub fn finish_parse_mon_base(p: Parser<MonsterBaseParse>) -> Result<Vec<MonsterBase>, Errr> {
    let mut p = p;
    let mut records = std::mem::take(&mut state(&mut p).records);
    records.reverse();
    let len = records.len();
    for (index, record) in records.iter_mut().enumerate() {
        record.next = (index + 1 < len).then_some(MonsterBaseId((index + 1) as u32));
    }
    parser_destroy(p);
    Ok(records)
}
/// Port of `src/mon-init.c:cleanup_mon_base:1091-1103`.
pub fn cleanup_mon_base(data: &mut Vec<MonsterBase>) {
    *data = Vec::new();
}
