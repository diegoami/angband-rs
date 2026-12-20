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
use super::p_race::apply_flag_values;
use super::parser::{
    parser_destroy, parser_getchar, parser_getint, parser_getstr, parser_getsym, parser_getuint,
    parser_hasval, parser_new, parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::bitflag::{flag_has, FLAG_END};
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors};
use crate::base::util::{string_append, Log, Quit};
use crate::cave::lookup_feat_code;
use crate::list::terrain_flags::{TF_COUNT, TF_SHOP};
use crate::types::cave::{Feature, FEAT_MAX, TF_SIZE};
use crate::types::misc::{AngbandConstants, Errr, FeatureId};
use std::ffi::{CStr, CString};

/// Fixed terrain slots and the currently selected feature.
pub struct TerrainParse<'a> {
    pub features: Vec<Feature>,
    pub current: Option<usize>,
    pub colors: &'a Colors,
}

// src/init.c:terrain_flags:151-157.
const TERRAIN_FLAGS: [Option<&CStr>; TF_COUNT + 1] = {
    let mut names = [None; TF_COUNT + 1];
    let mut index = 0;
    macro_rules! flag {
        ($name:ident, $description:literal) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("terrain flag contains a null byte"),
                };
            index += 1;
        };
    }
    crate::list_terrain_flags_entries!(flag);
    assert!(index == TF_COUNT);
    names
};

// src/player.h:105-113.
const DIGGING_RUBBLE: i32 = 0;
const DIGGING_MAX: i32 = 5;

fn state<'p, 'a>(p: &'p mut Parser<TerrainParse<'a>>) -> &'p mut TerrainParse<'a> {
    parser_priv(p).expect("terrain parser state")
}

fn current_feature<'p>(p: &'p mut Parser<TerrainParse<'_>>) -> Option<&'p mut Feature> {
    let state = state(p);
    state.features.get_mut(state.current?)
}

pub(super) fn data_color(colors: &Colors, color: &CStr) -> i32 {
    if color.to_bytes().len() > 1 {
        color_text_to_attr(colors, color)
    } else {
        color_char_to_attr(
            colors,
            color.to_bytes().first().copied().unwrap_or_default() as i8,
        )
    }
}

