#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    grab_int_range, parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError,
    FileParserContext,
};
use super::init::grab_effect_data;
use super::option::{option_name, option_type};
use super::p_race::{
    apply_flag_values, split_flag_values, OBJECT_FLAG_NAMES, PLAYER_FLAG_NAMES, SKILL_DEVICE,
    SKILL_DIGGING, SKILL_DISARM_MAGIC, SKILL_DISARM_PHYS, SKILL_SAVE, SKILL_SEARCH, SKILL_STEALTH,
    SKILL_TO_HIT_BOW, SKILL_TO_HIT_MELEE, SKILL_TO_HIT_THROW,
};
use super::parser::{
    parser_destroy, parser_getchar, parser_getint, parser_getstr, parser_getsym, parser_getuint,
    parser_hasval, parser_new, parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use super::shape::{bind_effect_expression, replace_effect_dice};
use crate::base::bitflag::{flag_on, flag_union};
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors, COLOUR_RED};
use crate::base::util::{string_append, Log, Quit};
use crate::list::kind_flags::KF_GOOD;
use crate::list::stats::{STAT_CON, STAT_DEX, STAT_INT, STAT_STR, STAT_WIS};
use crate::obj::tval::tval_find_idx;
use crate::obj::types::{
    Effect, ObjectBase, ObjectBaseId, ObjectKind, ELEM_BASE_MAX, ELEM_BASE_MIN, EL_INFO_IGNORE,
    KF_SIZE,
};
use crate::obj::util::{lookup_kind, lookup_sval};
use crate::player::lookup_realm;
use crate::player::types::{
    ClassBook, ClassSpell, MagicRealm, PlayerClass, PlayerClassId, StartItem, StartItemId,
};
use crate::rules::effects::{EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, Bitflag, EffectId, Errr};
use crate::types::option::{OPT_MAX, OP_BIRTH};
use std::ffi::CStr;

/// The loaded classes and their owned equipment lists and spell effects.
#[derive(Default)]
pub struct ClassTable {
    pub records: Vec<PlayerClass>,
    pub start_items: Vec<StartItem>,
    pub effects: EffectStore,
}

/// The loaded tables and constants used to resolve and register books.
pub struct ClassLookups<'a> {
    pub constants: &'a mut AngbandConstants,
    pub object_bases: &'a mut [ObjectBase],
    pub object_kinds: &'a mut Vec<ObjectKind>,
    pub realms: &'a [MagicRealm],
    pub colors: &'a Colors,
}

/// The class records under construction, including the directive limits.
pub struct ClassParse<'a> {
    pub table: ClassTable,
    pub lookups: ClassLookups<'a>,
    pub effect_lookup: Option<EffectLookupContext<'a>>,
    pub class_max_books: i32,
    pub book_max_spells: i32,
}

fn state<'p, 'a>(p: &'p mut Parser<ClassParse<'a>>) -> &'p mut ClassParse<'a> {
    parser_priv(p).expect("class parser state")
}

fn current_class<'p>(p: &'p mut Parser<ClassParse<'_>>) -> Option<&'p mut PlayerClass> {
    state(p).table.records.last_mut()
}

fn current_spell(table: &mut ClassTable) -> Option<&mut ClassSpell> {
    table
        .records
        .last_mut()?
        .magic
        .books
        .last_mut()?
        .spells
        .last_mut()
}

fn last_effect(table: &mut ClassTable) -> Result<Option<EffectId>, ParserError> {
    let mut id = current_spell(table)
        .ok_or(ParserError::MissingRecordHeader)?
        .effect;
    while let Some(next) = id.and_then(|id| table.effects.effect(id).expect("spell effect").next) {
        id = Some(next);
    }
    Ok(id)
}

