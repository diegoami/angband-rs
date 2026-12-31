#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::curse::{grab_element_flag, write_curse_kinds, CurseTable, OBJECT_MODIFIERS};
use super::datafile::{
    grab_flag, grab_int_range, grab_int_value, parse_file_quit_not_found,
    run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::ego_item::findact;
use super::object::{apply_item_resistance, ItemPropertyLookups};
use super::p_race::{split_flag_values, OBJECT_FLAG_NAMES};
use super::parser::{
    parser_destroy, parser_getchar, parser_getint, parser_getrand, parser_getstr, parser_getsym,
    parser_hasval, parser_new, parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::bitflag::{flag_has, flag_on};
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors, COLOUR_RED};
use crate::base::form::strnfmt;
use crate::base::util::{string_append, Log, Quit};
use crate::game::event::EventBus;
use crate::game::message::Messages;
use crate::list::elements::{ELEM_ACID, ELEM_POIS};
use crate::list::kind_flags::KF_INSTA_ART;
use crate::list::tvals::TV_LIGHT;
use crate::obj::tval::tval_find_idx;
use crate::obj::types::{
    Activation, Artifact, ArtifactId, ArtifactUpkeep, Brand, ObjectBase, ObjectBaseId, ObjectKind,
    Slay, EL_INFO_IGNORE, KF_SIZE,
};
use crate::obj::util::{lookup_kind, lookup_sval};
use crate::types::misc::{AngbandConstants, Errr, ObjectKindId, OF_SIZE};
use crate::types::state::VariadicArg;
use std::ffi::{CStr, CString};

/// Tables and diagnostics used by the artifact directives and finish hook.
pub struct ArtifactLookups<'a> {
    pub constants: &'a mut AngbandConstants,
    pub object_bases: &'a mut [ObjectBase],
    pub object_kinds: &'a mut Vec<ObjectKind>,
    pub activations: &'a [Activation],
    pub brands: &'a [Brand],
    pub slays: &'a [Slay],
    pub curses: &'a mut CurseTable,
    pub colors: &'a Colors,
    pub messages: &'a mut Messages,
    pub event_bus: &'a mut EventBus,
}

/// Loaded artifacts and the object kinds resolved after the final directive.
#[derive(Default)]
pub struct ArtifactTable {
    pub records: Vec<Artifact>,
    pub upkeep: Vec<ArtifactUpkeep>,
    pub unknown_item_kind: Option<ObjectKindId>,
    pub unknown_gold_kind: Option<ObjectKindId>,
    pub pile_kind: Option<ObjectKindId>,
    pub curse_object_kind: Option<ObjectKindId>,
}

/// Artifact data under construction, including mutable object-kind lookups.
pub struct ArtifactParse<'a> {
    pub table: ArtifactTable,
    pub lookups: ArtifactLookups<'a>,
}

impl ArtifactLookups<'_> {
    fn properties(&self) -> ItemPropertyLookups<'_> {
        ItemPropertyLookups {
            brands: self.brands,
            slays: self.slays,
            curses: &self.curses.records,
        }
    }

    fn kind_index(&mut self, tval: i32, sval: i32) -> Option<usize> {
        let resolved = lookup_kind(self.object_kinds, self.messages, self.event_bus, tval, sval)?;
        self.object_kinds
            .iter()
            .position(|kind| std::ptr::eq(kind, resolved))
    }
}

fn state<'p, 'a>(p: &'p mut Parser<ArtifactParse<'a>>) -> &'p mut ArtifactParse<'a> {
    parser_priv(p).expect("artifact parser state")
}

fn current_artifact<'p>(p: &'p mut Parser<ArtifactParse<'_>>) -> &'p mut Artifact {
    state(p).table.records.last_mut().expect("artifact record")
}

