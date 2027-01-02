#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    code_index_in_array, grab_name, lookup_flag, parse_file_quit_not_found,
    run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::init::grab_effect_data;
use super::p_race::{split_flag_values, ELEMENT_NAMES, OBJECT_FLAG_NAMES, PLAYER_FLAG_NAMES};
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_getuint, parser_hasval,
    parser_new, parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use super::shape::{bind_effect_expression, replace_effect_dice};
use crate::base::bitflag::FLAG_END;
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors};
use crate::base::util::{string_append, Log, Quit};
use crate::game::message::message_lookup_by_name;
use crate::list::elements::ELEM_COUNT;
use crate::list::object_flags::OF_NONE;
use crate::list::player_timed::TMD_COUNT;
use crate::obj::types::{Brand, Effect, Slay};
use crate::player::types::{
    TimedEffectData, TimedEffectDataId, TimedEffectParseState, TimedFailure, TimedFailureId,
    TimedGrade, TimedGradeId,
};
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::rules::project::proj_name_to_idx;
use crate::types::misc::{Bitflag, EffectId, Errr};
use std::ffi::{CStr, CString};

/// The timed effect records and their owned grade, failure, and effect chains.
#[derive(Default)]
pub struct TimedTable {
    pub records: Vec<TimedEffectData>,
    pub grades: Vec<TimedGrade>,
    pub failures: Vec<TimedFailure>,
    pub effects: EffectStore,
    pub food: TimedFoodThresholds,
}

/// The food-specific limits defined by `src/player-timed.c:36-41`.
#[derive(Default)]
pub struct TimedFoodThresholds {
    pub starve: i32,
    pub faint: i32,
    pub weak: i32,
    pub hungry: i32,
    pub full: i32,
    pub max: i32,
}

/// Timed records under construction and the tables they reference.
pub struct TimedParse<'a> {
    pub table: TimedTable,
    pub cursor: TimedEffectParseState,
    pub brands: &'a [Brand],
    pub food_value: u16,
    pub colors: &'a Colors,
    pub slays: &'a [Slay],
    pub lookup: Option<EffectLookupContext<'a>>,
}

// src/player-calcs.h:36-75. These are the flags used by list-player-timed.h.
const PU_BONUS: u32 = 0x00000001;
const PU_UPDATE_VIEW: u32 = 0x00000020;
const PU_MONSTERS: u32 = 0x00000040;
const PR_STATUS: u32 = 0x00002000;
const PR_MAP: u32 = 0x00010000;
const PR_MONLIST: u32 = 0x00800000;
const PR_ITEMLIST: u32 = 0x01000000;

// src/player-timed.h:39-46 and 54-58.
pub(crate) const TMD_FAIL_FLAG_OBJECT: i32 = 1;
pub(crate) const TMD_FAIL_FLAG_RESIST: i32 = 2;
pub(crate) const TMD_FAIL_FLAG_VULN: i32 = 3;
pub(crate) const TMD_FAIL_FLAG_PLAYER: i32 = 4;
pub(crate) const TMD_FAIL_FLAG_TIMED_EFFECT: i32 = 5;
pub(crate) const TMD_FLAG_COMPLETE_REST: Bitflag = 0x01;
pub(crate) const TMD_FLAG_NONSTACKING: Bitflag = 0x02;

// src/player-timed.c:83-88. The final code is part of the name lookup array.
const TIMED_NAMES: [&CStr; TMD_COUNT + 1] = {
    let mut names = [c"MAX"; TMD_COUNT + 1];
    let mut index = 0;
    macro_rules! add_name {
        ($name:ident, $redraw:expr, $update:expr) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => name,
                    Err(_) => panic!("timed name contains a null byte"),
                };
            index += 1;
        };
    }
    crate::list_player_timed_entries!(add_name);
    assert!(index == TMD_COUNT);
    names
};

// src/player-timed.c:55-59.
fn initial_timed_records() -> Vec<TimedEffectData> {
    let mut records = Vec::with_capacity(TMD_COUNT);
    macro_rules! init_record {
        ($name:ident, $redraw:expr, $update:expr) => {
            records.push(TimedEffectData {
                name: Some(stringify!($name).to_owned()),
                flag_redraw: $redraw,
                flag_update: $update,
                oflag_dup: OF_NONE,
                temp_resist: -1,
                temp_brand: -1,
                temp_slay: -1,
                ..TimedEffectData::default()
            });
        };
    }
    crate::list_player_timed_entries!(init_record);
    records
}

