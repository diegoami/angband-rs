#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{
    flag_diff, flag_has, flag_inter, flag_is_empty, flag_is_subset, flag_negate, flag_on,
    flag_union,
};
use crate::base::form::{format, FormatBuffer};
use crate::base::quark::quark_add;
use crate::base::rand::{randcalc_max, randcalc_min};
use crate::base::types::loc_is_zero;
use crate::cave::map::square_light_spot;
use crate::cave::square::{
    square_excise_object, square_holds_object, square_object, square_pile_mut,
};
use crate::game::event::event_signal;
use crate::game::message::{msg, msgt};
use crate::list::kind_flags::KF_EASY_KNOW;
use crate::list::message::MSG_RUNE;
use crate::list::object_flags::OF_MAX;
use crate::list::object_modifiers::OBJ_MOD_MAX;
use crate::list::stats::STAT_MAX;
use crate::list::terrain::FEAT_HOME;
use crate::mon::types::Monster;
use crate::obj::curse::{curses_are_equal, lookup_curse};
use crate::obj::desc::{object_desc, ODESC_BASE, ODESC_FULL, ODESC_PREFIX};
use crate::obj::gear::{gear_to_label, object_is_carried, slot_by_name, slot_object};
use crate::obj::ignore::{
    autoinscribe_ground, autoinscribe_pack, kind_ignore_when_aware, kind_is_ignored_unaware,
    PN_IGNORE,
};
use crate::obj::pile::{object_new, pile_insert_end};
use crate::obj::properties::{
    create_obj_flag_mask, flag_message, lookup_obj_property, sustain_flag,
};
use crate::obj::slays::same_monsters_slain;
use crate::obj::tval::{
    tval_find_idx, tval_is_body_armor, tval_is_chest, tval_is_jewelry, tval_is_launcher,
    tval_is_money, tval_is_wearable,
};
use crate::obj::types::{
    CurseData, DetachedObject, EgoItem, Object, ObjectKind, ObjectLocation, Quark, ELEM_HIGH_MAX,
    ELEM_MAX, KF_SIZE, OBJ_NOTICE_ASSESSED, OBJ_NOTICE_WORN, OBJ_PROPERTY_FLAG, OBJ_PROPERTY_MOD,
    OFID_TIMED, OFID_WIELD, OFT_CURSE_ONLY, OFT_DIG, OFT_LIGHT, OFT_MAX, OFT_NONE, OFT_THROW,
    OF_SIZE,
};
use crate::obj::util::lookup_sval;
use crate::obj::util::object_flags;
use crate::player::history::history_find_artifact;
use crate::player::player_exp_gain;
use crate::player::types::{ChunkId, Player};
use crate::player::util::lookup_player_shape;
use crate::types::cave::Chunk;
use crate::types::event::GameEventType::{EVENT_EQUIPMENT, EVENT_INVENTORY};
use crate::types::misc::{Bitflag, Loc, ObjectContainer, ObjectId, ObjectRef};
use crate::types::slots;
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng, VariadicArg};
use crate::types::store::StoreId;
use std::ffi::{CStr, CString};

/// `enum rune_variety` (`obj-knowledge.h:23-31`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum RuneVariety {
    Combat = 0,
    Modifier,
    Resistance,
    Brand,
    Slay,
    Curse,
    Flag,
}

/// `struct rune` (`obj-knowledge.h:41-46`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rune {
    pub variety: RuneVariety,
    /// Property index within this variety.
    pub index: i32,
    /// Autoinscription quark, or zero when absent.
    pub note: Quark,
    pub name: Option<CString>,
}

// `enum combat_runes` (obj-knowledge.h:34-39).
const COMBAT_RUNE_TO_A: i32 = 0;
const COMBAT_RUNE_TO_H: i32 = 1;
const COMBAT_RUNE_TO_D: i32 = 2;

/// Build rune records in table order from the loaded property data.
/// `src/obj-knowledge.c:init_rune:75-193` (static).
pub(crate) fn init_rune(game_data: &GameData) -> Vec<Rune> {
    let mut runes = Vec::new();
    let mut push = |variety, index, name| {
        runes.push(Rune {
            variety,
            index,
            note: 0,
            name,
        });
    };

    for (index, name) in [
        (COMBAT_RUNE_TO_A, c"enchantment to armor"),
        (COMBAT_RUNE_TO_H, c"enchantment to hit"),
        (COMBAT_RUNE_TO_D, c"enchantment to damage"),
    ] {
        push(RuneVariety::Combat, index, Some(name.to_owned()));
    }
    for index in 0..OBJ_MOD_MAX {
        let property = lookup_obj_property(game_data, OBJ_PROPERTY_MOD as i32, index);
        push(
            RuneVariety::Modifier,
            index,
            property.and_then(|property| property.name.clone()),
        );
    }
    for index in 0..ELEM_HIGH_MAX {
        push(
            RuneVariety::Resistance,
            index,
            game_data
                .projections
                .get(index as usize)
                .and_then(|projection| projection.name.clone()),
        );
    }
    for (index, brand) in game_data.brands.iter().enumerate().skip(1) {
        let Some(name) = &brand.name else {
            continue;
        };
        if !game_data.brands[1..index]
            .iter()
            .any(|earlier| earlier.name.as_ref() == Some(name))
        {
            push(RuneVariety::Brand, index as i32, Some(name.clone()));
        }
    }
    for (index, slay) in game_data.slays.iter().enumerate().skip(1) {
        let Some(name) = &slay.name else {
            continue;
        };
        if !(1..index).any(|earlier| same_monsters_slain(game_data, index as i32, earlier as i32)) {
            push(RuneVariety::Slay, index as i32, Some(name.clone()));
        }
    }
    for (index, curse) in game_data.curses.records.iter().enumerate().skip(1) {
        if let Some(name) = &curse.name {
            push(RuneVariety::Curse, index as i32, Some(name.clone()));
        }
    }
    let excluded =
        [OFT_NONE, OFT_LIGHT, OFT_DIG, OFT_THROW, OFT_CURSE_ONLY].map(|kind| kind as i32);
    for index in 1..OF_MAX {
        let Some(property) = lookup_obj_property(game_data, OBJ_PROPERTY_FLAG as i32, index) else {
            continue;
        };
        if !excluded.contains(&property.subtype) {
            push(RuneVariety::Flag, index, property.name.clone());
        }
    }
    runes
}

/// The number of runes.
/// Port of `src/obj-knowledge.c:max_runes:234-237`.
pub fn max_runes(game_state: &GameState) -> i32 {
    game_state.runes.len() as i32
}

/// The variety of a rune.
/// Port of `src/obj-knowledge.c:rune_variety:242-245`.
pub fn rune_variety(game_state: &GameState, i: usize) -> RuneVariety {
    game_state.runes[i].variety
}

/// The display name of a rune.
/// Port of `src/obj-knowledge.c:rune_name:325-341`.
pub fn rune_name(game_state: &GameState, i: usize) -> Option<CString> {
    let rune = &game_state.runes[i];
    let template = match rune.variety {
        RuneVariety::Brand => c"%s brand",
        RuneVariety::Slay => c"slay %s",
        RuneVariety::Curse => c"%s curse",
        RuneVariety::Resistance => c"resist %s",
        _ => c"%s",
    };
    let args = [VariadicArg::Text(rune.name.clone().unwrap_or_default())];
    Some(format(&mut FormatBuffer::default(), Some(template), &args).to_owned())
}

/// The description of a rune.
/// Port of `src/obj-knowledge.c:rune_desc:346-401`.
pub fn rune_desc(game_data: &GameData, game_state: &GameState, i: usize) -> Option<CString> {
    let rune = game_state.runes.get(i)?;
    let template = match rune.variety {
        RuneVariety::Combat => {
            let description = match rune.index {
                COMBAT_RUNE_TO_A => c"Object magically increases the player's armor class",
                COMBAT_RUNE_TO_H => c"Object magically increases the player's chance to hit",
                COMBAT_RUNE_TO_D => c"Object magically increases the player's damage",
                _ => return None,
            };
            return Some(description.to_owned());
        }
        RuneVariety::Modifier => c"Object gives the player a magical bonus to %s.",
        RuneVariety::Resistance => c"Object affects the player's resistance to %s.",
        RuneVariety::Brand => c"Object brands the player's attacks with %s.",
        RuneVariety::Slay => c"Object makes the player's attacks against %s more powerful.",
        RuneVariety::Curse => c"Object %s.",
        RuneVariety::Flag => c"Object gives the player the property of %s.",
    };
    let name = match rune.variety {
        RuneVariety::Curse => game_data
            .curses
            .records
            .get(rune.index as usize)?
            .desc
            .as_ref(),
        _ => rune.name.as_ref(),
    };
    let args = [VariadicArg::Text(name.cloned().unwrap_or_default())];
    Some(format(&mut FormatBuffer::default(), Some(template), &args).to_owned())
}

/// The autoinscription index for a rune, or zero when absent.
/// Port of `src/obj-knowledge.c:rune_note:406-409`.
pub fn rune_note(game_state: &GameState, i: usize) -> Quark {
    game_state.runes[i].note
}

/// Set or clear a rune's autoinscription.
/// Port of `src/obj-knowledge.c:rune_set_note:414-422`.
pub fn rune_set_note(game_state: &mut GameState, i: usize, inscription: Option<&CStr>) {
    let rune = &mut game_state.runes[i];
    rune.note = inscription.map_or(0, |text| quark_add(&mut game_state.quarks, text));
}

fn record_has_rune(record: &Object, rune: &Rune) -> bool {
    let index = rune.index as usize;
    match rune.variety {
        RuneVariety::Combat => match rune.index {
            COMBAT_RUNE_TO_A => record.to_a != 0,
            COMBAT_RUNE_TO_H => record.to_h != 0,
            COMBAT_RUNE_TO_D => record.to_d != 0,
            _ => false,
        },
        RuneVariety::Modifier => record.modifiers.get(index).is_some_and(|&value| value != 0),
        RuneVariety::Resistance => record
            .el_info
            .get(index)
            .is_some_and(|info| info.res_level != 0),
        RuneVariety::Brand => record.brands.get(index) == Some(&true),
        RuneVariety::Slay => record.slays.get(index) == Some(&true),
        RuneVariety::Curse => record
            .curses
            .get(index)
            .is_some_and(|curse| curse.power != 0),
        RuneVariety::Flag => flag_has(&record.flags, OF_SIZE, rune.index),
    }
}

/// Whether the player's learned record contains the rune's representative property.
/// Port of `src/obj-knowledge.c:player_knows_rune:253-320`.
pub fn player_knows_rune(
    game_data: &GameData,
    game_state: &GameState,
    p: &Player,
    i: usize,
) -> bool {
    let Some(rune) = game_state.runes.get(i) else {
        return false;
    };
    debug_assert!(match rune.variety {
        RuneVariety::Brand => (rune.index as usize) < game_data.brands.len(),
        RuneVariety::Slay => (rune.index as usize) < game_data.slays.len(),
        RuneVariety::Curse => (rune.index as usize) < game_data.curses.records.len(),
        _ => true,
    });
    p.obj_k
        .as_deref()
        .is_some_and(|learned| record_has_rune(learned, rune))
}

/// Whether an object has any property represented by this rune.
/// Port of `src/obj-knowledge.c:object_has_rune:603-671`.
pub fn object_has_rune(
    game_data: &GameData,
    game_state: &GameState,
    obj: &Object,
    rune_no: i32,
) -> bool {
    let Some(rune) = game_state.runes.get(rune_no as usize) else {
        return false;
    };
    match (rune.variety, rune.index) {
        (RuneVariety::Combat, COMBAT_RUNE_TO_H) => !object_has_standard_to_h(game_data, obj),
        (RuneVariety::Brand, _) => obj
            .brands
            .iter()
            .zip(&game_data.brands)
            .any(|(&present, brand)| present && brand.name == rune.name),
        (RuneVariety::Slay, index) => obj
            .slays
            .iter()
            .take(game_data.slays.len())
            .enumerate()
            .any(|(i, &present)| present && same_monsters_slain(game_data, index, i as i32)),
        _ => record_has_rune(obj, rune),
    }
}

/// Check if a brand is known to the player.
/// Port of `src/obj-knowledge.c:player_knows_brand:436-439`.
pub fn player_knows_brand(p: Option<&mut Player>, i: i32) -> bool {
    p.and_then(|p| p.obj_k.as_deref())
        .and_then(|known| known.brands.get(i as usize))
        == Some(&true)
}

