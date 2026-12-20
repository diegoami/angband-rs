#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{parse_file_quit_not_found, FileParserContext};
use super::parser::{
    parser_destroy, parser_getstr, parser_getsym, parser_new, parser_priv, parser_reg,
    parser_setpriv, Parser, ParserError,
};
use crate::base::util::{Log, Quit};
use crate::player::stat_name_to_idx;
use crate::player::types::{MagicRealm, MagicRealmId};
use crate::types::misc::Errr;

fn current(p: &mut Parser<Vec<MagicRealm>>) -> Option<&mut MagicRealm> {
    parser_priv(p)?.last_mut()
}

/// ------------------------------------------------------------------------
/// Initialize player magic realms
/// ------------------------------------------------------------------------
/// Port of `src/init.c:parse_realm_name:2909-2918`.
pub fn parse_realm_name(
    p: &mut Parser<Vec<MagicRealm>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = parser_priv(p).expect("magic realm parser state");
    let next = records.len().checked_sub(1).map(MagicRealmId);
    records.push(MagicRealm {
        name: Some(name),
        next,
        ..MagicRealm::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_realm_stat:2920-2931`.
pub fn parse_realm_stat(
    p: &mut Parser<Vec<MagicRealm>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let stat = stat_name_to_idx(Some(parser_getsym(p, log, c"stat")?));
    current(p).unwrap().stat = stat;
    if stat < 0 {
        return Ok(ParserError::InvalidSpellStat);
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_realm_verb:2933-2943`.
pub fn parse_realm_verb(
    p: &mut Parser<Vec<MagicRealm>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let text = parser_getstr(p, log, c"verb")?.to_owned();
    let Some(realm) = current(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    realm.verb = Some(text);
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_realm_spell_noun:2945-2955`.
pub fn parse_realm_spell_noun(
    p: &mut Parser<Vec<MagicRealm>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let text = parser_getstr(p, log, c"spell")?.to_owned();
    let Some(realm) = current(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    realm.spell_noun = Some(text);
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_realm_book_noun:2957-2967`.
pub fn parse_realm_book_noun(
    p: &mut Parser<Vec<MagicRealm>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let text = parser_getstr(p, log, c"book")?.to_owned();
    let Some(realm) = current(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    realm.book_noun = Some(text);
    Ok(ParserError::None)
}
/// Port of `src/init.c:init_parse_realm:2969-2978`.
pub fn init_parse_realm() -> Option<Parser<Vec<MagicRealm>>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(Vec::new()));
    parser_reg(&mut p, c"name str name", parse_realm_name);
    parser_reg(&mut p, c"stat sym stat", parse_realm_stat);
    parser_reg(&mut p, c"verb str verb", parse_realm_verb);
    parser_reg(&mut p, c"spell-noun str spell", parse_realm_spell_noun);
    parser_reg(&mut p, c"book-noun str book", parse_realm_book_noun);
    Some(p)
}
/// Port of `src/init.c:run_parse_realm:2980-2982`.
pub fn run_parse_realm(
    p: &mut Parser<Vec<MagicRealm>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"realm")
}
/// Port of `src/init.c:finish_parse_realm:2984-2988`.
pub fn finish_parse_realm(p: Parser<Vec<MagicRealm>>) -> Result<Vec<MagicRealm>, Errr> {
    let mut p = p;
    let mut records = std::mem::take(parser_priv(&mut p).expect("magic realm parser state"));
    records.reverse();
    let len = records.len();
    for (index, record) in records.iter_mut().enumerate() {
        record.next = (index + 1 < len).then_some(MagicRealmId(index + 1));
    }
    parser_destroy(p);
    Ok(records)
}
/// Port of `src/init.c:cleanup_realm:2990-3004`.
pub fn cleanup_realm(data: &mut Vec<MagicRealm>) {
    *data = Vec::new();
}