fn parse_skill(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
    index: usize,
) -> Result<ParserError, Quit> {
    if current_class(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let base = parser_getint(p, log, c"base")?;
    let incr = parser_getint(p, log, c"incr")?;
    let class = current_class(p).unwrap();
    class.c_skills[index] = base;
    class.x_skills[index] = incr;
    Ok(ParserError::None)
}

fn parse_class_number(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
    token: &CStr,
    field: impl FnOnce(&mut PlayerClass) -> &mut i32,
) -> Result<ParserError, Quit> {
    if current_class(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    *field(current_class(p).unwrap()) = parser_getint(p, log, token)?;
    Ok(ParserError::None)
}

fn parse_class_flags(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
    names: &[Option<&CStr>],
    field: impl FnOnce(&mut PlayerClass) -> &mut [Bitflag],
) -> Result<ParserError, Quit> {
    if current_class(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let flags = parser_getstr(p, log, c"flags")?.to_owned();
    Ok(apply_flag_values(
        field(current_class(p).unwrap()),
        names,
        &flags,
    ))
}

/// Resolve a named option with zero reserved (src/init.c:lookup_option:3581-3594).
fn lookup_option(name: &CStr) -> i32 {
    (1..OPT_MAX as i32)
        .find(|&index| option_name(index) == Some(name))
        .unwrap_or(0)
}

/// Reuse a named book or add its object kind (src/init.c:write_book_kind:208-277).
fn write_book_kind(
    book: &mut ClassBook,
    name: &CStr,
    lookups: &mut ClassLookups<'_>,
) -> ParserError {
    if let Some(kind) = lookups
        .object_kinds
        .iter()
        .take(usize::from(lookups.constants.k_max))
        .find(|kind| kind.name.as_deref() == Some(name))
    {
        book.sval = kind.sval;
        return ParserError::None;
    }
    lookups.constants.k_max = lookups.constants.k_max.wrapping_add(1);
    lookups.constants.ordinary_kind_max = lookups.constants.ordinary_kind_max.wrapping_add(1);
    let index = usize::from(lookups.constants.k_max - 1);
    if index >= lookups.object_kinds.len() {
        lookups
            .object_kinds
            .resize_with(index + 1, ObjectKind::default);
    }
    let kind = &mut lookups.object_kinds[index];
    *kind = ObjectKind {
        name: Some(name.to_owned()),
        kidx: index as u32,
        tval: book.tval,
        base: Some(ObjectBaseId(book.tval)),
        ..ObjectKind::default()
    };
    let Some(base) = lookups
        .object_bases
        .iter_mut()
        .find(|base| base.tval == book.tval)
    else {
        return ParserError::Internal;
    };
    base.num_svals += 1;
    kind.sval = base.num_svals;
    book.sval = kind.sval;
    kind.d_char = '*' as i32;
    kind.d_attr = COLOUR_RED;
    kind.dd = 1;
    kind.ds = 1;
    kind.weight = 30;
    flag_union(&mut kind.kind_flags, &base.kind_flags, KF_SIZE);
    if book.dungeon {
        for element in &mut kind.el_info[ELEM_BASE_MIN as usize..ELEM_BASE_MAX as usize] {
            element.flags |= EL_INFO_IGNORE as u8;
        }
        flag_on(&mut kind.kind_flags, KF_SIZE, KF_GOOD);
    }
    ParserError::None
}

fn book_kind<'p>(parse: &'p mut ClassParse<'_>) -> Option<&'p mut ObjectKind> {
    let book = parse.table.records.last()?.magic.books.last()?;
    let kinds = &mut parse.lookups.object_kinds;
    let effects = parse.effect_lookup.as_mut().expect("class lookup context");
    let kind = lookup_kind(
        kinds,
        effects.messages,
        effects.event_bus,
        book.tval,
        book.sval,
    )
    .expect("class book kind");
    let index = kinds
        .iter()
        .position(|candidate| std::ptr::eq(candidate, kind))
        .expect("book from the object kind table");
    Some(&mut kinds[index])
}

/// Port of `src/init.c:parse_class_name:3406-3413`.
pub fn parse_class_name(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let parse = state(p);
    let records = &mut parse.table.records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|index| PlayerClassId(index as u32));
    records.push(PlayerClass {
        name: Some(name),
        next,
        ..PlayerClass::default()
    });
    parse.class_max_books = 0;
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_class_stats:3415-3427`.
pub fn parse_class_stats(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_class(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    for (index, token) in [
        (STAT_STR, c"str"),
        (STAT_INT, c"int"),
        (STAT_WIS, c"wis"),
        (STAT_DEX, c"dex"),
        (STAT_CON, c"con"),
    ] {
        let value = parser_getint(p, log, token)?;
        current_class(p).unwrap().c_adj[index as usize] = value;
    }
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_class_skill_disarm_phys:3429-3436`.
pub fn parse_class_skill_disarm_phys(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_skill(p, log, SKILL_DISARM_PHYS)
}

/// Port of `src/init.c:parse_class_skill_disarm_magic:3438-3445`.
pub fn parse_class_skill_disarm_magic(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_skill(p, log, SKILL_DISARM_MAGIC)
}

/// Port of `src/init.c:parse_class_skill_device:3447-3454`.
pub fn parse_class_skill_device(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_skill(p, log, SKILL_DEVICE)
}

/// Port of `src/init.c:parse_class_skill_save:3456-3463`.
pub fn parse_class_skill_save(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_skill(p, log, SKILL_SAVE)
}

/// Port of `src/init.c:parse_class_skill_stealth:3465-3472`.
pub fn parse_class_skill_stealth(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_skill(p, log, SKILL_STEALTH)
}

/// Port of `src/init.c:parse_class_skill_search:3474-3481`.
pub fn parse_class_skill_search(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_skill(p, log, SKILL_SEARCH)
}

/// Port of `src/init.c:parse_class_skill_melee:3483-3490`.
pub fn parse_class_skill_melee(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_skill(p, log, SKILL_TO_HIT_MELEE)
}

/// Port of `src/init.c:parse_class_skill_shoot:3492-3499`.
pub fn parse_class_skill_shoot(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_skill(p, log, SKILL_TO_HIT_BOW)
}

/// Port of `src/init.c:parse_class_skill_throw:3501-3508`.
pub fn parse_class_skill_throw(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_skill(p, log, SKILL_TO_HIT_THROW)
}

/// Port of `src/init.c:parse_class_skill_dig:3510-3517`.
pub fn parse_class_skill_dig(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_skill(p, log, SKILL_DIGGING)
}

/// Port of `src/init.c:parse_class_hitdie:3519-3526`.
pub fn parse_class_hitdie(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_class_number(p, log, c"mhp", |class| &mut class.c_mhp)
}

/// Port of `src/init.c:parse_class_exp:3528-3535`.
pub fn parse_class_exp(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_class_number(p, log, c"exp", |class| &mut class.c_exp)
}

/// Port of `src/init.c:parse_class_max_attacks:3537-3544`.
pub fn parse_class_max_attacks(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_class_number(p, log, c"max-attacks", |class| &mut class.max_attacks)
}

/// Port of `src/init.c:parse_class_min_weight:3546-3553`.
pub fn parse_class_min_weight(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_class_number(p, log, c"min-weight", |class| &mut class.min_weight)
}

/// Port of `src/init.c:parse_class_str_mult:3555-3562`.
pub fn parse_class_str_mult(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_class_number(p, log, c"att-multiply", |class| &mut class.att_multiply)
}

/// Port of `src/init.c:parse_class_title:3564-3579`.
pub fn parse_class_title(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let Some(class) = current_class(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = class.title.iter().position(Option::is_none) else {
        return Ok(ParserError::TooManyEntries);
    };
    let title = parser_getstr(p, log, c"title")?.to_owned();
    current_class(p).unwrap().title[index] = Some(title);
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_class_equip:3596-3669`.
pub fn parse_class_equip(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_class(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    if tval < 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    let name = parser_getsym(p, log, c"sval")?.to_owned();
    let sval = lookup_sval(state(p).lookups.object_kinds, tval, Some(&name));
    if sval < 0 {
        return Ok(ParserError::UnrecognisedSval);
    }
    let options = parser_getsym(p, log, c"eopts")?;
    let mut eopts = Vec::new();
    for token in split_flag_values(options) {
        let negated = token.to_bytes().starts_with(b"NOT-");
        let name = if negated {
            CStr::from_bytes_with_nul(&token.to_bytes_with_nul()[4..]).expect("option name")
        } else {
            &token
        };
        let index = lookup_option(name);
        if index > 0 && option_type(index) == OP_BIRTH {
            eopts.push(if negated { -index } else { index });
        } else if name != c"none" {
            return Ok(ParserError::InvalidOption);
        }
    }
    if !eopts.is_empty() {
        eopts.push(0);
    }
    let min = parser_getuint(p, log, c"min")? as i32;
    let max = parser_getuint(p, log, c"max")? as i32;
    if min > 99 || max > 99 {
        return Ok(ParserError::InvalidItemNumber);
    }
    let table = &mut state(p).table;
    let class = table.records.last_mut().unwrap();
    let next = class.start_items;
    class.start_items = Some(StartItemId(table.start_items.len()));
    table.start_items.push(StartItem {
        tval,
        sval,
        min,
        max,
        eopts,
        next,
    });
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_class_obj_flags:3671-3690`.
pub fn parse_class_obj_flags(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_class_flags(p, log, &OBJECT_FLAG_NAMES, |class| &mut class.flags)
}

/// Port of `src/init.c:parse_class_play_flags:3692-3711`.
pub fn parse_class_play_flags(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_class_flags(p, log, &PLAYER_FLAG_NAMES, |class| &mut class.pflags)
}

/// Port of `src/init.c:parse_class_magic:3713-3730`.
pub fn parse_class_magic(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if parse.class_max_books != 0 {
        return Ok(ParserError::RepeatedDirective);
    }
    let first = parser_getuint(p, log, c"first")? as i32;
    let weight = parser_getuint(p, log, c"weight")? as i32;
    let books = parser_getuint(p, log, c"books")? as i32;
    let parse = state(p);
    let magic = &mut parse.table.records.last_mut().unwrap().magic;
    magic.spell_first = first;
    magic.spell_weight = weight;
    parse.class_max_books = books;
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_class_book:3732-3772`.
pub fn parse_class_book(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_class(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    if tval < 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    let parse = state(p);
    if parse.table.records.last().unwrap().magic.num_books >= parse.class_max_books {
        return Ok(ParserError::TooManyEntries);
    }
    let dungeon = parser_getsym(p, log, c"quality")? == c"dungeon";
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let mut book = ClassBook {
        tval,
        dungeon,
        ..ClassBook::default()
    };
    let _ = write_book_kind(&mut book, &name, &mut state(p).lookups);
    let spells = parser_getuint(p, log, c"spells")? as i32;
    let realm = parser_getstr(p, log, c"realm")?.to_owned();
    let parse = state(p);
    parse.book_max_spells = spells;
    book.realm = Some(lookup_realm(parse.lookups.realms, log, Some(&realm))?);
    let magic = &mut parse.table.records.last_mut().unwrap().magic;
    magic.books.push(book);
    magic.num_books += 1;
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_class_book_graphics:3774-3803`.
pub fn parse_class_book_graphics(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let glyph = parser_getchar(p, log, c"glyph")?;
    let color = parser_getsym(p, log, c"color")?.to_owned();
    let parse = state(p);
    let colors = parse.lookups.colors;
    let Some(kind) = book_kind(parse) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    kind.d_char = glyph;
    kind.d_attr = if color.to_bytes().len() > 1 {
        color_text_to_attr(colors, &color) as u8
    } else {
        color_char_to_attr(colors, color.to_bytes_with_nul()[0] as i8) as u8
    };
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_class_book_properties:3805-3838`.
pub fn parse_class_book_properties(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_class(p).is_none_or(|class| class.magic.books.is_empty()) {
        return Ok(ParserError::MissingRecordHeader);
    }
    let cost = parser_getint(p, log, c"cost")?;
    let probability = parser_getint(p, log, c"common")?;
    let minmax = parser_getstr(p, log, c"minmax")?.to_owned();
    let kind = book_kind(state(p)).unwrap();
    kind.cost = cost;
    kind.alloc_prob = probability;
    let (mut min, mut max) = (0, 0);
    if grab_int_range(&mut min, &mut max, &minmax, Some(c"to")) != ParserError::None {
        return Ok(ParserError::InvalidAllocation);
    }
    kind.level = min;
    kind.alloc_min = min;
    kind.alloc_max = max;
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_class_spell:3840-3898`.
pub fn parse_class_spell(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let Some(class) = parse.table.records.last() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(book) = class.magic.books.last() else {
        return Ok(ParserError::TooManyEntries);
    };
    if book.num_spells >= parse.book_max_spells {
        return Ok(ParserError::TooManyEntries);
    }
    let level = parser_getint(p, log, c"level")?;
    if level < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let exp = parser_getint(p, log, c"exp")?;
    if exp < 0 || exp > i32::MAX / level.max(1) {
        return Ok(ParserError::InvalidValue);
    }
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let mana = parser_getint(p, log, c"mana")?;
    let fail = parser_getint(p, log, c"fail")?;
    let magic = &mut current_class(p).unwrap().magic;
    let book = magic.books.last_mut().unwrap();
    book.spells.push(ClassSpell {
        realm: book.realm,
        name: Some(name),
        sidx: magic.total_spells,
        bidx: magic.num_books - 1,
        slevel: level,
        smana: mana,
        sfail: fail,
        sexp: exp,
        ..ClassSpell::default()
    });
    magic.total_spells += 1;
    book.num_spells += 1;
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_class_effect:3900-3935`.
pub fn parse_class_effect(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let previous = match last_effect(&mut parse.table) {
        Ok(previous) => previous,
        Err(error) => return Ok(error),
    };
    let Some(id) = parse.table.effects.insert_effect(Effect::default()) else {
        return Ok(ParserError::OutOfBounds);
    };
    if let Some(previous) = previous {
        parse.table.effects.effect_mut(previous).unwrap().next = Some(id);
    } else {
        current_spell(&mut parse.table).unwrap().effect = Some(id);
    }
    let mut lookup = parse.effect_lookup.take().expect("class effect lookups");
    let mut effect = Effect::default();
    let result = grab_effect_data(p, &mut effect, &mut lookup, log);
    let parse = state(p);
    parse.effect_lookup = Some(lookup);
    *parse.table.effects.effect_mut(id).unwrap() = effect;
    result
}

/// Port of `src/init.c:parse_class_effect_yx:3937-3971`.
pub fn parse_class_effect_yx(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match last_effect(&mut state(p).table) {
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

/// Port of `src/init.c:parse_class_dice:3973-4021`.
pub fn parse_class_dice(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match last_effect(&mut state(p).table) {
        Ok(Some(id)) => id,
        Ok(None) => return Ok(ParserError::None),
        Err(error) => return Ok(error),
    };
    let text = parser_getstr(p, log, c"dice")?.to_owned();
    Ok(replace_effect_dice(&mut state(p).table.effects, id, &text))
}

/// Port of `src/init.c:parse_class_expr:4023-4087`.
pub fn parse_class_expr(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let table = &mut state(p).table;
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

/// Port of `src/init.c:parse_class_effect_msg:4089-4122`.
pub fn parse_class_effect_msg(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match last_effect(&mut state(p).table) {
        Ok(Some(id)) => id,
        Ok(None) => return Ok(ParserError::None),
        Err(error) => return Ok(error),
    };
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let effect = state(p).table.effects.effect_mut(id).unwrap();
    effect.msg = string_append(effect.msg.take(), Some(&text));
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_class_desc:4124-4149`.
pub fn parse_class_desc(
    p: &mut Parser<ClassParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_spell(&mut state(p).table).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"desc")?.to_owned();
    let spell = current_spell(&mut state(p).table).unwrap();
    spell.text = string_append(spell.text.take(), Some(&text));
    Ok(ParserError::None)
}

/// Port of `src/init.c:init_parse_class:4151-4195`.
pub fn init_parse_class<'a>(
    lookups: ClassLookups<'a>,
    effect_lookup: EffectLookupContext<'a>,
) -> Option<Parser<ClassParse<'a>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(ClassParse {
            table: ClassTable::default(),
            lookups,
            effect_lookup: Some(effect_lookup),
            class_max_books: 0,
            book_max_spells: 0,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_class_name);
    parser_reg(
        &mut p,
        c"stats int str int int int wis int dex int con",
        parse_class_stats,
    );
    parser_reg(
        &mut p,
        c"skill-disarm-phys int base int incr",
        parse_class_skill_disarm_phys,
    );
    parser_reg(
        &mut p,
        c"skill-disarm-magic int base int incr",
        parse_class_skill_disarm_magic,
    );
    parser_reg(
        &mut p,
        c"skill-device int base int incr",
        parse_class_skill_device,
    );
    parser_reg(
        &mut p,
        c"skill-save int base int incr",
        parse_class_skill_save,
    );
    parser_reg(
        &mut p,
        c"skill-stealth int base int incr",
        parse_class_skill_stealth,
    );
    parser_reg(
        &mut p,
        c"skill-search int base int incr",
        parse_class_skill_search,
    );
    parser_reg(
        &mut p,
        c"skill-melee int base int incr",
        parse_class_skill_melee,
    );
    parser_reg(
        &mut p,
        c"skill-shoot int base int incr",
        parse_class_skill_shoot,
    );
    parser_reg(
        &mut p,
        c"skill-throw int base int incr",
        parse_class_skill_throw,
    );
    parser_reg(
        &mut p,
        c"skill-dig int base int incr",
        parse_class_skill_dig,
    );
    parser_reg(&mut p, c"hitdie int mhp", parse_class_hitdie);
    parser_reg(&mut p, c"exp int exp", parse_class_exp);
    parser_reg(
        &mut p,
        c"max-attacks int max-attacks",
        parse_class_max_attacks,
    );
    parser_reg(&mut p, c"min-weight int min-weight", parse_class_min_weight);
    parser_reg(
        &mut p,
        c"strength-multiplier int att-multiply",
        parse_class_str_mult,
    );
    parser_reg(&mut p, c"title str title", parse_class_title);
    parser_reg(
        &mut p,
        c"equip sym tval sym sval uint min uint max sym eopts",
        parse_class_equip,
    );
    parser_reg(&mut p, c"obj-flags ?str flags", parse_class_obj_flags);
    parser_reg(&mut p, c"player-flags ?str flags", parse_class_play_flags);
    parser_reg(
        &mut p,
        c"magic uint first uint weight uint books",
        parse_class_magic,
    );
    parser_reg(
        &mut p,
        c"book sym tval sym quality sym name uint spells str realm",
        parse_class_book,
    );
    parser_reg(
        &mut p,
        c"book-graphics char glyph sym color",
        parse_class_book_graphics,
    );
    parser_reg(
        &mut p,
        c"book-properties int cost int common str minmax",
        parse_class_book_properties,
    );
    parser_reg(
        &mut p,
        c"spell sym name int level int mana int fail int exp",
        parse_class_spell,
    );
    parser_reg(
        &mut p,
        c"effect sym eff ?sym type ?int radius ?int other",
        parse_class_effect,
    );
    parser_reg(&mut p, c"effect-yx int y int x", parse_class_effect_yx);
    parser_reg(&mut p, c"dice str dice", parse_class_dice);
    parser_reg(&mut p, c"expr sym name sym base str expr", parse_class_expr);
    parser_reg(&mut p, c"effect-msg str text", parse_class_effect_msg);
    parser_reg(&mut p, c"desc str desc", parse_class_desc);
    Some(p)
}

/// Port of `src/init.c:run_parse_class:4197-4199`.
pub fn run_parse_class(
    p: &mut Parser<ClassParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"class")
}

/// Port of `src/init.c:finish_parse_class:4201-4212`.
pub fn finish_parse_class(p: Parser<ClassParse<'_>>) -> Result<ClassTable, Errr> {
    let mut p = p;
    let mut table = std::mem::take(&mut state(&mut p).table);
    let count = table.records.len();
    table.records.reverse();
    for (index, class) in table.records.iter_mut().enumerate() {
        class.cidx = (count - index - 1) as u32;
        class.next = (index + 1 < count).then_some(PlayerClassId((index + 1) as u32));
    }
    parser_destroy(p);
    Ok(table)
}

/// Port of `src/init.c:cleanup_class:4214-4250`.
pub fn cleanup_class(data: &mut ClassTable) {
    *data = ClassTable::default();
}

/// Read classes, starting equipment, books and spell effects from the data directory.
pub fn load_classes(
    lookups: ClassLookups<'_>,
    effects: EffectLookupContext<'_>,
    context: &mut FileParserContext<'_>,
) -> Result<ClassTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"player classes",
        || init_parse_class(lookups, effects),
        run_parse_class,
        context,
        |p, _| finish_parse_class(p),
    )
}
