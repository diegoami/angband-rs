#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
use super::datafile::{
    parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::parser::{
    parser_destroy, parser_getstr, parser_getuint, parser_hasval, parser_new, parser_priv,
    parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::util::{string_append, Log, Quit};
use crate::game::message::message_lookup_by_name;
use crate::mon::types::{BlowMessage, BlowMessageId, BlowMethod, BlowMethodId};
use crate::types::misc::{AngbandConstants, Errr};
use std::ffi::CStr;

/// Loaded blow methods and their owned action messages.
#[derive(Default)]
pub struct BlowMethodTable {
    pub records: Vec<BlowMethod>,
    pub messages: Vec<BlowMessage>,
}

fn state(p: &mut Parser<BlowMethodTable>) -> &mut BlowMethodTable {
    parser_priv(p).expect("blow method parser state")
}

fn current_method(p: &mut Parser<BlowMethodTable>) -> &mut BlowMethod {
    state(p).records.last_mut().expect("blow method record")
}

/// Look up a name in the finished blow method table
/// (`src/mon-init.c:findmeth:92-100`).
pub(super) fn findmeth(methods: &[BlowMethod], meth_name: &CStr) -> Option<BlowMethodId> {
    methods
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, method)| method.name.as_deref() == Some(meth_name))
        .map(|(index, _)| BlowMethodId(index as u16))
}

/// Port of `src/mon-init.c:parse_meth_name:102-112`.
pub fn parse_meth_name(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|index| BlowMethodId(index as u16));
    records.push(BlowMethod {
        name: Some(name),
        next,
        ..BlowMethod::default()
    });
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_meth_cut:114-122`.
pub fn parse_meth_cut(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    current_method(p).cut = parser_getuint(p, log, c"cut")? != 0;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_meth_stun:124-132`.
pub fn parse_meth_stun(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    current_method(p).stun = parser_getuint(p, log, c"stun")? != 0;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_meth_miss:134-142`.
pub fn parse_meth_miss(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    current_method(p).miss = parser_getuint(p, log, c"miss")? != 0;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_meth_phys:144-152`.
pub fn parse_meth_phys(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    current_method(p).phys = parser_getuint(p, log, c"phys")? != 0;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_meth_message_type:154-172`.
pub fn parse_meth_message_type(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    assert!(!state(p).records.is_empty(), "missing blow method record");
    if parser_hasval(p, c"msg") {
        let index = message_lookup_by_name(parser_getstr(p, log, c"msg")?);
        if index < 0 {
            return Ok(ParserError::InvalidMessage);
        }
        current_method(p).msgt = index;
    }
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_meth_act_msg:174-188`.
pub fn parse_meth_act_msg(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let message = parser_getstr(p, log, c"act")?.to_owned();
    let table = state(p);
    let Some(method) = table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let id = BlowMessageId(table.messages.len());
    table.messages.push(BlowMessage {
        act_msg: Some(message),
        next: method.messages,
    });
    method.messages = Some(id);
    method.num_messages += 1;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_meth_desc:190-196`.
pub fn parse_meth_desc(
    p: &mut Parser<BlowMethodTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let text = parser_getstr(p, log, c"desc")?.to_owned();
    let method = current_method(p);
    method.desc = string_append(method.desc.take(), Some(&text));
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:init_parse_meth:198-210`.
pub fn init_parse_meth() -> Option<Parser<BlowMethodTable>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(BlowMethodTable::default()));
    parser_reg(&mut p, c"name str name", parse_meth_name);
    parser_reg(&mut p, c"cut uint cut", parse_meth_cut);
    parser_reg(&mut p, c"stun uint stun", parse_meth_stun);
    parser_reg(&mut p, c"miss uint miss", parse_meth_miss);
    parser_reg(&mut p, c"phys uint phys", parse_meth_phys);
    parser_reg(&mut p, c"msg ?str msg", parse_meth_message_type);
    parser_reg(&mut p, c"act str act", parse_meth_act_msg);
    parser_reg(&mut p, c"desc str desc", parse_meth_desc);
    Some(p)
}

/// Port of `src/mon-init.c:run_parse_meth:212-214`.
pub fn run_parse_meth(
    p: &mut Parser<BlowMethodTable>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"blow_methods")
}

/// Port of `src/mon-init.c:finish_parse_meth:216-244`.
pub fn finish_parse_meth(
    p: Parser<BlowMethodTable>,
    constants: &mut AngbandConstants,
) -> Result<BlowMethodTable, Errr> {
    let mut p = p;
    let mut table = std::mem::take(state(&mut p));
    table.records.reverse();
    table.records.insert(0, BlowMethod::default());
    let last = table.records.len() - 1;
    for (index, method) in table.records.iter_mut().enumerate().skip(1) {
        method.next = (index < last).then(|| BlowMethodId(index as u16 + 1));
    }
    constants.blow_methods_max = table.records.len() as u16;
    parser_destroy(p);
    Ok(table)
}

/// Port of `src/mon-init.c:cleanup_meth:246-263`.
pub fn cleanup_meth(data: &mut BlowMethodTable) {
    *data = BlowMethodTable::default();
}

/// Read blow methods and action messages with the shared file driver.
pub fn load_blow_methods(
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<BlowMethodTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"blow_methods",
        init_parse_meth,
        run_parse_meth,
        context,
        |p, _| finish_parse_meth(p, constants),
    )
}
