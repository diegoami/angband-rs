#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::curse::OBJECT_MODIFIERS;
use super::datafile::{
    grab_index_and_int, grab_int_range, grab_rand_value, parse_file_quit_not_found,
    run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::init::grab_effect_data;
use super::object_base::apply_item_flags;
use super::p_race::{split_flag_values, ELEMENT_NAMES};
use super::parser::{
    parser_destroy, parser_getchar, parser_getint, parser_getrand, parser_getstr, parser_getsym,
    parser_new, parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use super::shape::{bind_effect_expression, replace_effect_dice};
use crate::base::bitflag::flag_union;
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors};
use crate::base::util::{string_append, Log, Quit};
use crate::obj::tval::tval_find_idx;
use crate::obj::types::{
    Brand, Curse, Effect, ElementInfo, ObjectBase, ObjectBaseId, ObjectKind, Slay, KF_SIZE,
};
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, EffectId, Errr, ObjectKindId, RandomValue};
use std::ffi::{CStr, CString};

/// Item properties referenced by name in object-kind and ego-item directives.
#[derive(Clone, Copy)]
pub struct ItemPropertyLookups<'a> {
    pub brands: &'a [Brand],
    pub slays: &'a [Slay],
    pub curses: &'a [Curse],
}

/// The tables used to resolve an object kind while reading it.
pub struct ObjectKindLookups<'a> {
    pub object_bases: &'a mut [ObjectBase],
    pub colors: &'a Colors,
    pub properties: ItemPropertyLookups<'a>,
}

/// Loaded object kinds and their owned effects.
#[derive(Default)]
pub struct ObjectKindTable {
    pub records: Vec<ObjectKind>,
    pub effects: EffectStore,
}

/// Object kinds under construction and their shared lookups.
pub struct ObjectKindParse<'a> {
    pub table: ObjectKindTable,
    pub lookups: ObjectKindLookups<'a>,
    pub effect_lookup: Option<EffectLookupContext<'a>>,
}

impl ItemPropertyLookups<'_> {
    pub(super) fn brand(&self, code: &CStr) -> Option<usize> {
        self.brands
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, brand)| brand.code.as_deref() == Some(code))
            .map(|(index, _)| index)
    }

    pub(super) fn slay(&self, code: &CStr) -> Option<usize> {
        self.slays
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, slay)| slay.code.as_deref() == Some(code))
            .map(|(index, _)| index)
    }

    pub(super) fn curse(&self, name: &CStr) -> Option<usize> {
        self.curses
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, curse)| curse.name.as_deref() == Some(name))
            .map(|(index, _)| index)
    }
}

fn state<'p, 'a>(p: &'p mut Parser<ObjectKindParse<'a>>) -> &'p mut ObjectKindParse<'a> {
    parser_priv(p).expect("object kind parser state")
}

fn current_kind<'p>(p: &'p mut Parser<ObjectKindParse<'_>>) -> &'p mut ObjectKind {
    state(p)
        .table
        .records
        .last_mut()
        .expect("object kind record")
}

fn last_effect(table: &ObjectKindTable) -> Result<Option<EffectId>, ParserError> {
    let kind = table
        .records
        .last()
        .ok_or(ParserError::MissingRecordHeader)?;
    let Some(mut id) = kind.effect else {
        return Ok(None);
    };
    while let Some(next) = table
        .effects
        .effect(id)
        .expect("object kind effect link")
        .next
    {
        id = next;
    }
    Ok(Some(id))
}

