#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::init::grab_effect_data;
use super::p_race::{apply_flag_values, OBJECT_FLAG_NAMES};
use super::parser::{
    parser_destroy, parser_getchar, parser_getint, parser_getstr, parser_getsym, parser_getuint,
    parser_hasval, parser_new, parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use super::shape::{bind_effect_expression, replace_effect_dice};
use super::terrain::data_color;
use crate::base::color::Colors;
use crate::base::dice::{dice_new, dice_parse_string, dice_random_value};
use crate::base::util::{string_append, Log, Quit};
use crate::list::trap_flags::TRF_COUNT;
use crate::obj::types::Effect;
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, EffectId, Errr, TrapKindId};
use crate::types::trap::TrapKind;
use std::ffi::{CStr, CString};

/// Loaded trap kinds and their two kinds of owned effect chains.
#[derive(Default)]
pub struct TrapTable {
    pub records: Vec<TrapKind>,
    pub effects: EffectStore,
}

/// The trap data being read and shared color and subtype lookups.
pub struct TrapParse<'a> {
    pub table: TrapTable,
    pub colors: &'a Colors,
    pub lookup: Option<EffectLookupContext<'a>>,
}

// src/init.c:trap_flags:141-148.
const TRAP_FLAGS: [Option<&CStr>; TRF_COUNT + 1] = {
    let mut names = [None; TRF_COUNT + 1];
    let mut index = 0;
    macro_rules! flag {
        ($name:ident, $description:literal) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("trap flag contains a null byte"),
                };
            index += 1;
        };
    }
    crate::list_trap_flags_entries!(flag);
    assert!(index == TRF_COUNT);
    names
};

fn state<'p, 'a>(p: &'p mut Parser<TrapParse<'a>>) -> &'p mut TrapParse<'a> {
    parser_priv(p).expect("trap parser state")
}

type EffectField = fn(&mut TrapKind) -> &mut Option<EffectId>;

fn last_effect(table: &mut TrapTable, field: EffectField) -> Option<EffectId> {
    let mut id = (*field(table.records.last_mut()?))?;
    while let Some(next) = table.effects.effect(id).expect("trap effect link").next {
        id = next;
    }
    Some(id)
}

fn add_effect(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
    field: EffectField,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let previous = last_effect(&mut parse.table, field);
    let Some(id) = parse.table.effects.insert_effect(Effect::default()) else {
        return Ok(ParserError::OutOfBounds);
    };
    if let Some(previous) = previous {
        parse
            .table
            .effects
            .effect_mut(previous)
            .expect("trap effect link")
            .next = Some(id);
    } else {
        *field(parse.table.records.last_mut().unwrap()) = Some(id);
    }
    let mut lookup = parse.lookup.take().expect("trap effect lookup context");
    let mut effect = Effect::default();
    let result = grab_effect_data(p, &mut effect, &mut lookup, log);
    let parse = state(p);
    parse.lookup = Some(lookup);
    *parse.table.effects.effect_mut(id).expect("new trap effect") = effect;
    result
}

fn set_effect_coordinates(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
    field: EffectField,
) -> Result<ParserError, Quit> {
    let table = &mut state(p).table;
    if table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let Some(id) = last_effect(table, field) else {
        return Ok(ParserError::None);
    };
    let y = parser_getint(p, log, c"y")?;
    let x = parser_getint(p, log, c"x")?;
    let effect = state(p)
        .table
        .effects
        .effect_mut(id)
        .expect("trap effect link");
    effect.y = y;
    effect.x = x;
    Ok(ParserError::None)
}

fn set_effect_dice(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
    field: EffectField,
) -> Result<ParserError, Quit> {
    let table = &mut state(p).table;
    if table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let Some(id) = last_effect(table, field) else {
        return Ok(ParserError::None);
    };
    let text = parser_getstr(p, log, c"dice")?.to_owned();
    Ok(replace_effect_dice(&mut state(p).table.effects, id, &text))
}

fn set_effect_expression(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
    field: EffectField,
) -> Result<ParserError, Quit> {
    let table = &mut state(p).table;
    if table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let Some(dice) = last_effect(table, field)
        .and_then(|id| table.effects.effect(id).expect("trap effect link").dice)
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

fn append_text(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut TrapKind) -> &mut Option<CString>,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let destination = field(state(p).table.records.last_mut().unwrap());
    *destination = string_append(destination.take(), Some(&text));
    Ok(ParserError::None)
}