/// Check if a slay is known to the player.
/// Port of `src/obj-knowledge.c:player_knows_slay:447-450`.
pub fn player_knows_slay(p: Option<&mut Player>, i: i32) -> bool {
    p.and_then(|p| p.obj_k.as_deref())
        .and_then(|known| known.slays.get(i as usize))
        == Some(&true)
}

fn learned_curse(known: &Object, index: usize) -> bool {
    known
        .curses
        .get(index)
        .is_some_and(|curse| curse.power == 1)
}

/// Check if a curse is known to the player.
/// Port of `src/obj-knowledge.c:player_knows_curse:458-461`.
pub fn player_knows_curse(p: Option<&mut Player>, index: i32) -> bool {
    p.and_then(|p| p.obj_k.as_deref())
        .is_some_and(|known| learned_curse(known, index as usize))
}

fn ego_indexed_flags_known(required: &[bool], learned: &[bool], count: usize) -> bool {
    required
        .iter()
        .take(count)
        .enumerate()
        .skip(1)
        .all(|(i, &needed)| !needed || learned.get(i) == Some(&true))
}

/// Whether the player knows an ego's properties, accounting for an optional actual roll.
/// Port of `src/obj-knowledge.c:player_knows_ego:475-533`.
pub fn player_knows_ego(
    game_data: &GameData,
    rng: &mut Rng,
    p: Option<&mut Player>,
    ego: Option<&mut EgoItem>,
    obj: Option<&Object>,
) -> bool {
    let Some((ego, learned)) = ego.zip(p.and_then(|p| p.obj_k.as_deref())) else {
        return false;
    };
    learned_ego(game_data, learned, ego, obj)
}

fn learned_ego(
    game_data: &GameData,
    learned: &Object,
    ego: &EgoItem,
    obj: Option<&Object>,
) -> bool {
    if !flag_is_subset(&learned.flags, &ego.flags, OF_SIZE) {
        return false;
    }
    for (index, &modifier) in ego.modifiers.iter().enumerate() {
        let max = randcalc_max(modifier);
        let min = randcalc_min(modifier);
        if (max > 0 || min < 0)
            && learned.modifiers[index] == 0
            && (i64::from(max) * i64::from(min) > 0
                || obj.is_none_or(|obj| obj.modifiers[index] != 0))
        {
            return false;
        }
    }
    ego.el_info
        .iter()
        .zip(&learned.el_info)
        .all(|(required, present)| required.res_level == 0 || present.res_level != 0)
        && ego_indexed_flags_known(&ego.brands, &learned.brands, game_data.brands.len())
        && ego_indexed_flags_known(&ego.slays, &learned.slays, game_data.slays.len())
        && ego
            .curses
            .iter()
            .take(game_data.curses.records.len())
            .enumerate()
            .skip(1)
            .all(|(i, &power)| power == 0 || learned_curse(learned, i))
}

/// Whether the remembered record has the object's effect.
/// Port of `src/obj-knowledge.c:object_effect_is_known:540-545`.
pub fn object_effect_is_known(obj: &Object, known: Option<&Object>) -> bool {
    known.is_some_and(|known| known.effect == obj.effect)
}

/// Whether the remembered record identifies the object as an artifact.
/// Port of `src/obj-knowledge.c:object_is_known_artifact:552-556`.
pub fn object_is_known_artifact(obj: &Object, known: Option<&Object>) -> bool {
    known.is_some_and(|known| known.artifact.is_some())
}

/// Compare the presence of brands or slays indexed by a loaded table. An empty
/// slice represents an absent table on the object.
fn indexed_flags_known(actual: &[bool], known: &[bool], count: usize) -> bool {
    actual.is_empty()
        || (!known.is_empty()
            && actual
                .iter()
                .take(count)
                .enumerate()
                .all(|(index, &present)| !present || known.get(index) == Some(&true)))
}

/// Compare the non-curse properties of an actual and remembered object.
/// `src/obj-knowledge.c:object_non_curse_runes_known:678-727` (static).
fn object_non_curse_runes_known(game_data: &GameData, obj: &Object, known: &Object) -> bool {
    (obj.to_a, obj.to_h, obj.to_d) == (known.to_a, known.to_h, known.to_d)
        && obj.modifiers == known.modifiers
        && obj
            .el_info
            .iter()
            .zip(&known.el_info)
            .all(|(actual, known)| actual.res_level == 0 || known.res_level != 0)
        && indexed_flags_known(&obj.brands, &known.brands, game_data.brands.len())
        && indexed_flags_known(&obj.slays, &known.slays, game_data.slays.len())
        && flag_is_subset(&known.flags, &obj.flags, OF_SIZE)
}

/// Whether the remembered record accounts for all the object's runes.
/// Port of `src/obj-knowledge.c:object_runes_known:734-746`.
pub fn object_runes_known(game_data: &GameData, obj: &Object, known: Option<&Object>) -> bool {
    let Some(known) = known else {
        return false;
    };
    curses_are_equal(game_data, Some(obj), Some(known))
        && object_non_curse_runes_known(game_data, obj, known)
}

/// Whether the object's runes and its effect are known.
/// Port of `src/obj-knowledge.c:object_fully_known:754-763`.
pub fn object_fully_known(game_data: &GameData, obj: &Object, known: Option<&Object>) -> bool {
    object_runes_known(game_data, obj, known) && object_effect_is_known(obj, known)
}

/// Whether the player can determine the presence of a flag on the object.
/// Port of `src/obj-knowledge.c:object_flag_is_known:773-786`.
pub fn object_flag_is_known(
    game_data: &GameData,
    p: &Player,
    obj: &Object,
    known: Option<&Object>,
    flag: i32,
) -> bool {
    object_fully_known(game_data, obj, known)
        || p.obj_k
            .as_ref()
            .is_some_and(|learned| flag_has(&learned.flags, OF_SIZE, flag))
        || known.is_some_and(|known| flag_has(&known.flags, OF_SIZE, flag))
}

/// Whether the player knows the object's properties for an element.
/// Port of `src/obj-knowledge.c:object_element_is_known:795-810`.
pub fn object_element_is_known(
    game_data: &GameData,
    p: &Player,
    obj: &Object,
    known: Option<&Object>,
    element: i32,
) -> bool {
    if !(0..ELEM_MAX as i32).contains(&element) {
        return false;
    }
    let element = element as usize;
    object_fully_known(game_data, obj, known)
        || p.obj_k
            .as_ref()
            .is_some_and(|learned| learned.el_info[element].res_level != 0)
        || known.is_some_and(|known| known.el_info[element].res_level != 0)
}

fn loaded_kind<'a>(game_data: &'a GameData, obj: &Object) -> &'a ObjectKind {
    let id = obj.kind.expect("a loaded object kind");
    &game_data.object_kinds.records[id.0 as usize]
}

/// Whether the object's kind is aware and has the easy-know flag.
/// Port of `src/obj-knowledge.c:easy_know:2247-2254`.
pub fn easy_know(game_data: &GameData, obj: &Object) -> bool {
    let kind = loaded_kind(game_data, obj);
    kind.aware && flag_has(&kind.kind_flags, KF_SIZE, KF_EASY_KNOW)
}

/// Whether the object's kind is aware.
/// Port of `src/obj-knowledge.c:object_flavor_is_aware:2261-2265`.
pub fn object_flavor_is_aware(game_data: &GameData, obj: &Object) -> bool {
    loaded_kind(game_data, obj).aware
}

/// Whether an object of this kind has been tried.
/// Port of `src/obj-knowledge.c:object_flavor_was_tried:2272-2276`.
pub fn object_flavor_was_tried(game_data: &GameData, obj: &Object) -> bool {
    loaded_kind(game_data, obj).tried
}

/// Check whether the object's to-hit value is standard for its kind.
/// Port of `src/obj-knowledge.c:object_has_standard_to_h:584-595`.
pub fn object_has_standard_to_h(game_data: &GameData, obj: &Object) -> bool {
    if obj.kind.is_none() {
        return true;
    }
    if tval_is_body_armor(Some(obj)) {
        let kind = loaded_kind(game_data, obj);
        if randcalc_min(kind.to_h) == randcalc_max(kind.to_h) {
            return i32::from(obj.to_h) == kind.to_h.base;
        }
    }
    obj.to_h == 0
}

/// Copy the basic visible details and apply learned base properties.
/// Port of `src/obj-knowledge.c:object_set_base_known:820-857`.
pub fn object_set_base_known(game_data: &GameData, p: &Object, obj: &Object, known: &mut Object) {
    let kind = loaded_kind(game_data, obj);
    known.kind = obj.kind;
    known.tval = obj.tval;
    known.sval = obj.sval;
    known.weight = obj.weight;
    known.number = obj.number;

    if known.dd == 0 {
        known.dd = kind.dd.wrapping_mul(i32::from(p.dd)) as u8;
    }
    if known.ds == 0 {
        known.ds = kind.ds.wrapping_mul(i32::from(p.ds)) as u8;
    }
    if known.ac == 0 {
        known.ac = kind.ac.wrapping_mul(i32::from(p.ac)) as i16;
    }
    if object_has_standard_to_h(game_data, obj) {
        known.to_h = kind.to_h.base as i16;
    }
    if tval_is_launcher(Some(obj)) {
        known.pval = obj.pval;
    }

    let wearable = tval_is_wearable(Some(obj));
    let flavored = kind.flavor.is_some();
    if (kind.aware && flavored) || (!wearable && !flavored) {
        known.pval = obj.pval;
        known.effect = obj.effect;
    }
    if wearable && kind.effect.is_some() && kind.aware {
        known.effect = obj.effect;
    }
}

fn project_indexed_flags(actual: &[bool], learned: &[bool], known: &mut Vec<bool>, count: usize) {
    if actual.is_empty() {
        return;
    }
    let mut any_known = false;
    for index in 1..count {
        if actual.get(index) == Some(&true) && learned.get(index) == Some(&true) {
            if known.len() < count {
                known.resize(count, false);
            }
            known[index] = true;
            any_known = true;
        } else if let Some(value) = known.get_mut(index) {
            *value = false;
        }
    }
    if !any_known {
        *known = Vec::new();
    }
}

fn project_curses(
    actual: &[CurseData],
    learned: &[CurseData],
    known: &mut Vec<CurseData>,
    count: usize,
) {
    let mut any_known = false;
    for index in 1..count {
        let power = actual.get(index).map_or(0, |curse| curse.power);
        if power != 0 && learned.get(index).is_some_and(|curse| curse.power != 0) {
            if known.len() < count {
                known.resize(count, CurseData::default());
            }
            known[index].power = power;
            any_known = true;
        } else if let Some(value) = known.get_mut(index) {
            value.power = 0;
        }
    }
    if !any_known {
        *known = Vec::new();
    }
}

/// Project learned properties into a remembered record.
///
/// Returns whether the record is for an assessed object with a concrete kind,
/// which can proceed to ego and flavor updates.
/// `src/obj-knowledge.c:player_know_object:1022-1152` (property projection).
pub fn project_object_knowledge(
    game_data: &GameData,
    learned: &Object,
    obj: &Object,
    known: &mut Object,
) -> bool {
    if obj.kind != known.kind {
        return false;
    }
    if obj.kind.is_some() && known.notice & OBJ_NOTICE_ASSESSED as u8 == 0 {
        object_set_base_known(game_data, learned, obj, known);
        return false;
    }

    known.dd = obj.dd.wrapping_mul(learned.dd);
    known.ds = obj.ds.wrapping_mul(learned.ds);
    known.ac = obj.ac.wrapping_mul(learned.ac);
    if !tval_is_chest(Some(obj)) {
        known.pval = obj.pval;
    }
    known.to_a = obj.to_a.wrapping_mul(learned.to_a);
    if !object_has_standard_to_h(game_data, obj) {
        known.to_h = obj.to_h.wrapping_mul(learned.to_h);
    }
    known.to_d = obj.to_d.wrapping_mul(learned.to_d);
    for ((value, &actual), &learned) in known
        .modifiers
        .iter_mut()
        .zip(&obj.modifiers)
        .zip(&learned.modifiers)
    {
        *value = if learned != 0 { actual } else { 0 };
    }
    for ((value, &actual), learned) in known
        .el_info
        .iter_mut()
        .zip(&obj.el_info)
        .zip(&learned.el_info)
    {
        *value = if learned.res_level == 1 {
            actual
        } else {
            Default::default()
        };
    }
    known.flags = learned.flags;
    flag_inter(&mut known.flags, &obj.flags, OF_SIZE);

    if obj.kind.is_none() {
        return false;
    }
    project_indexed_flags(
        &obj.brands,
        &learned.brands,
        &mut known.brands,
        game_data.brands.len(),
    );
    project_indexed_flags(
        &obj.slays,
        &learned.slays,
        &mut known.slays,
        game_data.slays.len(),
    );
    project_curses(
        &obj.curses,
        &learned.curses,
        &mut known.curses,
        game_data.curses.records.len(),
    );
    true
}