/// Port of `src/obj-init.c:parse_object_name:1710-1719`.
pub fn parse_object_name(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).table.records;
    let next = records.len().checked_sub(1).map(|n| ObjectKindId(n as u32));
    records.push(ObjectKind {
        name: Some(name),
        next,
        ..ObjectKind::default()
    });
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_graphics:1721-1736`.
pub fn parse_object_graphics(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let glyph = parser_getchar(p, log, c"glyph")?;
    let color = parser_getsym(p, log, c"color")?.to_owned();
    let parse = state(p);
    let Some(kind) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let colors = parse.lookups.colors;
    kind.d_char = glyph;
    kind.d_attr = if color.as_bytes().len() > 1 {
        color_text_to_attr(colors, &color) as u8
    } else {
        color_char_to_attr(colors, color.as_bytes_with_nul()[0] as i8) as u8
    };
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_type:1738-1754`.
pub fn parse_object_type(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    if tval < 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    let parse = state(p);
    let base = &mut parse.lookups.object_bases[tval as usize];
    let kind = parse.table.records.last_mut().unwrap();
    kind.tval = tval;
    kind.base = Some(ObjectBaseId(tval));
    base.num_svals += 1;
    kind.sval = base.num_svals;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_alloc:1786-1801`.
pub fn parse_object_alloc(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let minmax = parser_getstr(p, log, c"minmax")?.to_owned();
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_kind(p).alloc_prob = parser_getint(p, log, c"common")?;
    let (mut min, mut max) = (0, 0);
    if grab_int_range(&mut min, &mut max, &minmax, Some(c"to")) != ParserError::None {
        return Ok(ParserError::InvalidAllocation);
    }
    let kind = current_kind(p);
    kind.alloc_min = min;
    kind.alloc_max = max;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_attack:1803-1815`.
pub fn parse_object_attack(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let dice = parser_getrand(p, log, c"hd")?;
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let hit = parser_getrand(p, log, c"to-h")?;
    let damage = parser_getrand(p, log, c"to-d")?;
    let kind = current_kind(p);
    kind.dd = dice.dice;
    kind.ds = dice.sides;
    kind.to_h = hit;
    kind.to_d = damage;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_armor:1817-1826`.
pub fn parse_object_armor(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let ac = parser_getint(p, log, c"ac")?;
    let bonus = parser_getrand(p, log, c"to-a")?;
    let kind = current_kind(p);
    kind.ac = ac;
    kind.to_a = bonus;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_pile:1838-1847`.
pub fn parse_object_pile(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let probability = parser_getint(p, log, c"prob")?;
    let stack = parser_getrand(p, log, c"stack")?;
    let kind = current_kind(p);
    kind.gen_mult_prob = probability;
    kind.stack_size = stack;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_flags:1849-1876`.
pub fn parse_object_flags(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    let kind = current_kind(p);
    Ok(apply_item_flags(
        &mut kind.flags,
        &mut kind.kind_flags,
        &mut kind.el_info,
        &text,
    ))
}

/// Port of `src/obj-init.c:parse_object_effect:1888-1906`.
pub fn parse_object_effect(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let previous = match last_effect(&parse.table) {
        Ok(previous) => previous,
        Err(error) => return Ok(error),
    };
    let Some(id) = parse.table.effects.insert_effect(Effect::default()) else {
        return Ok(ParserError::OutOfBounds);
    };
    if let Some(previous) = previous {
        parse.table.effects.effect_mut(previous).unwrap().next = Some(id);
    } else {
        parse.table.records.last_mut().unwrap().effect = Some(id);
    }
    let mut lookup = parse.effect_lookup.take().expect("object effect lookups");
    let mut effect = Effect::default();
    let result = grab_effect_data(p, &mut effect, &mut lookup, log);
    let parse = state(p);
    parse.effect_lookup = Some(lookup);
    *parse.table.effects.effect_mut(id).unwrap() = effect;
    result
}

/// Port of `src/obj-init.c:parse_object_effect_yx:1908-1924`.
pub fn parse_object_effect_yx(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match last_effect(&state(p).table) {
        Ok(Some(id)) => id,
        Ok(None) => return Ok(ParserError::None),
        Err(error) => return Ok(error),
    };
    let y = parser_getint(p, log, c"y")?;
    let x = parser_getint(p, log, c"x")?;
    let effect = state(p).table.effects.effect_mut(id).unwrap();
    effect.y = y;
    effect.x = x;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_dice:1926-1955`.
pub fn parse_object_dice(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match last_effect(&state(p).table) {
        Ok(Some(id)) => id,
        Ok(None) => return Ok(ParserError::None),
        Err(error) => return Ok(error),
    };
    let text = parser_getstr(p, log, c"dice")?.to_owned();
    Ok(replace_effect_dice(&mut state(p).table.effects, id, &text))
}

/// Port of `src/obj-init.c:parse_object_expr:1957-2000`.
pub fn parse_object_expr(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let table = &state(p).table;
    let id = match last_effect(table) {
        Ok(Some(id)) => id,
        Ok(None) => return Ok(ParserError::None),
        Err(error) => return Ok(error),
    };
    let Some(dice) = table.effects.effect(id).unwrap().dice else {
        return Ok(ParserError::None);
    };
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let base = parser_getsym(p, log, c"base")?.to_owned();
    let expression = parser_getstr(p, log, c"expr")?.to_owned();
    Ok(bind_effect_expression(
        &mut state(p).table.effects,
        dice,
        &name,
        &base,
        &expression,
    ))
}

fn append_text(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut ObjectKind) -> &mut Option<CString>,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let field = field(current_kind(p));
    *field = string_append(field.take(), Some(&text));
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_values:2052-2081`.
pub fn parse_object_values(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"values")?.to_owned();
    let kind = current_kind(p);
    Ok(apply_random_item_values(
        &mut kind.modifiers,
        &mut kind.el_info,
        &text,
    ))
}

// src/obj-init.c:2052-2081,2464-2496.
pub(super) fn apply_random_item_values(
    modifiers: &mut [RandomValue],
    elements: &mut [ElementInfo],
    text: &CStr,
) -> ParserError {
    for token in split_flag_values(text) {
        let modifier = grab_rand_value(modifiers, &OBJECT_MODIFIERS, &token) == ParserError::None;
        if !apply_item_resistance(elements, &token) && !modifier {
            return ParserError::InvalidValue;
        }
    }
    ParserError::None
}

pub(super) fn apply_item_resistance(elements: &mut [ElementInfo], token: &CStr) -> bool {
    let (mut value, mut index) = (0, 0);
    if grab_index_and_int(&mut value, &mut index, &ELEMENT_NAMES, c"RES_", token)
        != ParserError::None
    {
        return false;
    }
    elements[index as usize].res_level = value as i16;
    true
}

/// Port of `src/obj-init.c:parse_object_level:1756-1764`.
pub fn parse_object_level(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_kind(p).level = parser_getint(p, log, c"level")?;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_weight:1766-1774`.
pub fn parse_object_weight(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_kind(p).weight = parser_getint(p, log, c"weight")?;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_cost:1776-1784`.
pub fn parse_object_cost(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_kind(p).cost = parser_getint(p, log, c"cost")?;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_charges:1828-1836`.
pub fn parse_object_charges(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_kind(p).charge = parser_getrand(p, log, c"charges")?;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_power:1878-1886`.
pub fn parse_object_power(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_kind(p).power = parser_getint(p, log, c"power")?;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_time:2022-2030`.
pub fn parse_object_time(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_kind(p).time = parser_getrand(p, log, c"time")?;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_pval:2042-2050`.
pub fn parse_object_pval(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_kind(p).pval = parser_getrand(p, log, c"pval")?;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_msg:2002-2010`.
pub fn parse_object_msg(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_text(p, log, |kind| &mut kind.effect_msg)
}

/// Port of `src/obj-init.c:parse_object_vis_msg:2012-2020`.
pub fn parse_object_vis_msg(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_text(p, log, |kind| &mut kind.vis_msg)
}

/// Port of `src/obj-init.c:parse_object_desc:2032-2040`.
pub fn parse_object_desc(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_text(p, log, |kind| &mut kind.text)
}

/// Port of `src/obj-init.c:parse_object_slay:2083-2102`.
pub fn parse_object_slay(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let parse = state(p);
    let Some(kind) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = parse.lookups.properties.slay(&code) else {
        return Ok(ParserError::UnrecognisedSlay);
    };
    if kind.slays.is_empty() {
        kind.slays
            .resize(parse.lookups.properties.slays.len(), false);
    }
    kind.slays[index] = true;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_brand:2104-2123`.
pub fn parse_object_brand(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let parse = state(p);
    let Some(kind) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = parse.lookups.properties.brand(&code) else {
        return Ok(ParserError::UnrecognisedBrand);
    };
    if kind.brands.is_empty() {
        kind.brands
            .resize(parse.lookups.properties.brands.len(), false);
    }
    kind.brands[index] = true;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_object_curse:2125-2148`.
pub fn parse_object_curse(
    p: &mut Parser<ObjectKindParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let power = parser_getint(p, log, c"power")?;
    let parse = state(p);
    let Some(kind) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = parse.lookups.properties.curse(&name) else {
        return Ok(ParserError::UnrecognisedCurse);
    };
    if power > 0 {
        if kind.curses.is_empty() {
            kind.curses.resize(parse.lookups.properties.curses.len(), 0);
        }
        kind.curses[index] = power;
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:init_parse_object:2151-2181`.
pub fn init_parse_object<'a>(
    lookups: ObjectKindLookups<'a>,
    effects: EffectLookupContext<'a>,
) -> Option<Parser<ObjectKindParse<'a>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(ObjectKindParse {
            table: ObjectKindTable::default(),
            lookups,
            effect_lookup: Some(effects),
        }),
    );
    parser_reg(&mut p, c"name str name", parse_object_name);
    parser_reg(&mut p, c"type sym tval", parse_object_type);
    parser_reg(
        &mut p,
        c"graphics char glyph sym color",
        parse_object_graphics,
    );
    parser_reg(&mut p, c"level int level", parse_object_level);
    parser_reg(&mut p, c"weight int weight", parse_object_weight);
    parser_reg(&mut p, c"cost int cost", parse_object_cost);
    parser_reg(&mut p, c"alloc int common str minmax", parse_object_alloc);
    parser_reg(
        &mut p,
        c"attack rand hd rand to-h rand to-d",
        parse_object_attack,
    );
    parser_reg(&mut p, c"armor int ac rand to-a", parse_object_armor);
    parser_reg(&mut p, c"charges rand charges", parse_object_charges);
    parser_reg(&mut p, c"pile int prob rand stack", parse_object_pile);
    parser_reg(&mut p, c"flags str flags", parse_object_flags);
    parser_reg(&mut p, c"power int power", parse_object_power);
    parser_reg(
        &mut p,
        c"effect sym eff ?sym type ?int radius ?int other",
        parse_object_effect,
    );
    parser_reg(&mut p, c"effect-yx int y int x", parse_object_effect_yx);
    parser_reg(&mut p, c"dice str dice", parse_object_dice);
    parser_reg(
        &mut p,
        c"expr sym name sym base str expr",
        parse_object_expr,
    );
    parser_reg(&mut p, c"msg str text", parse_object_msg);
    parser_reg(&mut p, c"vis-msg str text", parse_object_vis_msg);
    parser_reg(&mut p, c"time rand time", parse_object_time);
    parser_reg(&mut p, c"pval rand pval", parse_object_pval);
    parser_reg(&mut p, c"values str values", parse_object_values);
    parser_reg(&mut p, c"desc str text", parse_object_desc);
    parser_reg(&mut p, c"slay str code", parse_object_slay);
    parser_reg(&mut p, c"brand str code", parse_object_brand);
    parser_reg(&mut p, c"curse sym name int power", parse_object_curse);
    Some(p)
}

/// Port of `src/obj-init.c:run_parse_object:2183-2185`.
pub fn run_parse_object(
    p: &mut Parser<ObjectKindParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"object")
}

/// Port of `src/obj-init.c:finish_parse_object:2187-2224`.
pub fn finish_parse_object(
    p: Parser<ObjectKindParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<ObjectKindTable, Errr> {
    let mut p = p;
    let parse = state(&mut p);
    let mut table = std::mem::take(&mut parse.table);
    let count = table.records.len();
    for (index, kind) in table.records.iter_mut().enumerate() {
        kind.kidx = index as u32;
        let base = &parse.lookups.object_bases[kind.tval as usize];
        flag_union(&mut kind.kind_flags, &base.kind_flags, KF_SIZE);
        kind.next = (index + 1 < count).then(|| ObjectKindId(index as u32 + 1));
    }
    table.records.push(ObjectKind::default());
    constants.k_max = table.records.len() as u16;
    constants.ordinary_kind_max = constants.k_max;
    parser_destroy(p);
    Ok(table)
}

/// Port of `src/obj-init.c:cleanup_object:2226-2241`.
pub fn cleanup_object(data: &mut ObjectKindTable) {
    *data = ObjectKindTable::default();
}

/// Read object kinds and their effects with the shared file driver.
pub fn load_object_kinds(
    lookups: ObjectKindLookups<'_>,
    effects: EffectLookupContext<'_>,
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<ObjectKindTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"objects",
        || init_parse_object(lookups, effects),
        run_parse_object,
        context,
        |p, _| finish_parse_object(p, constants),
    )
}
