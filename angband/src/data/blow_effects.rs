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
use super::p_race::OBJECT_FLAG_NAMES;
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_new, parser_priv,
    parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors};
use crate::base::util::{string_append, Log, Quit};
use crate::list::projections::PROJ_MISSILE;
use crate::mon::types::{BlowEffect, BlowEffectId};
use crate::rules::project::proj_name_to_idx;
use crate::types::misc::{AngbandConstants, Errr};
use std::ffi::CStr;

/// Blow effects under construction and their shared color table.
pub struct BlowEffectParse<'a> {
    pub records: Vec<BlowEffect>,
    pub colors: &'a Colors,
}

fn state<'p, 'a>(p: &'p mut Parser<BlowEffectParse<'a>>) -> &'p mut BlowEffectParse<'a> {
    parser_priv(p).expect("blow effect parser state")
}

fn current_effect<'p>(p: &'p mut Parser<BlowEffectParse<'_>>) -> &'p mut BlowEffect {
    state(p).records.last_mut().expect("blow effect record")
}

/// Look up a name in the finished blow effect table
/// (`src/mon-init.c:findeff:279-287`).
pub(super) fn findeff(effects: &[BlowEffect], eff_name: &CStr) -> Option<BlowEffectId> {
    effects
        .iter()
        .position(|effect| effect.name.as_deref() == Some(eff_name))
        .map(|index| BlowEffectId(index as u16))
}

// src/mon-init.c:flag_index_by_name:75-85. Its flag table ends in the
// empty string rather than the NULL terminator of OBJECT_FLAG_NAMES.
fn flag_index_by_name(name: &CStr) -> i32 {
    if name.is_empty() {
        (OBJECT_FLAG_NAMES.len() - 1) as i32
    } else {
        code_index_in_array(&OBJECT_FLAG_NAMES, name)
    }
}

/// Port of `src/mon-init.c:parse_eff_name:289-299`.
pub fn parse_eff_name(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|index| BlowEffectId(index as u16));
    records.push(BlowEffect {
        name: Some(name),
        next,
        ..BlowEffect::default()
    });
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_eff_power:301-306`.
pub fn parse_eff_power(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    current_effect(p).power = parser_getint(p, log, c"power")?;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_eff_eval:308-313`.
pub fn parse_eff_eval(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    current_effect(p).eval = parser_getint(p, log, c"eval")?;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_eff_desc:315-321`.
pub fn parse_eff_desc(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let text = parser_getstr(p, log, c"desc")?.to_owned();
    let effect = current_effect(p);
    effect.desc = string_append(effect.desc.take(), Some(&text));
    Ok(ParserError::None)
}

fn set_color(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut BlowEffect) -> &mut u8,
) -> Result<ParserError, Quit> {
    let state = state(p);
    if state.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let colors = state.colors;
    let color = parser_getsym(p, log, c"color")?;
    let attr = if color.to_bytes().len() > 1 {
        color_text_to_attr(colors, color)
    } else {
        color_char_to_attr(colors, color.to_bytes_with_nul()[0] as i8)
    };
    if attr < 0 {
        return Ok(ParserError::InvalidColor);
    }
    *field(current_effect(p)) = attr as u8;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_eff_lore_color:323-340`.
pub fn parse_eff_lore_color(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_color(p, log, |effect| &mut effect.lore_attr)
}

/// Port of `src/mon-init.c:parse_eff_lore_color_resist:342-359`.
pub fn parse_eff_lore_color_resist(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_color(p, log, |effect| &mut effect.lore_attr_resist)
}

/// Port of `src/mon-init.c:parse_eff_lore_color_immune:361-378`.
pub fn parse_eff_lore_color_immune(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_color(p, log, |effect| &mut effect.lore_attr_immune)
}

/// Port of `src/mon-init.c:parse_eff_effect_type:380-386`.
pub fn parse_eff_effect_type(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    current_effect(p).effect_type = Some(parser_getstr(p, log, c"type")?.to_owned());
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_eff_resist:388-401`.
pub fn parse_eff_resist(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let resist = parser_getstr(p, log, c"resist")?.to_owned();
    let effect = current_effect(p);
    effect.resist = match effect.effect_type.as_deref() {
        Some(kind) if kind == c"element" => proj_name_to_idx(Some(&resist)),
        Some(kind) if kind == c"flag" => flag_index_by_name(&resist),
        _ => return Ok(ParserError::MissingBlowEffType),
    };
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_eff_lash_type:403-411`.
pub fn parse_eff_lash_type(
    p: &mut Parser<BlowEffectParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let kind = proj_name_to_idx(Some(parser_getstr(p, log, c"type")?));
    current_effect(p).lash_type = if kind >= 0 { kind } else { PROJ_MISSILE };
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:init_parse_eff:413-427`.
pub fn init_parse_eff(colors: &Colors) -> Option<Parser<BlowEffectParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(BlowEffectParse {
            records: Vec::new(),
            colors,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_eff_name);
    parser_reg(&mut p, c"power int power", parse_eff_power);
    parser_reg(&mut p, c"eval int eval", parse_eff_eval);
    parser_reg(&mut p, c"desc str desc", parse_eff_desc);
    parser_reg(&mut p, c"lore-color-base sym color", parse_eff_lore_color);
    parser_reg(
        &mut p,
        c"lore-color-resist sym color",
        parse_eff_lore_color_resist,
    );
    parser_reg(
        &mut p,
        c"lore-color-immune sym color",
        parse_eff_lore_color_immune,
    );
    parser_reg(&mut p, c"effect-type str type", parse_eff_effect_type);
    parser_reg(&mut p, c"resist str resist", parse_eff_resist);
    parser_reg(&mut p, c"lash-type str type", parse_eff_lash_type);
    Some(p)
}

/// Port of `src/mon-init.c:run_parse_eff:429-431`.
pub fn run_parse_eff(
    p: &mut Parser<BlowEffectParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"blow_effects")
}

/// Port of `src/mon-init.c:finish_parse_eff:433-462`.
pub fn finish_parse_eff(
    p: Parser<BlowEffectParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<BlowEffect>, Errr> {
    let mut p = p;
    let mut records = std::mem::take(&mut state(&mut p).records);
    let count = records.len();
    for (index, effect) in records.iter_mut().enumerate() {
        effect.next = (index + 1 < count).then(|| BlowEffectId(index as u16 + 1));
    }
    records.push(BlowEffect::default());
    constants.blow_effects_max = records.len() as u16;
    parser_destroy(p);
    Ok(records)
}

/// Port of `src/mon-init.c:cleanup_eff:464-477`.
pub fn cleanup_eff(data: &mut Vec<BlowEffect>) {
    data.clear();
}

/// Read blow effect records with the shared file driver.
pub fn load_blow_effects(
    colors: &Colors,
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<Vec<BlowEffect>, FileParseError> {
    run_parser_with_contextual_finish(
        c"blow_effects",
        || init_parse_eff(colors),
        run_parse_eff,
        context,
        |p, _| finish_parse_eff(p, constants),
    )
}