fn observation_pair<'a>(
    game_state: &'a mut GameState,
    c: ChunkId,
    player: &Player,
    id: ObjectId,
) -> (&'a mut Object, &'a mut Chunk<Object, Monster>) {
    let [actual, remembered] = game_state
        .chunk_pair_mut(c, player.cave.expect("the player's chunk"))
        .expect("distinct live and remembered chunks");
    let object = actual.objects[usize::from(id.0)]
        .as_mut()
        .expect("a listed live object");
    assert_eq!(object.oidx, id.0);
    (object, remembered)
}

/// Claim the known slot at the same index as its live record.
fn remembered_object<'a>(
    actual: &mut Object,
    remembered: &'a mut Chunk<Object, Monster>,
    id: ObjectId,
) -> &'a mut Object {
    let slot = &mut remembered.objects[usize::from(id.0)];
    assert_eq!(actual.known, slot.as_ref().map(|_| id));
    slot.get_or_insert_with(|| {
        actual.known = Some(id);
        Object {
            oidx: id.0,
            ..object_new()
        }
    })
}

fn append_remembered_object(c: &mut Chunk<Object, Monster>, grid: Loc, id: ObjectId) {
    let (head, arena) = square_pile_mut(c, grid).expect("an in-bounds floor pile");
    arena[usize::from(id.0)]
        .as_mut()
        .expect("a remembered object")
        .grid = grid;
    pile_insert_end(arena, head, id);
}

/// Sense that a floor object exists and record its placeholder kind.
/// Port of `src/obj-knowledge.c:object_sense:862-898`.
pub fn object_sense(
    game_data: &GameData,
    game_state: &mut GameState,
    c: ChunkId,
    p: &Player,
    obj: ObjectId,
) {
    let (actual, remembered) = observation_pair(game_state, c, p, obj);
    let grid = actual.grid;
    if remembered.object(obj).is_some() && square_holds_object(remembered, grid, Some(obj)) {
        return;
    }
    let (kind, name) = if tval_is_money(Some(actual)) {
        (game_data.artifacts.unknown_gold_kind, c"<unknown treasure>")
    } else {
        (game_data.artifacts.unknown_item_kind, c"<unknown item>")
    };
    let known = remembered_object(actual, remembered, obj);
    known.number = 1;
    known.kind = kind;
    known.sval = lookup_sval(
        &game_data.object_kinds.records,
        tval_find_idx(Some(c"none")),
        Some(name),
    ) as u8;
    append_remembered_object(remembered, grid, obj);
}

/// Observe an object's visible details and update its remembered location.
/// Port of `src/obj-knowledge.c:object_see:903-955`.
pub fn object_see(
    game_data: &GameData,
    game_state: &mut GameState,
    c: ChunkId,
    p: &Player,
    obj: ObjectId,
) {
    let (actual, remembered) = observation_pair(game_state, c, p, obj);
    let old = remembered.object(obj).map(|known| known.grid);
    let known = remembered_object(actual, remembered, obj);
    if old.is_none() || known.kind != actual.kind {
        let learned = p.obj_k.as_deref().expect("the player's learned properties");
        object_set_base_known(game_data, learned, actual, known);
    } else {
        known.number = actual.number;
    }

    let grid = actual.grid;
    if actual.held_m_idx != 0 || square_holds_object(remembered, grid, Some(obj)) {
        return;
    }
    if let Some(old) =
        old.filter(|&old| !loc_is_zero(old) && square_holds_object(remembered, old, Some(obj)))
    {
        square_excise_object(remembered, old, obj);
    }
    append_remembered_object(remembered, grid, obj);
}

fn refresh_base_knowledge(
    game_data: &GameData,
    learned: Option<&Object>,
    head: Option<ObjectId>,
    real_slots: &[Option<Object>],
    known_slots: &mut [Option<Object>],
) {
    let pile = slots::follow_links(
        head,
        |id| slots::get(real_slots, usize::from(id.0)),
        |obj| obj.next,
    );
    for obj in pile {
        let obj = obj.expect("a listed object");
        let id = obj.known.expect("a known object link");
        let known = slots::get_mut(known_slots, usize::from(id.0)).expect("a listed known object");
        object_set_base_known(
            game_data,
            learned.expect("the player's learned properties"),
            obj,
            known,
        );
    }
}

/// Mark a kind's flavor as aware and refresh the affected records.
/// Port of `src/obj-knowledge.c:object_flavor_aware:2284-2331`.
pub fn object_flavor_aware(
    game_data: &mut GameData,
    game_state: &mut GameState,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    let (actual, known) = match obj {
        ObjectLocation::Listed(target) => match target.container {
            ObjectContainer::Chunk => {
                let c = game_state.cave.expect("the active dungeon");
                let (actual, remembered) = observation_pair(game_state, c, p, target.id);
                assert_eq!(actual.known, Some(target.id));
                let known = slots::get_mut(&mut remembered.objects, usize::from(target.id.0));
                (actual, known)
            }
            ObjectContainer::Gear => p
                .gear_object_and_known_mut(target.id)
                .expect("listed gear and its known link"),
            _ => panic!("a listed flavor awareness target must be a live cave or gear item"),
        },
        ObjectLocation::Stock { store, id } => game_state.stores[store.0]
            .stock_object_and_known_mut(id)
            .expect("listed stock and its known link"),
        ObjectLocation::Detached(detached) => {
            let detached = detached.as_mut().expect("a detached object");
            (&mut detached.real, detached.known.as_mut())
        }
    };
    let known = known.expect("the object's known record");
    let kind_id = actual.kind.expect("a loaded object kind");
    let kind = &mut game_data.object_kinds.records[kind_id.0 as usize];
    if kind.aware {
        return;
    }
    kind.aware = true;
    known.effect = actual.effect;

    if kind_is_ignored_unaware(Some(kind)) {
        kind_ignore_when_aware(p, Some(kind));
    }
    p.upkeep.notice |= PN_IGNORE;

    let learned = p.obj_k.as_deref();
    refresh_base_knowledge(
        game_data,
        learned,
        p.gear,
        &p.gear_slots,
        &mut p.known_gear_slots,
    );
    for store in &mut game_state.stores {
        refresh_base_knowledge(
            game_data,
            learned,
            store.stock,
            &store.stock_slots,
            &mut store.known_stock_slots,
        );
    }

    let Some(c) = game_state.cave else {
        return;
    };
    let chunk = game_state.chunk(c).expect("the active dungeon");
    let (height, width) = (chunk.height, chunk.width);
    for y in 1..height {
        for x in 1..width {
            let grid = Loc { x, y };
            let chunk = game_state.chunk(c).expect("the active dungeon");
            let light = slots::follow_links(
                square_object(chunk, grid),
                |id| chunk.object(id),
                |floor_obj| floor_obj.next,
            )
            .any(|floor_obj| floor_obj.expect("a listed floor object").kind == Some(kind_id));
            if light {
                square_light_spot(game_state, p, event_bus, c, grid);
            }
        }
    }
}

fn linked_knowledge_mut<'a>(
    actual: &'a Object,
    remembered: &'a mut [Option<Object>],
) -> Option<(&'a Object, &'a mut Object)> {
    let known = slots::get_mut(remembered, usize::from(actual.known?.0))?;
    Some((actual, known))
}

fn knowledge_pair<'a>(
    game_state: &'a GameState,
    p: &'a Player,
    obj: &'a ObjectLocation<'_>,
) -> Option<(&'a Object, &'a Object)> {
    let (actual, remembered) = match obj {
        ObjectLocation::Listed(target) => match target.container {
            ObjectContainer::Chunk => {
                let actual = game_state.chunk(game_state.cave?)?.object(target.id)?;
                if actual.oidx != target.id.0 || actual.known != Some(target.id) {
                    return None;
                }
                (actual, game_state.chunk(p.cave?)?.objects.as_slice())
            }
            ObjectContainer::Gear => (p.gear_object(target.id)?, p.known_gear_slots.as_slice()),
            _ => return None,
        },
        ObjectLocation::Stock { store, id } => {
            let store = game_state.stores.get(store.0)?;
            (store.stock_object(*id)?, store.known_stock_slots.as_slice())
        }
        ObjectLocation::Detached(detached) => {
            let detached = detached.as_ref()?;
            return Some((&detached.real, detached.known.as_ref()?));
        }
    };
    Some((
        actual,
        slots::get(remembered, usize::from(actual.known?.0))?,
    ))
}

fn knowledge_pair_mut<'a>(
    game_state: &'a mut GameState,
    cave: Option<ChunkId>,
    gear: &'a [Option<Object>],
    gear_known: &'a mut [Option<Object>],
    obj: &'a mut ObjectLocation<'_>,
) -> Option<(&'a Object, &'a mut Object)> {
    match obj {
        ObjectLocation::Listed(target) => match target.container {
            ObjectContainer::Chunk => {
                let [actual, remembered] = game_state.chunk_pair_mut(game_state.cave?, cave?)?;
                let actual = actual.object(target.id)?;
                // Floor observation and awareness share the matching slot across chunks.
                if actual.oidx != target.id.0 || actual.known != Some(target.id) {
                    return None;
                }
                linked_knowledge_mut(actual, &mut remembered.objects)
            }
            ObjectContainer::Gear => {
                let actual = slots::get(gear, usize::from(target.id.0))?;
                linked_knowledge_mut(actual, gear_known)
            }
            _ => None,
        },
        ObjectLocation::Stock { store, id } => {
            let store = game_state.stores.get_mut(store.0)?;
            let (actual, known) = store.stock_object_and_known_mut(*id)?;
            Some((actual, known?))
        }
        ObjectLocation::Detached(detached) => {
            let detached = detached.as_mut()?;
            Some((&detached.real, detached.known.as_mut()?))
        }
    }
}

/// Report a newly recognized item only where the player can use it.
/// `src/obj-knowledge.c:player_know_object:1184-1198` (reporting).
fn report_object_knowledge(
    game_data: &mut GameData,
    game_state: &GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &Player,
    obj: &ObjectLocation<'_>,
) {
    let ObjectLocation::Listed(target) = obj else {
        return;
    };
    let carried = object_is_carried(p, *target);
    let pair = if carried {
        p.gear_object(target.id).and_then(|actual| {
            let known = slots::get(&p.known_gear_slots, usize::from(actual.known?.0))?;
            Some((actual, known))
        })
    } else if target.container == ObjectContainer::Chunk {
        game_state.cave.and_then(|cave| {
            let cave = game_state.chunk(cave)?;
            if !square_holds_object(cave, p.grid, Some(target.id)) {
                return None;
            }
            let actual = cave.object(target.id)?;
            let known = game_state.chunk(p.cave?)?.object(actual.known?)?;
            Some((actual, known))
        })
    } else {
        None
    };
    let Some((actual, known)) = pair else {
        return;
    };

    const CAPACITY: usize = 80;
    let mut name = [0; CAPACITY];
    object_desc(
        game_data,
        game_state,
        &mut name,
        CAPACITY,
        Some(actual),
        Some(known),
        ODESC_PREFIX | ODESC_FULL,
        Some(p),
    );
    let name = CStr::from_bytes_until_nul(&name).expect("bounded object description");
    if carried {
        msg(
            messages,
            event_bus,
            Some(c"You have %s (%c)."),
            &[
                VariadicArg::Text(name.to_owned()),
                VariadicArg::Signed(i64::from(gear_to_label(game_data, p, target.id))),
            ],
        );
    } else {
        msg(
            messages,
            event_bus,
            Some(c"On the ground: %s."),
            &[VariadicArg::Text(name.to_owned())],
        );
    }
}

/// Mark the kind's flavor as tried when it is an ordinary kind.
/// Port of `src/obj-knowledge.c:object_flavor_tried:2338-2347`.
pub fn object_flavor_tried(game_data: &mut GameData, obj: &Object) {
    let id = obj.kind.expect("a loaded object kind");
    let kind = &mut game_data.object_kinds.records[id.0 as usize];
    if kind.kidx < u32::from(game_data.constants.ordinary_kind_max) {
        kind.tried = true;
    }
}