/// Register a new kind for a special artifact (src/obj-init.c:write_dummy_object_record:113-169).
fn write_dummy_object_record(
    art: &mut Artifact,
    name: &CStr,
    lookups: &mut ArtifactLookups<'_>,
) -> ParserError {
    lookups.constants.k_max = lookups.constants.k_max.wrapping_add(1);
    let index = usize::from(lookups.constants.k_max - 1);
    if index >= lookups.object_kinds.len() {
        lookups
            .object_kinds
            .resize_with(index + 1, ObjectKind::default);
    }
    let mut formatted = [0; 100];
    let length = strnfmt(
        &mut formatted,
        100,
        Some(c"& %s~"),
        &[VariadicArg::Text(name.to_owned())],
    );
    let formatted =
        CStr::from_bytes_with_nul(&formatted[..=length]).expect("formatted artifact kind");
    let dummy = &mut lookups.object_kinds[index];
    *dummy = ObjectKind {
        tval: art.tval,
        base: Some(ObjectBaseId(art.tval)),
        level: art.level,
        name: Some(formatted.to_owned()),
        kidx: index as u32,
        ..ObjectKind::default()
    };
    let Some(base) = lookups
        .object_bases
        .iter_mut()
        .find(|base| base.tval == dummy.tval)
    else {
        return ParserError::Internal;
    };
    base.num_svals += 1;
    dummy.sval = base.num_svals;
    art.sval = dummy.sval;
    dummy.d_char = i32::from(b'*');
    dummy.d_attr = COLOUR_RED;
    dummy.flags = base.flags;
    dummy.kind_flags = base.kind_flags;
    dummy.el_info = base.el_info;
    flag_on(&mut dummy.kind_flags, KF_SIZE, KF_INSTA_ART);
    ParserError::None
}

/// Port of `src/obj-init.c:parse_artifact_name:2701-2717`.
pub fn parse_artifact_name(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).table.records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|index| ArtifactId(index as u32));
    let mut art = Artifact {
        name: Some(name),
        next,
        ..Artifact::default()
    };
    // ELEM_BASE_MIN .. ELEM_HIGH_MIN (src/object.h:29-31).
    for element in &mut art.el_info[ELEM_ACID as usize..ELEM_POIS as usize] {
        element.flags |= EL_INFO_IGNORE as u8;
    }
    records.push(art);
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_base_object:2719-2742`.
pub fn parse_artifact_base_object(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    if tval < 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    current_artifact(p).tval = tval;
    let name = parser_getsym(p, log, c"sval")?.to_owned();
    let parse = state(p);
    let art = parse.table.records.last_mut().unwrap();
    let sval = lookup_sval(parse.lookups.object_kinds, tval, Some(&name));
    if sval < 0 {
        return Ok(write_dummy_object_record(art, &name, &mut parse.lookups));
    }
    art.sval = sval;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_graphics:2744-2765`.
