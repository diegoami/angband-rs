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
use super::history::{findchart, HistoryTable};
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getuint, parser_hasval, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::util::{Log, Quit};
use crate::list::elements::ELEM_COUNT;
use crate::list::object_flags::OF_COUNT;
use crate::list::player_flags::PF_COUNT;
use crate::list::stats::{STAT_CON, STAT_DEX, STAT_INT, STAT_STR, STAT_WIS};
use crate::player::types::{PlayerRace, PlayerRaceId};
use crate::types::misc::{Bitflag, Errr};
use std::ffi::{CStr, CString};

/// Player races under construction and their previously loaded history graph.
pub struct RaceParse<'a> {
    pub records: Vec<PlayerRace>,
    pub histories: &'a HistoryTable,
}

// src/player.h:115-131.
pub(super) const SKILL_DISARM_PHYS: usize = 0;
pub(super) const SKILL_DISARM_MAGIC: usize = 1;
pub(super) const SKILL_DEVICE: usize = 2;
pub(super) const SKILL_SAVE: usize = 3;
pub(super) const SKILL_SEARCH: usize = 4;
pub(super) const SKILL_STEALTH: usize = 5;
pub(super) const SKILL_TO_HIT_MELEE: usize = 6;
pub(super) const SKILL_TO_HIT_BOW: usize = 7;
pub(super) const SKILL_TO_HIT_THROW: usize = 8;
pub(super) const SKILL_DIGGING: usize = 9;

// src/init.c:list_obj_flag_names:110-116.
pub(super) const OBJECT_FLAG_NAMES: [Option<&CStr>; OF_COUNT + 2] = {
    let mut names = [None; OF_COUNT + 2];
    names[0] = Some(c"NONE");
    let mut index = 1;
    macro_rules! add_flag {
        ($name:ident, $label:literal) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("object flag contains a null byte"),
                };
            index += 1;
        };
    }
    crate::list_object_flags_entries!(add_flag);
    assert!(index == OF_COUNT + 1);
    names
};

// src/init.c:player_info_flags:167-174.
pub(super) const PLAYER_FLAG_NAMES: [Option<&CStr>; PF_COUNT + 1] = {
    let mut names = [None; PF_COUNT + 1];
    let mut index = 0;
    macro_rules! add_flag {
        ($name:ident) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("player flag contains a null byte"),
                };
            index += 1;
        };
    }
    crate::list_player_flags_entries!(add_flag);
    assert!(index == PF_COUNT);
    names
};

// src/init.c:list_element_names:128-134.
pub(super) const ELEMENT_NAMES: [Option<&CStr>; ELEM_COUNT + 1] = {
    let mut names = [None; ELEM_COUNT + 1];
    let mut index = 0;
    macro_rules! add_element {
        ($name:ident) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("element code contains a null byte"),
                };
            index += 1;
        };
    }
    crate::list_elements_entries!(add_element);
    assert!(index == ELEM_COUNT);
    names
};

fn current_race<'p>(p: &'p mut Parser<RaceParse<'_>>) -> Option<&'p mut PlayerRace> {
    parser_priv(p)?.records.last_mut()
}

