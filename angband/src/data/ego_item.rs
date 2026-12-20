#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::curse::OBJECT_MODIFIERS;
use super::datafile::{
    grab_int_range, grab_int_value, parse_file_quit_not_found, run_parser_with_contextual_finish,
    FileParseError, FileParserContext,
};
use super::object::{apply_random_item_values, ItemPropertyLookups};
use super::object_base::apply_item_flags;
use super::p_race::{apply_flag_values, split_flag_values, OBJECT_FLAG_NAMES};
use super::parser::{
    parser_destroy, parser_getint, parser_getrand, parser_getstr, parser_getsym, parser_hasval,
    parser_new, parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::util::{string_append, Log, Quit};
use crate::obj::tval::tval_find_idx;
use crate::obj::types::{
    Activation, ActivationId, EgoItem, EgoItemId, ObjectKind, PossItem, PossItemId,
};
use crate::obj::util::lookup_sval;
use crate::types::misc::{AngbandConstants, Errr};
use std::ffi::CStr;

/// The sentinel for a combat bonus without a minimum (src/obj-make.h:28).
pub const NO_MINIMUM: i32 = 255;

/// Lookups used by the ego-item directives.
pub struct EgoLookups<'a> {
    pub object_kinds: &'a [ObjectKind],
    pub activations: &'a [Activation],
    pub properties: ItemPropertyLookups<'a>,
}

/// Loaded ego items and their owned links to possible object kinds.
#[derive(Default)]
pub struct EgoTable {
    pub records: Vec<EgoItem>,
    pub possible_items: Vec<PossItem>,
}

/// Ego items under construction and their lookup tables.
pub struct EgoParse<'a> {
    pub table: EgoTable,
    pub lookups: EgoLookups<'a>,
}

fn state<'p, 'a>(p: &'p mut Parser<EgoParse<'a>>) -> &'p mut EgoParse<'a> {
    parser_priv(p).expect("ego parser state")
}

fn current_ego<'p>(p: &'p mut Parser<EgoParse<'_>>) -> &'p mut EgoItem {
    state(p).table.records.last_mut().expect("ego item record")
}

/// Look up an activation by its complete name (src/obj-init.c:findact:198-207).
pub(super) fn findact(activations: &[Activation], name: &CStr) -> Option<ActivationId> {
    activations
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, activation)| activation.name.as_deref() == Some(name))
        .map(|(index, _)| ActivationId(index as i32))
}

fn add_possible_kind(table: &mut EgoTable, kidx: u32) {
    let ego = table.records.last_mut().expect("ego item record");
    let id = PossItemId(table.possible_items.len());
    table.possible_items.push(PossItem {
        kidx,
        next: ego.poss_items,
    });
    ego.poss_items = Some(id);
}

/// Port of `src/obj-init.c:parse_ego_name:2256-2270`.
pub fn parse_ego_name(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).table.records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|index| EgoItemId(index as u32));
    records.push(EgoItem {
        name: Some(name),
        next,
        min_to_h: NO_MINIMUM,
        min_to_d: NO_MINIMUM,
        min_to_a: NO_MINIMUM,
        ..EgoItem::default()
    });
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_info:2272-2282`.
pub fn parse_ego_info(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let cost = parser_getint(p, log, c"cost")?;
    let rating = parser_getint(p, log, c"rating")?;
    let ego = current_ego(p);
    ego.cost = cost;
    ego.rating = rating;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_alloc:2284-2302`.
