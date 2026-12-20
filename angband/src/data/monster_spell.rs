#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
use super::datafile::{
    grab_name, parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError,
    FileParserContext,
};
use super::init::grab_effect_data;
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_getuint, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use super::shape::{bind_effect_expression, replace_effect_dice};
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors};
use crate::base::util::{string_append, Log, Quit};
use crate::game::message::message_lookup_by_name;
use crate::list::mon_spells::RSF_COUNT;
use crate::mon::types::{MonsterSpell, MonsterSpellId, MonsterSpellLevel, MonsterSpellLevelId};
use crate::obj::types::Effect;
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{EffectId, Errr};
use std::ffi::{CStr, CString};

// src/mon-init.c:r_info_spell_flags:55-61.
pub(super) const SPELL_NAMES: [&CStr; RSF_COUNT] = {
    let mut names = [c""; RSF_COUNT];
    let mut index = 0;
    macro_rules! add_spell {
        ($name:ident, $kind:expr) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => name,
                    Err(_) => panic!("spell name contains a NUL"),
                };
            index += 1;
        };
    }
    crate::list_mon_spells_entries!(add_spell);
    assert!(index == RSF_COUNT);
    names
};

pub(super) const SPELL_FLAGS: [Option<&CStr>; RSF_COUNT + 1] = {
    let mut flags = [None; RSF_COUNT + 1];
    let mut index = 0;
    while index < RSF_COUNT {
        flags[index] = Some(SPELL_NAMES[index]);
        index += 1;
    }
    flags
};

/// Loaded spells, their ordered messages at each power and their effects.
#[derive(Default)]
pub struct MonsterSpellTable {
    pub records: Vec<MonsterSpell>,
    pub head: Option<MonsterSpellId>,
    pub levels: Vec<MonsterSpellLevel>,
    pub effects: EffectStore,
}

/// Spell data under construction and the shared color and effect lookups.
pub struct MonsterSpellParse<'a> {
    pub table: MonsterSpellTable,
    pub colors: &'a Colors,
    pub lookup: Option<EffectLookupContext<'a>>,
}

fn state<'p, 'a>(p: &'p mut Parser<MonsterSpellParse<'a>>) -> &'p mut MonsterSpellParse<'a> {
    parser_priv(p).expect("monster spell parser state")
}

fn last_level(table: &MonsterSpellTable) -> Option<MonsterSpellLevelId> {
    let mut current = table.records.last()?.level?;
    while let Some(next) = table.levels[current.0].next {
        current = next;
    }
    Some(current)
}

fn last_effect(table: &MonsterSpellTable) -> Result<Option<EffectId>, ParserError> {
    let spell = table
        .records
        .last()
        .ok_or(ParserError::MissingRecordHeader)?;
    let Some(mut current) = spell.effect else {
        return Ok(None);
    };
    while let Some(next) = table
        .effects
        .effect(current)
        .expect("monster spell effect link")
        .next
    {
        current = next;
    }
    Ok(Some(current))
}

