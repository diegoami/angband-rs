#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    code_index_in_array, parse_file_quit_not_found, run_parser_with_contextual_finish,
    FileParseError, FileParserContext,
};
use super::p_race::{ELEMENT_NAMES, OBJECT_FLAG_NAMES, PLAYER_FLAG_NAMES};
use super::parser::{
    parse_long, parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::form::{format, FormatBuffer};
use crate::base::util::{my_strcap, string_append, Log, Quit};
use crate::player::types::{PlayerAbility, PlayerAbilityId};
use crate::types::misc::Errr;
use crate::types::projection::Projection;
use crate::types::state::VariadicArg;
use std::ffi::{CStr, CString};

/// A `bindui` directive as read by `src/init.c:1298-1339`.
pub struct PlayerPropertyBinding {
    pub name: CString,
    pub value: i32,
    pub is_special: bool,
    pub is_aux: bool,
}

/// A prototype before the finalization hook expands element properties.
pub struct PlayerPropertyPrototype {
    pub ability: PlayerAbility,
    pub bindings: Vec<PlayerPropertyBinding>,
}

/// The owned abilities and their UI binding requests in application order.
#[derive(Default)]
pub struct PlayerPropertyTable {
    pub records: Vec<PlayerAbility>,
    pub bindings: Vec<(PlayerAbilityId, PlayerPropertyBinding)>,
}

/// The prototypes and the loaded projections used to name element abilities.
pub struct PlayerPropertyParse<'a> {
    pub prototypes: Vec<PlayerPropertyPrototype>,
    pub projections: &'a [Projection],
}

fn current_property<'p>(
    p: &'p mut Parser<PlayerPropertyParse<'_>>,
) -> Option<&'p mut PlayerPropertyPrototype> {
    parser_priv(p)?.prototypes.last_mut()
}