fn parse_race_scalar(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
    key: &CStr,
    field: impl FnOnce(&mut PlayerRace) -> &mut i32,
) -> Result<ParserError, Quit> {
    if current_race(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getint(p, log, key)?;
    *field(current_race(p).unwrap()) = value;
    Ok(ParserError::None)
}

fn parse_race_range(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
    base_key: &CStr,
    mod_key: &CStr,
    fields: impl FnOnce(&mut PlayerRace) -> (&mut i32, &mut i32),
) -> Result<ParserError, Quit> {
    if current_race(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let base_value = parser_getint(p, log, base_key)?;
    let mod_value = parser_getint(p, log, mod_key)?;
    let (base, modifier) = fields(current_race(p).unwrap());
    *base = base_value;
    *modifier = mod_value;
    Ok(ParserError::None)
}

pub(super) fn split_flag_values(text: &CStr) -> impl Iterator<Item = CString> + '_ {
    text.to_bytes()
        .split(|&byte| matches!(byte, b' ' | b'|'))
        .filter(|token| !token.is_empty())
        .map(|token| CString::new(token).expect("token came from a C string"))
}

pub(super) fn apply_flag_values(
    flags: &mut [Bitflag],
    names: &[Option<&CStr>],
    text: &CStr,
) -> ParserError {
    for token in split_flag_values(text) {
        if grab_flag(flags, flags.len(), names, &token) != ParserError::None {
            return ParserError::InvalidFlag;
        }
    }
    ParserError::None
}

fn parse_race_flags(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
    names: &[Option<&CStr>],
    flags: impl FnOnce(&mut PlayerRace) -> &mut [Bitflag],
) -> Result<ParserError, Quit> {
    if current_race(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    Ok(apply_flag_values(
        flags(current_race(p).unwrap()),
        names,
        &text,
    ))
}

/// ------------------------------------------------------------------------
/// Initialize player races
/// ------------------------------------------------------------------------
/// Port of `src/init.c:parse_p_race_name:2608-2618`.
pub fn parse_p_race_name(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut parser_priv(p).expect("race parser state").records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|id| PlayerRaceId(id as u32));
    records.push(PlayerRace {
        name: Some(name),
        next,
        ..PlayerRace::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_p_race_stats:2620-2630`.
pub fn parse_p_race_stats(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_race(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    for (index, key) in [
        (STAT_STR, c"str"),
        (STAT_DEX, c"dex"),
        (STAT_CON, c"con"),
        (STAT_INT, c"int"),
        (STAT_WIS, c"wis"),
    ] {
        let value = parser_getint(p, log, key)?;
        current_race(p).unwrap().r_adj[index as usize] = value;
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_p_race_skill_disarm_phys:2632-2638`.
pub fn parse_p_race_skill_disarm_phys(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"disarm", |race| {
        &mut race.r_skills[SKILL_DISARM_PHYS]
    })
}
/// Port of `src/init.c:parse_p_race_skill_disarm_magic:2640-2646`.
pub fn parse_p_race_skill_disarm_magic(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"disarm", |race| {
        &mut race.r_skills[SKILL_DISARM_MAGIC]
    })
}
/// Port of `src/init.c:parse_p_race_skill_device:2648-2654`.
pub fn parse_p_race_skill_device(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"device", |race| &mut race.r_skills[SKILL_DEVICE])
}
/// Port of `src/init.c:parse_p_race_skill_save:2656-2662`.
pub fn parse_p_race_skill_save(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"save", |race| &mut race.r_skills[SKILL_SAVE])
}
/// Port of `src/init.c:parse_p_race_skill_stealth:2664-2670`.
pub fn parse_p_race_skill_stealth(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"stealth", |race| &mut race.r_skills[SKILL_STEALTH])
}
/// Port of `src/init.c:parse_p_race_skill_search:2672-2678`.
pub fn parse_p_race_skill_search(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"search", |race| &mut race.r_skills[SKILL_SEARCH])
}
/// Port of `src/init.c:parse_p_race_skill_melee:2680-2686`.
pub fn parse_p_race_skill_melee(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"melee", |race| {
        &mut race.r_skills[SKILL_TO_HIT_MELEE]
    })
}
/// Port of `src/init.c:parse_p_race_skill_shoot:2688-2694`.
pub fn parse_p_race_skill_shoot(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"shoot", |race| {
        &mut race.r_skills[SKILL_TO_HIT_BOW]
    })
}
/// Port of `src/init.c:parse_p_race_skill_throw:2696-2702`.
pub fn parse_p_race_skill_throw(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"throw", |race| {
        &mut race.r_skills[SKILL_TO_HIT_THROW]
    })
}
/// Port of `src/init.c:parse_p_race_skill_dig:2704-2710`.
pub fn parse_p_race_skill_dig(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"dig", |race| &mut race.r_skills[SKILL_DIGGING])
}
/// Port of `src/init.c:parse_p_race_hitdie:2712-2718`.
pub fn parse_p_race_hitdie(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"mhp", |race| &mut race.r_mhp)
}
/// Port of `src/init.c:parse_p_race_exp:2720-2726`.
pub fn parse_p_race_exp(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"exp", |race| &mut race.r_exp)
}
/// Port of `src/init.c:parse_p_race_infravision:2728-2734`.
pub fn parse_p_race_infravision(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_scalar(p, log, c"infra", |race| &mut race.infra)
}
/// Port of `src/init.c:parse_p_race_history:2736-2742`.
pub fn parse_p_race_history(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_race(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let chart = parser_getuint(p, log, c"hist")?;
    let state = parser_priv(p).expect("race parser state");
    state.records.last_mut().unwrap().history = findchart(state.histories, chart);
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_p_race_age:2744-2751`.
pub fn parse_p_race_age(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_range(p, log, c"base_age", c"mod_age", |race| {
        (&mut race.b_age, &mut race.m_age)
    })
}
/// Port of `src/init.c:parse_p_race_height:2753-2760`.
pub fn parse_p_race_height(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_range(p, log, c"base_hgt", c"mod_hgt", |race| {
        (&mut race.base_hgt, &mut race.mod_hgt)
    })
}
/// Port of `src/init.c:parse_p_race_weight:2762-2769`.
pub fn parse_p_race_weight(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_range(p, log, c"base_wgt", c"mod_wgt", |race| {
        (&mut race.base_wgt, &mut race.mod_wgt)
    })
}
/// Port of `src/init.c:parse_p_race_obj_flags:2771-2789`.
pub fn parse_p_race_obj_flags(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_flags(p, log, &OBJECT_FLAG_NAMES, |race| &mut race.flags)
}
/// Port of `src/init.c:parse_p_race_play_flags:2791-2809`.
pub fn parse_p_race_play_flags(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_race_flags(p, log, &PLAYER_FLAG_NAMES, |race| &mut race.pflags)
}
/// Port of `src/init.c:parse_p_race_values:2811-2837`.
pub fn parse_p_race_values(
    p: &mut Parser<RaceParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_race(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"values")?.to_owned();
    let race = current_race(p).unwrap();
    for token in split_flag_values(&text) {
        let (mut value, mut index) = (0, 0);
        if grab_index_and_int(&mut value, &mut index, &ELEMENT_NAMES, c"RES_", &token)
            != ParserError::None
        {
            return Ok(ParserError::InvalidValue);
        }
        race.el_info[index as usize].res_level = value as i16;
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:init_parse_p_race:2839-2865`.
pub fn init_parse_p_race(histories: &HistoryTable) -> Option<Parser<RaceParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(RaceParse {
            records: Vec::new(),
            histories,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_p_race_name);
    parser_reg(
        &mut p,
        c"stats int str int int int wis int dex int con",
        parse_p_race_stats,
    );
    parser_reg(
        &mut p,
        c"skill-disarm-phys int disarm",
        parse_p_race_skill_disarm_phys,
    );
    parser_reg(
        &mut p,
        c"skill-disarm-magic int disarm",
        parse_p_race_skill_disarm_magic,
    );
    parser_reg(
        &mut p,
        c"skill-device int device",
        parse_p_race_skill_device,
    );
    parser_reg(&mut p, c"skill-save int save", parse_p_race_skill_save);
    parser_reg(
        &mut p,
        c"skill-stealth int stealth",
        parse_p_race_skill_stealth,
    );
    parser_reg(
        &mut p,
        c"skill-search int search",
        parse_p_race_skill_search,
    );
    parser_reg(&mut p, c"skill-melee int melee", parse_p_race_skill_melee);
    parser_reg(&mut p, c"skill-shoot int shoot", parse_p_race_skill_shoot);
    parser_reg(&mut p, c"skill-throw int throw", parse_p_race_skill_throw);
    parser_reg(&mut p, c"skill-dig int dig", parse_p_race_skill_dig);
    parser_reg(&mut p, c"hitdie int mhp", parse_p_race_hitdie);
    parser_reg(&mut p, c"exp int exp", parse_p_race_exp);
    parser_reg(&mut p, c"infravision int infra", parse_p_race_infravision);
    parser_reg(&mut p, c"history uint hist", parse_p_race_history);
    parser_reg(&mut p, c"age int base_age int mod_age", parse_p_race_age);
    parser_reg(
        &mut p,
        c"height int base_hgt int mod_hgt",
        parse_p_race_height,
    );
    parser_reg(
        &mut p,
        c"weight int base_wgt int mod_wgt",
        parse_p_race_weight,
    );
    parser_reg(&mut p, c"obj-flags ?str flags", parse_p_race_obj_flags);
    parser_reg(&mut p, c"player-flags ?str flags", parse_p_race_play_flags);
    parser_reg(&mut p, c"values str values", parse_p_race_values);
    Some(p)
}
/// Port of `src/init.c:run_parse_p_race:2867-2869`.
pub fn run_parse_p_race(
    p: &mut Parser<RaceParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"p_race")
}
/// Port of `src/init.c:finish_parse_p_race:2871-2882`.
pub fn finish_parse_p_race(p: Parser<RaceParse<'_>>) -> Result<Vec<PlayerRace>, Errr> {
    let mut p = p;
    let mut records = std::mem::take(&mut parser_priv(&mut p).expect("race parser state").records);
    let count = records.len();
    records.reverse();
    for (index, record) in records.iter_mut().enumerate() {
        record.ridx = (count - index - 1) as u32;
        record.next = (index + 1 < count).then_some(PlayerRaceId((index + 1) as u32));
    }
    parser_destroy(p);
    Ok(records)
}
/// Port of `src/init.c:cleanup_p_race:2884-2895`.
pub fn cleanup_p_race(data: &mut Vec<PlayerRace>) {
    data.clear();
}

/// Read race records using the history table returned by the history reader.
pub fn load_p_race(
    histories: &HistoryTable,
    context: &mut FileParserContext<'_>,
) -> Result<Vec<PlayerRace>, FileParseError> {
    run_parser_with_contextual_finish(
        c"p_race",
        || init_parse_p_race(histories),
        run_parse_p_race,
        context,
        |p, _| finish_parse_p_race(p),
    )
}
