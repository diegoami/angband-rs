#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    grab_flag, grab_index_and_int, parse_file_quit_not_found, run_parser_with_contextual_finish,
    FileParseError, FileParserContext,
};
use super::init::grab_effect_data;
use super::p_race::{apply_flag_values, split_flag_values, ELEMENT_NAMES, OBJECT_FLAG_NAMES};
use super::parser::{
    parser_destroy, parser_getint, parser_getrand, parser_getstr, parser_getsym, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use super::shape::{bind_effect_expression, replace_effect_dice};
use crate::base::bitflag::flag_has;
use crate::base::form::{format, FormatBuffer};
use crate::base::util::{plog, string_append, Log, Quit};
use crate::list::object_flags::OF_MULTIPLY_WEIGHT;
use crate::obj::tval::tval_find_idx;
use crate::obj::types::{
    Curse, CurseId, Effect, ElementInfo, Object, ObjectKind, EL_INFO_HATES, EL_INFO_IGNORE,
    OBJ_MOD_MAX, OBJ_NOTICE_ASSESSED, TV_MAX,
};
use crate::obj::util::lookup_sval;
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, EffectId, Errr, ObjectId, ObjectKindId, OF_SIZE};
use crate::types::state::VariadicArg;
use std::ffi::CStr;

/// Loaded curses, their owned object templates, and their effect chains.
#[derive(Default)]
pub struct CurseTable {
    pub records: Vec<Curse>,
    pub objects: Vec<Object>,
    pub effects: EffectStore,
}

/// The curse table being read and its subtype lookup data.
pub struct CurseParse<'a> {
    pub table: CurseTable,
    pub lookup: Option<EffectLookupContext<'a>>,
}

// src/obj-init.c:obj_mods:64-72.
pub(super) const OBJECT_MODIFIERS: [Option<&CStr>; OBJ_MOD_MAX + 1] = {
    let mut names = [None; OBJ_MOD_MAX + 1];
    let mut index = 0;
    macro_rules! name {
        ($name:ident) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("modifier contains a null byte"),
                };
            index += 1;
        };
    }
    crate::list_stats_entries!(name);
    crate::list_object_modifiers_entries!(name);
    assert!(index == OBJ_MOD_MAX);
    names
};

/// Read the ignore or hate bit for an element (`src/obj-init.c:grab_element_flag:88-111`).
pub(super) fn grab_element_flag(info: &mut [ElementInfo], flag_name: &CStr) -> bool {
    let bytes = flag_name.to_bytes();
    let Some(under) = bytes.iter().position(|&byte| byte == b'_') else {
        return false;
    };
    let (prefix, suffix) = (&bytes[..under], &bytes[under + 1..]);
    for (element, name) in info.iter_mut().zip(ELEMENT_NAMES) {
        if !name.is_some_and(|name| name.to_bytes() == suffix) {
            continue;
        }
        if b"IGNORE".starts_with(prefix) {
            element.flags |= EL_INFO_IGNORE as u8;
            return true;
        }
        if b"HATES".starts_with(prefix) {
            element.flags |= EL_INFO_HATES as u8;
            return true;
        }
    }
    false
}

fn state<'p, 'a>(p: &'p mut Parser<CurseParse<'a>>) -> &'p mut CurseParse<'a> {
    parser_priv(p).expect("curse parser state")
}

fn last_effect(table: &CurseTable) -> Option<EffectId> {
    let mut id = table.objects.last()?.effect?;
    while let Some(next) = table.effects.effect(id).expect("curse effect link").next {
        id = next;
    }
    Some(id)
}