pub fn parse_artifact_graphics(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let glyph = parser_getchar(p, log, c"glyph")?;
    let color = parser_getsym(p, log, c"color")?.to_owned();
    let parse = state(p);
    let Some(art) = parse.table.records.last() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let index = parse
        .lookups
        .kind_index(art.tval, art.sval)
        .expect("artifact base object kind");
    let kind = &mut parse.lookups.object_kinds[index];
    if !flag_has(&kind.kind_flags, KF_SIZE, KF_INSTA_ART) {
        return Ok(ParserError::NotSpecialArtifact);
    }
    kind.d_char = glyph;
    let colors = parse.lookups.colors;
    kind.d_attr = if color.as_bytes().len() > 1 {
        color_text_to_attr(colors, &color) as u8
    } else {
        color_char_to_attr(colors, color.as_bytes_with_nul()[0] as i8) as u8
    };
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_level:2767-2775`.
pub fn parse_artifact_level(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_artifact(p).level = parser_getint(p, log, c"level")?;
    Ok(ParserError::None)
}

fn set_kind_number(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
    token: &CStr,
    field: impl FnOnce(&mut Artifact) -> &mut i32,
    kind_field: impl FnOnce(&mut ObjectKind) -> &mut i32,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let Some(art) = parse.table.records.last() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let index = parse
        .lookups
        .kind_index(art.tval, art.sval)
        .expect("artifact base object kind");
    let value = parser_getint(p, log, token)?;
    let parse = state(p);
    *field(parse.table.records.last_mut().unwrap()) = value;
    let kind = &mut parse.lookups.object_kinds[index];
    if kind.kidx >= u32::from(parse.lookups.constants.ordinary_kind_max) {
        *kind_field(kind) = value;
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_weight:2777-2792`.
pub fn parse_artifact_weight(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_kind_number(
        p,
        log,
        c"weight",
        |art| &mut art.weight,
        |kind| &mut kind.weight,
    )
}

/// Port of `src/obj-init.c:parse_artifact_cost:2794-2809`.
pub fn parse_artifact_cost(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_kind_number(p, log, c"cost", |art| &mut art.cost, |kind| &mut kind.cost)
}

/// Port of `src/obj-init.c:parse_artifact_alloc:2811-2829`.
pub fn parse_artifact_alloc(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let minmax = parser_getstr(p, log, c"minmax")?.to_owned();
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_artifact(p).alloc_prob = parser_getint(p, log, c"common")?;
    let (mut min, mut max) = (0, 0);
    if grab_int_range(&mut min, &mut max, &minmax, Some(c"to")) != ParserError::None {
        return Ok(ParserError::InvalidAllocation);
    }
    if !(0..=255).contains(&min) || !(0..=255).contains(&max) {
        return Ok(ParserError::OutOfBounds);
    }
    let art = current_artifact(p);
    art.alloc_min = min;
    art.alloc_max = max;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_attack:2831-2843`.
pub fn parse_artifact_attack(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let dice = parser_getrand(p, log, c"hd")?;
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let hit = parser_getint(p, log, c"to-h")?;
    let damage = parser_getint(p, log, c"to-d")?;
    let art = current_artifact(p);
    art.dd = dice.dice;
    art.ds = dice.sides;
    art.to_h = hit;
    art.to_d = damage;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_armor:2845-2854`.
pub fn parse_artifact_armor(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let ac = parser_getint(p, log, c"ac")?;
    let bonus = parser_getint(p, log, c"to-a")?;
    let art = current_artifact(p);
    art.ac = ac;
    art.to_a = bonus;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_flags:2856-2883`.
pub fn parse_artifact_flags(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    let art = current_artifact(p);
    for flag in split_flag_values(&text) {
        let object =
            grab_flag(&mut art.flags, OF_SIZE, &OBJECT_FLAG_NAMES, &flag) == ParserError::None;
        let element = grab_element_flag(&mut art.el_info, &flag);
        if !object && !element {
            return Ok(ParserError::InvalidFlag);
        }
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_act:2885-2901`.
pub fn parse_artifact_act(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let parse = state(p);
    let Some(art) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let index = parse.lookups.kind_index(art.tval, art.sval);
    let activation = findact(parse.lookups.activations, &name);
    if art.tval == TV_LIGHT
        && parse.lookups.object_kinds[index.expect("artifact light kind")].kidx
            >= u32::from(parse.lookups.constants.ordinary_kind_max)
    {
        parse.lookups.object_kinds[index.unwrap()].activation = activation;
    } else {
        art.activation = activation;
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_time:2903-2918`.
pub fn parse_artifact_time(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let Some(art) = parse.table.records.last() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let index = parse.lookups.kind_index(art.tval, art.sval);
    let time = parser_getrand(p, log, c"time")?;
    let parse = state(p);
    let art = parse.table.records.last_mut().unwrap();
    if art.tval == TV_LIGHT
        && parse.lookups.object_kinds[index.expect("artifact light kind")].kidx
            >= u32::from(parse.lookups.constants.ordinary_kind_max)
    {
        parse.lookups.object_kinds[index.unwrap()].time = time;
    } else {
        art.time = time;
    }
    Ok(ParserError::None)
}

fn append_artifact_text(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut Artifact) -> &mut Option<CString>,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let field = field(current_artifact(p));
    *field = string_append(field.take(), Some(&text));
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_msg:2920-2928`.
pub fn parse_artifact_msg(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_artifact_text(p, log, |art| &mut art.alt_msg)
}

/// Port of `src/obj-init.c:parse_artifact_values:2930-2960`.
pub fn parse_artifact_values(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"values")?.to_owned();
    let art = current_artifact(p);
    for token in split_flag_values(&text) {
        let modifier =
            grab_int_value(&mut art.modifiers, &OBJECT_MODIFIERS, &token) == ParserError::None;
        if !apply_item_resistance(&mut art.el_info, &token) && !modifier {
            return Ok(ParserError::InvalidValue);
        }
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_desc:2962-2970`.
pub fn parse_artifact_desc(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_artifact_text(p, log, |art| &mut art.text)
}

/// Port of `src/obj-init.c:parse_artifact_slay:2972-2991`.
pub fn parse_artifact_slay(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let parse = state(p);
    let properties = parse.lookups.properties();
    let Some(art) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = properties.slay(&code) else {
        return Ok(ParserError::UnrecognisedSlay);
    };
    if art.slays.is_empty() {
        art.slays.resize(properties.slays.len(), false);
    }
    art.slays[index] = true;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_brand:2993-3012`.
pub fn parse_artifact_brand(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let parse = state(p);
    let properties = parse.lookups.properties();
    let Some(art) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = properties.brand(&code) else {
        return Ok(ParserError::UnrecognisedBrand);
    };
    if art.brands.is_empty() {
        art.brands.resize(properties.brands.len(), false);
    }
    art.brands[index] = true;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_artifact_curse:3014-3037`.
pub fn parse_artifact_curse(
    p: &mut Parser<ArtifactParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let power = parser_getint(p, log, c"power")?;
    let parse = state(p);
    let properties = parse.lookups.properties();
    let Some(art) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = properties.curse(&name) else {
        return Ok(ParserError::UnrecognisedCurse);
    };
    if power > 0 {
        if art.curses.is_empty() {
            art.curses.resize(properties.curses.len(), 0);
        }
        art.curses[index] = power;
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:init_parse_artifact:3039-3061`.
pub fn init_parse_artifact(lookups: ArtifactLookups<'_>) -> Option<Parser<ArtifactParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(ArtifactParse {
            table: ArtifactTable::default(),
            lookups,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_artifact_name);
    parser_reg(
        &mut p,
        c"base-object sym tval sym sval",
        parse_artifact_base_object,
    );
    parser_reg(
        &mut p,
        c"graphics char glyph sym color",
        parse_artifact_graphics,
    );
    parser_reg(&mut p, c"level int level", parse_artifact_level);
    parser_reg(&mut p, c"weight int weight", parse_artifact_weight);
    parser_reg(&mut p, c"cost int cost", parse_artifact_cost);
    parser_reg(&mut p, c"alloc int common str minmax", parse_artifact_alloc);
    parser_reg(
        &mut p,
        c"attack rand hd int to-h int to-d",
        parse_artifact_attack,
    );
    parser_reg(&mut p, c"armor int ac int to-a", parse_artifact_armor);
    parser_reg(&mut p, c"flags ?str flags", parse_artifact_flags);
    parser_reg(&mut p, c"act str name", parse_artifact_act);
    parser_reg(&mut p, c"time rand time", parse_artifact_time);
    parser_reg(&mut p, c"msg str text", parse_artifact_msg);
    parser_reg(&mut p, c"values str values", parse_artifact_values);
    parser_reg(&mut p, c"desc str text", parse_artifact_desc);
    parser_reg(&mut p, c"slay str code", parse_artifact_slay);
    parser_reg(&mut p, c"brand str code", parse_artifact_brand);
    parser_reg(&mut p, c"curse sym name int power", parse_artifact_curse);
    Some(p)
}

/// Port of `src/obj-init.c:run_parse_artifact:3063-3065`.
pub fn run_parse_artifact(
    p: &mut Parser<ArtifactParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"artifact")
}

fn generic_kind(lookups: &mut ArtifactLookups<'_>, tval: i32, name: &CStr) -> Option<ObjectKindId> {
    let sval = lookup_sval(lookups.object_kinds, tval, Some(name));
    lookup_kind(
        lookups.object_kinds,
        lookups.messages,
        lookups.event_bus,
        tval,
        sval,
    )
    .map(|kind| ObjectKindId(kind.kidx))
}

/// Number artifact records and their upkeep slots for either parser.
pub(crate) fn finish_artifact_records(parse: &mut ArtifactParse<'_>) -> ArtifactTable {
    let mut table = std::mem::take(&mut parse.table);
    table.records.insert(0, Artifact::default());
    let last = table.records.len() - 1;
    table.upkeep = vec![ArtifactUpkeep::default(); table.records.len()];
    for (index, art) in table.records.iter_mut().enumerate().skip(1) {
        art.aidx = index as u32;
        art.next = (index < last).then(|| ArtifactId(index as u32 + 1));
        table.upkeep[index].aidx = art.aidx;
    }
    parse.lookups.constants.a_max = table.records.len() as u16;
    table
}

/// Port of `src/obj-init.c:finish_parse_artifact:3067-3107`.
pub fn finish_parse_artifact(mut p: Parser<ArtifactParse<'_>>) -> Result<ArtifactTable, Errr> {
    let parse = state(&mut p);
    let mut table = finish_artifact_records(parse);
    let lookups = &mut parse.lookups;
    let none = tval_find_idx(Some(c"none"));
    table.unknown_item_kind = generic_kind(lookups, none, c"<unknown item>");
    table.unknown_gold_kind = generic_kind(lookups, none, c"<unknown treasure>");
    table.pile_kind = generic_kind(lookups, none, c"<pile>");
    table.curse_object_kind = generic_kind(lookups, none, c"<curse object>");
    write_curse_kinds(
        lookups.curses,
        lookups.object_kinds,
        table.curse_object_kind,
    );
    parser_destroy(p);
    Ok(table)
}

/// Port of `src/obj-init.c:cleanup_artifact:3109-3123`.
pub fn cleanup_artifact(data: &mut ArtifactTable) {
    *data = ArtifactTable::default();
}

/// Read artifacts, updating the special kinds they introduce.
pub fn load_artifacts(
    lookups: ArtifactLookups<'_>,
    context: &mut FileParserContext<'_>,
) -> Result<ArtifactTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"artifact",
        || init_parse_artifact(lookups),
        run_parse_artifact,
        context,
        |p, _| finish_parse_artifact(p),
    )
}