fn append_feature_text(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut Feature) -> &mut Option<CString>,
) -> Result<ParserError, Quit> {
    if current_feature(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let destination = field(current_feature(p).unwrap());
    *destination = string_append(destination.take(), Some(&text));
    Ok(ParserError::None)
}

/// ------------------------------------------------------------------------
/// Initialize terrain
/// ------------------------------------------------------------------------
/// Port of `src/init.c:parse_feat_code:2038-2056`.
pub fn parse_feat_code(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let index = lookup_feat_code(Some(parser_getstr(p, log, c"code")?));
    if index < 0 {
        return Ok(ParserError::OutOfBounds);
    }
    let state = state(p);
    state.features[index as usize].fidx = index;
    state.current = Some(index as usize);
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_feat_name:2058-2070`.
pub fn parse_feat_name(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let Some(feature) = current_feature(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    if feature.name.is_some() {
        return Ok(ParserError::RepeatedDirective);
    }
    feature.name = Some(name);
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_feat_graphics:2072-2089`.
pub fn parse_feat_graphics(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let glyph = parser_getchar(p, log, c"glyph")?;
    let color = parser_getsym(p, log, c"color")?.to_owned();
    let state = state(p);
    let Some(index) = state.current else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let feature = &mut state.features[index];
    feature.d_char = glyph;
    let attr = data_color(state.colors, &color);
    if attr < 0 {
        return Ok(ParserError::InvalidColor);
    }
    feature.d_attr = attr as u8;
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_feat_mimic:2091-2106`.
pub fn parse_feat_mimic(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let mimic = parser_getstr(p, log, c"feat")?.to_owned();
    let Some(feature) = current_feature(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let mimic = lookup_feat_code(Some(&mimic));
    if mimic < 0 {
        return Ok(ParserError::OutOfBounds);
    }
    feature.mimic = Some(FeatureId(mimic as u16));
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_feat_priority:2108-2116`.
pub fn parse_feat_priority(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let priority = parser_getuint(p, log, c"priority")? as u8;
    let Some(feature) = current_feature(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    feature.priority = priority;
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_feat_flags:2118-2138`.
pub fn parse_feat_flags(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_feature(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    Ok(apply_flag_values(
        &mut current_feature(p).unwrap().flags,
        &TERRAIN_FLAGS,
        &text,
    ))
}
/// Port of `src/init.c:parse_feat_digging:2140-2151`.
pub fn parse_feat_digging(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let dig = parser_getint(p, log, c"dig")?;
    let Some(feature) = current_feature(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    if !(DIGGING_RUBBLE + 1..DIGGING_MAX + 1).contains(&dig) {
        return Ok(ParserError::OutOfBounds);
    }
    feature.dig = dig as u8;
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_feat_desc:2153-2161`.
pub fn parse_feat_desc(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_feature_text(p, log, |feature| &mut feature.desc)
}
/// Port of `src/init.c:parse_feat_walk_msg:2163-2171`.
pub fn parse_feat_walk_msg(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_feature_text(p, log, |feature| &mut feature.walk_msg)
}
/// Port of `src/init.c:parse_feat_run_msg:2173-2181`.
pub fn parse_feat_run_msg(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_feature_text(p, log, |feature| &mut feature.run_msg)
}
/// Port of `src/init.c:parse_feat_hurt_msg:2183-2191`.
pub fn parse_feat_hurt_msg(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_feature_text(p, log, |feature| &mut feature.hurt_msg)
}
/// Port of `src/init.c:parse_feat_die_msg:2193-2201`.
pub fn parse_feat_die_msg(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_feature_text(p, log, |feature| &mut feature.die_msg)
}
/// Port of `src/init.c:parse_feat_confused_msg:2203-2212`.
pub fn parse_feat_confused_msg(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_feature_text(p, log, |feature| &mut feature.confused_msg)
}
/// Port of `src/init.c:parse_feat_look_prefix:2214-2223`.
pub fn parse_feat_look_prefix(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_feature_text(p, log, |feature| &mut feature.look_prefix)
}
/// Port of `src/init.c:parse_feat_look_in_preposition:2225-2234`.
pub fn parse_feat_look_in_preposition(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_feature_text(p, log, |feature| &mut feature.look_in_preposition)
}
/// Port of `src/init.c:parse_feat_resist_flag:2236-2248`.
pub fn parse_feat_resist_flag(
    p: &mut Parser<TerrainParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let flag = lookup_flag(&RACE_FLAGS, parser_getsym(p, log, c"flag")?);
    let Some(feature) = current_feature(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    if flag == FLAG_END {
        return Ok(ParserError::InvalidFlag);
    }
    feature.resist_flag = flag;
    Ok(ParserError::None)
}
/// Port of `src/init.c:init_parse_feat:2250-2278`.
pub fn init_parse_feat(colors: &Colors) -> Option<Parser<TerrainParse<'_>>> {
    let mut p = parser_new();
    parser_reg(&mut p, c"code str code", parse_feat_code);
    parser_reg(&mut p, c"name str name", parse_feat_name);
    parser_reg(
        &mut p,
        c"graphics char glyph sym color",
        parse_feat_graphics,
    );
    parser_reg(&mut p, c"mimic str feat", parse_feat_mimic);
    parser_reg(&mut p, c"priority uint priority", parse_feat_priority);
    parser_reg(&mut p, c"flags ?str flags", parse_feat_flags);
    parser_reg(&mut p, c"digging int dig", parse_feat_digging);
    parser_reg(&mut p, c"desc str text", parse_feat_desc);
    parser_reg(&mut p, c"walk-msg str text", parse_feat_walk_msg);
    parser_reg(&mut p, c"run-msg str text", parse_feat_run_msg);
    parser_reg(&mut p, c"hurt-msg str text", parse_feat_hurt_msg);
    parser_reg(&mut p, c"die-msg str text", parse_feat_die_msg);
    parser_reg(&mut p, c"confused-msg str text", parse_feat_confused_msg);
    parser_reg(&mut p, c"look-prefix str text", parse_feat_look_prefix);
    parser_reg(
        &mut p,
        c"look-in-preposition str text",
        parse_feat_look_in_preposition,
    );
    parser_reg(&mut p, c"resist-flag sym flag", parse_feat_resist_flag);
    parser_setpriv(
        &mut p,
        Some(TerrainParse {
            features: vec![Feature::default(); FEAT_MAX],
            current: None,
            colors,
        }),
    );
    Some(p)
}
/// Port of `src/init.c:run_parse_feat:2280-2282`.
pub fn run_parse_feat(
    p: &mut Parser<TerrainParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"terrain")
}
/// Port of `src/init.c:finish_parse_feat:2284-2315`.
pub fn finish_parse_feat(
    p: Parser<TerrainParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<Feature>, Errr> {
    let mut p = p;
    let mut features = std::mem::take(&mut state(&mut p).features);
    let mut shop_count = 0;
    for feature in &mut features {
        if flag_has(&feature.flags, TF_SIZE, TF_SHOP) {
            shop_count += 1;
            feature.shopnum = shop_count as u8;
        }
        for field in [&mut feature.look_prefix, &mut feature.look_in_preposition] {
            if field
                .as_ref()
                .is_some_and(|text| !text.to_bytes().ends_with(b" "))
            {
                *field = string_append(field.take(), Some(c" "));
            }
        }
    }
    constants.store_max = shop_count;
    parser_destroy(p);
    Ok(features)
}
/// Port of `src/init.c:cleanup_feat:2317-2331`.
pub fn cleanup_feat(data: &mut Vec<Feature>) {
    *data = Vec::new();
}

/// Read terrain into fixed feature slots and update the shop count.
pub fn load_terrain(
    colors: &Colors,
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<Vec<Feature>, FileParseError> {
    run_parser_with_contextual_finish(
        c"terrain",
        || init_parse_feat(colors),
        run_parse_feat,
        context,
        |p, _| finish_parse_feat(p, constants),
    )
}