#[cfg(test)]
#[test]
fn shared_runes_keep_the_first_property_index() {
    use crate::obj::types::{Brand, Slay};

    let brand = Brand {
        name: Some(c"test brand".to_owned()),
        ..Brand::default()
    };
    let slay = Slay {
        name: Some(c"first target".to_owned()),
        race_flag: 1,
        ..Slay::default()
    };
    let data = GameData {
        brands: vec![Brand::default(), brand.clone(), brand],
        slays: vec![
            Slay::default(),
            slay.clone(),
            Slay {
                name: Some(c"alternate name".to_owned()),
                ..slay.clone()
            },
            Slay {
                race_flag: 2,
                ..slay
            },
        ],
        ..GameData::default()
    };
    let runes = init_rune(&data);
    let shared: Vec<_> = runes
        .iter()
        .filter(|rune| matches!(rune.variety, RuneVariety::Brand | RuneVariety::Slay))
        .map(|rune| (rune.variety, rune.index))
        .collect();
    assert_eq!(
        shared,
        [
            (RuneVariety::Brand, 1),
            (RuneVariety::Slay, 1),
            (RuneVariety::Slay, 3)
        ]
    );
}

/// Transfer player object knowledge to an object
///
/// \param p is the player
/// \param obj is the object
/// Port of `src/obj-knowledge.c:player_know_object:1022-1211`.
pub fn player_know_object(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    let mut obj = obj;
    let Some(learned) = p.obj_k.as_deref() else {
        return;
    };
    let (seen, make_aware) = {
        let Some((actual, known)) = knowledge_pair_mut(
            game_state,
            p.cave,
            &p.gear_slots,
            &mut p.known_gear_slots,
            &mut obj,
        ) else {
            return;
        };
        let kind = actual
            .kind
            .and_then(|id| game_data.object_kinds.records.get(id.0 as usize));
        if actual.kind.is_some() && kind.is_none() {
            return;
        }
        if !project_object_knowledge(game_data, learned, actual, known) {
            return;
        }
        let Some(kind) = kind else {
            return;
        };

        let mut seen = true;
        known.ego = actual.ego.filter(|id| {
            game_data
                .egos
                .records
                .get(id.0 as usize)
                .is_some_and(|ego| {
                    if learned_ego(game_data, learned, ego, Some(actual)) {
                        seen = ego.everseen;
                        true
                    } else {
                        false
                    }
                })
        });

        let make_aware = if tval_is_jewelry(Some(actual)) {
            if object_non_curse_runes_known(game_data, actual, known) {
                seen = actual.artifact.is_some() || kind.everseen;
                true
            } else {
                false
            }
        } else if kind.kidx >= u32::from(game_data.constants.ordinary_kind_max) {
            seen = true;
            true
        } else {
            false
        };
        (seen, make_aware)
    };

    if make_aware {
        let target = match &mut obj {
            ObjectLocation::Listed(target) => ObjectLocation::Listed(*target),
            ObjectLocation::Stock { store, id } => ObjectLocation::Stock {
                store: *store,
                id: *id,
            },
            ObjectLocation::Detached(detached) => ObjectLocation::Detached(detached),
        };
        object_flavor_aware(game_data, game_state, event_bus, p, target);
    }

    let Some((actual, known)) = knowledge_pair_mut(
        game_state,
        p.cave,
        &p.gear_slots,
        &mut p.known_gear_slots,
        &mut obj,
    ) else {
        return;
    };
    let kind = loaded_kind(game_data, actual);
    let flavored = kind.flavor.is_some();
    let wearable = tval_is_wearable(Some(actual));
    if (kind.aware && flavored)
        || (!wearable && !flavored)
        || (wearable && kind.effect.is_some() && kind.aware)
    {
        known.effect = actual.effect;
    }

    if !seen {
        report_object_knowledge(game_data, game_state, messages, event_bus, p, &obj);
    }

    let Some((actual, known)) = knowledge_pair_mut(
        game_state,
        p.cave,
        &p.gear_slots,
        &mut p.known_gear_slots,
        &mut obj,
    ) else {
        return;
    };
    if object_fully_known(game_data, actual, Some(known)) {
        known.el_info = actual.el_info;
        known.flags = actual.flags;
    }
}

/// Refresh the paired template in `src/obj-knowledge.c:update_player_object_knowledge:1239-1242`.
fn refresh_curse_template(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    id: ObjectId,
) {
    let objects = &mut game_data.curses.objects;
    let real_index = usize::from(id.0);
    let Some(known_id) = objects.get(real_index).and_then(|object| object.known) else {
        return;
    };
    let indices = [real_index, usize::from(known_id.0)];
    let Ok([real, known]) = objects.get_disjoint_mut(indices) else {
        return;
    };

    // Both records occupy the loaded data that the projection also reads.
    // Move just the pair out and put it back in the same slots afterwards.
    let mut pair = Some(DetachedObject {
        real: std::mem::take(real),
        known: Some(std::mem::take(known)),
    });
    player_know_object(
        game_data,
        game_state,
        messages,
        event_bus,
        p,
        ObjectLocation::Detached(&mut pair),
    );
    let pair = pair.expect("projected curse pair");
    let [real, known] = game_data
        .curses
        .objects
        .get_disjoint_mut(indices)
        .expect("unchanged curse template slots");
    *real = pair.real;
    *known = pair.known.expect("remembered curse template");
}

/// Propagate player knowledge of objects to all objects
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:update_player_object_knowledge:1218-1250`.
pub fn update_player_object_knowledge(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
) {
    if let Some(obj_max) = game_state
        .cave
        .and_then(|id| game_state.chunk(id))
        .map(|cave| cave.obj_max)
    {
        for id in (0..obj_max).map(ObjectId) {
            let target = ObjectLocation::Listed(ObjectRef {
                container: ObjectContainer::Chunk,
                id,
            });
            player_know_object(game_data, game_state, messages, event_bus, p, target);
        }
    }

    let mut gear = slots::LinkCursor::new(p.gear);
    while let Some(Ok((id, _))) = gear.advance(|id| p.gear_object(id), |obj| obj.next) {
        let target = ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        });
        player_know_object(game_data, game_state, messages, event_bus, p, target);
    }

    for index in 0..game_state.stores.len() {
        let mut stock = slots::LinkCursor::new(game_state.stores[index].stock);
        while let Some(Ok((id, _))) = stock.advance(
            |id| game_state.stores[index].stock_object(id),
            |obj| obj.next,
        ) {
            let target = ObjectLocation::Stock {
                store: StoreId(index),
                id,
            };
            player_know_object(game_data, game_state, messages, event_bus, p, target);
        }
    }

    for index in 1..game_data.curses.records.len() {
        if let Some(id) = game_data.curses.records[index].obj {
            refresh_curse_template(game_data, game_state, messages, event_bus, p, id);
        }
    }

    if game_state.cave.is_some() {
        autoinscribe_ground(game_data, messages, event_bus, game_state, p);
    }
    autoinscribe_pack(game_data, messages, event_bus, game_state, p);
    event_signal(event_bus, EVENT_INVENTORY);
    event_signal(event_bus, EVENT_EQUIPMENT);
}

/// Checks whether the object is in a store (not the home)
///
/// \param obj is the object
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_is_in_store:563-577`.
pub fn object_is_in_store(game_state: &GameState, obj: Option<&Object>) -> bool {
    let Some(obj) = obj else {
        return false;
    };
    game_state
        .stores
        .iter()
        .filter(|store| store.feat != FEAT_HOME)
        .any(|store| {
            slots::follow_links(store.stock, |id| store.stock_object(id), |stock| stock.next)
                .any(|record| record.is_ok_and(|stock| std::ptr::eq(stock, obj)))
        })
}
/// Gain knowledge based on being an the same square as an object
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_touch:960-972`.
pub fn object_touch(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    let mut obj = obj;
    let Some((actual, known)) = knowledge_pair_mut(
        game_state,
        p.cave,
        &p.gear_slots,
        &mut p.known_gear_slots,
        &mut obj,
    ) else {
        return;
    };
    let artifact = actual.artifact;
    known.artifact = artifact;
    known.notice |= OBJ_NOTICE_ASSESSED as u8;
    player_know_object(game_data, game_state, messages, event_bus, p, obj);
    if let Some(artifact) = artifact {
        history_find_artifact(game_data, rng, messages, event_bus, game_state, p, artifact);
    }
}
/// Gain knowledge based on grabbing an object from a monster
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_grab:978-1013`.
pub fn object_grab(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectId,
) {
    let c = game_state.cave.expect("the active dungeon");
    let (actual, remembered) = observation_pair(game_state, c, p, obj);
    let old = remembered_object(actual, remembered, obj).grid;
    if !loc_is_zero(old) && square_holds_object(remembered, old, Some(obj)) {
        square_excise_object(remembered, old, obj);
    }
    let known =
        slots::get_mut(&mut remembered.objects, usize::from(obj.0)).expect("the remembered object");
    let learned = p.obj_k.as_deref().expect("the player's learned properties");
    object_set_base_known(game_data, learned, actual, known);
    object_touch(
        game_data,
        game_state,
        rng,
        messages,
        event_bus,
        p,
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Chunk,
            id: obj,
        }),
    );
}

/// Learn one representative rune and refresh the player's object knowledge.
/// `src/obj-knowledge.c:player_learn_rune:1264-1374` (static).
fn player_learn_rune(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    i: usize,
    message: bool,
) {
    let Some(rune) = game_state.runes.get(i) else {
        return;
    };
    if player_knows_rune(game_data, game_state, p, i) {
        return;
    }
    let Some(learned) = p.obj_k.as_deref_mut() else {
        return;
    };
    let index = rune.index as usize;
    match rune.variety {
        RuneVariety::Combat => match rune.index {
            COMBAT_RUNE_TO_A => learned.to_a = 1,
            COMBAT_RUNE_TO_H => learned.to_h = 1,
            COMBAT_RUNE_TO_D => learned.to_d = 1,
            _ => return,
        },
        RuneVariety::Modifier => learned.modifiers[index] = 1,
        RuneVariety::Resistance => learned.el_info[index].res_level = 1,
        RuneVariety::Brand => {
            let Some(name) = game_data
                .brands
                .get(index)
                .and_then(|brand| brand.name.as_deref())
            else {
                return;
            };
            learned
                .brands
                .resize(learned.brands.len().max(game_data.brands.len()), false);
            for (known, brand) in learned.brands.iter_mut().zip(&game_data.brands).skip(1) {
                if brand.name.as_deref() == Some(name) {
                    *known = true;
                }
            }
        }
        RuneVariety::Slay => {
            let count = game_data.slays.len();
            learned.slays.resize(learned.slays.len().max(count), false);
            for (alias, known) in learned.slays.iter_mut().take(count).enumerate().skip(1) {
                if same_monsters_slain(game_data, rune.index, alias as i32) {
                    *known = true;
                }
            }
        }
        RuneVariety::Curse => {
            learned.curses.resize(
                learned.curses.len().max(game_data.curses.records.len()),
                CurseData::default(),
            );
            learned.curses[index].power = 1;
        }
        RuneVariety::Flag => {
            flag_on(&mut learned.flags, OF_SIZE, rune.index);
        }
    }
    if message {
        msgt(
            p,
            messages,
            event_bus,
            MSG_RUNE as u32,
            Some(c"You have learned the rune of %s."),
            &[VariadicArg::Text(
                rune_name(game_state, i).expect("a learned rune name"),
            )],
        );
    }
    update_player_object_knowledge(game_data, game_state, messages, event_bus, p);
}

/// Learn a slay.
/// Port of `src/obj-knowledge.c:player_learn_slay:1388-1406`.
pub fn player_learn_slay(
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    index: i32,
) {
    let Some(p) = p else {
        return;
    };
    if player_knows_slay(Some(p), index) {
        return;
    }
    let Some(representative) = (1..game_data.slays.len())
        .find(|&candidate| same_monsters_slain(game_data, candidate as i32, index))
    else {
        return;
    };
    learn_combat_property(
        game_data,
        game_state,
        messages,
        event_bus,
        p,
        RuneVariety::Slay,
        representative,
    );
}
/// Learn a brand.
/// Port of `src/obj-knowledge.c:player_learn_brand:1411-1429`.
pub fn player_learn_brand(
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    index: i32,
) {
    let Some(p) = p else {
        return;
    };
    if player_knows_brand(Some(p), index) {
        return;
    }
    let Some(name) = game_data
        .brands
        .get(index as usize)
        .and_then(|brand| brand.name.as_deref())
    else {
        return;
    };
    let Some(representative) = (1..game_data.brands.len())
        .find(|&candidate| game_data.brands[candidate].name.as_deref() == Some(name))
    else {
        return;
    };
    learn_combat_property(
        game_data,
        game_state,
        messages,
        event_bus,
        p,
        RuneVariety::Brand,
        representative,
    );
}
fn learn_combat_property(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    variety: RuneVariety,
    representative: usize,
) {
    if p.obj_k.is_none() {
        return;
    }
    if let Some(i) = game_state
        .runes
        .iter()
        .position(|rune| rune.variety == variety && rune.index as usize == representative)
    {
        player_learn_rune(game_data, game_state, messages, event_bus, p, i, true);
    }
    // The pinned entry points refresh a second time after attempting to learn.
    update_player_object_knowledge(game_data, game_state, messages, event_bus, p);
}