/// Port of `src/init.c:parse_player_prop_type:1230-1243`.
pub fn parse_player_prop_type(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let kind = parser_getstr(p, log, c"type")?.to_owned();
    parser_priv(p)
        .expect("player property parser state")
        .prototypes
        .push(PlayerPropertyPrototype {
            ability: PlayerAbility {
                r#type: Some(kind),
                ..PlayerAbility::default()
            },
            bindings: Vec::new(),
        });
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_player_prop_code:1245-1266`.
pub fn parse_player_prop_code(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let Some(prototype) = current_property(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(kind) = prototype.ability.r#type.as_deref() else {
        return Ok(ParserError::MissingPlayPropType);
    };
    let index = match kind {
        name if name == c"player" => code_index_in_array(&PLAYER_FLAG_NAMES, &code),
        name if name == c"object" => code_index_in_array(&OBJECT_FLAG_NAMES, &code),
        _ => -1,
    };
    if index < 0 {
        return Ok(ParserError::InvalidPlayPropCode);
    }
    prototype.ability.index = index as u16;
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_player_prop_desc:1268-1275`.
pub fn parse_player_prop_desc(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_property(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"desc")?.to_owned();
    let description = &mut current_property(p).unwrap().ability.desc;
    *description = string_append(description.take(), Some(&text));
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_player_prop_name:1277-1287`.
pub fn parse_player_prop_name(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"desc")?.to_owned();
    let Some(prototype) = current_property(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    prototype.ability.name = Some(name);
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_player_prop_value:1289-1296`.
pub fn parse_player_prop_value(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_property(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getint(p, log, c"value")?;
    current_property(p).unwrap().ability.value = value;
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_player_prop_bindui:1298-1339`.
pub fn parse_player_prop_bindui(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getsym(p, log, c"ui")?.to_owned();
    let raw = parser_getsym(p, log, c"uival")?.to_owned();
    let is_aux = parser_getint(p, log, c"aux")? != 0;
    let Some(prototype) = current_property(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let is_special = raw.as_c_str() == c"special";
    let value = if is_special {
        0
    } else {
        let Some((parsed, remaining)) = parse_long(raw.to_bytes(), 10) else {
            return Ok(ParserError::NotNumber);
        };
        if !remaining.is_empty() {
            return Ok(ParserError::NotNumber);
        }
        if parsed <= i64::from(i32::MIN) || parsed >= i64::from(i32::MAX) {
            return Ok(ParserError::InvalidValue);
        }
        parsed as i32
    };
    prototype.bindings.push(PlayerPropertyBinding {
        name,
        value,
        is_special,
        is_aux,
    });
    Ok(ParserError::None)
}
/// Port of `src/init.c:init_parse_player_prop:1341-1351`.
pub fn init_parse_player_prop(
    projections: &[Projection],
) -> Option<Parser<PlayerPropertyParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(PlayerPropertyParse {
            prototypes: Vec::new(),
            projections,
        }),
    );
    parser_reg(&mut p, c"type str type", parse_player_prop_type);
    parser_reg(&mut p, c"code str code", parse_player_prop_code);
    parser_reg(&mut p, c"desc str desc", parse_player_prop_desc);
    parser_reg(&mut p, c"name str desc", parse_player_prop_name);
    parser_reg(&mut p, c"value int value", parse_player_prop_value);
    parser_reg(
        &mut p,
        c"bindui sym ui int aux sym uival",
        parse_player_prop_bindui,
    );
    Some(p)
}
/// Port of `src/init.c:run_parse_player_prop:1353-1355`.
pub fn run_parse_player_prop(
    p: &mut Parser<PlayerPropertyParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"player_property")
}
/// Port of `src/init.c:finish_parse_player_prop:1357-1427`.
pub fn finish_parse_player_prop(
    p: Parser<PlayerPropertyParse<'_>>,
) -> Result<PlayerPropertyTable, Errr> {
    let mut p = p;
    let state = parser_priv(&mut p).expect("player property parser state");
    let mut table = PlayerPropertyTable::default();
    let mut buffer = FormatBuffer::default();
    for prototype in std::mem::take(&mut state.prototypes) {
        if prototype.ability.r#type.as_deref() == Some(c"element") {
            for (index, code) in ELEMENT_NAMES.iter().map_while(|code| *code).enumerate() {
                let projection = &state.projections[index];
                let id = push_ability(
                    &mut table,
                    element_ability(&prototype.ability, projection, index, &mut buffer),
                );
                for binding in prototype.bindings.iter().rev() {
                    let name = format(
                        &mut buffer,
                        Some(c"%s<%s>"),
                        &[
                            VariadicArg::Text(binding.name.clone()),
                            VariadicArg::Text(code.to_owned()),
                        ],
                    )
                    .to_owned();
                    table.bindings.push((
                        id,
                        PlayerPropertyBinding {
                            name,
                            value: binding.value,
                            is_special: binding.is_special,
                            is_aux: binding.is_aux,
                        },
                    ));
                }
            }
        } else {
            let id = push_ability(
                &mut table,
                PlayerAbility {
                    value: 0,
                    ..prototype.ability
                },
            );
            table.bindings.extend(
                prototype
                    .bindings
                    .into_iter()
                    .rev()
                    .map(|binding| (id, binding)),
            );
        }
    }
    if table.records.is_empty() {
        table.records.push(PlayerAbility::default());
    }
    parser_destroy(p);
    Ok(table)
}
/// Port of `src/init.c:cleanup_player_prop:1429-1440`.
pub fn cleanup_player_prop(data: &mut PlayerPropertyTable) {
    *data = PlayerPropertyTable::default();
}

fn push_ability(table: &mut PlayerPropertyTable, ability: PlayerAbility) -> PlayerAbilityId {
    let id = PlayerAbilityId(table.records.len());
    if let Some(previous) = table.records.last_mut() {
        previous.next = Some(id);
    }
    table.records.push(ability);
    id
}

// src/init.c:finish_parse_player_prop:1373-1380.
fn element_ability(
    prototype: &PlayerAbility,
    projection: &Projection,
    index: usize,
    buffer: &mut FormatBuffer,
) -> PlayerAbility {
    fn text_argument(text: Option<&CString>) -> VariadicArg {
        text.map_or(VariadicArg::Pointer(0), |text| {
            VariadicArg::Text(text.clone())
        })
    }
    let description = format(
        buffer,
        Some(c"%s %s."),
        &[
            text_argument(prototype.desc.as_ref()),
            text_argument(projection.name.as_ref()),
        ],
    )
    .to_owned();
    let name = projection.name.as_ref().map(|name| {
        let mut bytes = name.to_bytes().to_vec();
        my_strcap(Some(&mut bytes));
        CString::new(bytes).expect("projection name came from a C string")
    });
    let name = format(
        buffer,
        Some(c"%s %s"),
        &[
            text_argument(name.as_ref()),
            text_argument(prototype.name.as_ref()),
        ],
    )
    .to_owned();
    PlayerAbility {
        index: index as u16,
        r#type: prototype.r#type.clone(),
        desc: Some(description),
        name: Some(name),
        value: prototype.value,
        ..PlayerAbility::default()
    }
}

/// Read player abilities and the binding requests generated during finalization.
pub fn load_player_property(
    projections: &[Projection],
    context: &mut FileParserContext<'_>,
) -> Result<PlayerPropertyTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"player_property",
        || init_parse_player_prop(projections),
        run_parse_player_prop,
        context,
        |p, _| finish_parse_player_prop(p),
    )
}
