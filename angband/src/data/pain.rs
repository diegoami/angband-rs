#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{parse_file_quit_not_found, FileParserContext};
use super::parser::{
    parser_destroy, parser_getstr, parser_getuint, parser_new, parser_priv, parser_reg,
    parser_setpriv, Parser, ParserError,
};
use crate::base::util::{Log, Quit};
use crate::mon::types::{MonsterPain, MonsterPainId};
use crate::types::misc::{AngbandConstants, Errr};

/// ------------------------------------------------------------------------
/// Initialize monster pain messages
/// ------------------------------------------------------------------------
/// Port of `src/mon-init.c:parse_pain_type:492-499`.
pub fn parse_pain_type(
    p: &mut Parser<Vec<MonsterPain>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let pain_idx = parser_getuint(p, log, c"index")? as i32;
    let records = parser_priv(p).expect("pain parser state");
    let next = records
        .last()
        .map(|record| MonsterPainId(record.pain_idx as u16));
    records.push(MonsterPain {
        pain_idx,
        next,
        ..MonsterPain::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/mon-init.c:parse_pain_message:501-514`.
pub fn parse_pain_message(
    p: &mut Parser<Vec<MonsterPain>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let records = parser_priv(p).expect("pain parser state");
    let Some(record) = records.last() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = record.messages.iter().position(Option::is_none) else {
        return Ok(ParserError::TooManyEntries);
    };
    let message = parser_getstr(p, log, c"message")?.to_owned();
    let record = parser_priv(p).unwrap().last_mut().unwrap();
    record.messages[index] = Some(message);
    Ok(ParserError::None)
}
/// Port of `src/mon-init.c:init_parse_pain:516-523`.
pub fn init_parse_pain() -> Option<Parser<Vec<MonsterPain>>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(Vec::new()));
    parser_reg(&mut p, c"type uint index", parse_pain_type);
    parser_reg(&mut p, c"message str message", parse_pain_message);
    Some(p)
}
/// Port of `src/mon-init.c:run_parse_pain:525-527`.
pub fn run_parse_pain(
    p: &mut Parser<Vec<MonsterPain>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"pain")
}
/// Port of `src/mon-init.c:finish_parse_pain:529-556`.
pub fn finish_parse_pain(
    p: Parser<Vec<MonsterPain>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<MonsterPain>, Errr> {
    let mut p = p;
    let records = std::mem::take(parser_priv(&mut p).expect("pain parser state"));
    let mut max = 0u16;
    for record in records.iter().rev() {
        if record.pain_idx > i32::from(max) {
            max = record.pain_idx as u16;
        }
    }
    let mut table = vec![MonsterPain::default(); usize::from(max) + 1];
    for record in records.into_iter().rev() {
        let index = usize::try_from(record.pain_idx).expect("valid pain table index");
        table[index] = record;
    }
    constants.mp_max = max.wrapping_add(1);
    parser_destroy(p);
    Ok(table)
}
/// Port of `src/mon-init.c:cleanup_pain:558-567`.
pub fn cleanup_pain(data: &mut Vec<MonsterPain>) {
    *data = Vec::new();
}
