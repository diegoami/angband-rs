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
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_new, parser_priv,
    parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::bitflag::FLAG_END;
use crate::base::util::{Log, Quit};
use crate::game::message::message_lookup_by_name;
use crate::mon::summon::summon_name_to_idx;
use crate::mon::types::{MonsterBase, MonsterBaseList, MonsterBaseListId, Summon, SummonId};
use crate::mon::util::lookup_monster_base;
use crate::types::misc::Errr;

/// Loaded summon descriptors and their base-filter nodes.
#[derive(Default)]
pub struct SummonTable {
    pub records: Vec<Summon>,
    pub bases: Vec<MonsterBaseList>,
}

/// Summon descriptors under construction and their base lookup table.
pub struct SummonParse<'a> {
    pub table: SummonTable,
    pub monster_bases: &'a [MonsterBase],
}

fn state<'p, 'a>(p: &'p mut Parser<SummonParse<'a>>) -> &'p mut SummonParse<'a> {
    parser_priv(p).expect("summon parser state")
}

fn current_summon<'p>(p: &'p mut Parser<SummonParse<'_>>) -> &'p mut Summon {
    state(p).table.records.last_mut().expect("summon record")
}

/// Port of `src/mon-summon.c:parse_summon_name:63-71`.
pub fn parse_summon_name(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).table.records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|index| SummonId(index as i32));
    records.push(Summon {
        name: Some(name),
        next,
        ..Summon::default()
    });
    Ok(ParserError::None)
}

/// Port of `src/mon-summon.c:parse_summon_message_type:73-86`.
pub fn parse_summon_message_type(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    assert!(!state(p).table.records.is_empty(), "missing summon record");
    let kind = message_lookup_by_name(parser_getsym(p, log, c"type")?);
    if kind < 0 {
        return Ok(ParserError::InvalidMessage);
    }
    current_summon(p).message_type = kind;
    Ok(ParserError::None)
}

/// Port of `src/mon-summon.c:parse_summon_unique:88-97`.
pub fn parse_summon_unique(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    assert!(!state(p).table.records.is_empty(), "missing summon record");
    if parser_getint(p, log, c"allowed")? != 0 {
        current_summon(p).unique_allowed = true;
    }
    Ok(ParserError::None)
}

/// Port of `src/mon-summon.c:parse_summon_base:99-113`.
pub fn parse_summon_base(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    assert!(!parse.table.records.is_empty(), "missing summon record");
    let bases = parse.monster_bases;
    let Some(base) = lookup_monster_base(bases, Some(parser_getsym(p, log, c"base")?)) else {
        return Ok(ParserError::InvalidMonsterBase);
    };
    let table = &mut state(p).table;
    let summon = table.records.last_mut().unwrap();
    let id = MonsterBaseListId(table.bases.len());
    table.bases.push(MonsterBaseList {
        base: Some(base),
        next: summon.bases,
    });
    summon.bases = Some(id);
    Ok(ParserError::None)
}

/// Port of `src/mon-summon.c:parse_summon_race_flag:115-128`.
pub fn parse_summon_race_flag(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    assert!(!state(p).table.records.is_empty(), "missing summon record");
    let flag = lookup_flag(&RACE_FLAGS, parser_getsym(p, log, c"flag")?);
    if flag == FLAG_END {
        return Ok(ParserError::InvalidFlag);
    }
    current_summon(p).race_flag = flag;
    Ok(ParserError::None)
}

/// Port of `src/mon-summon.c:parse_summon_fallback:130-135`.
pub fn parse_summon_fallback(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    current_summon(p).fallback_name = Some(parser_getstr(p, log, c"fallback")?.to_owned());
    Ok(ParserError::None)
}

/// Port of `src/mon-summon.c:parse_summon_desc:137-142`.
pub fn parse_summon_desc(
    p: &mut Parser<SummonParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    current_summon(p).desc = Some(parser_getstr(p, log, c"desc")?.to_owned());
    Ok(ParserError::None)
}

/// Port of `src/mon-summon.c:init_parse_summon:146-158`.
pub fn init_parse_summon(monster_bases: &[MonsterBase]) -> Option<Parser<SummonParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(SummonParse {
            table: SummonTable::default(),
            monster_bases,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_summon_name);
    parser_reg(&mut p, c"msgt sym type", parse_summon_message_type);
    parser_reg(&mut p, c"uniques int allowed", parse_summon_unique);
    parser_reg(&mut p, c"base sym base", parse_summon_base);
    parser_reg(&mut p, c"race-flag sym flag", parse_summon_race_flag);
    parser_reg(&mut p, c"fallback str fallback", parse_summon_fallback);
    parser_reg(&mut p, c"desc str desc", parse_summon_desc);
    Some(p)
}

/// Port of `src/mon-summon.c:run_parse_summon:160-162`.
pub fn run_parse_summon(
    p: &mut Parser<SummonParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"summon")
}

/// Port of `src/mon-summon.c:finish_parse_summon:164-196`.
pub fn finish_parse_summon(p: Parser<SummonParse<'_>>) -> Result<SummonTable, Errr> {
    let mut p = p;
    let mut table = std::mem::take(&mut state(&mut p).table);
    for summon in &mut table.records {
        summon.next = None;
    }
    table.records.push(Summon::default());
    for index in 0..table.records.len() {
        let name = table.records[index].fallback_name.as_deref();
        table.records[index].fallback = summon_name_to_idx(&table.records, name);
    }
    parser_destroy(p);
    Ok(table)
}

/// Port of `src/mon-summon.c:cleanup_summon:198-213`.
pub fn cleanup_summon(data: &mut SummonTable) {
    *data = SummonTable::default();
}

/// Read summon descriptors with the shared file driver.
pub fn load_summons(
    bases: &[MonsterBase],
    context: &mut FileParserContext<'_>,
) -> Result<SummonTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"summon",
        || init_parse_summon(bases),
        run_parse_summon,
        context,
        |p, _| finish_parse_summon(p),
    )
}