/// ------------------------------------------------------------------------
/// Initialize traps
/// ------------------------------------------------------------------------
/// Port of `src/init.c:parse_trap_name:1551-1562`.
pub fn parse_trap_name(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let desc = parser_getstr(p, log, c"desc")?.to_owned();
    let records = &mut state(p).table.records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|index| TrapKindId(index as u16));
    records.push(TrapKind {
        name: Some(name),
        desc: Some(desc),
        next,
        ..TrapKind::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_trap_graphics:1564-1581`.
pub fn parse_trap_graphics(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let glyph = parser_getchar(p, log, c"glyph")?;
    let color = parser_getsym(p, log, c"color")?.to_owned();
    let parse = state(p);
    let Some(record) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    record.d_char = glyph;
    let attr = data_color(parse.colors, &color);
    if attr < 0 {
        return Ok(ParserError::InvalidColor);
    }
    record.d_attr = attr as u8;
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_trap_appear:1583-1592`.
pub fn parse_trap_appear(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let rarity = parser_getuint(p, log, c"rarity")? as i32;
    let min_depth = parser_getuint(p, log, c"mindepth")? as i32;
    let max_num = parser_getuint(p, log, c"maxnum")? as i32;
    let record = state(p).table.records.last_mut().unwrap();
    record.rarity = rarity;
    record.min_depth = min_depth;
    record.max_num = max_num;
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_trap_visibility:1594-1609`.
pub fn parse_trap_visibility(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let mut dice = dice_new();
    if !dice_parse_string(Some(&mut dice), Some(parser_getstr(p, log, c"visibility")?)) {
        return Ok(ParserError::NotRandom);
    }
    dice_random_value(
        &dice,
        Some(&mut state(p).table.records.last_mut().unwrap().power),
    );
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_trap_flags:1611-1631`.
pub fn parse_trap_flags(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    Ok(apply_flag_values(
        &mut state(p).table.records.last_mut().unwrap().flags,
        &TRAP_FLAGS,
        &text,
    ))
}
/// Port of `src/init.c:parse_trap_effect:1633-1651`.
pub fn parse_trap_effect(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    add_effect(p, log, |trap| &mut trap.effect)
}
/// Port of `src/init.c:parse_trap_effect_yx:1653-1670`.
pub fn parse_trap_effect_yx(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_effect_coordinates(p, log, |trap| &mut trap.effect)
}
/// Port of `src/init.c:parse_trap_dice:1672-1703`.
pub fn parse_trap_dice(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_effect_dice(p, log, |trap| &mut trap.effect)
}
/// Port of `src/init.c:parse_trap_expr:1705-1751`.
pub fn parse_trap_expr(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_effect_expression(p, log, |trap| &mut trap.effect)
}
/// Port of `src/init.c:parse_trap_effect_xtra:1753-1771`.
pub fn parse_trap_effect_xtra(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    add_effect(p, log, |trap| &mut trap.effect_xtra)
}
/// Port of `src/init.c:parse_trap_effect_yx_xtra:1773-1790`.
pub fn parse_trap_effect_yx_xtra(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_effect_coordinates(p, log, |trap| &mut trap.effect_xtra)
}
/// Port of `src/init.c:parse_trap_dice_xtra:1792-1823`.
pub fn parse_trap_dice_xtra(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_effect_dice(p, log, |trap| &mut trap.effect_xtra)
}
/// Port of `src/init.c:parse_trap_expr_xtra:1825-1872`.
pub fn parse_trap_expr_xtra(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_effect_expression(p, log, |trap| &mut trap.effect_xtra)
}
/// Port of `src/init.c:parse_trap_save_flags:1874-1891`.
pub fn parse_trap_save_flags(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    Ok(apply_flag_values(
        &mut state(p).table.records.last_mut().unwrap().save_flags,
        &OBJECT_FLAG_NAMES,
        &text,
    ))
}
/// Port of `src/init.c:parse_trap_desc:1893-1901`.
pub fn parse_trap_desc(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_text(p, log, |trap| &mut trap.text)
}
/// Port of `src/init.c:parse_trap_msg:1903-1911`.
pub fn parse_trap_msg(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_text(p, log, |trap| &mut trap.msg)
}
/// Port of `src/init.c:parse_trap_msg_good:1913-1921`.
pub fn parse_trap_msg_good(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_text(p, log, |trap| &mut trap.msg_good)
}
/// Port of `src/init.c:parse_trap_msg_bad:1923-1931`.
pub fn parse_trap_msg_bad(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_text(p, log, |trap| &mut trap.msg_bad)
}
/// Port of `src/init.c:parse_trap_msg_xtra:1933-1941`.
pub fn parse_trap_msg_xtra(
    p: &mut Parser<TrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_text(p, log, |trap| &mut trap.msg_xtra)
}
/// Port of `src/init.c:init_parse_trap:1943-1966`.
pub fn init_parse_trap<'a>(
    colors: &'a Colors,
    lookup: EffectLookupContext<'a>,
) -> Option<Parser<TrapParse<'a>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(TrapParse {
            table: TrapTable::default(),
            colors,
            lookup: Some(lookup),
        }),
    );
    parser_reg(&mut p, c"name sym name str desc", parse_trap_name);
    parser_reg(
        &mut p,
        c"graphics char glyph sym color",
        parse_trap_graphics,
    );
    parser_reg(
        &mut p,
        c"appear uint rarity uint mindepth uint maxnum",
        parse_trap_appear,
    );
    parser_reg(&mut p, c"visibility str visibility", parse_trap_visibility);
    parser_reg(&mut p, c"flags ?str flags", parse_trap_flags);
    parser_reg(
        &mut p,
        c"effect sym eff ?sym type ?int radius ?int other",
        parse_trap_effect,
    );
    parser_reg(&mut p, c"effect-yx int y int x", parse_trap_effect_yx);
    parser_reg(&mut p, c"dice str dice", parse_trap_dice);
    parser_reg(&mut p, c"expr sym name sym base str expr", parse_trap_expr);
    parser_reg(
        &mut p,
        c"effect-xtra sym eff ?sym type ?int radius ?int other",
        parse_trap_effect_xtra,
    );
    parser_reg(
        &mut p,
        c"effect-yx-xtra int y int x",
        parse_trap_effect_yx_xtra,
    );
    parser_reg(&mut p, c"dice-xtra str dice", parse_trap_dice_xtra);
    parser_reg(
        &mut p,
        c"expr-xtra sym name sym base str expr",
        parse_trap_expr_xtra,
    );
    parser_reg(&mut p, c"save str flags", parse_trap_save_flags);
    parser_reg(&mut p, c"desc str text", parse_trap_desc);
    parser_reg(&mut p, c"msg str text", parse_trap_msg);
    parser_reg(&mut p, c"msg-good str text", parse_trap_msg_good);
    parser_reg(&mut p, c"msg-bad str text", parse_trap_msg_bad);
    parser_reg(&mut p, c"msg-xtra str text", parse_trap_msg_xtra);
    Some(p)
}
/// Port of `src/init.c:run_parse_trap:1968-1970`.
pub fn run_parse_trap(
    p: &mut Parser<TrapParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"trap")
}
/// Port of `src/init.c:finish_parse_trap:1972-2006`.
pub fn finish_parse_trap(
    p: Parser<TrapParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<TrapTable, Errr> {
    let mut p = p;
    let mut table = std::mem::take(&mut state(&mut p).table);
    let count = u16::try_from(table.records.len()).map_err(|_| -1)?;
    constants.trap_max = count;
    for (index, record) in (0..count).zip(&mut table.records) {
        record.tidx = i32::from(index);
        record.next = (index + 1 < count).then_some(TrapKindId(index + 1));
    }
    table.records.push(TrapKind::default());
    parser_destroy(p);
    Ok(table)
}
/// Port of `src/init.c:cleanup_trap:2008-2023`.
pub fn cleanup_trap(data: &mut TrapTable) {
    *data = TrapTable::default();
}

/// Read trap kinds and finalize their table positions and effect storage.
pub fn load_trap(
    colors: &Colors,
    lookup: EffectLookupContext<'_>,
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<TrapTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"trap",
        || init_parse_trap(colors, lookup),
        run_parse_trap,
        context,
        |p, _| finish_parse_trap(p, constants),
    )
}
