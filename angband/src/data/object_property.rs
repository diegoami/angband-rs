#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::curse::OBJECT_MODIFIERS;
use super::datafile::{
    code_index_in_array, parse_file_quit_not_found, run_parser_with_contextual_finish,
    FileParseError, FileParserContext,
};
use super::p_race::{ELEMENT_NAMES, OBJECT_FLAG_NAMES};
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_hasval, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::util::{Log, Quit};
use crate::obj::tval::tval_find_idx;
use crate::obj::types::{
    ObjProperty, ObjPropertyId, OBJ_PROPERTY_FLAG, OBJ_PROPERTY_IGNORE, OBJ_PROPERTY_IMM,
    OBJ_PROPERTY_MOD, OBJ_PROPERTY_RESIST, OBJ_PROPERTY_STAT, OBJ_PROPERTY_VULN, OFID_NORMAL,
    OFID_TIMED, OFID_WIELD, OFT_BAD, OFT_CURSE_ONLY, OFT_DIG, OFT_LIGHT, OFT_MELEE, OFT_MISC,
    OFT_PROT, OFT_SUST, OFT_THROW, TV_MAX,
};
use crate::types::misc::{AngbandConstants, Errr};
use std::ffi::{CStr, CString};

/// A `bindui` request for the property type and index at the directive.
pub struct ObjectPropertyBinding {
    pub name: CString,
    pub property_type: i32,
    pub property_index: i32,
    pub value: Option<i32>,
    pub is_aux: bool,
}

/// Loaded object properties and their pending UI bindings in file order.
#[derive(Default)]
pub struct ObjectPropertyTable {
    pub records: Vec<ObjProperty>,
    pub bindings: Vec<ObjectPropertyBinding>,
}

fn state(p: &mut Parser<ObjectPropertyTable>) -> &mut ObjectPropertyTable {
    parser_priv(p).expect("object property parser state")
}

fn zero_property() -> ObjProperty {
    ObjProperty {
        next: None,
        r#type: 0,
        subtype: 0,
        id_type: 0,
        index: 0,
        power: 0,
        mult: 0,
        type_mult: [0; TV_MAX],
        name: None,
        adjective: None,
        neg_adj: None,
        msg: None,
        desc: None,
    }
}

fn set_number(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
    key: &CStr,
    field: impl FnOnce(&mut ObjProperty) -> &mut i32,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getint(p, log, key)?;
    *field(state(p).records.last_mut().unwrap()) = value;
    Ok(ParserError::None)
}

fn set_text(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
    key: &CStr,
    field: impl FnOnce(&mut ObjProperty) -> &mut Option<CString>,
) -> Result<ParserError, Quit> {
    let value = parser_getstr(p, log, key)?.to_owned();
    let Some(property) = state(p).records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    *field(property) = Some(value);
    Ok(ParserError::None)
}

/// ------------------------------------------------------------------------
/// Initialize object properties
/// ------------------------------------------------------------------------
/// Port of `src/obj-init.c:parse_object_property_name:3189-3204`.
pub fn parse_object_property_name(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).records;
    let next = records.len().checked_sub(1).map(ObjPropertyId);
    records.push(ObjProperty {
        name: Some(name),
        next,
        type_mult: [1; TV_MAX],
        ..zero_property()
    });
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_object_property_type:3206-3231`.
pub fn parse_object_property_type(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let value = match parser_getstr(p, log, c"type")?.to_bytes() {
        b"stat" => Some(OBJ_PROPERTY_STAT),
        b"mod" => Some(OBJ_PROPERTY_MOD),
        b"flag" => Some(OBJ_PROPERTY_FLAG),
        b"ignore" => Some(OBJ_PROPERTY_IGNORE),
        b"resistance" => Some(OBJ_PROPERTY_RESIST),
        b"vulnerability" => Some(OBJ_PROPERTY_VULN),
        b"immunity" => Some(OBJ_PROPERTY_IMM),
        _ => None,
    };
    let Some(property) = state(p).records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(value) = value else {
        return Ok(ParserError::InvalidProperty);
    };
    property.r#type = value as i32;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_object_property_subtype:3233-3262`.