#[cfg(test)]
#[test]
fn learning_combat_aliases_marks_the_whole_equivalence_class_once() {
    use crate::game::message::{message_str, message_type, messages_init, messages_num};
    use crate::obj::types::{Brand, Slay};
    use crate::types::misc::ObjectKindId;

    let brand = Brand {
        name: Some(c"sample trait".to_owned()),
        ..Brand::default()
    };
    let slay = Slay {
        name: Some(c"first group".to_owned()),
        race_flag: 1,
        ..Slay::default()
    };
    let mut data = GameData {
        brands: vec![
            Brand::default(),
            brand.clone(),
            brand,
            Brand {
                name: Some(c"unrelated trait".to_owned()),
                ..Brand::default()
            },
        ],
        slays: vec![
            Slay::default(),
            slay.clone(),
            Slay {
                name: Some(c"alias".to_owned()),
                ..slay.clone()
            },
            Slay {
                race_flag: 2,
                ..slay
            },
        ],
        ..GameData::default()
    };
    data.object_kinds.records.push(ObjectKind::default());
    let mut state = GameState {
        runes: init_rune(&data),
        ..GameState::default()
    };
    let real_slot = ObjectId(0);
    let known_slot = ObjectId(0);
    let kind = Some(ObjectKindId(0));
    let mut player = Player {
        obj_k: Some(Box::new(Object::default())),
        gear: Some(real_slot),
        gear_k: Some(known_slot),
        gear_slots: vec![Some(Object {
            kind,
            known: Some(known_slot),
            brands: vec![false, false, true, true],
            slays: vec![false, false, true, true],
            ..Object::default()
        })],
        known_gear_slots: vec![Some(Object {
            kind,
            notice: OBJ_NOTICE_ASSESSED as u8,
            ..Object::default()
        })],
        ..Player::default()
    };
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();

    for index in [2, 1, -1, 4] {
        player_learn_brand(
            &mut data,
            &mut messages,
            &mut events,
            &mut state,
            Some(&mut player),
            index,
        );
        player_learn_slay(
            &mut data,
            &mut messages,
            &mut events,
            &mut state,
            Some(&mut player),
            index,
        );
    }

    let learned = player.obj_k.as_deref().unwrap();
    assert_eq!(learned.brands, [false, true, true, false]);
    assert_eq!(learned.slays, [false, true, true, false]);
    let known = player.known_gear_slots[0].as_ref().unwrap();
    assert_eq!(known.brands, [false, false, true, false]);
    assert_eq!(known.slays, [false, false, true, false]);
    assert_eq!(messages_num(&messages), 2);
    assert_eq!(message_type(&messages, 0), MSG_RUNE as u16);
    assert_eq!(message_type(&messages, 1), MSG_RUNE as u16);
    let displayed_sl_rune = state
        .runes
        .iter()
        .position(|rune| rune.variety == RuneVariety::Slay && rune.index == 1)
        .unwrap();
    let displayed_brand_rune = state
        .runes
        .iter()
        .position(|rune| rune.variety == RuneVariety::Brand && rune.index == 1)
        .unwrap();
    for (age, rune) in [displayed_sl_rune, displayed_brand_rune]
        .into_iter()
        .enumerate()
    {
        assert!(message_str(&messages, age as u16)
            .to_bytes()
            .strip_suffix(b".")
            .unwrap()
            .ends_with(rune_name(&state, rune).unwrap().to_bytes()));
    }
}

/// Choose among the unlearned runes present on an item, in rune-table order.
/// `src/obj-knowledge.c:object_find_unknown_rune:1770-1790` (static).
fn object_find_unknown_rune(
    game_data: &GameData,
    game_state: &GameState,
    rng: &mut Rng,
    p: &Player,
    obj: &Object,
    known: &Object,
) -> Option<usize> {
    if object_runes_known(game_data, obj, Some(known)) {
        return None;
    }
    let possibilities: Vec<_> = (0..game_state.runes.len())
        .filter(|&i| {
            object_has_rune(game_data, game_state, obj, i as i32)
                && !player_knows_rune(game_data, game_state, p, i)
        })
        .collect();
    (!possibilities.is_empty())
        .then(|| possibilities[rng.randint0(possibilities.len() as i32) as usize])
}

/// Learn a random unknown rune from an object
///
/// \param p is the player
/// \param obj is the object
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_learn_unknown_rune:1798-1812`.
pub fn object_learn_unknown_rune(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    if p.obj_k.is_none() {
        return;
    }
    let Some((actual, known)) = knowledge_pair(game_state, p, &obj) else {
        return;
    };
    if let Some(i) = object_find_unknown_rune(game_data, game_state, rng, p, actual, known) {
        player_learn_rune(game_data, game_state, messages, event_bus, p, i, true);
        return;
    }

    let mut obj = obj;
    if let Some((_, known)) = knowledge_pair_mut(
        game_state,
        p.cave,
        &p.gear_slots,
        &mut p.known_gear_slots,
        &mut obj,
    ) {
        known.notice |= OBJ_NOTICE_ASSESSED as u8;
        player_know_object(game_data, game_state, messages, event_bus, p, obj);
    }
}

enum WearUpdate {
    Describe,
    Learn(RuneVariety, i32),
}

/// Collect the observations and property discoveries made on first wear.
fn wear_updates(game_data: &GameData, actual: &Object, learned: &Object) -> Vec<WearUpdate> {
    let mut obvious = [0; OF_SIZE];
    create_obj_flag_mask(
        game_data,
        &mut obvious,
        true,
        &[OFID_WIELD as i32, OFT_MAX as i32],
    );
    for (stat, modifier) in actual.modifiers.iter().take(STAT_MAX as usize).enumerate() {
        if *modifier != 0 {
            flag_on(&mut obvious, OF_SIZE, sustain_flag(stat as i32));
        }
    }

    let visible_flags = |flags: [Bitflag; OF_SIZE]| {
        (1..OF_MAX).filter(move |&flag| {
            flag_has(&obvious, OF_SIZE, flag) && flag_has(&flags, OF_SIZE, flag)
        })
    };
    let modifiers = |values: [i16; OBJ_MOD_MAX as usize]| {
        (0..OBJ_MOD_MAX).filter(move |&index| values[index as usize] != 0)
    };
    let mut updates = vec![WearUpdate::Describe];
    updates.extend(
        visible_flags(actual.flags).map(|index| WearUpdate::Learn(RuneVariety::Flag, index)),
    );
    updates.extend(
        modifiers(actual.modifiers).map(|index| WearUpdate::Learn(RuneVariety::Modifier, index)),
    );
    let curses: Vec<_> = actual
        .curses
        .iter()
        .zip(&game_data.curses.records)
        .enumerate()
        .skip(1)
        .filter_map(|(index, (active, curse))| {
            if active.power == 0 {
                return None;
            }
            let id = curse.obj?;
            let template = game_data.curses.objects.get(usize::from(id.0))?;
            Some((index as i32, template))
        })
        .collect();

    // The pinned combat-bonus scan uses the bonus rune for the first
    // matching curse, then carries forward the previous curse rune.
    for bonus in [COMBAT_RUNE_TO_A, COMBAT_RUNE_TO_H, COMBAT_RUNE_TO_D] {
        let mut previous = (RuneVariety::Combat, bonus);
        for &(index, template) in &curses {
            if [template.to_a, template.to_h, template.to_d][bonus as usize] != 0 {
                updates.push(WearUpdate::Learn(previous.0, previous.1));
                previous = (RuneVariety::Curse, index);
                updates.push(WearUpdate::Learn(previous.0, previous.1));
            }
        }
    }
    updates.push(WearUpdate::Describe);
    for &(index, template) in &curses {
        for flag in visible_flags(template.flags) {
            updates.push(WearUpdate::Learn(RuneVariety::Flag, flag));
            updates.push(WearUpdate::Learn(RuneVariety::Curse, index));
        }
    }
    for &(index, template) in &curses {
        for modifier in modifiers(template.modifiers) {
            updates.push(WearUpdate::Learn(RuneVariety::Modifier, modifier));
            updates.push(WearUpdate::Learn(RuneVariety::Curse, index));
        }
    }
    for (element, resistance) in learned.el_info.iter().enumerate() {
        if resistance.res_level != 0 {
            updates.push(WearUpdate::Describe);
            for &(index, template) in &curses {
                if template.el_info[element].res_level != 0 {
                    updates.push(WearUpdate::Learn(RuneVariety::Curse, index));
                }
            }
        }
    }
    updates
}

/// Learn object properties that become obvious on wielding or wearing
///
/// \param p is the player
/// \param obj is the wielded object
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_learn_on_wield:1820-1883`.
pub fn object_learn_on_wield(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    let Some(learned) = p.obj_k.as_deref() else {
        return;
    };
    let mut obj = obj;
    let Some((actual, known)) = knowledge_pair_mut(
        game_state,
        p.cave,
        &p.gear_slots,
        &mut p.known_gear_slots,
        &mut obj,
    ) else {
        return;
    };
    if known.notice & OBJ_NOTICE_WORN as u8 != 0 {
        return;
    }
    known.notice |= OBJ_NOTICE_WORN as u8;
    object_flavor_tried(game_data, actual);
    let updates = wear_updates(game_data, actual, learned);

    let mut name = [0; 80];
    for update in updates {
        let WearUpdate::Learn(variety, index) = update else {
            let (actual, known) = knowledge_pair(game_state, p, &obj).expect("worn item pair");
            let max = name.len();
            object_desc(
                game_data,
                game_state,
                &mut name,
                max,
                Some(actual),
                Some(known),
                ODESC_BASE,
                Some(p),
            );
            continue;
        };
        let Some(rune) = rune_index(game_state, variety, index) else {
            continue;
        };
        if player_knows_rune(game_data, game_state, p, rune) {
            continue;
        }
        player_learn_rune(game_data, game_state, messages, event_bus, p, rune, true);
        if p.upkeep.playing && variety == RuneVariety::Flag {
            let name = CStr::from_bytes_until_nul(&name).expect("formatted item name");
            flag_message(game_data, messages, event_bus, index, name);
        }
    }
}