fn state<'p, 'a>(p: &'p mut Parser<TimedParse<'a>>) -> &'p mut TimedParse<'a> {
    parser_priv(p).expect("timed effect parser state")
}

fn current_timed<'p>(p: &'p mut Parser<TimedParse<'_>>) -> Option<&'p mut TimedEffectData> {
    let state = state(p);
    state.table.records.get_mut(state.cursor.t?.0)
}

fn resolve_timed(state: &mut TimedParse<'_>, name: &CStr) -> Option<i32> {
    let lookup = state.lookup.as_mut().expect("timed effect lookup context");
    let mut index = 0;
    (grab_name(
        lookup.messages,
        lookup.event_bus,
        c"timed effect",
        name,
        &TIMED_NAMES,
        TIMED_NAMES.len() as i32,
        &mut index,
    ) == ParserError::None)
        .then_some(index)
}

fn append_timed_text(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut TimedEffectData) -> &mut Option<CString>,
) -> Result<ParserError, Quit> {
    if current_timed(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let destination = field(current_timed(p).unwrap());
    *destination = string_append(destination.take(), Some(&text));
    Ok(ParserError::None)
}

// src/player-timed.c:427-471.
fn append_transition_effect(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut TimedEffectData) -> &mut Option<EffectId>,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let Some(timed) = parse.cursor.t else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(id) = parse.table.effects.insert_effect(Effect::default()) else {
        return Ok(ParserError::OutOfBounds);
    };
    parse.cursor.e = Some(id);
    let head = field(&mut parse.table.records[timed.0]);
    if let Some(mut tail) = *head {
        while let Some(next) = parse
            .table
            .effects
            .effect(tail)
            .expect("timed effect link")
            .next
        {
            tail = next;
        }
        parse
            .table
            .effects
            .effect_mut(tail)
            .expect("timed effect link")
            .next = Some(id);
    } else {
        *head = Some(id);
    }
    let mut lookup = parse.lookup.take().expect("timed effect lookup context");
    let mut effect = Effect::default();
    let result = grab_effect_data(p, &mut effect, &mut lookup, log);
    let parse = state(p);
    parse.lookup = Some(lookup);
    *parse
        .table
        .effects
        .effect_mut(id)
        .expect("new timed effect") = effect;
    result
}