pub fn parse_object_property_subtype(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let value = match parser_getstr(p, log, c"subtype")?.to_bytes() {
        b"sustain" => Some(OFT_SUST),
        b"protection" => Some(OFT_PROT),
        b"misc ability" => Some(OFT_MISC),
        b"light" => Some(OFT_LIGHT),
        b"melee" => Some(OFT_MELEE),
        b"bad" => Some(OFT_BAD),
        b"dig" => Some(OFT_DIG),
        b"throw" => Some(OFT_THROW),
        b"curse-only" => Some(OFT_CURSE_ONLY),
        _ => None,
    };
    let Some(property) = state(p).records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(value) = value else {
        return Ok(ParserError::InvalidSubtype);
    };
    property.subtype = value as i32;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_object_property_id_type:3264-3281`.
pub fn parse_object_property_id_type(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let value = match parser_getstr(p, log, c"id")?.to_bytes() {
        b"on effect" => Some(OFID_NORMAL),
        b"timed" => Some(OFID_TIMED),
        b"on wield" => Some(OFID_WIELD),
        _ => None,
    };
    let Some(property) = state(p).records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(value) = value else {
        return Ok(ParserError::InvalidIdType);
    };
    property.id_type = value as i32;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_object_property_code:3283-3315`.
pub fn parse_object_property_code(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let Some(property) = state(p).records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let names: &[Option<&CStr>] = match property.r#type {
        0 => return Ok(ParserError::MissingObjPropType),
        value if value == OBJ_PROPERTY_STAT as i32 || value == OBJ_PROPERTY_MOD as i32 => {
            &OBJECT_MODIFIERS
        }
        value if value == OBJ_PROPERTY_FLAG as i32 => &OBJECT_FLAG_NAMES,
        value if (OBJ_PROPERTY_IGNORE as i32..=OBJ_PROPERTY_IMM as i32).contains(&value) => {
            &ELEMENT_NAMES
        }
        _ => return Ok(ParserError::InvalidObjPropCode),
    };
    let index = code_index_in_array(names, &code);
    if index < 0 {
        return Ok(ParserError::InvalidObjPropCode);
    }
    property.index = index;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_object_property_power:3317-3325`.
pub fn parse_object_property_power(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_number(p, log, c"power", |property| &mut property.power)
}
/// Port of `src/obj-init.c:parse_object_property_mult:3327-3335`.
pub fn parse_object_property_mult(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_number(p, log, c"mult", |property| &mut property.mult)
}
/// Port of `src/obj-init.c:parse_object_property_type_mult:3337-3351`.
pub fn parse_object_property_type_mult(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"type")?));
    if !(0..TV_MAX as i32).contains(&tval) {
        return Ok(ParserError::UnrecognisedTval);
    }
    let mult = parser_getint(p, log, c"mult")?;
    state(p).records.last_mut().unwrap().type_mult[tval as usize] = mult;
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:parse_object_property_adjective:3353-3363`.
pub fn parse_object_property_adjective(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_text(p, log, c"adj", |property| &mut property.adjective)
}
/// Port of `src/obj-init.c:parse_object_property_neg_adj:3365-3375`.
pub fn parse_object_property_neg_adj(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_text(p, log, c"neg_adj", |property| &mut property.neg_adj)
}
/// Port of `src/obj-init.c:parse_object_property_msg:3377-3387`.
pub fn parse_object_property_msg(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_text(p, log, c"msg", |property| &mut property.msg)
}
/// Port of `src/obj-init.c:parse_object_property_desc:3389-3399`.
pub fn parse_object_property_desc(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_text(p, log, c"desc", |property| &mut property.desc)
}
/// Port of `src/obj-init.c:parse_object_property_bindui:3401-3417`.
pub fn parse_object_property_bindui(
    p: &mut Parser<ObjectPropertyTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getsym(p, log, c"ui")?.to_owned();
    let is_aux = parser_getint(p, log, c"aux")? != 0;
    let value = if parser_hasval(p, c"uival") {
        Some(parser_getint(p, log, c"uival")?)
    } else {
        None
    };
    let table = state(p);
    let Some(property) = table.records.last() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    if property.r#type == 0 {
        return Ok(ParserError::MissingObjPropType);
    }
    table.bindings.push(ObjectPropertyBinding {
        name,
        property_type: property.r#type,
        property_index: property.index,
        value,
        is_aux,
    });
    Ok(ParserError::None)
}
/// Port of `src/obj-init.c:init_parse_object_property:3419-3436`.
pub fn init_parse_object_property() -> Option<Parser<ObjectPropertyTable>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(ObjectPropertyTable::default()));
    parser_reg(&mut p, c"name str name", parse_object_property_name);
    parser_reg(&mut p, c"code str code", parse_object_property_code);
    parser_reg(&mut p, c"type str type", parse_object_property_type);
    parser_reg(
        &mut p,
        c"subtype str subtype",
        parse_object_property_subtype,
    );
    parser_reg(&mut p, c"id-type str id", parse_object_property_id_type);
    parser_reg(&mut p, c"power int power", parse_object_property_power);
    parser_reg(&mut p, c"mult int mult", parse_object_property_mult);
    parser_reg(
        &mut p,
        c"type-mult sym type int mult",
        parse_object_property_type_mult,
    );
    parser_reg(
        &mut p,
        c"adjective str adj",
        parse_object_property_adjective,
    );
    parser_reg(
        &mut p,
        c"neg-adjective str neg_adj",
        parse_object_property_neg_adj,
    );
    parser_reg(&mut p, c"msg str msg", parse_object_property_msg);
    parser_reg(&mut p, c"desc str desc", parse_object_property_desc);
    parser_reg(
        &mut p,
        c"bindui sym ui int aux ?int uival",
        parse_object_property_bindui,
    );
    Some(p)
}
/// Port of `src/obj-init.c:run_parse_object_property:3438-3440`.
pub fn run_parse_object_property(
    p: &mut Parser<ObjectPropertyTable>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"object_property")
}
/// Port of `src/obj-init.c:finish_parse_object_property:3442-3469`.
pub fn finish_parse_object_property(
    p: Parser<ObjectPropertyTable>,
    constants: &mut AngbandConstants,
) -> Result<ObjectPropertyTable, Errr> {
    let mut p = p;
    let mut table = std::mem::take(state(&mut p));
    table.records.insert(0, zero_property());
    constants.property_max =
        u16::try_from(table.records.len()).map_err(|_| ParserError::TooManyEntries as Errr)?;
    for property in &mut table.records {
        // `finish_parse_object_property` frees the C parser nodes after copying
        // their links. The dump uses this index to record only link presence.
        property.next = property.next.map(|id| ObjPropertyId(id.0 + 1));
    }
    parser_destroy(p);
    Ok(table)
}
/// Port of `src/obj-init.c:cleanup_object_property:3471-3484`.
pub fn cleanup_object_property(data: &mut ObjectPropertyTable) {
    *data = ObjectPropertyTable::default();
}

/// Read object properties and preserve UI binding requests in directive order.
pub fn load_object_property(
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<ObjectPropertyTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"object_property",
        init_parse_object_property,
        run_parse_object_property,
        context,
        |p, _| finish_parse_object_property(p, constants),
    )
}