/// Port of `src/mon-init.c:parse_mon_spell_name:583-599`.
pub fn parse_mon_spell_name(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let data = state(p);
    let lookup = data.lookup.as_mut().expect("monster spell lookup context");
    let mut index = 0;
    if grab_name(
        lookup.messages,
        lookup.event_bus,
        c"monster spell",
        &name,
        &SPELL_NAMES,
        RSF_COUNT as i32,
        &mut index,
    ) != ParserError::None
    {
        return Ok(ParserError::InvalidSpellName);
    }
    let table = &mut data.table;
    let level = MonsterSpellLevelId(table.levels.len());
    table.levels.push(MonsterSpellLevel::default());
    let id = MonsterSpellId(table.records.len());
    table.records.push(MonsterSpell {
        next: table.head,
        index: index as u16,
        level: Some(level),
        ..MonsterSpell::default()
    });
    table.head = Some(id);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_mon_spell_message_type:602-616`.
pub fn parse_mon_spell_message_type(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let kind = message_lookup_by_name(parser_getsym(p, log, c"type")?);
    let Some(spell) = state(p).table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    if kind < 0 {
        return Ok(ParserError::InvalidMessage);
    }
    spell.msgt = kind;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_mon_spell_hit:618-626`.
pub fn parse_mon_spell_hit(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    state(p).table.records.last_mut().unwrap().hit = parser_getuint(p, log, c"hit")? as i32;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_mon_spell_effect:628-649`.
pub fn parse_mon_spell_effect(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let tail = match last_effect(&parse.table) {
        Err(error) => return Ok(error),
        Ok(tail) => tail,
    };
    let Some(id) = parse.table.effects.insert_effect(Effect::default()) else {
        return Ok(ParserError::OutOfBounds);
    };
    if let Some(tail) = tail {
        parse.table.effects.effect_mut(tail).unwrap().next = Some(id);
    } else {
        parse.table.records.last_mut().unwrap().effect = Some(id);
    }
    let mut lookup = parse.lookup.take().expect("monster spell lookup context");
    let mut effect = Effect::default();
    let result = grab_effect_data(p, &mut effect, &mut lookup, log);
    let parse = state(p);
    parse.lookup = Some(lookup);
    *parse.table.effects.effect_mut(id).unwrap() = effect;
    result
}

/// Port of `src/mon-init.c:parse_mon_spell_effect_yx:651-669`.
pub fn parse_mon_spell_effect_yx(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match last_effect(&state(p).table) {
        Err(error) => return Ok(error),
        Ok(None) => return Ok(ParserError::None),
        Ok(Some(id)) => id,
    };
    let y = parser_getint(p, log, c"y")?;
    let x = parser_getint(p, log, c"x")?;
    let effect = state(p).table.effects.effect_mut(id).unwrap();
    effect.y = y;
    effect.x = x;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_mon_spell_dice:671-701`.
pub fn parse_mon_spell_dice(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match last_effect(&state(p).table) {
        Err(error) => return Ok(error),
        Ok(None) => return Ok(ParserError::None),
        Ok(Some(id)) => id,
    };
    let text = parser_getstr(p, log, c"dice")?.to_owned();
    Ok(replace_effect_dice(&mut state(p).table.effects, id, &text))
}

/// Port of `src/mon-init.c:parse_mon_spell_expr:703-749`.
pub fn parse_mon_spell_expr(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let table = &state(p).table;
    let id = match last_effect(table) {
        Err(error) => return Ok(error),
        Ok(None) => return Ok(ParserError::None),
        Ok(Some(id)) => id,
    };
    let Some(dice) = table.effects.effect(id).unwrap().dice else {
        return Ok(ParserError::None);
    };
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let base = parser_getsym(p, log, c"base")?.to_owned();
    let expr = parser_getstr(p, log, c"expr")?.to_owned();
    Ok(bind_effect_expression(
        &mut state(p).table.effects,
        dice,
        &name,
        &base,
        &expr,
    ))
}

/// Port of `src/mon-init.c:parse_mon_spell_power_cutoff:751-767`.
pub fn parse_mon_spell_power_cutoff(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let Some(last) = last_level(&state(p).table) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let power = parser_getint(p, log, c"power")?;
    let levels = &mut state(p).table.levels;
    let id = MonsterSpellLevelId(levels.len());
    levels.push(MonsterSpellLevel {
        power,
        ..MonsterSpellLevel::default()
    });
    levels[last.0].next = Some(id);
    Ok(ParserError::None)
}

fn append_level_text(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut MonsterSpellLevel) -> &mut Option<CString>,
) -> Result<ParserError, Quit> {
    let Some(last) = last_level(&state(p).table) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let field = field(&mut state(p).table.levels[last.0]);
    *field = string_append(field.take(), Some(&text));
    Ok(ParserError::None)
}

fn set_level_attr(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut MonsterSpellLevel) -> &mut u8,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let colors = parse.colors;
    let color = parser_getsym(p, log, c"color")?;
    let attr = if color.to_bytes().len() > 1 {
        color_text_to_attr(colors, color)
    } else {
        color_char_to_attr(colors, color.to_bytes_with_nul()[0] as i8)
    };
    if attr < 0 {
        return Ok(ParserError::InvalidColor);
    }
    let table = &mut state(p).table;
    let last = last_level(table).expect("monster spell level");
    *field(&mut table.levels[last.0]) = attr as u8;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_mon_spell_lore_desc:769-783`.
pub fn parse_mon_spell_lore_desc(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_level_text(p, log, |level| &mut level.lore_desc)
}

/// Port of `src/mon-init.c:parse_mon_spell_lore_color:785-810`.
pub fn parse_mon_spell_lore_color(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_level_attr(p, log, |level| &mut level.lore_attr)
}

/// Port of `src/mon-init.c:parse_mon_spell_lore_color_resist:812-837`.
pub fn parse_mon_spell_lore_color_resist(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_level_attr(p, log, |level| &mut level.lore_attr_resist)
}

/// Port of `src/mon-init.c:parse_mon_spell_lore_color_immune:839-864`.
pub fn parse_mon_spell_lore_color_immune(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_level_attr(p, log, |level| &mut level.lore_attr_immune)
}

/// Port of `src/mon-init.c:parse_mon_spell_message:866-880`.
pub fn parse_mon_spell_message(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_level_text(p, log, |level| &mut level.message)
}

/// Port of `src/mon-init.c:parse_mon_spell_blind_message:882-896`.
pub fn parse_mon_spell_blind_message(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_level_text(p, log, |level| &mut level.blind_message)
}

/// Port of `src/mon-init.c:parse_mon_spell_miss_message:898-912`.
pub fn parse_mon_spell_miss_message(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_level_text(p, log, |level| &mut level.miss_message)
}

/// Port of `src/mon-init.c:parse_mon_spell_save_message:914-928`.
pub fn parse_mon_spell_save_message(
    p: &mut Parser<MonsterSpellParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_level_text(p, log, |level| &mut level.save_message)
}

/// Port of `src/mon-init.c:init_parse_mon_spell:930-950`.
pub fn init_parse_mon_spell<'a>(
    colors: &'a Colors,
    lookup: EffectLookupContext<'a>,
) -> Option<Parser<MonsterSpellParse<'a>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(MonsterSpellParse {
            table: MonsterSpellTable::default(),
            colors,
            lookup: Some(lookup),
        }),
    );
    parser_reg(&mut p, c"name str name", parse_mon_spell_name);
    parser_reg(&mut p, c"msgt sym type", parse_mon_spell_message_type);
    parser_reg(&mut p, c"hit uint hit", parse_mon_spell_hit);
    parser_reg(
        &mut p,
        c"effect sym eff ?sym type ?int radius ?int other",
        parse_mon_spell_effect,
    );
    parser_reg(&mut p, c"effect-yx int y int x", parse_mon_spell_effect_yx);
    parser_reg(&mut p, c"dice str dice", parse_mon_spell_dice);
    parser_reg(
        &mut p,
        c"expr sym name sym base str expr",
        parse_mon_spell_expr,
    );
    parser_reg(
        &mut p,
        c"power-cutoff int power",
        parse_mon_spell_power_cutoff,
    );
    parser_reg(&mut p, c"lore str text", parse_mon_spell_lore_desc);
    parser_reg(
        &mut p,
        c"lore-color-base sym color",
        parse_mon_spell_lore_color,
    );
    parser_reg(
        &mut p,
        c"lore-color-resist sym color",
        parse_mon_spell_lore_color_resist,
    );
    parser_reg(
        &mut p,
        c"lore-color-immune sym color",
        parse_mon_spell_lore_color_immune,
    );
    parser_reg(&mut p, c"message-vis str text", parse_mon_spell_message);
    parser_reg(
        &mut p,
        c"message-invis str text",
        parse_mon_spell_blind_message,
    );
    parser_reg(
        &mut p,
        c"message-miss str text",
        parse_mon_spell_miss_message,
    );
    parser_reg(
        &mut p,
        c"message-save str text",
        parse_mon_spell_save_message,
    );
    Some(p)
}

/// Port of `src/mon-init.c:run_parse_mon_spell:952-954`.
pub fn run_parse_mon_spell(
    p: &mut Parser<MonsterSpellParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"monster_spell")
}

/// Port of `src/mon-init.c:finish_parse_mon_spell:956-960`.
pub fn finish_parse_mon_spell(p: Parser<MonsterSpellParse<'_>>) -> Result<MonsterSpellTable, Errr> {
    let mut p = p;
    let table = std::mem::take(&mut state(&mut p).table);
    parser_destroy(p);
    Ok(table)
}

/// Port of `src/mon-init.c:cleanup_mon_spell:962-985`.
pub fn cleanup_mon_spell(data: &mut MonsterSpellTable) {
    *data = MonsterSpellTable::default();
}

/// Read monster spells with the shared file driver.
pub fn load_monster_spells(
    colors: &Colors,
    lookup: EffectLookupContext<'_>,
    context: &mut FileParserContext<'_>,
) -> Result<MonsterSpellTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"monster_spell",
        || init_parse_mon_spell(colors, lookup),
        run_parse_mon_spell,
        context,
        |p, _| finish_parse_mon_spell(p),
    )
}
