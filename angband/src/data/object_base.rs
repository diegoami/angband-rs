#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::curse::grab_element_flag;
use super::datafile::{
    grab_flag, parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError,
    FileParserContext,
};
use super::p_race::{split_flag_values, OBJECT_FLAG_NAMES};
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_hasval, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors};
use crate::base::util::{Log, Quit};
use crate::list::kind_flags::KF_COUNT;
use crate::obj::tval::tval_find_idx;
use crate::obj::types::{ElementInfo, ObjectBase, ObjectBaseId, KF_SIZE, TV_MAX};
use crate::types::misc::{Bitflag, Errr, OF_SIZE};
use std::ffi::CStr;

/// Defaults, object bases under construction and the shared color table.
pub struct ObjectBaseParse<'a> {
    pub defaults: ObjectBase,
    pub records: Vec<ObjectBase>,
    pub colors: &'a Colors,
}

/// Final object-base slots indexed by tval.
pub type ObjectBaseTable = [ObjectBase; TV_MAX];

// src/obj-init.c:kind_flags:74-79.
pub(super) const KIND_FLAG_NAMES: [Option<&CStr>; KF_COUNT + 1] = {
    let mut names = [None; KF_COUNT + 1];
    let mut index = 0;
    macro_rules! add_flag {
        ($name:ident, $description:literal) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("kind flag contains a NUL"),
                };
            index += 1;
        };
    }
    crate::list_kind_flags_entries!(add_flag);
    assert!(index == KF_COUNT);
    names
};

fn state<'p, 'a>(p: &'p mut Parser<ObjectBaseParse<'a>>) -> &'p mut ObjectBaseParse<'a> {
    parser_priv(p).expect("object base parser state")
}

/// Port of `src/obj-init.c:parse_object_base_defaults:496-512`.
pub fn parse_object_base_defaults(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    let defaults = &mut state(p).defaults;
    if label.as_c_str() == c"break-chance" {
        defaults.break_perc = value;
    } else if label.as_c_str() == c"max-stack" {
        defaults.max_stack = value;
    } else {
        return Ok(ParserError::UndefinedDirective);
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_base_name:514-533`.
pub fn parse_object_base_name(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let previous = parse
        .records
        .len()
        .checked_sub(1)
        .map(|index| ObjectBaseId(index as i32));
    let mut record = parse.defaults.clone();
    record.next = previous;
    parse.records.push(record);
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    state(p).records.last_mut().unwrap().tval = tval;
    if tval == -1 {
        return Ok(ParserError::UnrecognisedTval);
    }
    let name = if parser_hasval(p, c"name") {
        Some(parser_getstr(p, log, c"name")?.to_owned())
    } else {
        None
    };
    let record = state(p).records.last_mut().unwrap();
    record.name = name;
    record.num_svals = 0;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_base_graphics:535-552`.
pub fn parse_object_base_graphics(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let colors = parse.colors;
    let name = parser_getsym(p, log, c"color")?;
    let attr = if name.to_bytes().len() > 1 {
        color_text_to_attr(colors, name)
    } else {
        color_char_to_attr(colors, name.to_bytes_with_nul()[0] as i8)
    };
    state(p).records.last_mut().unwrap().attr = attr;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_base_break:554-565`.
pub fn parse_object_base_break(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    state(p).records.last_mut().unwrap().break_perc = parser_getint(p, log, c"breakage")?;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_base_max_stack:567-579`.
pub fn parse_object_base_max_stack(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    state(p).records.last_mut().unwrap().max_stack = parser_getint(p, log, c"size")?;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_base_flags:581-611`.
pub fn parse_object_base_flags(
    p: &mut Parser<ObjectBaseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let flags = parser_getstr(p, log, c"flags")?.to_owned();
    let base = state(p).records.last_mut().unwrap();
    Ok(apply_item_flags(
        &mut base.flags,
        &mut base.kind_flags,
        &mut base.el_info,
        &flags,
    ))
}

// The three flag categories can each match a token (src/obj-init.c:581-611,1849-1876,2407-2438).
pub(super) fn apply_item_flags(
    flags: &mut [Bitflag; OF_SIZE],
    kind_flags: &mut [Bitflag; KF_SIZE],
    elements: &mut [ElementInfo],
    text: &CStr,
) -> ParserError {
    for flag in split_flag_values(text) {
        let object = grab_flag(flags, OF_SIZE, &OBJECT_FLAG_NAMES, &flag) == ParserError::None;
        let kind = grab_flag(kind_flags, KF_SIZE, &KIND_FLAG_NAMES, &flag) == ParserError::None;
        let element = grab_element_flag(elements, &flag);
        if !object && !kind && !element {
            return ParserError::InvalidFlag;
        }
    }
    ParserError::None
}

/// Port of `src/obj-init.c:init_parse_object_base:613-626`.
pub fn init_parse_object_base(colors: &Colors) -> Option<Parser<ObjectBaseParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(ObjectBaseParse {
            defaults: ObjectBase::default(),
            records: Vec::new(),
            colors,
        }),
    );
    parser_reg(
        &mut p,
        c"default sym label int value",
        parse_object_base_defaults,
    );
    parser_reg(&mut p, c"name sym tval ?str name", parse_object_base_name);
    parser_reg(&mut p, c"graphics sym color", parse_object_base_graphics);
    parser_reg(&mut p, c"break int breakage", parse_object_base_break);
    parser_reg(&mut p, c"max-stack int size", parse_object_base_max_stack);
    parser_reg(&mut p, c"flags str flags", parse_object_base_flags);
    Some(p)
}

/// Port of `src/obj-init.c:run_parse_object_base:628-630`.
pub fn run_parse_object_base(
    p: &mut Parser<ObjectBaseParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"object_base")
}

/// Port of `src/obj-init.c:finish_parse_object_base:632-654`.
pub fn finish_parse_object_base(p: Parser<ObjectBaseParse<'_>>) -> Result<ObjectBaseTable, Errr> {
    let mut p = p;
    let mut bases = std::array::from_fn(|_| ObjectBase::default());
    // Each C next pointer is stale here. Keep the presence of the link in the record.
    for record in std::mem::take(&mut state(&mut p).records).into_iter().rev() {
        let index = record.tval as usize;
        if let Some(slot) = bases.get_mut(index) {
            *slot = record;
        }
    }
    parser_destroy(p);
    Ok(bases)
}

/// Port of `src/obj-init.c:cleanup_object_base:656-663`.
pub fn cleanup_object_base(data: &mut ObjectBaseTable) {
    *data = std::array::from_fn(|_| ObjectBase::default());
}

/// Read the object bases and their defaults from the data directory.
pub fn load_object_bases(
    colors: &Colors,
    context: &mut FileParserContext<'_>,
) -> Result<ObjectBaseTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"object bases",
        || init_parse_object_base(colors),
        run_parse_object_base,
        context,
        |p, _| finish_parse_object_base(p),
    )
}