/// ------------------------------------------------------------------------
/// Initialize object curses
/// ------------------------------------------------------------------------
/// Port of `src/obj-init.c:parse_curse_name:1047-1059`.
pub fn parse_curse_name(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let table = &mut state(p).table;
    let Ok(object_index) = u16::try_from(table.objects.len()) else {
        return Ok(ParserError::TooManyEntries);
    };
    let next = table.records.len().checked_sub(1).map(CurseId);
    table.objects.push(Object::default());
    table.records.push(Curse {
        next,
        name: Some(name),
        poss: vec![false; TV_MAX],
        obj: Some(ObjectId(object_index)),
        ..Curse::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_type:1061-1073`.
pub fn parse_curse_type(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    let Some(curse) = state(p).table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    if !(0..TV_MAX as i32).contains(&tval) {
        return Ok(ParserError::UnrecognisedTval);
    }
    curse.poss[tval as usize] = true;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_weight:1075-1092`.
pub fn parse_curse_weight(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let adjustment = parser_getint(p, log, c"adj")?;
    let Some(object) = state(p).table.objects.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Ok(adjustment) = i16::try_from(adjustment) else {
        return Ok(ParserError::InvalidValue);
    };
    object.weight = adjustment;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_combat:1094-1104`.
pub fn parse_curse_combat(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let to_h = parser_getint(p, log, c"to-h")? as i16;
    let to_d = parser_getint(p, log, c"to-d")? as i16;
    let to_a = parser_getint(p, log, c"to-a")? as i16;
    let object = state(p).table.objects.last_mut().unwrap();
    object.to_h = to_h;
    object.to_d = to_d;
    object.to_a = to_a;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_flags:1106-1130`.
pub fn parse_curse_flags(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    let object = state(p).table.objects.last_mut().unwrap();
    for token in split_flag_values(&text) {
        let object_flag =
            grab_flag(&mut object.flags, OF_SIZE, &OBJECT_FLAG_NAMES, &token) == ParserError::None;
        let element_flag = grab_element_flag(&mut object.el_info, &token);
        if !object_flag && !element_flag {
            return Ok(ParserError::InvalidFlag);
        }
    }
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_values:1132-1162`.
pub fn parse_curse_values(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"values")?.to_owned();
    let object = state(p).table.objects.last_mut().unwrap();
    for token in split_flag_values(&text) {
        let (mut value, mut index) = (0, 0);
        let modifier = grab_index_and_int(&mut value, &mut index, &OBJECT_MODIFIERS, c"", &token)
            == ParserError::None;
        if modifier {
            object.modifiers[index as usize] = value as i16;
        }
        let resistance =
            grab_index_and_int(&mut value, &mut index, &ELEMENT_NAMES, c"RES_", &token)
                == ParserError::None;
        if resistance {
            object.el_info[index as usize].res_level = value as i16;
        }
        if !modifier && !resistance {
            return Ok(ParserError::InvalidValue);
        }
    }
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_effect:1164-1182`.
pub fn parse_curse_effect(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let previous = last_effect(&parse.table);
    let Some(id) = parse.table.effects.insert_effect(Effect::default()) else {
        return Ok(ParserError::OutOfBounds);
    };
    if let Some(previous) = previous {
        parse
            .table
            .effects
            .effect_mut(previous)
            .expect("curse effect link")
            .next = Some(id);
    } else {
        parse.table.objects.last_mut().unwrap().effect = Some(id);
    }
    let mut lookup = parse.lookup.take().expect("curse effect lookup context");
    let mut effect = Effect::default();
    let result = grab_effect_data(p, &mut effect, &mut lookup, log);
    let parse = state(p);
    parse.lookup = Some(lookup);
    *parse
        .table
        .effects
        .effect_mut(id)
        .expect("new curse effect") = effect;
    result
}
/// Port of `src/obj-init.c:parse_curse_effect_yx:1184-1200`.
pub fn parse_curse_effect_yx(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let table = &state(p).table;
    if table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let Some(id) = last_effect(table) else {
        return Ok(ParserError::None);
    };
    let y = parser_getint(p, log, c"y")?;
    let x = parser_getint(p, log, c"x")?;
    let effect = state(p)
        .table
        .effects
        .effect_mut(id)
        .expect("curse effect link");
    effect.y = y;
    effect.x = x;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_dice:1202-1232`.
pub fn parse_curse_dice(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let table = &state(p).table;
    if table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let Some(id) = last_effect(table) else {
        return Ok(ParserError::None);
    };
    let text = parser_getstr(p, log, c"dice")?.to_owned();
    Ok(replace_effect_dice(&mut state(p).table.effects, id, &text))
}
/// Port of `src/obj-init.c:parse_curse_expr:1234-1278`.
pub fn parse_curse_expr(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let table = &state(p).table;
    if table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let Some(dice) =
        last_effect(table).and_then(|id| table.effects.effect(id).expect("curse effect link").dice)
    else {
        return Ok(ParserError::None);
    };
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let base = parser_getsym(p, log, c"base")?.to_owned();
    let operations = parser_getstr(p, log, c"expr")?.to_owned();
    Ok(bind_effect_expression(
        &mut state(p).table.effects,
        dice,
        &name,
        &base,
        &operations,
    ))
}
/// Port of `src/obj-init.c:parse_curse_msg:1280-1289`.
pub fn parse_curse_msg(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let object = state(p).table.objects.last_mut().unwrap();
    object.effect_msg = string_append(object.effect_msg.take(), Some(&text));
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_time:1291-1299`.
pub fn parse_curse_time(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let time = parser_getrand(p, log, c"time")?;
    state(p).table.objects.last_mut().unwrap().time = time;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_desc:1301-1309`.
pub fn parse_curse_desc(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"desc")?.to_owned();
    let curse = state(p).table.records.last_mut().unwrap();
    curse.desc = string_append(curse.desc.take(), Some(&text));
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_conflict:1311-1321`.
pub fn parse_curse_conflict(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"conf")?.to_owned();
    let curse = state(p).table.records.last_mut().unwrap();
    let prefix = string_append(curse.conflict.take(), Some(c"|"));
    let conflict = string_append(prefix, Some(&text));
    curse.conflict = string_append(conflict, Some(c"|"));
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_curse_conflict_flags:1323-1344`.
pub fn parse_curse_conflict_flags(
    p: &mut Parser<CurseParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    let curse = state(p).table.records.last_mut().unwrap();
    Ok(apply_flag_values(
        &mut curse.conflict_flags,
        &OBJECT_FLAG_NAMES,
        &text,
    ))
}
/// Port of `src/obj-init.c:init_parse_curse:1346-1365`.
pub fn init_parse_curse(lookup: EffectLookupContext<'_>) -> Option<Parser<CurseParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(CurseParse {
            table: CurseTable::default(),
            lookup: Some(lookup),
        }),
    );
    parser_reg(&mut p, c"name str name", parse_curse_name);
    parser_reg(&mut p, c"type sym tval", parse_curse_type);
    parser_reg(&mut p, c"weight int adj", parse_curse_weight);
    parser_reg(
        &mut p,
        c"combat int to-h int to-d int to-a",
        parse_curse_combat,
    );
    parser_reg(
        &mut p,
        c"effect sym eff ?sym type ?int radius ?int other",
        parse_curse_effect,
    );
    parser_reg(&mut p, c"effect-yx int y int x", parse_curse_effect_yx);
    parser_reg(&mut p, c"dice str dice", parse_curse_dice);
    parser_reg(&mut p, c"expr sym name sym base str expr", parse_curse_expr);
    parser_reg(&mut p, c"msg str text", parse_curse_msg);
    parser_reg(&mut p, c"time rand time", parse_curse_time);
    parser_reg(&mut p, c"flags str flags", parse_curse_flags);
    parser_reg(&mut p, c"values str values", parse_curse_values);
    parser_reg(&mut p, c"desc str desc", parse_curse_desc);
    parser_reg(&mut p, c"conflict str conf", parse_curse_conflict);
    parser_reg(
        &mut p,
        c"conflict-flags str flags",
        parse_curse_conflict_flags,
    );
    Some(p)
}
/// Port of `src/obj-init.c:run_parse_curse:1367-1369`.
pub fn run_parse_curse(
    p: &mut Parser<CurseParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"curse")
}
/// Port of `src/obj-init.c:finish_parse_curse:1371-1412`.
pub fn finish_parse_curse(
    p: Parser<CurseParse<'_>>,
    constants: &mut AngbandConstants,
    log: &mut dyn Log,
) -> Result<CurseTable, Errr> {
    let mut p = p;
    let mut table = std::mem::take(&mut state(&mut p).table);
    let max_curses = 254;
    let mut result = ParserError::None;
    constants.curse_max = table.records.len().min(max_curses) as u8;
    if table.records.len() > max_curses {
        plog(log, c"Cannot handle more than 254 curses in curse.txt.");
        result = ParserError::TooManyEntries;
    }
    table.records.reverse();
    for curse in &table.records {
        let object = &table.objects[curse.obj.expect("curse object link").0 as usize];
        if object.weight < 0 && flag_has(&object.flags, OF_SIZE, OF_MULTIPLY_WEIGHT) {
            let args = [VariadicArg::Text(
                curse.name.as_deref().expect("curse name").to_owned(),
            )];
            let message = format(
                &mut FormatBuffer::default(),
                Some(c"Curse '%s' uses MULTIPLY_WEIGHT and has a negative weight adjustment"),
                &args,
            )
            .to_owned();
            plog(log, &message);
            if result == ParserError::None {
                result = ParserError::InvalidValue;
            }
        }
    }
    constants.curse_max += 1;
    parser_destroy(p);
    if result != ParserError::None {
        return Err(result as Errr);
    }
    for curse in &mut table.records {
        curse.next = None;
    }
    table.records.insert(0, Curse::default());
    Ok(table)
}
/// Port of `src/obj-init.c:cleanup_curse:1414-1432`.
pub fn cleanup_curse(data: &mut CurseTable) {
    *data = CurseTable::default();
}

/// Fill the curse-template kind and known object (`src/obj-init.c:write_curse_kinds:174-196`).
pub fn write_curse_kinds(
    table: &mut CurseTable,
    kinds: &[ObjectKind],
    curse_object_kind: Option<ObjectKindId>,
) {
    let sval = lookup_sval(kinds, tval_find_idx(Some(c"none")), Some(c"<curse object>")) as u8;
    for curse in table.records.iter().skip(1) {
        let index = curse.obj.expect("curse object link").0 as usize;
        let object = &mut table.objects[index];
        object.kind = curse_object_kind;
        object.sval = sval;
        let known = if let Some(known) = object.known {
            known
        } else {
            let next = table.objects.len();
            let known = ObjectId(u16::try_from(next).expect("bounded curse object indices"));
            table.objects[index].known = Some(known);
            table.objects.push(crate::obj::pile::object_new());
            known
        };
        let known = &mut table.objects[known.0 as usize];
        known.kind = curse_object_kind;
        known.sval = sval;
        known.notice |= OBJ_NOTICE_ASSESSED as u8;
    }
}

/// Read curses and finalize their table and owned object templates.
pub fn load_curse(
    lookup: EffectLookupContext<'_>,
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<CurseTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"curse",
        || init_parse_curse(lookup),
        run_parse_curse,
        context,
        |p, context| finish_parse_curse(p, constants, context.log),
    )
}