#[cfg(test)]
#[test]
fn wearing_an_item_learns_visible_properties_in_order_once() {
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::elements::{ELEM_COLD, ELEM_FIRE};
    use crate::list::object_flags::{OF_FREE_ACT, OF_REGEN, OF_SUST_STR};
    use crate::list::object_modifiers::{OBJ_MOD_INT, OBJ_MOD_STR};
    use crate::list::tvals::{TV_FLASK, TV_MAX};
    use crate::obj::types::{Curse, ObjProperty, OFID_TIMED, OFT_PROT, OFT_SUST};
    use crate::types::misc::ObjectKindId;

    let flag_property = |index, id_type, subtype, name: &CStr| ObjProperty {
        next: None,
        r#type: OBJ_PROPERTY_FLAG as i32,
        subtype,
        id_type,
        index,
        power: 0,
        mult: 0,
        type_mult: [0; TV_MAX as usize],
        name: Some(name.to_owned()),
        adjective: None,
        neg_adj: None,
        msg: None,
        desc: None,
    };
    let mut data = GameData::default();
    data.constants.ordinary_kind_max = 2;
    data.object_kinds.records.push(ObjectKind {
        kidx: 1,
        tval: TV_FLASK,
        aware: true,
        name: Some(c"sample".to_owned()),
        ..ObjectKind::default()
    });
    data.object_properties.records = vec![
        flag_property(0, 0, OFT_NONE as i32, c"unused"),
        flag_property(OF_SUST_STR, 0, OFT_SUST as i32, c"sustain"),
        flag_property(OF_FREE_ACT, OFID_WIELD as i32, OFT_PROT as i32, c"visible"),
        flag_property(OF_REGEN, OFID_TIMED as i32, OFT_PROT as i32, c"hidden"),
    ];
    let mut first_curse = Object {
        to_a: -1,
        ..Object::default()
    };
    first_curse.modifiers[OBJ_MOD_INT as usize] = -1;
    let second_curse = Object {
        to_a: -2,
        ..Object::default()
    };
    let mut known_element = Object::default();
    known_element.el_info[ELEM_FIRE as usize].res_level = -1;
    let mut unknown_element = Object::default();
    unknown_element.el_info[ELEM_COLD as usize].res_level = -1;
    data.curses.objects = vec![first_curse, second_curse, known_element, unknown_element];
    data.curses.records.push(Curse::default());
    for (index, label) in [c"first", c"second", c"third", c"hidden"]
        .into_iter()
        .enumerate()
    {
        data.curses.records.push(Curse {
            obj: Some(ObjectId(index as u16)),
            name: Some(label.to_owned()),
            ..Curse::default()
        });
    }

    let gear = ObjectId(1);
    let remembered = ObjectId(0);
    let mut actual = Object {
        kind: Some(ObjectKindId(0)),
        known: Some(remembered),
        tval: TV_FLASK as u8,
        number: 1,
        to_a: -3,
        curses: vec![
            CurseData::default(),
            CurseData {
                power: 7,
                timeout: 0,
            },
            CurseData {
                power: 8,
                timeout: 0,
            },
            CurseData {
                power: 9,
                timeout: 0,
            },
            CurseData {
                power: 10,
                timeout: 0,
            },
        ],
        ..Object::default()
    };
    for flag in [OF_SUST_STR, OF_FREE_ACT, OF_REGEN] {
        flag_on(&mut actual.flags, OF_SIZE, flag);
    }
    actual.modifiers[OBJ_MOD_STR as usize] = 2;
    actual.modifiers[OBJ_MOD_INT as usize] = -1;
    let mut learned = Object::default();
    learned.el_info[ELEM_FIRE as usize].res_level = 1;
    let mut p = Player {
        gear: Some(gear),
        gear_k: Some(remembered),
        gear_slots: vec![None, Some(actual)],
        known_gear_slots: vec![Some(Object {
            kind: Some(ObjectKindId(0)),
            tval: TV_FLASK as u8,
            number: 1,
            notice: OBJ_NOTICE_ASSESSED as u8,
            ..Object::default()
        })],
        obj_k: Some(Box::new(learned)),
        ..Player::default()
    };
    let mut state = GameState {
        runes: init_rune(&data),
        ..GameState::default()
    };
    state.runes[3].name = Some(c"modifier zero".to_owned());
    state.runes[4].name = Some(c"modifier one".to_owned());
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();
    let target = ObjectRef {
        container: ObjectContainer::Gear,
        id: gear,
    };
    let expected = [
        (RuneVariety::Flag, OF_SUST_STR),
        (RuneVariety::Flag, OF_FREE_ACT),
        (RuneVariety::Modifier, OBJ_MOD_STR),
        (RuneVariety::Modifier, OBJ_MOD_INT),
        (RuneVariety::Combat, COMBAT_RUNE_TO_A),
        (RuneVariety::Curse, 1),
        (RuneVariety::Curse, 2),
        (RuneVariety::Curse, 3),
    ];
    for iteration in 0..2 {
        object_learn_on_wield(
            &mut data,
            &mut state,
            &mut messages,
            &mut events,
            &mut p,
            ObjectLocation::Listed(target),
        );
        assert_eq!(messages_num(&messages) as usize, expected.len());
        for (age, &(variety, index)) in expected.iter().rev().enumerate() {
            let i = state
                .runes
                .iter()
                .position(|rune| rune.variety == variety && rune.index == index)
                .unwrap();
            assert!(message_str(&messages, age as u16)
                .to_bytes()
                .strip_suffix(b".")
                .unwrap()
                .ends_with(rune_name(&state, i).unwrap().to_bytes()));
        }
        let known = p.known_gear_slots[0].as_ref().unwrap();
        let learned = p.obj_k.as_deref().unwrap();
        let has_flag = |flag| u8::from(flag_has(&learned.flags, OF_SIZE, flag));
        println!(
            "wear-knowledge {iteration} {} {} {} {} {} {} {}{}{} {}{}{}{} {}",
            u8::from(known.notice & OBJ_NOTICE_WORN as u8 != 0),
            u8::from(data.object_kinds.records[0].tried),
            u8::from(data.object_kinds.records[0].everseen),
            known.to_a,
            known.modifiers[OBJ_MOD_STR as usize],
            known.modifiers[OBJ_MOD_INT as usize],
            has_flag(OF_SUST_STR),
            has_flag(OF_FREE_ACT),
            has_flag(OF_REGEN),
            learned.curses[1].power,
            learned.curses[2].power,
            learned.curses[3].power,
            learned.curses[4].power,
            messages_num(&messages),
        );
    }

    let learned = p.obj_k.as_deref().unwrap();
    assert!(flag_has(&learned.flags, OF_SIZE, OF_SUST_STR));
    assert!(flag_has(&learned.flags, OF_SIZE, OF_FREE_ACT));
    assert!(!flag_has(&learned.flags, OF_SIZE, OF_REGEN));
    assert_eq!(
        learned
            .curses
            .iter()
            .map(|curse| curse.power)
            .collect::<Vec<_>>(),
        [0, 1, 1, 1, 0]
    );
    let known = p.known_gear_slots[0].as_ref().unwrap();
    assert_ne!(known.notice & OBJ_NOTICE_WORN as u8, 0);
    assert_eq!(known.modifiers[OBJ_MOD_STR as usize], 2);
    assert_eq!(known.modifiers[OBJ_MOD_INT as usize], -1);
    assert_eq!(known.to_a, -3);
    assert!(data.object_kinds.records[0].tried);
    assert!(data.object_kinds.records[0].everseen);
}

/// Look up a rune by its variety and property index.
/// `src/obj-knowledge.c:rune_index:198-209` (static).
fn rune_index(game_state: &GameState, variety: RuneVariety, index: i32) -> Option<usize> {
    game_state
        .runes
        .iter()
        .position(|rune| rune.variety == variety && rune.index == index)
}

/// Learn the selected race's innate properties before equipping starting gear.
/// Port of `src/obj-knowledge.c:player_learn_innate:1449-1467`.
pub(crate) fn learn_innate_runes(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    events: &mut EventBus,
    player: &mut Player,
) {
    let race = &game_data.player_races[player.race.expect("selected race").0 as usize];
    let elements = race.el_info;
    let flags = race.flags;
    for (element, info) in elements.iter().enumerate() {
        if info.res_level != 0 {
            if let Some(rune) = rune_index(game_state, RuneVariety::Resistance, element as i32) {
                player_learn_rune(game_data, game_state, messages, events, player, rune, false);
            }
        }
    }
    for flag in 1..OF_MAX {
        if flag_has(&flags, OF_SIZE, flag) {
            if let Some(rune) = rune_index(game_state, RuneVariety::Flag, flag) {
                player_learn_rune(game_data, game_state, messages, events, player, rune, false);
            }
        }
    }
    update_player_object_knowledge(game_data, game_state, messages, events, player);
}

/// Apply the birth option that reveals every rune, in catalogue order.
/// Port of `src/obj-knowledge.c:player_learn_all_runes:1474-1480`.
pub(crate) fn learn_all_runes(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    events: &mut EventBus,
    player: &mut Player,
) {
    for rune in 0..game_state.runes.len() {
        player_learn_rune(game_data, game_state, messages, events, player, rune, false);
    }
}

fn learn_observed_rune(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    variety: RuneVariety,
    index: i32,
) {
    if let Some(rune) = rune_index(game_state, variety, index) {
        player_learn_rune(game_data, game_state, messages, event_bus, p, rune, true);
    }
}

/// Learn a flag rune and refresh object knowledge.
/// Port of `src/obj-knowledge.c:player_learn_flag:1379-1383`.
pub fn player_learn_flag(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    flag: i32,
) {
    learn_observed_rune(
        game_data,
        game_state,
        messages,
        event_bus,
        p,
        RuneVariety::Flag,
        flag,
    );
    update_player_object_knowledge(game_data, game_state, messages, event_bus, p);
}

/// Learn the assumed shape's unknown flags that are obvious on wielding.
/// Port of `src/obj-knowledge.c:shape_learn_on_assume:1891-1911`.
pub fn shape_learn_on_assume(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    name: Option<&CStr>,
) {
    let Some(shape) = lookup_player_shape(&game_data.shapes.records, messages, event_bus, name)
    else {
        return;
    };
    let Some(known) = p.obj_k.as_deref() else {
        return;
    };
    let mut flags = shape.flags;
    flag_diff(&mut flags, &known.flags, OF_SIZE);
    let mut obvious = [0; OF_SIZE];
    create_obj_flag_mask(
        game_data,
        &mut obvious,
        true,
        &[OFID_WIELD as i32, OFT_MAX as i32],
    );
    flag_inter(&mut flags, &obvious, OF_SIZE);
    for flag in (1..OF_MAX).filter(|&flag| flag_has(&flags, OF_SIZE, flag)) {
        learn_observed_rune(
            game_data,
            game_state,
            messages,
            event_bus,
            p,
            RuneVariety::Flag,
            flag,
        );
    }
}

fn describe_equipment(
    game_data: &mut GameData,
    game_state: &GameState,
    p: &Player,
    target: &ObjectLocation<'_>,
) -> [u8; 80] {
    let (actual, remembered) = knowledge_pair(game_state, p, target).expect("equipped item pair");
    let mut name = [0; 80];
    let capacity = name.len();
    object_desc(
        game_data,
        game_state,
        &mut name,
        capacity,
        Some(actual),
        Some(remembered),
        ODESC_BASE,
        Some(p),
    );
    name
}

fn equipment_curse<'a>(
    game_data: &'a GameData,
    p: &Player,
    item: ObjectId,
    index: usize,
) -> Option<&'a Object> {
    let curse = p.gear_object(item)?.curses.get(index)?;
    if curse.power == 0 {
        return None;
    }
    let template = game_data.curses.records[index].obj?;
    game_data.curses.objects.get(usize::from(template.0))
}

fn equipment_glow(messages: &mut Messages, event_bus: &mut EventBus, name: &[u8]) {
    let name = CStr::from_bytes_until_nul(name).expect("formatted item name");
    msg(
        messages,
        event_bus,
        Some(c"Your %s glows."),
        &[VariadicArg::Text(name.to_owned())],
    );
}

