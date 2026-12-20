#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::brand::RACE_FLAGS;
use super::datafile::{
    lookup_flag, parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError,
    FileParserContext,
};
use super::parser::{
    parser_destroy, parser_getstr, parser_getsym, parser_getuint, parser_new, parser_priv,
    parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::bitflag::FLAG_END;
use crate::base::util::{plog, Log, Quit};
use crate::mon::types::MonsterBase;
use crate::mon::util::lookup_monster_base;
use crate::obj::types::{Slay, SlayId};
use crate::types::misc::{AngbandConstants, Errr};

/// Slay records under construction and their monster base lookup table.
pub struct SlayParse<'a> {
    pub records: Vec<Slay>,
    bases: &'a [MonsterBase],
}

fn state<'p, 'a>(p: &'p mut Parser<SlayParse<'a>>) -> &'p mut SlayParse<'a> {
    parser_priv(p).expect("slay parser state")
}

/// ------------------------------------------------------------------------
/// Initialize object slays
/// ------------------------------------------------------------------------
/// Port of `src/obj-init.c:parse_slay_code:680-689`.
pub fn parse_slay_code(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let records = &mut state(p).records;
    let next = records.len().checked_sub(1).map(SlayId);
    records.push(Slay {
        code: Some(code),
        next,
        ..Slay::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_slay_name:691-701`.
pub fn parse_slay_name(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let text = parser_getstr(p, log, c"name")?.to_owned();
    let Some(slay) = state(p).records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    slay.name = Some(text);
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_slay_race_flag:703-720`.
pub fn parse_slay_race_flag(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let flag = lookup_flag(&RACE_FLAGS, parser_getsym(p, log, c"flag")?);
    if flag == FLAG_END {
        return Ok(ParserError::InvalidFlag);
    }
    let slay = state(p).records.last_mut().unwrap();
    if slay.race_flag != 0 || slay.base.is_some() {
        return Ok(ParserError::InvalidSlay);
    }
    slay.race_flag = flag;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_slay_base:722-738`.
pub fn parse_slay_base(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getsym(p, log, c"base")?.to_owned();
    let data = state(p);
    let Some(slay) = data.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    if lookup_monster_base(data.bases, Some(&name)).is_none() {
        return Ok(ParserError::InvalidMonsterBase);
    }
    if slay.race_flag != 0 || slay.base.is_some() {
        return Ok(ParserError::InvalidSlay);
    }
    slay.base = Some(name);
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_slay_multiplier:740-748`.
pub fn parse_slay_multiplier(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getuint(p, log, c"multiplier")? as i32;
    state(p).records.last_mut().unwrap().multiplier = value;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_slay_o_multiplier:750-758`.
pub fn parse_slay_o_multiplier(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getuint(p, log, c"multiplier")? as i32;
    state(p).records.last_mut().unwrap().o_multiplier = value;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_slay_power:760-768`.
pub fn parse_slay_power(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getuint(p, log, c"power")? as i32;
    state(p).records.last_mut().unwrap().power = value;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_slay_melee_verb:770-780`.
pub fn parse_slay_melee_verb(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let text = parser_getstr(p, log, c"verb")?.to_owned();
    let Some(slay) = state(p).records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    slay.melee_verb = Some(text);
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_slay_range_verb:782-792`.
pub fn parse_slay_range_verb(
    p: &mut Parser<SlayParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let text = parser_getstr(p, log, c"verb")?.to_owned();
    let Some(slay) = state(p).records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    slay.range_verb = Some(text);
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:init_parse_slay:794-807`.
pub fn init_parse_slay(bases: &[MonsterBase]) -> Option<Parser<SlayParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(SlayParse {
            bases,
            records: Vec::new(),
        }),
    );
    parser_reg(&mut p, c"code str code", parse_slay_code);
    parser_reg(&mut p, c"name str name", parse_slay_name);
    parser_reg(&mut p, c"race-flag sym flag", parse_slay_race_flag);
    parser_reg(&mut p, c"base sym base", parse_slay_base);
    parser_reg(&mut p, c"multiplier uint multiplier", parse_slay_multiplier);
    parser_reg(
        &mut p,
        c"o-multiplier uint multiplier",
        parse_slay_o_multiplier,
    );
    parser_reg(&mut p, c"power uint power", parse_slay_power);
    parser_reg(&mut p, c"melee-verb str verb", parse_slay_melee_verb);
    parser_reg(&mut p, c"range-verb str verb", parse_slay_range_verb);
    Some(p)
}
/// Port of `src/obj-init.c:run_parse_slay:809-811`.
pub fn run_parse_slay(
    p: &mut Parser<SlayParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"slay")
}
/// Port of `src/obj-init.c:finish_parse_slay:813-845`.
pub fn finish_parse_slay(
    p: Parser<SlayParse<'_>>,
    constants: &mut AngbandConstants,
    log: &mut dyn Log,
) -> Result<Vec<Slay>, Errr> {
    let mut p = p;
    let slays = std::mem::take(&mut state(&mut p).records);
    let max_slays = 254;
    constants.slay_max = slays.len().min(max_slays) as u8;
    if slays.len() > max_slays {
        plog(log, c"Cannot handle more than 254 slays in slay.txt.");
        constants.slay_max += 1;
        parser_destroy(p);
        return Err(ParserError::TooManyEntries as Errr);
    }
    let mut table = Vec::with_capacity(slays.len() + 1);
    table.push(Slay::default());
    table.extend(slays.into_iter().rev().map(|mut slay| {
        slay.next = None;
        slay
    }));
    constants.slay_max += 1;
    parser_destroy(p);
    Ok(table)
}
/// Port of `src/obj-init.c:cleanup_slay:847-858`.
pub fn cleanup_slay(data: &mut Vec<Slay>) {
    *data = Vec::new();
}

/// Read slays using the loaded monster bases and update the slay count.
pub fn load_slay(
    bases: &[MonsterBase],
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<Vec<Slay>, FileParseError> {
    run_parser_with_contextual_finish(
        c"slay",
        || init_parse_slay(bases),
        run_parse_slay,
        context,
        |p, context| finish_parse_slay(p, constants, context.log),
    )
}
