#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
use super::brand::RACE_FLAGS;
use super::datafile::{
    grab_flag, parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError,
    FileParserContext,
};
use super::monster_spell::SPELL_FLAGS;
use super::p_race::split_flag_values;
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_getuint, parser_hasval,
    parser_new, parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors};
use crate::base::util::{Log, Quit};
use crate::mon::types::{MonsterBase, MonsterRace};
use crate::mon::util::{lookup_monster, lookup_monster_base};
use crate::types::misc::{
    AngbandConstants, Bitflag, Errr, MonsterRaceId, PitColorProfile, PitForbiddenMonster,
    PitMonsterProfile, PitProfile, PitProfileId, RF_SIZE, RSF_SIZE,
};
use std::ffi::CStr;

/// Pit profiles under construction and the tables referenced by their filters.
pub struct PitParse<'a> {
    pub records: Vec<PitProfile>,
    pub colors: &'a Colors,
    pub bases: &'a [MonsterBase],
    pub races: &'a [MonsterRace],
}

fn state<'p, 'a>(p: &'p mut Parser<PitParse<'a>>) -> &'p mut PitParse<'a> {
    parser_priv(p).expect("pit parser state")
}

/// Port of `src/mon-init.c:parse_pit_name:1995-2004`.
pub fn parse_pit_name(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|index| PitProfileId(index as u16));
    records.push(PitProfile {
        name: Some(name),
        next,
        ..PitProfile::default()
    });
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_pit_room:2006-2014`.
pub fn parse_pit_room(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    state(p).records.last_mut().unwrap().room_type = parser_getuint(p, log, c"type")? as i32;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_pit_alloc:2015-2024`.
pub fn parse_pit_alloc(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let rarity = parser_getuint(p, log, c"rarity")? as i32;
    let level = parser_getuint(p, log, c"level")? as i32;
    let pit = state(p).records.last_mut().unwrap();
    pit.rarity = rarity;
    pit.ave = level;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_pit_obj_rarity:2026-2034`.
pub fn parse_pit_obj_rarity(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    state(p).records.last_mut().unwrap().obj_rarity = parser_getuint(p, log, c"obj_rarity")? as i32;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_pit_mon_base:2036-2051`.
pub fn parse_pit_mon_base(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let bases = state(p).bases;
    let base = lookup_monster_base(bases, Some(parser_getsym(p, log, c"base")?));
    let Some(pit) = state(p).records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(base) = base else {
        return Ok(ParserError::UnrecognisedTval);
    };
    pit.bases = Some(Box::new(PitMonsterProfile {
        base: Some(base),
        next: pit.bases.take(),
    }));
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_pit_mon_ban:2053-2066`.
pub fn parse_pit_mon_ban(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let races = state(p).races;
    let race = lookup_monster(races, Some(parser_getsym(p, log, c"race")?))
        .map(|race| MonsterRaceId(race.ridx));
    let Some(pit) = state(p).records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    pit.forbidden_monsters = Some(Box::new(PitForbiddenMonster {
        race,
        next: pit.forbidden_monsters.take(),
    }));
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_pit_color:2068-2089`.
pub fn parse_pit_color(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.records.is_empty() {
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
    let pit = state(p).records.last_mut().unwrap();
    pit.colors = Some(Box::new(PitColorProfile {
        color: attr as u8,
        next: pit.colors.take(),
    }));
    Ok(ParserError::None)
}

fn set_flags<const N: usize>(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
    directive: &CStr,
    names: &[Option<&CStr>],
    field: impl FnOnce(&mut PitProfile) -> &mut [Bitflag; N],
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, directive) {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, directive)?.to_owned();
    let flags = field(state(p).records.last_mut().unwrap());
    for name in split_flag_values(&text) {
        if grab_flag(flags, N, names, &name) != ParserError::None {
            return Ok(ParserError::InvalidFlag);
        }
    }
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_pit_flags_req:2091-2112`.
pub fn parse_pit_flags_req(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_flags::<RF_SIZE>(p, log, c"flags", &RACE_FLAGS, |pit| &mut pit.flags)
}

/// Port of `src/mon-init.c:parse_pit_flags_ban:2114-2135`.
pub fn parse_pit_flags_ban(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_flags::<RF_SIZE>(p, log, c"flags", &RACE_FLAGS, |pit| {
        &mut pit.forbidden_flags
    })
}

/// Port of `src/mon-init.c:parse_pit_innate_freq:2137-2148`.
pub fn parse_pit_innate_freq(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let pct = parser_getint(p, log, c"freq")?;
    if !(1..=100).contains(&pct) {
        return Ok(ParserError::InvalidSpellFreq);
    }
    state(p).records.last_mut().unwrap().freq_innate = 100 / pct;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_pit_spell_req:2149-2170`.
pub fn parse_pit_spell_req(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_flags::<RSF_SIZE>(p, log, c"spells", &SPELL_FLAGS, |pit| &mut pit.spell_flags)
}

/// Port of `src/mon-init.c:parse_pit_spell_ban:2172-2193`.
pub fn parse_pit_spell_ban(
    p: &mut Parser<PitParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_flags::<RSF_SIZE>(p, log, c"spells", &SPELL_FLAGS, |pit| {
        &mut pit.forbidden_spell_flags
    })
}

/// Port of `src/mon-init.c:init_parse_pit:2195-2212`.
pub fn init_parse_pit<'a>(
    colors: &'a Colors,
    bases: &'a [MonsterBase],
    races: &'a [MonsterRace],
) -> Option<Parser<PitParse<'a>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(PitParse {
            records: Vec::new(),
            colors,
            bases,
            races,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_pit_name);
    parser_reg(&mut p, c"room uint type", parse_pit_room);
    parser_reg(&mut p, c"alloc uint rarity uint level", parse_pit_alloc);
    parser_reg(&mut p, c"obj-rarity uint obj_rarity", parse_pit_obj_rarity);
    parser_reg(&mut p, c"mon-base sym base", parse_pit_mon_base);
    parser_reg(&mut p, c"mon-ban sym race", parse_pit_mon_ban);
    parser_reg(&mut p, c"color sym color", parse_pit_color);
    parser_reg(&mut p, c"flags-req ?str flags", parse_pit_flags_req);
    parser_reg(&mut p, c"flags-ban ?str flags", parse_pit_flags_ban);
    parser_reg(&mut p, c"innate-freq int freq", parse_pit_innate_freq);
    parser_reg(&mut p, c"spell-req ?str spells", parse_pit_spell_req);
    parser_reg(&mut p, c"spell-ban ?str spells", parse_pit_spell_ban);
    Some(p)
}