pub fn parse_ego_alloc(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let minmax = parser_getstr(p, log, c"minmax")?.to_owned();
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_ego(p).alloc_prob = parser_getint(p, log, c"common")?;
    let (mut min, mut max) = (0, 0);
    if grab_int_range(&mut min, &mut max, &minmax, Some(c"to")) != ParserError::None {
        return Ok(ParserError::InvalidAllocation);
    }
    if !(0..=255).contains(&min) || !(0..=255).contains(&max) {
        return Ok(ParserError::OutOfBounds);
    }
    let ego = current_ego(p);
    ego.alloc_min = min;
    ego.alloc_max = max;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_type:2304-2331`.
pub fn parse_ego_type(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if tval < 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    let mut found_kind = false;
    for (index, kind) in parse.lookups.object_kinds.iter().enumerate() {
        if kind.tval == tval {
            add_possible_kind(&mut parse.table, index as u32);
            found_kind = true;
        }
    }
    Ok(if found_kind {
        ParserError::None
    } else {
        ParserError::NoKindForEgoType
    })
}

/// Port of `src/obj-init.c:parse_ego_item:2333-2354`.
pub fn parse_ego_item(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let kinds = state(p).lookups.object_kinds;
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    let sval = lookup_sval(kinds, tval, Some(parser_getsym(p, log, c"sval")?));
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if tval < 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    if sval < 0 {
        return Ok(ParserError::UnrecognisedSval);
    }
    // The C dereferences this lookup directly once the subtype has resolved.
    let kind = kinds
        .iter()
        .find(|kind| kind.tval == tval && kind.sval == sval)
        .expect("object kind for a known ego subtype");
    add_possible_kind(&mut parse.table, kind.kidx);
    Ok(if kind.kidx == 0 {
        ParserError::InvalidItemNumber
    } else {
        ParserError::None
    })
}

/// Port of `src/obj-init.c:parse_ego_combat:2356-2369`.
pub fn parse_ego_combat(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let th = parser_getrand(p, log, c"th")?;
    let td = parser_getrand(p, log, c"td")?;
    let ta = parser_getrand(p, log, c"ta")?;
    let Some(ego) = state(p).table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    ego.to_h = th;
    ego.to_d = td;
    ego.to_a = ta;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_min:2371-2384`.
pub fn parse_ego_min(p: &mut Parser<EgoParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    let th = parser_getint(p, log, c"th")?;
    let td = parser_getint(p, log, c"td")?;
    let ta = parser_getint(p, log, c"ta")?;
    let Some(ego) = state(p).table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    ego.min_to_h = th;
    ego.min_to_d = td;
    ego.min_to_a = ta;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_act:2386-2395`.
pub fn parse_ego_act(p: &mut Parser<EgoParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let parse = state(p);
    let Some(ego) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    ego.activation = findact(parse.lookups.activations, &name);
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_time:2397-2405`.
pub fn parse_ego_time(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    current_ego(p).time = parser_getrand(p, log, c"time")?;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_flags:2407-2438`.
pub fn parse_ego_flags(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    let ego = current_ego(p);
    Ok(apply_item_flags(
        &mut ego.flags,
        &mut ego.kind_flags,
        &mut ego.el_info,
        &text,
    ))
}

/// Port of `src/obj-init.c:parse_ego_flags_off:2440-2462`.
pub fn parse_ego_flags_off(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    Ok(apply_flag_values(
        &mut current_ego(p).flags_off,
        &OBJECT_FLAG_NAMES,
        &text,
    ))
}

/// Port of `src/obj-init.c:parse_ego_values:2464-2496`.
pub fn parse_ego_values(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"values") {
        return Ok(ParserError::MissingField);
    }
    let text = parser_getstr(p, log, c"values")?.to_owned();
    let ego = current_ego(p);
    Ok(apply_random_item_values(
        &mut ego.modifiers,
        &mut ego.el_info,
        &text,
    ))
}

/// Port of `src/obj-init.c:parse_ego_min_val:2498-2525`.
pub fn parse_ego_min_val(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"min_values") {
        return Ok(ParserError::MissingField);
    }
    let text = parser_getstr(p, log, c"min_values")?.to_owned();
    let ego = current_ego(p);
    for token in split_flag_values(&text) {
        if grab_int_value(&mut ego.min_modifiers, &OBJECT_MODIFIERS, &token) != ParserError::None {
            return Ok(ParserError::InvalidValue);
        }
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_desc:2527-2535`.
pub fn parse_ego_desc(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let ego = current_ego(p);
    ego.text = string_append(ego.text.take(), Some(&text));
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_slay:2537-2556`.
pub fn parse_ego_slay(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let parse = state(p);
    let Some(ego) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = parse.lookups.properties.slay(&code) else {
        return Ok(ParserError::UnrecognisedSlay);
    };
    if ego.slays.is_empty() {
        ego.slays
            .resize(parse.lookups.properties.slays.len(), false);
    }
    ego.slays[index] = true;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_brand:2558-2577`.
pub fn parse_ego_brand(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let parse = state(p);
    let Some(ego) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = parse.lookups.properties.brand(&code) else {
        return Ok(ParserError::UnrecognisedBrand);
    };
    if ego.brands.is_empty() {
        ego.brands
            .resize(parse.lookups.properties.brands.len(), false);
    }
    ego.brands[index] = true;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_ego_curse:2579-2602`.
pub fn parse_ego_curse(
    p: &mut Parser<EgoParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let power = parser_getint(p, log, c"power")?;
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let parse = state(p);
    let Some(ego) = parse.table.records.last_mut() else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let Some(index) = parse.lookups.properties.curse(&name) else {
        return Ok(ParserError::UnrecognisedCurse);
    };
    if power > 0 {
        if ego.curses.is_empty() {
            ego.curses.resize(parse.lookups.properties.curses.len(), 0);
        }
        ego.curses[index] = power;
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:init_parse_ego:2604-2625`.
pub fn init_parse_ego(lookups: EgoLookups<'_>) -> Option<Parser<EgoParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(EgoParse {
            table: EgoTable::default(),
            lookups,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_ego_name);
    parser_reg(&mut p, c"info int cost int rating", parse_ego_info);
    parser_reg(&mut p, c"alloc int common str minmax", parse_ego_alloc);
    parser_reg(&mut p, c"type sym tval", parse_ego_type);
    parser_reg(&mut p, c"item sym tval sym sval", parse_ego_item);
    parser_reg(&mut p, c"combat rand th rand td rand ta", parse_ego_combat);
    parser_reg(&mut p, c"min-combat int th int td int ta", parse_ego_min);
    parser_reg(&mut p, c"act str name", parse_ego_act);
    parser_reg(&mut p, c"time rand time", parse_ego_time);
    parser_reg(&mut p, c"flags ?str flags", parse_ego_flags);
    parser_reg(&mut p, c"flags-off ?str flags", parse_ego_flags_off);
    parser_reg(&mut p, c"values str values", parse_ego_values);
    parser_reg(&mut p, c"min-values str min_values", parse_ego_min_val);
    parser_reg(&mut p, c"desc str text", parse_ego_desc);
    parser_reg(&mut p, c"slay str code", parse_ego_slay);
    parser_reg(&mut p, c"brand str code", parse_ego_brand);
    parser_reg(&mut p, c"curse sym name int power", parse_ego_curse);
    Some(p)
}

/// Port of `src/obj-init.c:run_parse_ego:2627-2629`.
pub fn run_parse_ego(
    p: &mut Parser<EgoParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"ego_item")
}

/// Port of `src/obj-init.c:finish_parse_ego:2631-2663`.
pub fn finish_parse_ego(
    p: Parser<EgoParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<EgoTable, Errr> {
    let mut p = p;
    let mut table = std::mem::take(&mut state(&mut p).table);
    let count = table.records.len();
    for (index, ego) in table.records.iter_mut().enumerate() {
        ego.eidx = index as u32;
        ego.next = (index + 1 < count).then(|| EgoItemId(index as u32 + 1));
    }
    table.records.push(EgoItem::default());
    constants.e_max = table.records.len() as u16;
    parser_destroy(p);
    Ok(table)
}

/// Port of `src/obj-init.c:cleanup_ego:2665-2686`.
pub fn cleanup_ego(data: &mut EgoTable) {
    *data = EgoTable::default();
}

/// Read ego-item records and their lists of possible object kinds.
pub fn load_ego_items(
    lookups: EgoLookups<'_>,
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<EgoTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"ego-items",
        || init_parse_ego(lookups),
        run_parse_ego,
        context,
        |p, _| finish_parse_ego(p, constants),
    )
}
