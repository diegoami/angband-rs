#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{parse_file_quit_not_found, FileParserContext};
use super::dungeon_profile::room_builder_spec;
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getuint, parser_new, parser_priv,
    parser_reg, parser_setpriv, Parser, ParserError,
};
use super::room_template::parse_template_flags;
use crate::base::util::{string_append, Log, Quit};
use crate::types::misc::{AngbandConstants, Errr, Vault};

/// The owned vault chain in `src/generate.c:615-630`.
pub type Vaults = Option<Box<Vault>>;

/// Vaults under construction and the default depth used by a zero maximum.
pub struct VaultParse {
    pub vaults: Vaults,
    max_depth: u16,
}

fn state(p: &mut Parser<VaultParse>) -> &mut VaultParse {
    parser_priv(p).expect("vault parser state")
}

fn current(p: &mut Parser<VaultParse>) -> Option<&mut Vault> {
    state(p).vaults.as_deref_mut()
}

/// Parsing functions for vault.txt
/// Port of `src/generate.c:parse_vault_name:480-488`.
pub fn parse_vault_name(
    p: &mut Parser<VaultParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).vaults;
    *records = Some(Box::new(Vault {
        name: Some(name),
        next: records.take(),
        ..Vault::default()
    }));
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_vault_type:490-497`.
pub fn parse_vault_type(
    p: &mut Parser<VaultParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let typ = parser_getstr(p, log, c"type")?.to_owned();
    current(p).unwrap().typ = Some(typ);
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_vault_rating:499-506`.
pub fn parse_vault_rating(
    p: &mut Parser<VaultParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getint(p, log, c"rating")? as u8;
    current(p).unwrap().rat = value;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_vault_rows:508-525`.
pub fn parse_vault_rows(
    p: &mut Parser<VaultParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getuint(p, log, c"height")? as u8;
    let record = current(p).unwrap();
    record.hgt = value;
    let typ = record.typ.as_deref().expect("vault type before rows");
    let Some(spec) = room_builder_spec(typ) else {
        return Ok(ParserError::NoRoomFound);
    };
    if value > spec.1 {
        return Ok(ParserError::VaultTooBig);
    }
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_vault_columns:527-544`.
pub fn parse_vault_columns(
    p: &mut Parser<VaultParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getuint(p, log, c"width")? as u8;
    let record = current(p).unwrap();
    record.wid = value;
    let typ = record.typ.as_deref().expect("vault type before columns");
    let Some(spec) = room_builder_spec(typ) else {
        return Ok(ParserError::NoRoomFound);
    };
    if value > spec.2 {
        return Ok(ParserError::VaultTooBig);
    }
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_vault_min_depth:546-553`.
pub fn parse_vault_min_depth(
    p: &mut Parser<VaultParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getuint(p, log, c"min_lev")? as u8;
    current(p).unwrap().min_lev = value;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_vault_max_depth:555-564`.
pub fn parse_vault_max_depth(
    p: &mut Parser<VaultParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let depth = parser_getuint(p, log, c"max_lev")?;
    let depth = if depth == 0 {
        u32::from(state(p).max_depth)
    } else {
        depth
    };
    current(p).unwrap().max_lev = depth as u8;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_vault_flags:566-580`.
pub fn parse_vault_flags(
    p: &mut Parser<VaultParse>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let flags = parser_getstr(p, log, c"flags")?.to_owned();
    Ok(parse_template_flags(&mut current(p).unwrap().flags, &flags))
}
/// Port of `src/generate.c:parse_vault_d:582-594`.
pub fn parse_vault_d(p: &mut Parser<VaultParse>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let record = current(p).unwrap();
    if text.to_bytes().len() != usize::from(record.wid) {
        return Ok(ParserError::VaultDescWrongLength);
    }
    record.text = string_append(record.text.take(), Some(&text));
    Ok(ParserError::None)
}
/// Port of `src/generate.c:init_parse_vault:596-609`.
pub fn init_parse_vault(constants: &AngbandConstants) -> Option<Parser<VaultParse>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(VaultParse {
            vaults: None,
            max_depth: constants.max_depth,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_vault_name);
    parser_reg(&mut p, c"type str type", parse_vault_type);
    parser_reg(&mut p, c"rating int rating", parse_vault_rating);
    parser_reg(&mut p, c"rows uint height", parse_vault_rows);
    parser_reg(&mut p, c"columns uint width", parse_vault_columns);
    parser_reg(&mut p, c"min-depth uint min_lev", parse_vault_min_depth);
    parser_reg(&mut p, c"max-depth uint max_lev", parse_vault_max_depth);
    parser_reg(&mut p, c"flags str flags", parse_vault_flags);
    parser_reg(&mut p, c"D str text", parse_vault_d);
    Some(p)
}
/// Port of `src/generate.c:run_parse_vault:611-613`.
pub fn run_parse_vault(
    p: &mut Parser<VaultParse>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"vault")
}
/// Port of `src/generate.c:finish_parse_vault:615-619`.
pub fn finish_parse_vault(p: Parser<VaultParse>) -> Result<Vaults, Errr> {
    let mut p = p;
    let records = std::mem::take(&mut state(&mut p).vaults);
    parser_destroy(p);
    Ok(records)
}
/// Port of `src/generate.c:cleanup_vault:621-631`.
pub fn cleanup_vault(data: &mut Vaults) {
    while let Some(mut record) = data.take() {
        *data = record.next.take();
    }
}