/// Observe a given object flag on equipped items, their curses, and the player's shape.
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:equip_learn_flag:2083-2123`.
pub fn equip_learn_flag(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    flag: i32,
) {
    if flag == 0 || p.obj_k.is_none() {
        return;
    }
    let knows = |p: &Player| {
        flag_has(
            &p.obj_k.as_ref().expect("player rune knowledge").flags,
            OF_SIZE,
            flag,
        )
    };
    for slot in 0..i32::from(p.body.count) {
        let Some(id) = slot_object(&game_data.bodies.slots, p, slot) else {
            continue;
        };
        let target = ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        });
        let (actual, remembered) =
            knowledge_pair(game_state, p, &target).expect("equipped item pair");
        let curse_end = actual.curses.len().min(game_data.curses.records.len());
        if flag_has(&actual.flags, OF_SIZE, flag) {
            if !knows(p) {
                let name = describe_equipment(game_data, game_state, p, &target);
                let name = CStr::from_bytes_until_nul(&name).expect("formatted item name");
                flag_message(game_data, messages, event_bus, flag, name);
                learn_observed_rune(
                    game_data,
                    game_state,
                    messages,
                    event_bus,
                    p,
                    RuneVariety::Flag,
                    flag,
                );
            }
        } else if !object_fully_known(game_data, actual, Some(remembered)) {
            let (_, remembered) = p.gear_object_and_known_mut(id).expect("equipped item pair");
            flag_on(
                &mut remembered.expect("remembered item").flags,
                OF_SIZE,
                flag,
            );
        }

        // src/obj-knowledge.c:object_curses_find_flags:1638-1679.
        let name = describe_equipment(game_data, game_state, p, &target);
        for index in 1..curse_end {
            if !equipment_curse(game_data, p, id, index)
                .is_some_and(|curse| flag_has(&curse.flags, OF_SIZE, flag))
            {
                continue;
            }
            if !knows(p) {
                learn_observed_rune(
                    game_data,
                    game_state,
                    messages,
                    event_bus,
                    p,
                    RuneVariety::Flag,
                    flag,
                );
                if p.upkeep.playing {
                    let name = CStr::from_bytes_until_nul(&name).expect("formatted item name");
                    flag_message(game_data, messages, event_bus, flag, name);
                }
            }
            learn_observed_rune(
                game_data,
                game_state,
                messages,
                event_bus,
                p,
                RuneVariety::Curse,
                index as i32,
            );
        }
    }

    if p.shape
        .and_then(|shape| game_data.shapes.records.get(shape.0 as usize))
        .is_some_and(|shape| flag_has(&shape.flags, OF_SIZE, flag))
        && !knows(p)
    {
        learn_observed_rune(
            game_data,
            game_state,
            messages,
            event_bus,
            p,
            RuneVariety::Flag,
            flag,
        );
    }
}

/// Observe a resistance on equipped items, their curses, and the player's shape.
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:equip_learn_element:2131-2172`.
pub fn equip_learn_element(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    element: i32,
) {
    let index = element as usize;
    let Some(known_element) = p.obj_k.as_ref().and_then(|known| known.el_info.get(index)) else {
        return;
    };
    if known_element.res_level == 1 {
        return;
    }

    for slot in 0..i32::from(p.body.count) {
        let Some(id) = slot_object(&game_data.bodies.slots, p, slot) else {
            continue;
        };
        let target = ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        });
        let (actual, remembered) =
            knowledge_pair(game_state, p, &target).expect("equipped item pair");
        let curse_end = actual.curses.len().min(game_data.curses.records.len());
        let actual_element = actual.el_info[index];
        if actual_element.res_level != 0 {
            let name = describe_equipment(game_data, game_state, p, &target);
            equipment_glow(messages, event_bus, &name);
            learn_observed_rune(
                game_data,
                game_state,
                messages,
                event_bus,
                p,
                RuneVariety::Resistance,
                element,
            );
        } else if !object_fully_known(game_data, actual, Some(remembered)) {
            let (_, remembered) = p.gear_object_and_known_mut(id).expect("equipped item pair");
            let info = &mut remembered.expect("remembered item").el_info[index];
            info.res_level = 1;
            info.flags = actual_element.flags;
        }

        // src/obj-knowledge.c:object_curses_find_element:1727-1761.
        let name = describe_equipment(game_data, game_state, p, &target);
        for curse_index in 1..curse_end {
            if !equipment_curse(game_data, p, id, curse_index)
                .is_some_and(|curse| curse.el_info[index].res_level != 0)
            {
                continue;
            }
            if p.obj_k.as_ref().expect("player rune knowledge").el_info[index].res_level == 0 {
                equipment_glow(messages, event_bus, &name);
                learn_observed_rune(
                    game_data,
                    game_state,
                    messages,
                    event_bus,
                    p,
                    RuneVariety::Resistance,
                    element,
                );
            }
            learn_observed_rune(
                game_data,
                game_state,
                messages,
                event_bus,
                p,
                RuneVariety::Curse,
                curse_index as i32,
            );
        }
    }

    if p.shape
        .and_then(|shape| game_data.shapes.records.get(shape.0 as usize))
        .is_some_and(|shape| shape.el_info[index].res_level != 0)
        && p.obj_k.as_ref().expect("player rune knowledge").el_info[index].res_level == 0
    {
        learn_observed_rune(
            game_data,
            game_state,
            messages,
            event_bus,
            p,
            RuneVariety::Resistance,
            element,
        );
    }
}

#[test]
fn equipment_observations_match_pinned_direct_curse_and_shape_cases() {
    use crate::game::message::{message_type, messages_init, messages_num};
    use crate::list::elements::{ELEM_COLD, ELEM_FIRE, ELEM_POIS};
    use crate::list::message::MSG_GENERIC;
    use crate::list::object_flags::{OF_FREE_ACT, OF_REGEN, OF_SUST_STR};
    use crate::list::tvals::{TV_FLASK, TV_MAX};
    use crate::obj::types::{Curse, ObjProperty, OFT_PROT};
    use crate::player::types::{EquipSlot, EquipSlotId, PlayerBody, PlayerShape, PlayerShapeId};
    use crate::types::misc::ObjectKindId;

    let mut data = GameData::default();
    let item = ObjectId(1);
    let known = ObjectId(0);
    data.object_kinds.records.push(ObjectKind {
        tval: TV_FLASK,
        aware: true,
        name: Some(c"sample".to_owned()),
        ..ObjectKind::default()
    });
    data.bodies.slots.push(EquipSlot {
        obj: Some(item),
        ..EquipSlot::default()
    });
    data.object_properties.records = [OF_FREE_ACT, OF_REGEN, OF_SUST_STR]
        .into_iter()
        .map(|index| ObjProperty {
            next: None,
            r#type: OBJ_PROPERTY_FLAG as i32,
            subtype: OFT_PROT as i32,
            id_type: OFID_WIELD as i32,
            index,
            power: 0,
            mult: 0,
            type_mult: [0; TV_MAX as usize],
            name: Some(c"property".to_owned()),
            adjective: None,
            neg_adj: None,
            msg: Some(c"Observed {name}.".to_owned()),
            desc: None,
        })
        .collect();
    let mut curse_template = Object::default();
    flag_on(&mut curse_template.flags, OF_SIZE, OF_REGEN);
    curse_template.el_info[ELEM_COLD as usize].res_level = -1;
    data.curses.objects.push(curse_template);
    data.curses.records.extend([
        Curse::default(),
        Curse {
            obj: Some(ObjectId(0)),
            name: Some(c"sample".to_owned()),
            ..Curse::default()
        },
    ]);

    let mut p = Player {
        obj_k: Some(Box::default()),
        body: PlayerBody {
            count: 1,
            slots: Some(EquipSlotId(0)),
            ..PlayerBody::default()
        },
        gear_slots: vec![
            None,
            Some(Object {
                kind: Some(ObjectKindId(0)),
                known: Some(known),
                tval: TV_FLASK as u8,
                number: 1,
                to_h: 1,
                ..Object::default()
            }),
        ],
        known_gear_slots: vec![Some(Object {
            kind: Some(ObjectKindId(0)),
            tval: TV_FLASK as u8,
            number: 1,
            ..Object::default()
        })],
        ..Player::default()
    };
    let mut state = GameState {
        runes: init_rune(&data),
        ..GameState::default()
    };
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();

    for expected in [(true, 1, false, 0), (true, 1, true, 1)] {
        equip_learn_flag(
            &mut data,
            &mut state,
            &mut messages,
            &mut events,
            &mut p,
            OF_FREE_ACT,
        );
        equip_learn_element(
            &mut data,
            &mut state,
            &mut messages,
            &mut events,
            &mut p,
            ELEM_POIS,
        );
        let remembered = p.known_gear_slots[0].as_ref().unwrap();
        let learned = p.obj_k.as_ref().unwrap();
        assert_eq!(
            (
                flag_has(&remembered.flags, OF_SIZE, OF_FREE_ACT),
                remembered.el_info[ELEM_POIS as usize].res_level,
                flag_has(&learned.flags, OF_SIZE, OF_FREE_ACT),
                learned.el_info[ELEM_POIS as usize].res_level,
            ),
            expected,
        );

        let actual = p.gear_slots[usize::from(item.0)].as_mut().unwrap();
        flag_on(&mut actual.flags, OF_SIZE, OF_FREE_ACT);
        actual.el_info[ELEM_POIS as usize].res_level = 1;
    }

    p.gear_slots[usize::from(item.0)].as_mut().unwrap().curses = vec![
        CurseData::default(),
        CurseData {
            power: 7,
            timeout: 0,
        },
    ];
    p.upkeep.playing = true;
    let before = messages_num(&messages);
    equip_learn_flag(
        &mut data,
        &mut state,
        &mut messages,
        &mut events,
        &mut p,
        OF_REGEN,
    );
    equip_learn_element(
        &mut data,
        &mut state,
        &mut messages,
        &mut events,
        &mut p,
        ELEM_COLD,
    );
    let learned = p.obj_k.as_ref().unwrap();
    let known = p.known_gear_slots[0].as_ref().unwrap();
    assert_eq!(
        (
            flag_has(&learned.flags, OF_SIZE, OF_REGEN),
            learned.el_info[ELEM_COLD as usize].res_level,
            learned.curses[1].power,
            known.el_info[ELEM_COLD as usize].res_level,
            messages_num(&messages) - before,
        ),
        (true, 1, 1, 1, 5),
    );
    let observed: Vec<_> = (0..5)
        .rev()
        .map(|age| message_type(&messages, age))
        .collect();
    assert_eq!(
        observed,
        [MSG_RUNE, MSG_GENERIC, MSG_RUNE, MSG_GENERIC, MSG_RUNE].map(|kind| kind as u16)
    );

    let mut shape = PlayerShape::default();
    flag_on(&mut shape.flags, OF_SIZE, OF_SUST_STR);
    shape.el_info[ELEM_FIRE as usize].res_level = 1;
    data.shapes.records.push(shape);
    p.shape = Some(PlayerShapeId(0));
    let before = messages_num(&messages);
    equip_learn_flag(
        &mut data,
        &mut state,
        &mut messages,
        &mut events,
        &mut p,
        OF_SUST_STR,
    );
    equip_learn_element(
        &mut data,
        &mut state,
        &mut messages,
        &mut events,
        &mut p,
        ELEM_FIRE,
    );
    let learned = p.obj_k.as_ref().unwrap();
    assert_eq!(
        (
            flag_has(&learned.flags, OF_SIZE, OF_SUST_STR),
            learned.el_info[ELEM_FIRE as usize].res_level,
            messages_num(&messages) - before,
        ),
        (true, 1, 2),
    );
}

/// Learn all innate runes
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:player_learn_innate:1449-1467`.
pub fn player_learn_innate(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    if let Some(player) = p {
        learn_innate_runes(game_data, game_state, messages, event_bus, player);
    }
}

/// Learn absolutely everything
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:player_learn_all_runes:1474-1480`.
pub fn player_learn_all_runes(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    if let Some(player) = p {
        learn_all_runes(game_data, game_state, messages, event_bus, player);
    }
}

/// Observe armor enchantment and curses which change it.
/// Port of `src/obj-knowledge.c:object_curses_find_to_a:1561-1582`.
fn object_curses_find_to_a(
    data: &mut GameData,
    state: &mut GameState,
    messages: &mut Messages,
    events: &mut EventBus,
    p: &mut Player,
    id: ObjectId,
) {
    let item = p.gear_object(id).expect("equipped gear");
    let curse_end = item.curses.len().min(data.curses.records.len());
    let mut rune = rune_index(state, RuneVariety::Combat, COMBAT_RUNE_TO_A);
    for index in 1..curse_end {
        if !equipment_curse(data, p, id, index).is_some_and(|curse| curse.to_a != 0) {
            continue;
        }
        if let Some(rune) = rune {
            player_learn_rune(data, state, messages, events, p, rune, true);
        }
        // The C retains the curse rune index for the next observed curse.
        rune = rune_index(state, RuneVariety::Curse, index as i32);
        if let Some(rune) = rune {
            player_learn_rune(data, state, messages, events, p, rune, true);
        }
    }
}

