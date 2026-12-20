#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
use super::blow_effects::findeff;
use super::blow_methods::findmeth;
use super::brand::RACE_FLAGS;
use super::datafile::{
    grab_flag, grab_name, parse_file_quit_not_found, remove_flag,
    run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::monster_spell::{SPELL_FLAGS, SPELL_NAMES};
use super::p_race::split_flag_values;
use super::parser::{
    parser_destroy, parser_getchar, parser_getint, parser_getrand, parser_getstr, parser_getsym,
    parser_getuint, parser_hasval, parser_new, parser_priv, parser_reg, parser_setpriv, Parser,
    ParserError,
};
use crate::base::bitflag::{flag_diff, flag_is_inter, flag_setall, flag_union};
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors};
use crate::base::form::{format, FormatBuffer};
use crate::base::util::{contains_only_spaces, my_stricmp, plog, string_append, Log, Quit};
use crate::game::event::EventBus;
use crate::game::message::Messages;
use crate::list::mon_spells::RSF_COUNT;
use crate::mon::spell::{create_mon_spell_mask, RST_BREATH, RST_INNATE, RST_NONE};
use crate::mon::types::{
    BlowEffect, BlowMethod, MonsterAltmsg, MonsterAltmsgId, MonsterAltmsgType, MonsterBase,
    MonsterBlow, MonsterBlowId, MonsterDrop, MonsterDropId, MonsterFriends, MonsterFriendsBase,
    MonsterFriendsBaseId, MonsterFriendsId, MonsterGroupRole, MonsterLore, MonsterMimic,
    MonsterMimicId, MonsterRace, MonsterShape, MonsterShapeId,
};
use crate::mon::util::{lookup_monster, lookup_monster_base};
use crate::obj::tval::tval_find_idx;
use crate::obj::types::ObjectKind;
use crate::obj::util::{lookup_kind, lookup_sval};
use crate::types::misc::{
    AngbandConstants, Bitflag, Errr, MonsterRaceId, ObjectKindId, RF_SIZE, RSF_SIZE,
};
use crate::types::state::VariadicArg;
use std::ffi::CStr;
use std::sync::OnceLock;

/// Data and diagnostics used by monster directives.
pub struct MonsterLookups<'a> {
    pub bases: &'a [MonsterBase],
    pub kinds: &'a [ObjectKind],
    pub methods: &'a [BlowMethod],
    pub effects: &'a [BlowEffect],
    pub colors: &'a Colors,
    pub messages: &'a mut Messages,
    pub event_bus: &'a mut EventBus,
}

/// Loaded races, their linked records and the initial lore slots.
#[derive(Default)]
pub struct MonsterTable {
    pub records: Vec<MonsterRace>,
    pub spell_messages: Vec<MonsterAltmsg>,
    pub drops: Vec<MonsterDrop>,
    pub friends: Vec<MonsterFriends>,
    pub friends_bases: Vec<MonsterFriendsBase>,
    pub mimics: Vec<MonsterMimic>,
    pub shapes: Vec<MonsterShape>,
    pub lore: Vec<MonsterLore>,
}

/// Monster records under construction and the inputs to their directives.
pub struct MonsterParse<'a> {
    pub table: MonsterTable,
    pub lookups: MonsterLookups<'a>,
    pub max_depth: i32,
    pub max_sight: i32,
    pub max_hearing: i32,
}

fn state<'p, 'a>(p: &'p mut Parser<MonsterParse<'a>>) -> &'p mut MonsterParse<'a> {
    parser_priv(p).expect("monster parser state")
}

fn current_race<'p>(p: &'p mut Parser<MonsterParse<'_>>) -> &'p mut MonsterRace {
    state(p)
        .table
        .records
        .last_mut()
        .expect("monster race record")
}

fn report(log: &mut dyn Log, template: &CStr, args: &[VariadicArg]) {
    let mut buffer = FormatBuffer::default();
    plog(log, format(&mut buffer, Some(template), args));
}

