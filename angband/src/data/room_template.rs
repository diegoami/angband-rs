#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{grab_flag, parse_file_quit_not_found, FileParserContext};
use super::dungeon_profile::room_builder_spec;
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_getuint, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::util::{string_append, Log, Quit};
use crate::list::room_flags::ROOMF_COUNT;
use crate::obj::tval::tval_find_idx;
use crate::types::misc::{Bitflag, Errr, RoomTemplate, ROOMF_SIZE};
use std::ffi::{CStr, CString};

/// The owned template chain in `src/generate.c:451-466`.
pub type RoomTemplates = Option<Box<RoomTemplate>>;

// src/generate.c:82-89.
const ROOM_FLAG_NAMES: [Option<&CStr>; ROOMF_COUNT + 2] = {
    let mut names = [None; ROOMF_COUNT + 2];
    names[0] = Some(c"NONE");
    let mut index = 1;
    macro_rules! add_flag {
        ($name:ident, $help:literal) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("a room flag name contains a NUL"),
                };
            index += 1;
        };
    }
    crate::list_room_flags_entries!(add_flag);
    assert!(index == ROOMF_COUNT + 1);
    names
};

// src/generate.c:parse_room_flags:407-421 and parse_vault_flags:566-580.
pub(super) fn parse_template_flags(flags: &mut [Bitflag; ROOMF_SIZE], text: &CStr) -> ParserError {
    for token in text
        .to_bytes()
        .split(|byte| matches!(byte, b' ' | b'|'))
        .filter(|token| !token.is_empty())
    {
        let token = CString::new(token).expect("token from a C string");
        let result = grab_flag(flags, ROOMF_SIZE, &ROOM_FLAG_NAMES, &token);
        if result != ParserError::None {
            return result;
        }
    }
    ParserError::None
}

fn current(p: &mut Parser<RoomTemplates>) -> Option<&mut RoomTemplate> {
    parser_priv(p)?.as_deref_mut()
}

/// Parsing functions for room_template.txt
/// Port of `src/generate.c:parse_room_name:319-327`.
pub fn parse_room_name(
    p: &mut Parser<RoomTemplates>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = parser_priv(p).expect("room template parser state");
    *records = Some(Box::new(RoomTemplate {
        name: Some(name),
        next: records.take(),
        ..RoomTemplate::default()
    }));
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_room_type:329-336`.
pub fn parse_room_type(
    p: &mut Parser<RoomTemplates>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getuint(p, log, c"type")? as u8;
    current(p).unwrap().typ = value;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_room_rating:338-345`.
pub fn parse_room_rating(
    p: &mut Parser<RoomTemplates>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getint(p, log, c"rating")? as u8;
    current(p).unwrap().rat = value;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_room_height:347-364`.
pub fn parse_room_height(
    p: &mut Parser<RoomTemplates>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getuint(p, log, c"height")? as u8;
    let record = current(p).unwrap();
    record.hgt = value;
    let Some(spec) = room_builder_spec(c"room template") else {
        return Ok(ParserError::NoRoomFound);
    };
    if value > spec.1 {
        return Ok(ParserError::VaultTooBig);
    }
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_room_width:366-383`.
pub fn parse_room_width(
    p: &mut Parser<RoomTemplates>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getuint(p, log, c"width")? as u8;
    let record = current(p).unwrap();
    record.wid = value;
    let Some(spec) = room_builder_spec(c"room template") else {
        return Ok(ParserError::NoRoomFound);
    };
    if value > spec.2 {
        return Ok(ParserError::VaultTooBig);
    }
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_room_doors:385-392`.
pub fn parse_room_doors(
    p: &mut Parser<RoomTemplates>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getuint(p, log, c"doors")? as u8;
    current(p).unwrap().dor = value;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_room_tval:394-405`.
pub fn parse_room_tval(
    p: &mut Parser<RoomTemplates>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    if tval < 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    current(p).unwrap().tval = tval as u8;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_room_flags:407-421`.
pub fn parse_room_flags(
    p: &mut Parser<RoomTemplates>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let flags = parser_getstr(p, log, c"flags")?.to_owned();
    Ok(parse_template_flags(&mut current(p).unwrap().flags, &flags))
}
/// Port of `src/generate.c:parse_room_d:423-430`.
pub fn parse_room_d(p: &mut Parser<RoomTemplates>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let record = current(p).unwrap();
    record.text = string_append(record.text.take(), Some(&text));
    Ok(ParserError::None)
}
/// Port of `src/generate.c:init_parse_room:432-445`.
pub fn init_parse_room() -> Option<Parser<RoomTemplates>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(None));
    parser_reg(&mut p, c"name str name", parse_room_name);
    parser_reg(&mut p, c"type uint type", parse_room_type);
    parser_reg(&mut p, c"rating int rating", parse_room_rating);
    parser_reg(&mut p, c"rows uint height", parse_room_height);
    parser_reg(&mut p, c"columns uint width", parse_room_width);
    parser_reg(&mut p, c"doors uint doors", parse_room_doors);
    parser_reg(&mut p, c"tval sym tval", parse_room_tval);
    parser_reg(&mut p, c"flags str flags", parse_room_flags);
    parser_reg(&mut p, c"D str text", parse_room_d);
    Some(p)
}
/// Port of `src/generate.c:run_parse_room:447-449`.
pub fn run_parse_room(
    p: &mut Parser<RoomTemplates>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"room_template")
}
/// Port of `src/generate.c:finish_parse_room:451-455`.
pub fn finish_parse_room(p: Parser<RoomTemplates>) -> Result<RoomTemplates, Errr> {
    let mut p = p;
    let records = std::mem::take(parser_priv(&mut p).expect("room template parser state"));
    parser_destroy(p);
    Ok(records)
}
/// Port of `src/generate.c:cleanup_room:457-466`.
pub fn cleanup_room(data: &mut RoomTemplates) {
    while let Some(mut record) = data.take() {
        *data = record.next.take();
    }
}