/// Port of `src/mon-init.c:run_parse_pit:2214-2216`.
pub fn run_parse_pit(
    p: &mut Parser<PitParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"pit")
}

/// Port of `src/mon-init.c:finish_parse_pit:2218-2250`.
pub fn finish_parse_pit(
    p: Parser<PitParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<PitProfile>, Errr> {
    let mut p = p;
    let mut records = std::mem::take(&mut state(&mut p).records);
    let count = records.len();
    for (index, record) in records.iter_mut().enumerate() {
        record.pit_idx = index as i32;
        record.next = (index + 1 < count).then(|| PitProfileId(index as u16 + 1));
    }
    records.push(PitProfile::default());
    constants.pit_max = records.len() as u16;
    parser_destroy(p);
    Ok(records)
}

/// Port of `src/mon-init.c:cleanup_pits:2252-2284`.
pub fn cleanup_pits(data: &mut Vec<PitProfile>) {
    *data = Vec::new();
}

/// Read pit profiles with the shared file driver.
pub fn load_pits(
    colors: &Colors,
    bases: &[MonsterBase],
    races: &[MonsterRace],
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<Vec<PitProfile>, FileParseError> {
    run_parser_with_contextual_finish(
        c"pits",
        || init_parse_pit(colors, bases, races),
        run_parse_pit,
        context,
        |p, _| finish_parse_pit(p, constants),
    )
}