/// Learn things which happen on defending.
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:equip_learn_on_defend:1969-1994`.
pub fn equip_learn_on_defend(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    let Some(p) = p else {
        return;
    };
    let knows_armor = |p: &Player| p.obj_k.as_ref().is_some_and(|known| known.to_a != 0);
    if p.obj_k.is_none() || knows_armor(p) {
        return;
    }

    for slot in 0..i32::from(p.body.count) {
        let Some(id) = slot_object(&game_data.bodies.slots, p, slot) else {
            continue;
        };
        let armor_bonus = p.gear_object(id).expect("equipped gear").to_a;
        if armor_bonus != 0 {
            learn_observed_rune(
                game_data,
                game_state,
                messages,
                event_bus,
                p,
                RuneVariety::Combat,
                COMBAT_RUNE_TO_A,
            );
        }
        object_curses_find_to_a(game_data, game_state, messages, event_bus, p, id);
        if knows_armor(p) {
            return;
        }
    }
    if p.shape
        .and_then(|shape| game_data.shapes.records.get(shape.0 as usize))
        .is_some_and(|shape| shape.to_a != 0)
    {
        learn_observed_rune(
            game_data,
            game_state,
            messages,
            event_bus,
            p,
            RuneVariety::Combat,
            COMBAT_RUNE_TO_A,
        );
    }
}

/// Observe a combat bonus and the curses on an attacking item that affect it.
/// Ports of `src/obj-knowledge.c:object_curses_find_to_h:1584-1605`
/// and `src/obj-knowledge.c:object_curses_find_to_d:1607-1628`.
fn observe_attack_curses(
    data: &mut GameData,
    state: &mut GameState,
    messages: &mut Messages,
    events: &mut EventBus,
    p: &mut Player,
    item: &ObjectLocation<'_>,
    combat_rune: i32,
    bonus: fn(&Object) -> i16,
) {
    let (actual, _) = knowledge_pair(state, p, item).expect("attack item and its known record");
    let curse_end = actual.curses.len().min(data.curses.records.len());
    let mut rune = rune_index(state, RuneVariety::Combat, combat_rune);
    for index in 1..curse_end {
        let (actual, _) = knowledge_pair(state, p, item).expect("attack item and its known record");
        let template = data.curses.records[index]
            .obj
            .and_then(|id| data.curses.objects.get(usize::from(id.0)));
        if actual.curses[index].power == 0 || !template.is_some_and(|curse| bonus(curse) != 0) {
            continue;
        }
        if let Some(rune) = rune {
            player_learn_rune(data, state, messages, events, p, rune, true);
        }
        // The C retains the last curse rune index within this bonus's loop.
        rune = rune_index(state, RuneVariety::Curse, index as i32);
        if let Some(rune) = rune {
            player_learn_rune(data, state, messages, events, p, rune, true);
        }
    }
}

fn observe_item_attack_runes(
    data: &mut GameData,
    state: &mut GameState,
    messages: &mut Messages,
    events: &mut EventBus,
    p: &mut Player,
    item: &ObjectLocation<'_>,
    include_damage: bool,
) {
    let (actual, _) = knowledge_pair(state, p, item).expect("attack item and its known record");
    let has_hit_bonus = !object_has_standard_to_h(data, actual);
    let has_damage_bonus = actual.to_d != 0;
    if has_hit_bonus {
        learn_observed_rune(
            data,
            state,
            messages,
            events,
            p,
            RuneVariety::Combat,
            COMBAT_RUNE_TO_H,
        );
    }
    if include_damage && has_damage_bonus {
        learn_observed_rune(
            data,
            state,
            messages,
            events,
            p,
            RuneVariety::Combat,
            COMBAT_RUNE_TO_D,
        );
    }
    observe_attack_curses(
        data,
        state,
        messages,
        events,
        p,
        item,
        COMBAT_RUNE_TO_H,
        |curse| curse.to_h,
    );
    if include_damage {
        observe_attack_curses(
            data,
            state,
            messages,
            events,
            p,
            item,
            COMBAT_RUNE_TO_D,
            |curse| curse.to_d,
        );
    }
}

/// Learn combat runes from a missile or launcher used in a ranged attack.
/// Port of `src/obj-knowledge.c:missile_learn_on_ranged_attack:1940-1956`.
pub fn missile_learn_on_ranged_attack(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    if p.obj_k
        .as_ref()
        .is_none_or(|known| known.to_h != 0 && known.to_d != 0)
    {
        return;
    }
    observe_item_attack_runes(game_data, game_state, messages, event_bus, p, &obj, true);
}

/// Learn to-hit from non-weapon, non-launcher equipment or the active shape.
/// Port of `src/obj-knowledge.c:equip_learn_on_ranged_attack:2002-2029`.
pub fn equip_learn_on_ranged_attack(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
) {
    let knows_hit = |p: &Player| p.obj_k.as_ref().is_none_or(|known| known.to_h != 0);
    if knows_hit(p) {
        return;
    }

    for slot in 0..i32::from(p.body.count) {
        let slots = &game_data.bodies.slots;
        if slot == slot_by_name(slots, p, c"weapon") || slot == slot_by_name(slots, p, c"shooting")
        {
            continue;
        }
        let Some(id) = slot_object(slots, p, slot) else {
            continue;
        };
        let item = ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        });
        observe_item_attack_runes(game_data, game_state, messages, event_bus, p, &item, false);
        if knows_hit(p) {
            return;
        }
    }
    if p.shape
        .and_then(|shape| game_data.shapes.records.get(shape.0 as usize))
        .is_some_and(|shape| shape.to_h != 0)
    {
        learn_observed_rune(
            game_data,
            game_state,
            messages,
            event_bus,
            p,
            RuneVariety::Combat,
            COMBAT_RUNE_TO_H,
        );
    }
}

/// Learn melee bonuses from equipment other than the launcher, then the active shape.
/// Port of `src/obj-knowledge.c:equip_learn_on_melee_attack:2038-2074`.
pub fn equip_learn_on_melee_attack(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
) {
    let knows_attack = |p: &Player| {
        p.obj_k
            .as_ref()
            .is_none_or(|known| known.to_h != 0 && known.to_d != 0)
    };
    if knows_attack(p) {
        return;
    }

    for slot in 0..i32::from(p.body.count) {
        let slots = &game_data.bodies.slots;
        if slot == slot_by_name(slots, p, c"shooting") {
            continue;
        }
        let Some(id) = slot_object(slots, p, slot) else {
            continue;
        };
        let item = ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        });
        observe_item_attack_runes(game_data, game_state, messages, event_bus, p, &item, true);
        if knows_attack(p) {
            return;
        }
    }
    if let Some(shape) = p
        .shape
        .and_then(|shape| game_data.shapes.records.get(shape.0 as usize))
    {
        for (bonus, rune) in [
            (shape.to_h, COMBAT_RUNE_TO_H),
            (shape.to_d, COMBAT_RUNE_TO_D),
        ] {
            if bonus != 0 {
                learn_observed_rune(
                    game_data,
                    game_state,
                    messages,
                    event_bus,
                    p,
                    RuneVariety::Combat,
                    rune,
                );
            }
        }
    }
}

/// Learn a curse, named by its catalogue index.
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:player_learn_curse:1435-1442`.
pub fn player_learn_curse(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    curse_index: usize,
) {
    let index = lookup_curse(
        game_data,
        game_data.curses.records[curse_index].name.as_deref(),
    );
    learn_observed_rune(
        game_data,
        game_state,
        messages,
        event_bus,
        p,
        RuneVariety::Curse,
        index,
    );
    update_player_object_knowledge(game_data, game_state, messages, event_bus, p);
}

/// Learn object properties that become obvious on use, mark it as aware and
/// reward the player with some experience.
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_learn_on_use:1920-1931`.
pub fn object_learn_on_use(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    commands: &mut crate::types::state::CommandQueue,
    display: &crate::player::calcs::PlayerDisplay<'_>,
    p: &mut Player,
    mut obj: ObjectLocation<'_>,
) {
    let (actual, _) = knowledge_pair(game_state, p, &obj).expect("the used item pair");
    let kind = actual.kind.expect("a loaded object kind");
    let effect = actual.effect;
    // Object level
    let level = game_data.object_kinds.records[kind.0 as usize].level;

    let target = match &mut obj {
        ObjectLocation::Listed(target) => ObjectLocation::Listed(*target),
        ObjectLocation::Stock { store, id } => ObjectLocation::Stock {
            store: *store,
            id: *id,
        },
        ObjectLocation::Detached(detached) => ObjectLocation::Detached(detached),
    };
    object_flavor_aware(game_data, game_state, event_bus, p, target);
    let (_, known) = knowledge_pair_mut(
        game_state,
        p.cave,
        &p.gear_slots,
        &mut p.known_gear_slots,
        &mut obj,
    )
    .expect("the used item pair");
    known.effect = effect;
    update_player_object_knowledge(game_data, game_state, messages, event_bus, p);
    let player_level = i32::from(p.lev);
    player_exp_gain(
        game_data,
        game_state,
        rng,
        messages,
        commands,
        event_bus,
        display,
        p,
        (level + (player_level / 2)) / player_level,
    );

    p.upkeep.notice |= PN_IGNORE;
}

/// Learn the flags which an item's curses show over time.
/// Port of `src/obj-knowledge.c:object_curses_find_flags:1638-1679`.
fn object_curses_find_flags(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    id: ObjectId,
    test_flags: &[Bitflag],
) {
    let target = ObjectLocation::Listed(ObjectRef {
        container: ObjectContainer::Gear,
        id,
    });
    let name = describe_equipment(game_data, game_state, p, &target);
    let name = CStr::from_bytes_until_nul(&name).expect("formatted item name");
    let curse_end = p
        .gear_object(id)
        .expect("equipped gear")
        .curses
        .len()
        .min(game_data.curses.records.len());
    for index in 1..curse_end {
        let Some(curse) = equipment_curse(game_data, p, id, index) else {
            continue;
        };
        let mut flags = [0; OF_SIZE];
        object_flags(Some(curse), &mut flags);
        flag_inter(&mut flags, test_flags, OF_SIZE);
        for flag in (1..OF_MAX).filter(|&flag| flag_has(&flags, OF_SIZE, flag)) {
            // Learn any new flags
            if !knows_flag(p, flag) {
                learn_observed_rune(
                    game_data,
                    game_state,
                    messages,
                    event_bus,
                    p,
                    RuneVariety::Flag,
                    flag,
                );
                if p.upkeep.playing {
                    flag_message(game_data, messages, event_bus, flag, name);
                }
            }

            // Learn the curse
            learn_observed_rune(
                game_data,
                game_state,
                messages,
                event_bus,
                p,
                RuneVariety::Curse,
                index as i32,
            );
        }
    }
}

fn knows_flag(p: &Player, flag: i32) -> bool {
    p.obj_k
        .as_ref()
        .is_some_and(|known| flag_has(&known.flags, OF_SIZE, flag))
}

/// Learn things that would be noticed in time.
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:equip_learn_after_time:2179-2234`.
pub fn equip_learn_after_time(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
) {
    // Get the timed flags
    let mut timed_mask = [0; OF_SIZE];
    create_obj_flag_mask(
        game_data,
        &mut timed_mask,
        true,
        &[OFID_TIMED as i32, OFT_MAX as i32],
    );

    // Get the unknown timed flags, and return if there are none
    let mut unknown = [0; OF_SIZE];
    let Some(learned) = p.obj_k.as_deref() else {
        return;
    };
    object_flags(Some(learned), &mut unknown);
    flag_negate(&mut unknown, OF_SIZE);
    flag_inter(&mut timed_mask, &unknown, OF_SIZE);
    if flag_is_empty(&timed_mask, OF_SIZE) {
        return;
    }

    // All wielded items eligible
    for slot in 0..i32::from(p.body.count) {
        let Some(id) = slot_object(&game_data.bodies.slots, p, slot) else {
            continue;
        };
        let target = ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        });
        let name = describe_equipment(game_data, game_state, p, &target);
        let name = CStr::from_bytes_until_nul(&name).expect("formatted item name");

        // Get the unknown timed flags for this object
        let mut flags = [0; OF_SIZE];
        object_flags(p.gear_object(id), &mut flags);
        flag_inter(&mut flags, &timed_mask, OF_SIZE);

        // Attempt to learn every flag
        for flag in (1..OF_MAX).filter(|&flag| flag_has(&flags, OF_SIZE, flag)) {
            if !knows_flag(p, flag) {
                flag_message(game_data, messages, event_bus, flag, name);
            }
            learn_observed_rune(
                game_data,
                game_state,
                messages,
                event_bus,
                p,
                RuneVariety::Flag,
                flag,
            );
        }

        // Learn curses
        object_curses_find_flags(
            game_data,
            game_state,
            messages,
            event_bus,
            p,
            id,
            &timed_mask,
        );

        let (actual, remembered) =
            knowledge_pair(game_state, p, &target).expect("equipped item pair");
        if !object_fully_known(game_data, actual, Some(remembered)) {
            // Objects not fully known yet get marked as having had a chance
            // to display all the timed flags
            let (_, remembered) = p.gear_object_and_known_mut(id).expect("equipped item pair");
            flag_union(
                &mut remembered.expect("remembered item").flags,
                &timed_mask,
                OF_SIZE,
            );
        }
    }

    // May learn from the shape
    if let Some(shape) = p
        .shape
        .and_then(|shape| game_data.shapes.records.get(shape.0 as usize))
    {
        flag_inter(&mut timed_mask, &shape.flags, OF_SIZE);
        for flag in (1..OF_MAX).filter(|&flag| flag_has(&timed_mask, OF_SIZE, flag)) {
            learn_observed_rune(
                game_data,
                game_state,
                messages,
                event_bus,
                p,
                RuneVariety::Flag,
                flag,
            );
        }
    }
}