/// Port of `src/player-timed.c:parse_player_timed_name:90-111`.
pub fn parse_player_timed_name(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let parse = state(p);
    let Some(index) = resolve_timed(parse, &name) else {
        return Ok(ParserError::InvalidSpellName);
    };
    // MAX is in the C name list but is outside the actual records.
    if index as usize == TMD_COUNT {
        return Ok(ParserError::InvalidSpellName);
    }
    parse.cursor = TimedEffectParseState {
        t: Some(TimedEffectDataId(index as usize)),
        e: None,
    };
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:parse_player_timed_desc:113-124`.
pub fn parse_player_timed_desc(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_timed_text(p, log, |record| &mut record.desc)
}
/// Port of `src/player-timed.c:parse_player_timed_end_message:126-137`.
pub fn parse_player_timed_end_message(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_timed_text(p, log, |record| &mut record.on_end)
}
/// Port of `src/player-timed.c:parse_player_timed_increase_message:139-151`.
pub fn parse_player_timed_increase_message(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_timed_text(p, log, |record| &mut record.on_increase)
}
/// Port of `src/player-timed.c:parse_player_timed_decrease_message:153-165`.
pub fn parse_player_timed_decrease_message(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_timed_text(p, log, |record| &mut record.on_decrease)
}
/// Port of `src/player-timed.c:parse_player_timed_message_type:167-179`.
pub fn parse_player_timed_message_type(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_timed(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let code = message_lookup_by_name(parser_getsym(p, log, c"type")?);
    current_timed(p).unwrap().msgt = code;
    Ok(if code < 0 {
        ParserError::InvalidMessage
    } else {
        ParserError::None
    })
}
/// Port of `src/player-timed.c:parse_player_timed_fail:181-242`.
pub fn parse_player_timed_fail(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"flag")?.to_owned();
    if current_timed(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let code = parser_getuint(p, log, c"code")? as i32;
    let parse = state(p);
    let index = match code {
        TMD_FAIL_FLAG_OBJECT => lookup_flag(&OBJECT_FLAG_NAMES, &name),
        TMD_FAIL_FLAG_PLAYER => lookup_flag(&PLAYER_FLAG_NAMES, &name),
        TMD_FAIL_FLAG_RESIST | TMD_FAIL_FLAG_VULN => code_index_in_array(&ELEMENT_NAMES, &name),
        TMD_FAIL_FLAG_TIMED_EFFECT => resolve_timed(parse, &name).unwrap_or(-1),
        _ => return Ok(ParserError::InvalidFlag),
    };
    if index < 0 || matches!(code, TMD_FAIL_FLAG_OBJECT | TMD_FAIL_FLAG_PLAYER) && index == FLAG_END
    {
        return Ok(ParserError::InvalidFlag);
    }
    let record = &mut parse.table.records[parse.cursor.t.unwrap().0];
    let id = TimedFailureId(parse.table.failures.len());
    parse.table.failures.push(TimedFailure {
        next: record.fail,
        code,
        idx: index,
    });
    record.fail = Some(id);
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:parse_player_timed_grade:244-341`.
pub fn parse_player_timed_grade(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let color = parser_getsym(p, log, c"color")?.to_owned();
    let max = parser_getint(p, log, c"max")?;
    let parse = state(p);
    let Some(timed) = parse.cursor.t else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let record = &mut parse.table.records[timed.0];
    let scale = if record.name.as_deref() == Some("FOOD") {
        i32::from(parse.food_value)
    } else {
        1
    };
    if max <= 0 || max > 32767 / scale {
        return Ok(ParserError::InvalidValue);
    }
    let mut current = *record.grade.get_or_insert_with(|| {
        let id = TimedGradeId(parse.table.grades.len());
        parse.table.grades.push(TimedGrade::default());
        id
    });
    while let Some(next) = parse.table.grades[current.0].next {
        current = next;
        if max * scale <= parse.table.grades[current.0].max {
            return Ok(ParserError::InvalidValue);
        }
    }
    let id = TimedGradeId(parse.table.grades.len());
    let grade = parse.table.grades[current.0].grade + 1;
    parse.table.grades[current.0].next = Some(id);
    parse.table.grades.push(TimedGrade {
        grade,
        ..TimedGrade::default()
    });
    let attr = if color.to_bytes().len() > 1 {
        color_text_to_attr(parse.colors, &color)
    } else {
        color_char_to_attr(
            parse.colors,
            color.to_bytes().first().copied().unwrap_or_default() as i8,
        )
    };
    if attr < 0 {
        return Ok(ParserError::InvalidColor);
    }
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let up_msg = parser_getsym(p, log, c"up_msg")?.to_owned();
    let down_msg = if parser_hasval(p, c"down_msg") {
        Some(parser_getsym(p, log, c"down_msg")?.to_owned())
    } else {
        None
    };
    let table = &mut state(p).table;
    let grade = &mut table.grades[id.0];
    grade.color = attr as u8;
    grade.max = max * scale;
    grade.name = (name.to_bytes().len() != 1).then_some(name);
    grade.up_msg = (up_msg.to_bytes().len() != 1).then_some(up_msg);
    grade.down_msg = down_msg;
    if scale != 1 {
        match grade.name.as_deref().map(CStr::to_bytes) {
            Some(b"Starving") => table.food.starve = grade.max,
            Some(b"Faint") => table.food.faint = grade.max,
            Some(b"Weak") => table.food.weak = grade.max,
            Some(b"Hungry") => table.food.hungry = grade.max,
            Some(b"Fed") => table.food.full = grade.max,
            Some(b"Full") => table.food.max = grade.max,
            _ => (),
        }
    }
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:parse_player_timed_resist:343-359`.
pub fn parse_player_timed_resist(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let index = proj_name_to_idx(Some(parser_getsym(p, log, c"elem")?));
    let Some(record) = current_timed(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    if !(0..ELEM_COUNT as i32).contains(&index) {
        return Ok(ParserError::InvalidValue);
    }
    record.temp_resist = index;
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:parse_player_timed_brand:361-382`.
pub fn parse_player_timed_brand(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getsym(p, log, c"name")?.to_owned();
    let parse = state(p);
    let Some(timed) = parse.cursor.t else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = parse
        .brands
        .iter()
        .enumerate()
        .skip(1)
        .find_map(|(index, record)| {
            (record.code.as_deref() == Some(code.as_c_str())).then_some(index)
        })
    else {
        return Ok(ParserError::UnrecognisedBrand);
    };
    parse.table.records[timed.0].temp_brand = index as i32;
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:parse_player_timed_slay:384-405`.
pub fn parse_player_timed_slay(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getsym(p, log, c"name")?.to_owned();
    let parse = state(p);
    let Some(timed) = parse.cursor.t else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = parse
        .slays
        .iter()
        .enumerate()
        .skip(1)
        .find_map(|(index, record)| {
            (record.code.as_deref() == Some(code.as_c_str())).then_some(index)
        })
    else {
        return Ok(ParserError::UnrecognisedSlay);
    };
    parse.table.records[timed.0].temp_slay = index as i32;
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:parse_player_timed_flag_synonym:407-425`.
pub fn parse_player_timed_flag_synonym(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getsym(p, log, c"code")?.to_owned();
    let exact = parser_getint(p, log, c"exact")? != 0;
    let index = code_index_in_array(&OBJECT_FLAG_NAMES, &code);
    let Some(record) = current_timed(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    if index <= OF_NONE {
        return Ok(ParserError::InvalidObjPropCode);
    }
    record.oflag_dup = index;
    record.oflag_syn = exact;
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:parse_player_timed_on_begin_effect:427-448`.
pub fn parse_player_timed_on_begin_effect(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_transition_effect(p, log, |record| &mut record.on_begin_effect)
}
/// Port of `src/player-timed.c:parse_player_timed_on_end_effect:450-471`.
pub fn parse_player_timed_on_end_effect(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_transition_effect(p, log, |record| &mut record.on_end_effect)
}
/// Port of `src/player-timed.c:parse_player_timed_effect_yx:473-485`.
pub fn parse_player_timed_effect_yx(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let Some(id) = state(p).cursor.e else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let y = parser_getint(p, log, c"y")?;
    let x = parser_getint(p, log, c"x")?;
    let effect = state(p)
        .table
        .effects
        .effect_mut(id)
        .expect("timed effect link");
    effect.y = y;
    effect.x = x;
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:parse_player_timed_effect_dice:487-511`.
pub fn parse_player_timed_effect_dice(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let Some(id) = state(p).cursor.e else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let text = parser_getstr(p, log, c"dice")?.to_owned();
    Ok(replace_effect_dice(&mut state(p).table.effects, id, &text))
}
/// Port of `src/player-timed.c:parse_player_timed_effect_expr:513-548`.
pub fn parse_player_timed_effect_expr(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let Some(id) = parse
        .cursor
        .e
        .and_then(|id| parse.table.effects.effect(id))
        .and_then(|effect| effect.dice)
    else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let base = parser_getsym(p, log, c"base")?.to_owned();
    let operations = parser_getstr(p, log, c"expr")?.to_owned();
    Ok(bind_effect_expression(
        &mut state(p).table.effects,
        id,
        &name,
        &base,
        &operations,
    ))
}
/// Port of `src/player-timed.c:parse_player_timed_effect_msg:550-561`.
pub fn parse_player_timed_effect_msg(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let Some(id) = state(p).cursor.e else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let message = &mut state(p)
        .table
        .effects
        .effect_mut(id)
        .expect("timed effect link")
        .msg;
    *message = string_append(message.take(), Some(&text));
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:parse_player_timed_effect_flags:563-591`.
pub fn parse_player_timed_effect_flags(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_timed(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    let record = current_timed(p).unwrap();
    for token in split_flag_values(&text) {
        record.flags |= match token.to_bytes() {
            b"COMPLETE_REST" => TMD_FLAG_COMPLETE_REST,
            b"NONSTACKING" => TMD_FLAG_NONSTACKING,
            _ => return Ok(ParserError::InvalidFlag),
        };
    }
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:parse_player_timed_effect_lower_bound:593-614`.
pub fn parse_player_timed_effect_lower_bound(
    p: &mut Parser<TimedParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let bound = parser_getint(p, log, c"bound")?;
    let Some(record) = current_timed(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    if !(0..=32767).contains(&bound) {
        return Ok(ParserError::InvalidValue);
    }
    record.lower_bound = bound;
    Ok(ParserError::None)
}
/// Port of `src/player-timed.c:init_parse_player_timed:616-650`.
pub fn init_parse_player_timed<'a>(
    brands: &'a [Brand],
    slays: &'a [Slay],
    food_value: u16,
    colors: &'a Colors,
    lookup: EffectLookupContext<'a>,
) -> Option<Parser<TimedParse<'a>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(TimedParse {
            table: TimedTable {
                records: initial_timed_records(),
                ..TimedTable::default()
            },
            cursor: TimedEffectParseState::default(),
            brands,
            slays,
            food_value,
            colors,
            lookup: Some(lookup),
        }),
    );
    parser_reg(&mut p, c"name str name", parse_player_timed_name);
    parser_reg(&mut p, c"desc str text", parse_player_timed_desc);
    parser_reg(&mut p, c"on-end str text", parse_player_timed_end_message);
    parser_reg(
        &mut p,
        c"on-increase str text",
        parse_player_timed_increase_message,
    );
    parser_reg(
        &mut p,
        c"on-decrease str text",
        parse_player_timed_decrease_message,
    );
    parser_reg(&mut p, c"msgt sym type", parse_player_timed_message_type);
    parser_reg(&mut p, c"fail uint code str flag", parse_player_timed_fail);
    parser_reg(
        &mut p,
        c"grade sym color int max sym name sym up_msg ?sym down_msg",
        parse_player_timed_grade,
    );
    parser_reg(&mut p, c"resist sym elem", parse_player_timed_resist);
    parser_reg(&mut p, c"brand sym name", parse_player_timed_brand);
    parser_reg(&mut p, c"slay sym name", parse_player_timed_slay);
    parser_reg(
        &mut p,
        c"flag-synonym sym code int exact",
        parse_player_timed_flag_synonym,
    );
    parser_reg(
        &mut p,
        c"on-begin-effect sym eff ?sym type ?int radius ?int other",
        parse_player_timed_on_begin_effect,
    );
    parser_reg(
        &mut p,
        c"on-end-effect sym eff ?sym type ?int radius ?int other",
        parse_player_timed_on_end_effect,
    );
    parser_reg(
        &mut p,
        c"effect-yx int y int x",
        parse_player_timed_effect_yx,
    );
    parser_reg(
        &mut p,
        c"effect-dice str dice",
        parse_player_timed_effect_dice,
    );
    parser_reg(
        &mut p,
        c"effect-expr sym name sym base str expr",
        parse_player_timed_effect_expr,
    );
    parser_reg(
        &mut p,
        c"effect-msg str text",
        parse_player_timed_effect_msg,
    );
    parser_reg(&mut p, c"flags ?str flags", parse_player_timed_effect_flags);
    parser_reg(
        &mut p,
        c"lower-bound int bound",
        parse_player_timed_effect_lower_bound,
    );
    Some(p)
}
/// Port of `src/player-timed.c:run_parse_player_timed:652-655`.
pub fn run_parse_player_timed(
    p: &mut Parser<TimedParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"player_timed")
}
/// Port of `src/player-timed.c:finish_parse_player_timed:657-665`.
pub fn finish_parse_player_timed(p: Parser<TimedParse<'_>>) -> Result<TimedTable, Errr> {
    let mut p = p;
    let table = std::mem::take(&mut state(&mut p).table);
    parser_destroy(p);
    Ok(table)
}
/// Port of `src/player-timed.c:cleanup_player_timed:667-722`.
pub fn cleanup_player_timed(data: &mut TimedTable) {
    data.records = initial_timed_records();
    data.grades.clear();
    data.failures.clear();
    data.effects = EffectStore::default();
}

/// Read timed effects with the previously loaded subtype and color records.
pub fn load_player_timed<'a>(
    brands: &'a [Brand],
    slays: &'a [Slay],
    food_value: u16,
    colors: &'a Colors,
    lookup: EffectLookupContext<'a>,
    context: &mut FileParserContext<'_>,
) -> Result<TimedTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"player timed effects",
        || init_parse_player_timed(brands, slays, food_value, colors, lookup),
        run_parse_player_timed,
        context,
        |p, _| finish_parse_player_timed(p),
    )
}