/// Port of `src/mon-init.c:parse_monster_name:1119-1126`.
pub fn parse_monster_name(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).table.records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|index| MonsterRaceId(index as u32));
    records.push(MonsterRace {
        name: Some(name),
        next,
        ..MonsterRace::default()
    });
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_base:1128-1145`.
pub fn parse_monster_base(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let bases = parse.lookups.bases;
    let base = lookup_monster_base(bases, Some(parser_getsym(p, log, c"base")?));
    let race = current_race(p);
    race.base = base;
    let Some(id) = base else {
        return Ok(ParserError::InvalidMonsterBase);
    };
    let base = &bases[id.0 as usize];
    race.d_char = base.d_char;
    flag_union(&mut race.flags, &base.flags, RF_SIZE);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_color:1159-1176`.
pub fn parse_monster_color(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let colors = parse.lookups.colors;
    let color = parser_getsym(p, log, c"color")?;
    let attr = if color.to_bytes().len() > 1 {
        color_text_to_attr(colors, color)
    } else {
        color_char_to_attr(colors, color.to_bytes_with_nul()[0] as i8)
    };
    if attr < 0 {
        return Ok(ParserError::InvalidColor);
    }
    current_race(p).d_attr = attr as u8;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_hearing:1205-1217`.
pub fn parse_monster_hearing(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let hearing = parser_getint(p, log, c"hearing")?;
    let parse = state(p);
    let scaled = hearing * parse.max_sight / 20;
    parse.table.records.last_mut().unwrap().hearing = scaled;
    parse.max_hearing = parse.max_hearing.max(scaled);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_smell:1219-1227`.
pub fn parse_monster_smell(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let smell = parser_getint(p, log, c"smell")?;
    let parse = state(p);
    parse.table.records.last_mut().unwrap().smell = smell * parse.max_sight / 20;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_depth:1247-1263`.
pub fn parse_monster_depth(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let level = parser_getint(p, log, c"level")?;
    let parse = state(p);
    let race = parse.table.records.last_mut().unwrap();
    race.level = level;
    if !(0..=parse.max_depth).contains(&level) {
        return Ok(ParserError::InvalidValue);
    }
    race.spell_power = level;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_experience:1274-1288`.
pub fn parse_monster_experience(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let mexp = parser_getint(p, log, c"mexp")?;
    let parse = state(p);
    parse.table.records.last_mut().unwrap().mexp = mexp;
    if !(0..=i32::MAX / parse.max_depth.max(1)).contains(&mexp) {
        return Ok(ParserError::InvalidValue);
    }
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_blow:1290-1324`.
pub fn parse_monster_blow(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let Some(race) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let index = race.blow.len();
    if let Some(last) = race.blow.last_mut() {
        last.next = Some(MonsterBlowId(index as u16));
    }
    race.blow.push(MonsterBlow::default());
    let methods = parse.lookups.methods;
    let effects = parse.lookups.effects;
    let Some(method) = findmeth(methods, parser_getsym(p, log, c"method")?) else {
        return Ok(ParserError::UnrecognisedBlow);
    };
    current_race(p).blow[index].method = Some(method);
    let effect = if parser_hasval(p, c"effect") {
        let Some(effect) = findeff(effects, parser_getsym(p, log, c"effect")?) else {
            return Ok(ParserError::InvalidEffect);
        };
        Some(effect)
    } else {
        findeff(effects, c"NONE")
    };
    current_race(p).blow[index].effect = effect;
    if parser_hasval(p, c"damage") {
        current_race(p).blow[index].dice = parser_getrand(p, log, c"damage")?;
    }
    Ok(ParserError::None)
}

fn set_race_flags(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
    remove: bool,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    let flags = &mut current_race(p).flags;
    let set = if remove { remove_flag } else { grab_flag };
    for flag in split_flag_values(&text) {
        if set(flags, RF_SIZE, &RACE_FLAGS, &flag) != ParserError::None {
            report(
                log,
                c"bad monster race flag: %s",
                &[VariadicArg::Text(flag)],
            );
            return Ok(ParserError::InvalidFlag);
        }
    }
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_flags:1326-1348`.
pub fn parse_monster_flags(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_race_flags(p, log, false)
}

/// Port of `src/mon-init.c:parse_monster_flags_off:1350-1372`.
pub fn parse_monster_flags_off(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_race_flags(p, log, true)
}

/// Port of `src/mon-init.c:parse_monster_desc:1374-1381`.
pub fn parse_monster_desc(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let desc = parser_getstr(p, log, c"desc")?.to_owned();
    let race = current_race(p);
    race.text = string_append(race.text.take(), Some(&desc));
    Ok(ParserError::None)
}

fn set_frequency(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut MonsterRace) -> &mut i32,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let pct = parser_getint(p, log, c"freq")?;
    if !(1..=100).contains(&pct) {
        return Ok(ParserError::InvalidSpellFreq);
    }
    *field(current_race(p)) = 100 / pct;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_innate_freq:1383-1394`.
pub fn parse_monster_innate_freq(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_frequency(p, log, |race| &mut race.freq_innate)
}

/// Port of `src/mon-init.c:parse_monster_spell_freq:1396-1407`.
pub fn parse_monster_spell_freq(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_frequency(p, log, |race| &mut race.freq_spell)
}

/// Port of `src/mon-init.c:parse_monster_spells:1418-1468`.
pub fn parse_monster_spells(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"spells")?.to_owned();
    let race = current_race(p);
    let mut result = ParserError::None;
    for flag in split_flag_values(&text) {
        if grab_flag(&mut race.spell_flags, RSF_SIZE, &SPELL_FLAGS, &flag) != ParserError::None {
            report(
                log,
                c"bad monster spell flag: %s",
                &[VariadicArg::Text(flag)],
            );
            result = ParserError::InvalidFlag;
            break;
        }
    }
    static MASKS: OnceLock<([Bitflag; RSF_SIZE], [Bitflag; RSF_SIZE])> = OnceLock::new();
    let (innate, non_innate) = MASKS.get_or_init(|| {
        let mut innate = [0; RSF_SIZE];
        let mut excluded = [0; RSF_SIZE];
        let mut non_innate = [0; RSF_SIZE];
        create_mon_spell_mask(
            &mut innate,
            &[
                VariadicArg::Signed(i64::from(RST_INNATE)),
                VariadicArg::Signed(i64::from(RST_NONE)),
            ],
        );
        create_mon_spell_mask(
            &mut excluded,
            &[
                VariadicArg::Signed(i64::from(RST_BREATH)),
                VariadicArg::Signed(i64::from(RST_INNATE)),
                VariadicArg::Signed(i64::from(RST_NONE)),
            ],
        );
        flag_setall(&mut non_innate, RSF_SIZE);
        flag_diff(&mut non_innate, &excluded, RSF_SIZE);
        (innate, non_innate)
    });
    if flag_is_inter(innate, &race.spell_flags, RSF_SIZE) && race.freq_innate == 0 {
        race.freq_innate = 4;
    }
    if flag_is_inter(non_innate, &race.spell_flags, RSF_SIZE) && race.freq_spell == 0 {
        race.freq_spell = 4;
    }
    Ok(result)
}

/// Port of `src/mon-init.c:parse_monster_glyph:1147-1157`.
pub fn parse_monster_glyph(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_race(p).d_char = parser_getchar(p, log, c"glyph")?;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_speed:1178-1185`.
pub fn parse_monster_speed(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_race(p).speed = parser_getint(p, log, c"speed")?;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_hit_points:1187-1194`.
pub fn parse_monster_hit_points(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_race(p).avg_hp = parser_getint(p, log, c"hp")?;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_light:1196-1203`.
pub fn parse_monster_light(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_race(p).light = parser_getint(p, log, c"light")?;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_armor_class:1229-1236`.
pub fn parse_monster_armor_class(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_race(p).ac = parser_getint(p, log, c"ac")?;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_sleepiness:1238-1245`.
pub fn parse_monster_sleepiness(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_race(p).sleep = parser_getint(p, log, c"sleep")?;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_rarity:1265-1272`.
pub fn parse_monster_rarity(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_race(p).rarity = parser_getint(p, log, c"rarity")?;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_spell_power:1409-1416`.
pub fn parse_monster_spell_power(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_race(p).spell_power = parser_getuint(p, log, c"power")? as i32;
    Ok(ParserError::None)
}

// src/mon-init.c:add_alternate_spell_message:1470-1485 and message hooks:1487-1533.
fn add_alternate_message(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
    kind: MonsterAltmsgType,
) -> Result<ParserError, Quit> {
    let spell = parser_getsym(p, log, c"spell")?.to_owned();
    let message = if parser_hasval(p, c"message") {
        let text = parser_getstr(p, log, c"message")?;
        if contains_only_spaces(text) {
            c"".to_owned()
        } else {
            text.to_owned()
        }
    } else {
        c"".to_owned()
    };
    let parse = state(p);
    let Some(race) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let mut index = 0;
    if grab_name(
        parse.lookups.messages,
        parse.lookups.event_bus,
        c"monster spell",
        &spell,
        &SPELL_NAMES,
        RSF_COUNT as i32,
        &mut index,
    ) != ParserError::None
    {
        return Ok(ParserError::InvalidSpellName);
    }
    let id = MonsterAltmsgId(parse.table.spell_messages.len());
    parse.table.spell_messages.push(MonsterAltmsg {
        next: race.spell_msgs,
        message: Some(message),
        msg_type: kind,
        index: index as u16,
    });
    race.spell_msgs = Some(id);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_msg_vis:1487-1501`.
pub fn parse_monster_msg_vis(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    add_alternate_message(p, log, MonsterAltmsgType::MON_ALTMSG_SEEN)
}

/// Port of `src/mon-init.c:parse_monster_msg_invis:1503-1517`.
pub fn parse_monster_msg_invis(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    add_alternate_message(p, log, MonsterAltmsgType::MON_ALTMSG_UNSEEN)
}

/// Port of `src/mon-init.c:parse_monster_msg_miss:1519-1533`.
pub fn parse_monster_msg_miss(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    add_alternate_message(p, log, MonsterAltmsgType::MON_ALTMSG_MISS)
}

fn item_indices(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<Result<(i32, i32), ParserError>, Quit> {
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(Err(ParserError::MissingRecordHeader));
    }
    let kinds = parse.lookups.kinds;
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    if tval < 0 {
        return Ok(Err(ParserError::UnrecognisedTval));
    }
    let sval = lookup_sval(kinds, tval, Some(parser_getsym(p, log, c"sval")?));
    if sval < 0 {
        return Ok(Err(ParserError::UnrecognisedSval));
    }
    Ok(Ok((tval, sval)))
}

fn item_kind(lookups: &mut MonsterLookups<'_>, tval: i32, sval: i32) -> Option<ObjectKindId> {
    lookup_kind(
        lookups.kinds,
        lookups.messages,
        lookups.event_bus,
        tval,
        sval,
    )
    .map(|kind| ObjectKindId(kind.kidx))
}

fn push_drop(table: &mut MonsterTable, mut drop: MonsterDrop) {
    let race = table.records.last_mut().unwrap();
    let id = MonsterDropId(table.drops.len());
    drop.next = race.drops;
    table.drops.push(drop);
    race.drops = Some(id);
}

/// Port of `src/mon-init.c:parse_monster_drop:1535-1565`.
pub fn parse_monster_drop(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let (tval, sval) = match item_indices(p, log)? {
        Ok(indices) => indices,
        Err(error) => return Ok(error),
    };
    let min = parser_getuint(p, log, c"min")?;
    let max = parser_getuint(p, log, c"max")?;
    if min > 99 || max > 99 {
        return Ok(ParserError::InvalidItemNumber);
    }
    let Some(kind) = item_kind(&mut state(p).lookups, tval, sval) else {
        return Ok(ParserError::UnrecognisedSval);
    };
    let chance = parser_getuint(p, log, c"chance")?;
    push_drop(
        &mut state(p).table,
        MonsterDrop {
            kind: Some(kind),
            percent_chance: chance,
            min,
            max,
            ..MonsterDrop::default()
        },
    );
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_drop_base:1567-1589`.
pub fn parse_monster_drop_base(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    if tval < 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    let min = parser_getuint(p, log, c"min")?;
    let max = parser_getuint(p, log, c"max")?;
    if min > 99 || max > 99 {
        return Ok(ParserError::InvalidItemNumber);
    }
    let chance = parser_getuint(p, log, c"chance")?;
    push_drop(
        &mut state(p).table,
        MonsterDrop {
            tval: tval as u32,
            percent_chance: chance,
            min,
            max,
            ..MonsterDrop::default()
        },
    );
    Ok(ParserError::None)
}

pub(super) fn parse_group_role<T>(
    p: &Parser<T>,
    log: &mut dyn Log,
) -> Result<Option<MonsterGroupRole>, Quit> {
    use MonsterGroupRole::{MON_GROUP_BODYGUARD, MON_GROUP_MEMBER, MON_GROUP_SERVANT};
    if !parser_hasval(p, c"role") {
        return Ok(Some(MON_GROUP_MEMBER));
    }
    let role = parser_getsym(p, log, c"role")?;
    Ok(if role == c"servant" {
        Some(MON_GROUP_SERVANT)
    } else if role == c"bodyguard" {
        Some(MON_GROUP_BODYGUARD)
    } else {
        None
    })
}

/// Port of `src/mon-init.c:parse_monster_friends:1591-1621`.
pub fn parse_monster_friends(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let number = parser_getrand(p, log, c"number")?;
    let chance = parser_getuint(p, log, c"chance")?;
    let Some(role) = parse_group_role(p, log)? else {
        return Ok(ParserError::InvalidMonsterRole);
    };
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let table = &mut state(p).table;
    let race = table.records.last_mut().unwrap();
    let id = MonsterFriendsId(table.friends.len());
    table.friends.push(MonsterFriends {
        next: race.friends,
        name: Some(name),
        race: None,
        role,
        percent_chance: chance,
        number_dice: number.dice as u32,
        number_side: number.sides as u32,
    });
    race.friends = Some(id);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_friends_base:1623-1658`.
pub fn parse_monster_friends_base(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let bases = parse.lookups.bases;
    let number = parser_getrand(p, log, c"number")?;
    let chance = parser_getuint(p, log, c"chance")?;
    let Some(base) = lookup_monster_base(bases, Some(parser_getsym(p, log, c"name")?)) else {
        return Ok(ParserError::InvalidMonsterBase);
    };
    let Some(role) = parse_group_role(p, log)? else {
        return Ok(ParserError::InvalidMonsterRole);
    };
    let table = &mut state(p).table;
    let race = table.records.last_mut().unwrap();
    let id = MonsterFriendsBaseId(table.friends_bases.len());
    table.friends_bases.push(MonsterFriendsBase {
        next: race.friends_base,
        base: Some(base),
        role,
        percent_chance: chance,
        number_dice: number.dice as u32,
        number_side: number.sides as u32,
    });
    race.friends_base = Some(id);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_mimic:1660-1683`.
pub fn parse_monster_mimic(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let (tval, sval) = match item_indices(p, log)? {
        Ok(indices) => indices,
        Err(error) => return Ok(error),
    };
    let parse = state(p);
    let Some(kind) = item_kind(&mut parse.lookups, tval, sval) else {
        return Ok(ParserError::NoKindFound);
    };
    let table = &mut parse.table;
    let race = table.records.last_mut().unwrap();
    let id = MonsterMimicId(table.mimics.len());
    table.mimics.push(MonsterMimic {
        next: race.mimic_kinds,
        kind: Some(kind),
    });
    race.mimic_kinds = Some(id);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_shape:1685-1699`.
pub fn parse_monster_shape(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let parse = state(p);
    let base = lookup_monster_base(parse.lookups.bases, Some(&name));
    let table = &mut parse.table;
    let race = table.records.last_mut().unwrap();
    let id = MonsterShapeId(table.shapes.len());
    table.shapes.push(MonsterShape {
        next: race.shapes,
        name: Some(name),
        base,
        race: None,
    });
    race.shapes = Some(id);
    race.num_shapes += 1;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_plural:1701-1718`.
pub fn parse_monster_plural(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if parser_hasval(p, c"plural") {
        let plural = parser_getstr(p, log, c"plural")?;
        let plural = (!plural.is_empty()).then(|| plural.to_owned());
        current_race(p).plural = plural;
    }
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_monster_color_cycle:1720-1738`.
pub fn parse_monster_color_cycle(
    p: &mut Parser<MonsterParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let group_empty = parser_getsym(p, log, c"group")?.is_empty();
    let cycle_empty = parser_getsym(p, log, c"cycle")?.is_empty();
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if group_empty || cycle_empty {
        return Ok(ParserError::InvalidValue);
    }
    // The visual cycle tables are loaded by the M10 UI module.
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:init_parse_monster:1740-1778`.
pub fn init_parse_monster<'a>(
    lookups: MonsterLookups<'a>,
    constants: &AngbandConstants,
) -> Option<Parser<MonsterParse<'a>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(MonsterParse {
            table: MonsterTable::default(),
            lookups,
            max_depth: i32::from(constants.max_depth),
            max_sight: i32::from(constants.max_sight),
            max_hearing: constants.max_hearing,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_monster_name);
    parser_reg(&mut p, c"plural ?str plural", parse_monster_plural);
    parser_reg(&mut p, c"base sym base", parse_monster_base);
    parser_reg(&mut p, c"glyph char glyph", parse_monster_glyph);
    parser_reg(&mut p, c"color sym color", parse_monster_color);
    parser_reg(&mut p, c"speed int speed", parse_monster_speed);
    parser_reg(&mut p, c"hit-points int hp", parse_monster_hit_points);
    parser_reg(&mut p, c"light int light", parse_monster_light);
    parser_reg(&mut p, c"hearing int hearing", parse_monster_hearing);
    parser_reg(&mut p, c"smell int smell", parse_monster_smell);
    parser_reg(&mut p, c"armor-class int ac", parse_monster_armor_class);
    parser_reg(&mut p, c"sleepiness int sleep", parse_monster_sleepiness);
    parser_reg(&mut p, c"depth int level", parse_monster_depth);
    parser_reg(&mut p, c"rarity int rarity", parse_monster_rarity);
    parser_reg(&mut p, c"experience int mexp", parse_monster_experience);
    parser_reg(
        &mut p,
        c"blow sym method ?sym effect ?rand damage",
        parse_monster_blow,
    );
    parser_reg(&mut p, c"flags ?str flags", parse_monster_flags);
    parser_reg(&mut p, c"flags-off ?str flags", parse_monster_flags_off);
    parser_reg(&mut p, c"desc str desc", parse_monster_desc);
    parser_reg(&mut p, c"innate-freq int freq", parse_monster_innate_freq);
    parser_reg(&mut p, c"spell-freq int freq", parse_monster_spell_freq);
    parser_reg(&mut p, c"spell-power uint power", parse_monster_spell_power);
    parser_reg(&mut p, c"spells str spells", parse_monster_spells);
    parser_reg(
        &mut p,
        c"message-vis sym spell ?str message",
        parse_monster_msg_vis,
    );
    parser_reg(
        &mut p,
        c"message-invis sym spell ?str message",
        parse_monster_msg_invis,
    );
    parser_reg(
        &mut p,
        c"message-miss sym spell ?str message",
        parse_monster_msg_miss,
    );
    parser_reg(
        &mut p,
        c"drop sym tval sym sval uint chance uint min uint max",
        parse_monster_drop,
    );
    parser_reg(
        &mut p,
        c"drop-base sym tval uint chance uint min uint max",
        parse_monster_drop_base,
    );
    parser_reg(
        &mut p,
        c"friends uint chance rand number sym name ?sym role",
        parse_monster_friends,
    );
    parser_reg(
        &mut p,
        c"friends-base uint chance rand number sym name ?sym role",
        parse_monster_friends_base,
    );
    parser_reg(&mut p, c"mimic sym tval sym sval", parse_monster_mimic);
    parser_reg(&mut p, c"shape str name", parse_monster_shape);
    parser_reg(
        &mut p,
        c"color-cycle sym group sym cycle",
        parse_monster_color_cycle,
    );
    Some(p)
}

/// Port of `src/mon-init.c:run_parse_monster:1780-1782`.
pub fn run_parse_monster(
    p: &mut Parser<MonsterParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"monster")
}

fn report_missing(
    log: &mut dyn Log,
    template: &CStr,
    reference: &CStr,
    race: Option<&CStr>,
    errors: &mut i32,
    limit: i32,
) -> bool {
    if limit != 0 {
        if *errors >= limit {
            return false;
        }
        *errors += 1;
    }
    report(
        log,
        template,
        &[
            VariadicArg::Text(reference.to_owned()),
            race.map_or(VariadicArg::Pointer(0), |name| {
                VariadicArg::Text(name.to_owned())
            }),
        ],
    );
    true
}

/// Port of `src/mon-init.c:finish_parse_monster:1784-1920`.
pub fn finish_parse_monster(
    p: Parser<MonsterParse<'_>>,
    constants: &mut AngbandConstants,
    error_limit: i32,
    log: &mut dyn Log,
) -> Result<MonsterTable, Errr> {
    let mut p = p;
    let parse = state(&mut p);
    constants.max_hearing = parse.max_hearing;
    let mut table = std::mem::take(&mut parse.table);
    let count = table.records.len();
    let blows = table
        .records
        .iter()
        .map(|race| race.blow.len())
        .max()
        .unwrap_or(0);
    constants.mon_blows_max = blows as u16;
    for (index, race) in table.records.iter_mut().enumerate() {
        race.ridx = index as u32;
        race.next = (index + 1 < count).then(|| MonsterRaceId(index as u32 + 1));
        race.blow.resize(blows, MonsterBlow::default());
    }
    table.records.push(MonsterRace::default());
    constants.r_max = table.records.len() as u16;

    let mut result = ParserError::None;
    let mut errors = 0;
    for race in &table.records {
        let mut next = race.friends;
        while let Some(id) = next {
            let friend = &mut table.friends[id.0];
            let name = friend.name.as_deref().expect("monster friend name");
            friend.race = if my_stricmp(name, c"same") == 0 {
                Some(MonsterRaceId(race.ridx))
            } else {
                lookup_monster(&table.records, Some(name)).map(|target| MonsterRaceId(target.ridx))
            };
            if friend.race.is_none() {
                result = ParserError::InvalidMonster;
                if !report_missing(
                    log,
                    c"Could not find friend named '%s' for monster '%s'",
                    name,
                    race.name.as_deref(),
                    &mut errors,
                    error_limit,
                ) {
                    break;
                }
            }
            friend.name = None;
            next = friend.next;
        }
        let mut next = race.shapes;
        while let Some(id) = next {
            let shape = &mut table.shapes[id.0];
            if shape.base.is_none() {
                let name = shape.name.as_deref().expect("monster shape name");
                shape.race = lookup_monster(&table.records, Some(name))
                    .map(|target| MonsterRaceId(target.ridx));
                if shape.race.is_none() {
                    result = ParserError::InvalidMonster;
                    if !report_missing(
                        log,
                        c"Could not find shape named '%s' for monster '%s'",
                        name,
                        race.name.as_deref(),
                        &mut errors,
                        error_limit,
                    ) {
                        break;
                    }
                }
            }
            shape.name = None;
            next = shape.next;
        }
    }
    table.lore = vec![
        MonsterLore {
            blows: vec![MonsterBlow::default(); blows],
            blow_known: vec![false; blows],
            ..MonsterLore::default()
        };
        table.records.len()
    ];
    parser_destroy(p);
    if result != ParserError::None {
        return Err(result as Errr);
    }
    Ok(table)
}

/// Port of `src/mon-init.c:cleanup_monster:1922-1980`.
pub fn cleanup_monster(data: &mut MonsterTable) {
    *data = MonsterTable::default();
}

/// Read the monster races with the shared file driver.
pub fn load_monsters(
    lookups: MonsterLookups<'_>,
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<MonsterTable, FileParseError> {
    let inputs = AngbandConstants {
        max_depth: constants.max_depth,
        max_sight: constants.max_sight,
        max_hearing: constants.max_hearing,
        ..AngbandConstants::default()
    };
    run_parser_with_contextual_finish(
        c"monsters",
        || init_parse_monster(lookups, &inputs),
        run_parse_monster,
        context,
        |p, context| finish_parse_monster(p, constants, context.error_limit, context.log),
    )
}
