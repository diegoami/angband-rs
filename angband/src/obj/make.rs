#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{
    flag_diff, flag_has, flag_next, flag_off, flag_on, flag_union, FLAG_END, FLAG_START,
};
use crate::base::rand::{m_bonus, rand_div, randcalc};
use crate::data::ego_item::NO_MINIMUM;
use crate::list::kind_flags::{
    KF_GOOD, KF_INSTA_ART, KF_RAND_BASE_RES, KF_RAND_HI_RES, KF_RAND_POWER, KF_RAND_RES_POWER,
    KF_RAND_SUSTAIN,
};
use crate::list::object_flags::{OF_BLESSED, OF_BURNS_OUT, OF_TAKES_FUEL};
use crate::list::object_modifiers::OBJ_MOD_SPEED;
use crate::list::options::{OPT_BIRTH_NO_ARTIFACTS, OPT_BIRTH_NO_SELLING};
use crate::list::origins::ORIGIN_ACQUIRE;
use crate::list::tvals::{
    TV_ARROW, TV_BOLT, TV_BOOTS, TV_BOW, TV_CLOAK, TV_CROWN, TV_DIGGING, TV_DRAG_ARMOR, TV_GLOVES,
    TV_GOLD, TV_HAFTED, TV_HARD_ARMOR, TV_HELM, TV_MAX, TV_POLEARM, TV_SHIELD, TV_SOFT_ARMOR,
    TV_SWORD,
};
use crate::obj::chest::pick_chest_traps;
use crate::obj::curse::{append_object_curse, copy_curses};
use crate::obj::pile::drop_near;
use crate::obj::power::object_value_real;
use crate::obj::properties::create_obj_flag_mask;
use crate::obj::slays::{copy_brands, copy_slays};
use crate::obj::tval::{
    tval_can_have_charges, tval_is_ammo, tval_is_armor, tval_is_book_k, tval_is_chest,
    tval_is_edible, tval_is_fuel, tval_is_launcher, tval_is_light, tval_is_melee_weapon,
    tval_is_potion, tval_is_ring, tval_is_weapon, tval_is_wearable,
};
use crate::obj::types::{
    Artifact, ArtifactId, DetachedObject, EgoItemId, Object, ObjectKind, ELEM_BASE_MIN,
    ELEM_HIGH_MAX, ELEM_HIGH_MIN, EL_INFO_IGNORE, EL_INFO_RANDOM, KF_SIZE, OFT_MAX, OFT_MISC,
    OFT_PROT, OFT_SUST, OF_SIZE,
};
use crate::obj::util::{
    convert_depth_to_origin, is_artifact_created, lookup_kind, lookup_sval, mark_artifact_created,
    obj_kind_can_browse,
};
use crate::player::types::{ChunkId, Player};
use crate::types::misc::{Aspect, Bitflag, Loc, ObjectKindId};
use crate::types::slots;
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng};
use std::ffi::CStr;
use std::ops::Range;

/// Kind allocation weights for one depth and quality filter.
pub struct KindAllocationWeights {
    /// Prefix sums over loaded kind indices, with width `kind count + 1`.
    /// Entry 0 is zero, and entry `i + 1` includes the weight of kind `i`.
    /// `src/obj-make.c:obj_alloc:35-41` and `src/obj-make.c:obj_alloc_great:43-47`.
    pub cumulative: Vec<u32>,
    /// Total weight for each tval, indexed in the existing tval order.
    /// `src/obj-make.c:obj_total_tval:49-53` and `src/obj-make.c:obj_total_tval_great:55-59`.
    pub tval_totals: [u32; TV_MAX as usize],
}

/// The normal and good-kind allocations for one depth.
pub struct KindAllocationRow {
    pub normal: KindAllocationWeights,
    pub good: KindAllocationWeights,
}

/// A loaded ego's base allocation entry (`src/alloc.h:alloc_entry:29-37`).
pub struct EgoAllocationEntry {
    pub ego: EgoItemId,
    pub min_depth: i32,
    /// Initial value of `prob1`, `prob2`, and `prob3` (`src/obj-make.c:166-171`).
    /// Selection uses local scratch for `prob3`: this weight for eligible egos,
    /// and zero for the others (`src/obj-make.c:ego_find_random:347-366`).
    pub base_weight: i32,
}

// An empty template vector represents a null array in the pinned records.
fn present_entries<T>(entries: &[T]) -> Option<&[T]> {
    (!entries.is_empty()).then_some(entries)
}

/// Overlay an artifact template on an object.
/// Port of `src/obj-make.c:copy_artifact_data:520-565`.
pub fn copy_artifact_data(game_data: &GameData, rng: &mut Rng, obj: &mut Object, art: &Artifact) {
    obj.modifiers = art.modifiers.map(|modifier| modifier as i16);
    obj.ac = art.ac as i16;
    obj.dd = art.dd as u8;
    obj.ds = art.ds as u8;
    obj.to_a = art.to_a as i16;
    obj.to_h = art.to_h as i16;
    obj.to_d = art.to_d as i16;
    obj.weight = art.weight as i16;

    let activation = art.activation.map(|id| (id, art.time)).or_else(|| {
        game_data
            .object_kinds
            .records
            .iter()
            .find(|kind| kind.tval == art.tval && kind.sval == art.sval)
            .and_then(|kind| kind.activation.map(|id| (id, kind.time)))
    });
    if let Some((id, time)) = activation {
        obj.activation = Some(id);
        obj.time = time;
    }

    flag_off(&mut obj.flags, OF_SIZE, OF_TAKES_FUEL);
    flag_off(&mut obj.flags, OF_SIZE, OF_BURNS_OUT);
    obj.timeout = 0;
    flag_union(&mut obj.flags, &art.flags, OF_SIZE);
    copy_slays(game_data, &mut obj.slays, present_entries(&art.slays));
    copy_brands(game_data, &mut obj.brands, present_entries(&art.brands));
    copy_curses(game_data, rng, Some(obj), present_entries(&art.curses));
    for (element, overlay) in obj.el_info.iter_mut().zip(&art.el_info) {
        if overlay.res_level != 0 {
            element.res_level = overlay.res_level;
        }
        element.flags |= overlay.flags;
    }
}

/// Materialize an artifact for inspection.
/// Port of `src/obj-make.c:make_fake_artifact:728-745`.
pub fn make_fake_artifact(
    game_data: &GameData,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    obj: &mut Object,
    artifact: &Artifact,
) -> bool {
    if artifact.tval == 0 {
        return false;
    }
    let Some(kind) = lookup_kind(
        &game_data.object_kinds.records,
        messages,
        event_bus,
        artifact.tval,
        artifact.sval,
    ) else {
        return false;
    };
    object_prep(game_data, rng, obj, kind, 0, Aspect::MAXIMISE);
    obj.artifact = Some(ArtifactId(artifact.aidx));
    copy_artifact_data(game_data, rng, obj, artifact);
    true
}

/// Reset an object and materialize it from its kind template.
/// Port of `src/obj-make.c:object_prep:817-881`.
pub fn object_prep(
    game_data: &GameData,
    rng: &mut Rng,
    obj: &mut Object,
    k: &ObjectKind,
    lev: i32,
    rand_aspect: Aspect,
) {
    let base_id = k.base.expect("object kind has a base template");
    let base = &game_data.object_bases[base_id.0 as usize];
    *obj = Object {
        kind: Some(ObjectKindId(k.kidx)),
        tval: k.tval as u8,
        sval: k.sval as u8,
        ac: k.ac as i16,
        dd: k.dd as u8,
        ds: k.ds as u8,
        weight: k.weight as i16,
        effect: k.effect,
        time: k.time,
        number: 1,
        // The kind's flag copy replaces the base flags at obj-make.c:840-841.
        flags: k.flags,
        ..Object::default()
    };

    for (modifier, template) in obj.modifiers.iter_mut().zip(k.modifiers) {
        *modifier = randcalc(rng, template, lev, rand_aspect) as i16;
    }
    if tval_can_have_charges(Some(obj)) {
        obj.pval = randcalc(rng, k.charge, lev, rand_aspect) as i16;
    }
    if tval_is_edible(Some(obj))
        || tval_is_potion(Some(obj))
        || tval_is_fuel(Some(obj))
        || tval_is_launcher(Some(obj))
    {
        obj.pval = randcalc(rng, k.pval, lev, rand_aspect) as i16;
    }
    if tval_is_light(Some(obj)) {
        if flag_has(&obj.flags, OF_SIZE, OF_BURNS_OUT) {
            obj.timeout = game_data.constants.fuel_torch as i16;
        } else if flag_has(&obj.flags, OF_SIZE, OF_TAKES_FUEL) {
            obj.timeout = game_data.constants.default_lamp as i16;
        }
    }

    obj.to_h = randcalc(rng, k.to_h, lev, rand_aspect) as i16;
    obj.to_d = randcalc(rng, k.to_d, lev, rand_aspect) as i16;
    obj.to_a = randcalc(rng, k.to_a, lev, rand_aspect) as i16;
    copy_slays(game_data, &mut obj.slays, present_entries(&k.slays));
    copy_brands(game_data, &mut obj.brands, present_entries(&k.brands));
    copy_curses(game_data, rng, Some(obj), present_entries(&k.curses));
    obj.el_info = k.el_info;
    for (element, base_element) in obj.el_info.iter_mut().zip(&base.el_info) {
        element.flags |= base_element.flags;
    }
}

/// Choose among the missing flags in ascending flag order.
/// `src/obj-make.c:get_new_attr:233-249` (static).
fn get_new_attr(rng: &mut Rng, flags: &[Bitflag], candidates: &[Bitflag]) -> Option<i32> {
    let mut selected = None;
    let mut count = 0;
    let mut flag = flag_next(candidates, OF_SIZE, FLAG_START);
    while flag != FLAG_END {
        if !flag_has(flags, OF_SIZE, flag) {
            count += 1;
            if rng.one_in_(count) {
                selected = Some(flag);
            }
        }
        flag = flag_next(candidates, OF_SIZE, flag + 1);
    }
    selected
}

/// Choose a resistance that is absent from the object, in element order.
/// `src/obj-make.c:random_base_resist:254-278` and
/// `src/obj-make.c:random_high_resist:283-307` (static).
fn random_resist(rng: &mut Rng, obj: &Object, elements: Range<i32>) -> Option<usize> {
    let mut candidates = elements
        .map(|index| index as usize)
        .filter(|&index| obj.el_info[index].res_level == 0);
    let count = candidates.clone().count();
    if count == 0 {
        return None;
    }
    candidates.nth(rng.randint0(count as i32) as usize)
}

/// Apply the selected ego template to an object.
/// Port of `src/obj-make.c:ego_apply_magic:391-458`.
pub fn ego_apply_magic(game_data: &GameData, rng: &mut Rng, obj: &mut Object, level: i32) {
    let id = obj.ego.expect("an object with a selected ego template");
    let ego = &game_data.egos.records[id.0 as usize];
    let has = |flag| flag_has(&ego.kind_flags, KF_SIZE, flag);
    let pick = if has(KF_RAND_RES_POWER) {
        rng.randint1(3)
    } else {
        0
    };

    let flag_types: &[i32] = if has(KF_RAND_SUSTAIN) {
        &[OFT_SUST as i32, OFT_MAX as i32]
    } else if has(KF_RAND_POWER) || pick == 1 {
        &[OFT_PROT as i32, OFT_MISC as i32, OFT_MAX as i32]
    } else {
        &[]
    };
    if !flag_types.is_empty() {
        let mut candidates = [0; OF_SIZE];
        create_obj_flag_mask(game_data, &mut candidates, false, flag_types);
        if let Some(flag) = get_new_attr(rng, &obj.flags, &candidates) {
            flag_on(&mut obj.flags, OF_SIZE, flag);
        }
    } else {
        let resist = if has(KF_RAND_BASE_RES) || pick > 1 {
            random_resist(rng, obj, ELEM_BASE_MIN..ELEM_HIGH_MIN)
        } else if has(KF_RAND_HI_RES) {
            random_resist(rng, obj, ELEM_HIGH_MIN..ELEM_HIGH_MAX)
        } else {
            None
        };
        if let Some(index) = resist {
            obj.el_info[index].res_level = 1;
            obj.el_info[index].flags |= (EL_INFO_RANDOM | EL_INFO_IGNORE) as u8;
        }
    }

    obj.to_h = obj
        .to_h
        .wrapping_add(randcalc(rng, ego.to_h, level, Aspect::RANDOMISE) as i16);
    obj.to_d = obj
        .to_d
        .wrapping_add(randcalc(rng, ego.to_d, level, Aspect::RANDOMISE) as i16);
    obj.to_a = obj
        .to_a
        .wrapping_add(randcalc(rng, ego.to_a, level, Aspect::RANDOMISE) as i16);
    for (modifier, template) in obj.modifiers.iter_mut().zip(ego.modifiers) {
        *modifier = modifier.wrapping_add(randcalc(rng, template, level, Aspect::RANDOMISE) as i16);
    }

    flag_union(&mut obj.flags, &ego.flags, OF_SIZE);
    flag_diff(&mut obj.flags, &ego.flags_off, OF_SIZE);
    copy_slays(game_data, &mut obj.slays, present_entries(&ego.slays));
    copy_brands(game_data, &mut obj.brands, present_entries(&ego.brands));
    copy_curses(game_data, rng, Some(obj), present_entries(&ego.curses));
    for (element, overlay) in obj.el_info.iter_mut().zip(&ego.el_info) {
        element.res_level = element.res_level.max(overlay.res_level);
        element.flags |= overlay.flags;
    }
    if let Some(activation) = ego.activation {
        obj.activation = Some(activation);
        obj.time = ego.time;
    }
}

/// Select currency by exact name or by value in loaded subtype order.
/// Port of `src/obj-make.c:money_kind:1264-1285`.
pub fn money_kind(
    game_data: &GameData,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    name: Option<&CStr>,
    value: i32,
) -> ObjectKindId {
    let kinds = &game_data.object_kinds.records;
    // The pinned money table follows tval_sval_list's order (obj-make.c:185-204).
    let mut currency = kinds.iter().filter(|kind| kind.tval == TV_GOLD);
    let named = name.and_then(|name| {
        currency
            .clone()
            .find(|kind| kind.name.as_deref() == Some(name))
    });
    let chosen = named.unwrap_or_else(|| {
        let count = currency.clone().count() as i64;
        assert!(count > 0, "at least one loaded currency kind");
        let max_gold_drop = 3 * i64::from(game_data.constants.max_depth) + 30;
        let percent = i64::from(value) * 100 / max_gold_drop;
        let rank = usize::try_from((percent * count / 100).min(count - 1))
            .expect("currency value yields a nonnegative rank");
        currency.nth(rank).expect("a currency rank in range")
    });
    let kind = lookup_kind(kinds, messages, event_bus, TV_GOLD, chosen.sval)
        .expect("a loaded currency subtype");
    ObjectKindId(kind.kidx)
}

/// Materialize a currency stack for a depth and the player's options.
/// Port of `src/obj-make.c:make_gold:1294-1322`.
pub fn make_gold(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    lev: i32,
    coin_type: Option<&CStr>,
) -> Object {
    let avg = (16 * lev) / 10 + 16;
    let spread = lev + 10;
    let mut value = rng.rand_spread(avg, spread);
    let max_value = i32::from(i16::MAX);
    while rng.one_in_(100) && value * 10 <= max_value {
        value *= 10;
    }

    let id = money_kind(game_data, messages, event_bus, coin_type, value);
    let kind = &game_data.object_kinds.records[id.0 as usize];
    let mut object = Object::default();
    object_prep(game_data, rng, &mut object, kind, lev, Aspect::RANDOMISE);

    if player.opts.opt[OPT_BIRTH_NO_SELLING as usize] && player.depth != 0 {
        value *= 5;
    }
    if value >= max_value {
        value = max_value - rng.randint0(200);
    }
    object.pval = value as i16;
    object
}

/// Determine whether the kind qualifies for the good-item allocation table.
/// Port of `src/obj-make.c:kind_is_good:1016-1062`.
pub fn kind_is_good(kind: &ObjectKind) -> bool {
    // The minimum calculation uses no random draws.
    let minimum = |bonus| randcalc(&mut Rng::default(), bonus, 0, Aspect::MINIMISE);
    match kind.tval {
        TV_HARD_ARMOR | TV_SOFT_ARMOR | TV_DRAG_ARMOR | TV_SHIELD | TV_CLOAK | TV_BOOTS
        | TV_GLOVES | TV_HELM | TV_CROWN => minimum(kind.to_a) >= 0,
        TV_BOW | TV_SWORD | TV_HAFTED | TV_POLEARM | TV_DIGGING => {
            minimum(kind.to_h) >= 0 && minimum(kind.to_d) >= 0
        }
        TV_ARROW | TV_BOLT => true,
        _ => flag_has(&kind.kind_flags, KF_SIZE, KF_GOOD),
    }
}

/// Build the normal and good-kind weights at every supported depth.
/// `src/obj-make.c:alloc_init_objects:75-118` and `init_obj_make:206-210` (static).
pub fn init_kind_allocations(game_data: &GameData, game_state: &mut GameState) {
    let kinds = &game_data.object_kinds.records;
    let weights = || KindAllocationWeights {
        cumulative: vec![0; kinds.len() + 1],
        tval_totals: [0; TV_MAX as usize],
    };
    let mut rows: Vec<_> = (0..=game_data.constants.max_obj_depth)
        .map(|_| KindAllocationRow {
            normal: weights(),
            good: weights(),
        })
        .collect();
    for (index, kind) in kinds.iter().enumerate() {
        let tval = kind.tval as usize;
        let good = kind_is_good(kind);
        let depths = kind.alloc_min..=kind.alloc_max;
        for (depth, row) in rows.iter_mut().enumerate() {
            let weight = if depths.contains(&(depth as i32)) {
                kind.alloc_prob as u32
            } else {
                0
            };
            let good_weight = if good { weight } else { 0 };
            for (weights, weight) in [(&mut row.normal, weight), (&mut row.good, good_weight)] {
                weights.cumulative[index + 1] = weights.cumulative[index] + weight;
                weights.tval_totals[tval] += weight;
            }
        }
    }
    game_state.kind_allocations = rows;
}

/// Release the per-depth kind allocation tables (`src/obj-make.c:cleanup_obj_make:212-223`, static).
pub fn cleanup_kind_allocations(game_state: &mut GameState) {
    game_state.kind_allocations = Vec::new();
}

// src/obj-make.c:get_obj_num_by_kind:1068-1107 (static).
fn get_obj_num_by_kind(
    game_data: &GameData,
    rng: &mut Rng,
    weights: &KindAllocationWeights,
    tval: i32,
) -> Option<ObjectKindId> {
    let total = *weights.tval_totals.get(tval as usize)?;
    if total == 0 {
        return None;
    }
    let mut value = rand_div(rng, total);
    for (index, kind) in game_data.object_kinds.records.iter().enumerate() {
        if kind.tval == tval {
            let weight = weights.cumulative[index + 1] - weights.cumulative[index];
            if value < weight {
                return Some(ObjectKindId(index as u32));
            }
            value -= weight;
        }
    }
    None
}

/// Select a kind at the requested depth, optionally filtered by quality and tval.
/// Port of `src/obj-make.c:get_obj_num:1114-1146`.
pub fn get_obj_num(
    game_data: &GameData,
    rng: &mut Rng,
    game_state: &GameState,
    level: i32,
    good: bool,
    tval: i32,
) -> Option<ObjectKindId> {
    let max_depth = i32::from(game_data.constants.max_obj_depth);
    let mut level = i64::from(level);
    if level > 0 && rng.one_in_(i32::from(game_data.constants.great_obj)) {
        let denominator = i64::from(rng.randint1(max_depth));
        level = 1 + level * i64::from(max_depth) / denominator;
    }
    let depth = level.clamp(0, i64::from(max_depth)) as usize;
    let row = game_state.kind_allocations.get(depth)?;
    let weights = if good { &row.good } else { &row.normal };
    if tval != 0 {
        return get_obj_num_by_kind(game_data, rng, weights, tval);
    }

    let total = *weights.cumulative.last()?;
    if total == 0 {
        return None;
    }
    let value = rand_div(rng, total);
    // Upper-bound search skips zero-weight kinds (`src/obj-make.c:binary_search_probtable:315-334`, static).
    let index = weights.cumulative.partition_point(|&sum| sum <= value) - 1;
    Some(ObjectKindId(index as u32))
}

/// Build the nonzero ego allocation rows (`src/obj-make.c:alloc_init_egos:127-180`, static).
pub fn init_ego_allocations(game_data: &GameData, game_state: &mut GameState) {
    let mut entries: Vec<_> = game_data
        .egos
        .records
        .iter()
        .enumerate()
        .filter(|(_, ego)| ego.alloc_prob != 0)
        .map(|(index, ego)| EgoAllocationEntry {
            ego: EgoItemId(index as u32),
            min_depth: ego.alloc_min,
            base_weight: ego.alloc_prob,
        })
        .collect();
    // The stable sort preserves loaded ego order between rows at the same depth.
    entries.sort_by_key(|entry| entry.min_depth);
    game_state.ego_allocations = entries;
}

/// Release the ego allocation rows (`src/obj-make.c:cleanup_obj_make:212-223`, static).
pub fn cleanup_ego_allocations(game_state: &mut GameState) {
    game_state.ego_allocations = Vec::new();
}

/// Select an ego for a loaded kind (`src/obj-make.c:ego_find_random:340-385`, static).
pub fn ego_find_random(
    game_data: &GameData,
    rng: &mut Rng,
    game_state: &GameState,
    kind: ObjectKindId,
    level: i32,
) -> Option<EgoItemId> {
    let kind_index = game_data.object_kinds.records.get(kind.0 as usize)?.kidx;
    let mut eligible = Vec::new();
    let mut total = 0_i64;
    for entry in &game_state.ego_allocations {
        let ego = &game_data.egos.records[entry.ego.0 as usize];
        if level > ego.alloc_max {
            continue;
        }
        if level < ego.alloc_min {
            let difference = i64::from(ego.alloc_min) - i64::from(level);
            let chance = (difference / 3).max(2) as i32;
            if !rng.one_in_(chance) {
                continue;
            }
        }
        // The depth roll precedes this search, even if the ego cannot fit the kind.
        let matches_kind = slots::follow_links(
            ego.poss_items,
            |id| game_data.egos.possible_items.get(id.0),
            |item| item.next,
        )
        .filter_map(Result::ok)
        .any(|item| item.kidx == kind_index);
        if matches_kind {
            let weight = i64::from(entry.base_weight);
            eligible.push((entry.ego, weight));
            total += weight;
        }
    }
    if total == 0 {
        return None;
    }
    let mut value = i64::from(rand_div(rng, total as u32));
    for (ego, weight) in eligible {
        if value < weight {
            return Some(ego);
        }
        value -= weight;
    }
    None
}

// src/obj-make.c:make_ego_item:490-512 (static).
fn make_ego_item(
    game_data: &GameData,
    rng: &mut Rng,
    game_state: &GameState,
    obj: &mut Object,
    level: i32,
) {
    if obj.artifact.is_some() || obj.ego.is_some() {
        return;
    }
    let mut level = level;
    if level > 0 && rng.one_in_(i32::from(game_data.constants.great_ego)) {
        let max_depth = i32::from(game_data.constants.max_depth);
        let divisor = rng.randint1(max_depth);
        let boosted = 1 + i64::from(level) * i64::from(max_depth) / i64::from(divisor);
        level = boosted.min(i64::from(max_depth - 1)) as i32;
    }
    obj.ego = obj
        .kind
        .and_then(|kind| ego_find_random(game_data, rng, game_state, kind, level));
    if obj.ego.is_some() {
        ego_apply_magic(game_data, rng, obj, level);
    }
}

// src/obj-make.c:make_artifact:655-716 (static).
fn make_artifact(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    obj: &mut Object,
) -> bool {
    if player.opts.opt[OPT_BIRTH_NO_ARTIFACTS as usize] || player.depth == 0 || obj.number != 1 {
        return false;
    }
    let kinds = &game_data.object_kinds.records;
    if obj.artifact.is_none() {
        for art in &game_data.artifacts.records {
            // Look up the base even for unnamed candidates, as in the pinned scan.
            let kind = lookup_kind(kinds, messages, event_bus, art.tval, art.sval);
            let Some(kind) = kind.filter(|_| art.name.is_some()) else {
                continue;
            };
            if flag_has(&kind.kind_flags, KF_SIZE, KF_INSTA_ART)
                || is_artifact_created(&game_state.artifact_upkeep, Some(art))
                || art.tval != i32::from(obj.tval)
                || art.sval != i32::from(obj.sval)
            {
                continue;
            }
            let depth = i32::from(player.depth);
            if art.alloc_min > depth && rng.randint0((art.alloc_min - depth) * 2) != 0 {
                continue;
            }
            if art.alloc_max < depth || rng.randint1(100) > art.alloc_prob {
                continue;
            }
            obj.artifact = Some(ArtifactId(art.aidx));
            break;
        }
    }
    let Some(art) = obj
        .artifact
        .and_then(|id| game_data.artifacts.records.get(id.0 as usize))
    else {
        return false;
    };
    // The pinned copy looks up its kind even for a preassigned artifact.
    lookup_kind(kinds, messages, event_bus, art.tval, art.sval);
    copy_artifact_data(game_data, rng, obj, art);
    mark_artifact_created(&mut game_state.artifact_upkeep, Some(art), true);
    true
}

// src/obj-make.c:apply_magic_weapon:753-797 (static).
fn apply_magic_weapon(rng: &mut Rng, obj: &mut Object, level: i32, power: i32) {
    if power <= 0 {
        return;
    }
    let hit = rng.randint1(5) as i16;
    obj.to_h = obj.to_h.wrapping_add(hit + m_bonus(rng, 5, level));
    let damage = rng.randint1(5) as i16;
    obj.to_d = obj.to_d.wrapping_add(damage + m_bonus(rng, 5, level));
    if power <= 1 {
        return;
    }
    obj.to_h = obj.to_h.wrapping_add(m_bonus(rng, 10, level));
    obj.to_d = obj.to_d.wrapping_add(m_bonus(rng, 10, level));
    if tval_is_melee_weapon(Some(obj)) {
        while obj.dd != 0 && obj.ds != 0 && rng.one_in_(4 * i32::from(obj.dd) * i32::from(obj.ds)) {
            let dice = i32::from(obj.dd);
            let sides = i32::from(obj.ds);
            if rng.randint0(dice + sides) < dice {
                let mut rolls = rng.randint1(2 + dice / sides);
                while (i32::from(obj.dd) + 1) * sides <= 40 && rolls != 0 {
                    if !rng.one_in_(3) {
                        obj.dd += 1;
                    }
                    rolls -= 1;
                }
            } else {
                let mut rolls = rng.randint1(2 + sides / dice);
                while dice * (i32::from(obj.ds) + 1) <= 40 && rolls != 0 {
                    if !rng.one_in_(3) {
                        obj.ds += 1;
                    }
                    rolls -= 1;
                }
            }
        }
    } else if tval_is_ammo(Some(obj)) && rng.one_in_(6) {
        obj.ds = obj.ds.wrapping_add(1);
        if rng.one_in_(10) {
            obj.ds = obj.ds.wrapping_add(1);
        }
    }
}

// src/obj-make.c:apply_magic_armour:803-811 (static).
fn apply_magic_armour(rng: &mut Rng, obj: &mut Object, level: i32, power: i32) {
    if power <= 0 {
        return;
    }
    let armor = rng.randint1(5) as i16;
    obj.to_a = obj.to_a.wrapping_add(armor + m_bonus(rng, 5, level));
    if power > 1 {
        obj.to_a = obj.to_a.wrapping_add(m_bonus(rng, 10, level));
    }
}

// src/obj-make.c:apply_curse:887-910 (static).
fn apply_curse(game_data: &GameData, rng: &mut Rng, obj: &mut Object, lev: i32) -> i32 {
    let max_curses = rng.randint1(4);
    let base_power = rng.randint1(9);
    let power = base_power + 10 * i32::from(m_bonus(rng, 9, lev));
    let curses = &game_data.curses.records;
    if flag_has(&obj.flags, OF_SIZE, OF_BLESSED) || curses.len() <= 1 {
        return lev;
    }

    let mut new_lev = lev;
    for _ in 0..max_curses {
        for _ in 0..3 {
            let pick = rng.randint1(curses.len() as i32 - 1);
            if curses[pick as usize].poss.get(usize::from(obj.tval)) == Some(&true) {
                if append_object_curse(game_data, rng, Some(obj), pick, power) {
                    new_lev += rng.randint1(1 + power / 10);
                }
                break;
            }
        }
    }
    new_lev
}

/// Applying magic to an object, which includes creating ego-items, and applying
/// random bonuses,
///
/// The `good` argument forces the item to be at least `good`, and the `great`
/// argument does likewise.  Setting `allow_artifacts` to true allows artifacts
/// to be created here.
///
/// If `good` or `great` are not set, then the `lev` argument controls the
/// quality of item.
///
/// Returns 0 if a normal object, 1 if a good object, 2 if an ego item, 3 if an
/// artifact.
/// Port of `src/obj-make.c:apply_magic:926-1003`.
pub fn apply_magic(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    obj: &mut Object,
    lev: i32,
    allow_artifacts: bool,
    good: bool,
    great: bool,
    extra_roll: bool,
) -> i32 {
    let mut lev = lev;
    let mut power = 0_i16;
    if good || rng.randint0(100) < 33 + lev {
        power = 1;
        if great || rng.randint0(100) < 30 {
            power = 2;
        }
    }
    if allow_artifacts {
        let rolls = if great { 2 } else { i32::from(power >= 2) } + if extra_roll { 2 } else { 0 };
        for _ in 0..rolls {
            if make_artifact(game_data, player, rng, messages, event_bus, game_state, obj) {
                return 3;
            }
        }
    }
    if power == 2 {
        make_ego_item(game_data, rng, game_state, obj, lev);
    }
    // The chance roll precedes the wearable test, even for an ineligible type.
    if rng.one_in_(20) && tval_is_wearable(Some(obj)) {
        lev = apply_curse(game_data, rng, obj, lev);
    }

    if tval_is_weapon(Some(obj)) {
        apply_magic_weapon(rng, obj, lev, i32::from(power));
    } else if tval_is_armor(Some(obj)) {
        apply_magic_armour(rng, obj, lev, i32::from(power));
    } else if tval_is_ring(Some(obj)) {
        if i32::from(obj.sval)
            == lookup_sval(
                &game_data.object_kinds.records,
                i32::from(obj.tval),
                Some(c"Speed"),
            )
        {
            let speed = &mut obj.modifiers[OBJ_MOD_SPEED as usize];
            while rng.one_in_(2) {
                *speed = speed.wrapping_add(1);
            }
        }
    } else if tval_is_chest(Some(obj)) {
        obj.pval = pick_chest_traps(game_data, rng, obj) as i16;
    }

    // src/obj-make.c:ego_apply_minima:463-483 (static).
    if let Some(ego) = obj
        .ego
        .and_then(|id| game_data.egos.records.get(id.0 as usize))
    {
        for (bonus, minimum) in [
            (&mut obj.to_h, ego.min_to_h),
            (&mut obj.to_d, ego.min_to_d),
            (&mut obj.to_a, ego.min_to_a),
        ] {
            if minimum != NO_MINIMUM && i32::from(*bonus) < minimum {
                *bonus = minimum as i16;
            }
        }
        for (modifier, minimum) in obj.modifiers.iter_mut().zip(ego.min_modifiers) {
            if i32::from(*modifier) < minimum {
                *modifier = minimum as i16;
            }
        }
    }
    i32::from(power)
}

// src/obj-make.c:make_artifact_special:578-643 (static).
fn make_artifact_special(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    level: i32,
    tval: i32,
) -> Option<Object> {
    if player.opts.opt[OPT_BIRTH_NO_ARTIFACTS as usize] || player.depth == 0 {
        return None;
    }
    let depth = i32::from(player.depth);
    for art in &game_data.artifacts.records {
        let kind = lookup_kind(
            &game_data.object_kinds.records,
            messages,
            event_bus,
            art.tval,
            art.sval,
        );
        let Some(kind) = kind.filter(|_| art.name.is_some()) else {
            continue;
        };
        if (tval != 0 && tval != art.tval)
            || !flag_has(&kind.kind_flags, KF_SIZE, KF_INSTA_ART)
            || is_artifact_created(&game_state.artifact_upkeep, Some(art))
        {
            continue;
        }
        if art.alloc_min > depth && rng.randint0((art.alloc_min - depth) * 2) != 0 {
            continue;
        }
        if art.alloc_max < depth || rng.randint1(100) > art.alloc_prob {
            continue;
        }
        let mut obj = Object::default();
        object_prep(
            game_data,
            rng,
            &mut obj,
            kind,
            art.alloc_min,
            Aspect::RANDOMISE,
        );
        obj.artifact = Some(ArtifactId(art.aidx));
        copy_artifact_data(game_data, rng, &mut obj, art);
        mark_artifact_created(&mut game_state.artifact_upkeep, Some(art), true);
        return Some(obj);
    }
    None
}

/// Attempt to make an object
///
/// \param c is the current dungeon level.
/// \param lev is the creation level of the object (not necessarily == depth).
/// \param good is whether the object is to be good
/// \param great is whether the object is to be great
/// \param extra_roll is whether we get an extra roll in apply_magic()
/// \param value is the value to be returned to the calling function
/// \param tval is the desired tval, or 0 if we allow any tval
///
/// \return a pointer to the newly allocated object, or NULL on failure.
/// Port of `src/obj-make.c:make_object:1162-1234`.
pub fn make_object(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    c: Option<ChunkId>,
    lev: i32,
    good: bool,
    great: bool,
    extra_roll: bool,
    value: Option<&mut i32>,
    tval: i32,
) -> Option<Object> {
    let mut good = good;
    if rng.one_in_(if good { 10 } else { 1000 }) {
        if let Some(obj) = make_artifact_special(
            game_data, player, rng, messages, event_bus, game_state, lev, tval,
        ) {
            if let Some(value) = value {
                *value = object_value_real(game_data, player, &obj, 1);
            }
            return Some(obj);
        }
        good = true;
    }
    let base = if good { lev + 10 } else { lev };
    let mut selected = None;
    for _ in 0..3 {
        let id = get_obj_num(game_data, rng, game_state, base, good || great, tval)?;
        let kind = &game_data.object_kinds.records[id.0 as usize];
        if !tval_is_book_k(Some(kind))
            || obj_kind_can_browse(game_data, player, Some(kind))
            || rng.one_in_(5)
        {
            selected = Some(kind);
            break;
        }
    }
    let kind = selected?;

    let mut obj = Object::default();
    object_prep(game_data, rng, &mut obj, kind, lev, Aspect::RANDOMISE);
    apply_magic(
        game_data, player, rng, messages, event_bus, game_state, &mut obj, lev, true, good, great,
        extra_roll,
    );
    if obj.artifact.is_none() && kind.gen_mult_prob >= rng.randint1(100) {
        obj.number = randcalc(rng, kind.stack_size, lev, Aspect::RANDOMISE) as u8;
    }
    let max_stack = game_data.object_bases[kind.base.expect("object base").0 as usize].max_stack;
    if i32::from(obj.number) > max_stack {
        obj.number = max_stack as u8;
    }
    if let Some(value) = value {
        *value = object_value_real(game_data, player, &obj, i32::from(obj.number));
        if let Some(chunk) = c.and_then(|id| game_state.chunk(id)) {
            if obj.curses.is_empty() && kind.alloc_min > chunk.depth {
                let ood = kind.alloc_min.saturating_sub(chunk.depth);
                let adjustment = ood.saturating_mul((*value).max(0) / 5);
                *value = value.saturating_add(adjustment);
            }
        }
    }
    Some(obj)
}

/// Scatter some objects near the player
/// Rust ownership signature.
/// Port of `src/obj-make.c:acquirement:1240-1256`.
pub fn acquirement(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    grid: Loc,
    level: i32,
    num: i32,
    great: bool,
) {
    let Some(chunk) = game_state.cave else {
        return;
    };
    for _ in 0..num {
        let Some(mut real) = make_object(
            game_data,
            player,
            rng,
            messages,
            event_bus,
            game_state,
            Some(chunk),
            level,
            true,
            great,
            true,
            None,
            0,
        ) else {
            continue;
        };
        real.origin = ORIGIN_ACQUIRE as u8;
        real.origin_depth = convert_depth_to_origin(i32::from(player.depth));
        let mut dropped = Some(DetachedObject { real, known: None });
        drop_near(
            game_data,
            game_state,
            player,
            rng,
            messages,
            event_bus,
            chunk,
            &mut dropped,
            0,
            grid,
            true,
            false,
        );
    }
}

#[cfg(test)]
mod ego_allocation_tests {
    use super::{cleanup_ego_allocations, ego_find_random, init_ego_allocations};
    use crate::base::rand::{rand_fix, Rng};
    use crate::obj::types::{EgoItem, EgoItemId, ObjectKind, PossItem, PossItemId};
    use crate::types::misc::{AngbandConstants, ObjectKindId};
    use crate::types::state::{GameData, GameState};

    fn fixture() -> (GameData, GameState) {
        let mut data = GameData {
            constants: AngbandConstants {
                k_max: 4,
                e_max: 9,
                max_obj_depth: 30,
                ..AngbandConstants::default()
            },
            ..GameData::default()
        };
        data.object_kinds.records = (0..4)
            .map(|kidx| ObjectKind {
                kidx,
                ..ObjectKind::default()
            })
            .collect();
        let records = [
            (0, 0, 0, &[][..]),
            (7, 14, 4, &[2][..]),
            (0, 3, 1, &[1][..]),
            (7, 30, 7, &[1][..]),
            (15, 30, 3, &[2, 1][..]),
            (1, 30, 0, &[1][..]),
            (2, 6, 2, &[][..]),
            (0, 14, 5, &[1][..]),
            (12, 12, 2, &[2][..]),
        ];
        for (index, (min, max, weight, kinds)) in records.into_iter().enumerate() {
            let mut possible = None;
            for &kidx in kinds.iter().rev() {
                let id = PossItemId(data.egos.possible_items.len());
                data.egos.possible_items.push(PossItem {
                    kidx,
                    next: possible,
                });
                possible = Some(id);
            }
            data.egos.records.push(EgoItem {
                eidx: index as u32,
                alloc_min: min,
                alloc_max: max,
                alloc_prob: weight,
                poss_items: possible,
                ..EgoItem::default()
            });
        }
        let mut state = GameState::default();
        init_ego_allocations(&data, &mut state);
        (data, state)
    }

    #[test]
    fn ego_rows_sort_by_depth_and_loaded_index() {
        let (data, mut state) = fixture();
        let entries = state
            .ego_allocations
            .iter()
            .map(|entry| (entry.ego.0, entry.min_depth, entry.base_weight))
            .collect::<Vec<_>>();
        assert_eq!(
            entries,
            [
                (2, 0, 1),
                (7, 0, 5),
                (6, 2, 2),
                (1, 7, 4),
                (3, 7, 7),
                (8, 12, 2),
                (4, 15, 3)
            ]
        );
        let mut other = GameState::default();
        init_ego_allocations(&data, &mut other);
        cleanup_ego_allocations(&mut state);
        assert!(state.ego_allocations.is_empty());
        assert_eq!(other.ego_allocations.len(), entries.len());
        init_ego_allocations(&data, &mut state);
        init_ego_allocations(&data, &mut state);
        assert_eq!(state.ego_allocations.len(), entries.len());
    }

    #[test]
    fn ineligible_kinds_still_cost_depth_draws_but_no_weighted_draw() {
        let (data, state) = fixture();
        let mut rng = Rng::default();
        rng.rand_value = 41;
        let mut expected = rng.clone();
        for bound in [2, 2, 2, 4, 5] {
            expected.one_in_(bound);
        }
        assert_eq!(
            ego_find_random(&data, &mut rng, &state, ObjectKindId(3), 0),
            None
        );
        assert_eq!(rng.rand_value, expected.rand_value);
        assert_eq!(
            ego_find_random(&data, &mut rng, &state, ObjectKindId(1), 31),
            None
        );
        assert_eq!(rng.rand_value, expected.rand_value);
    }

    #[test]
    fn weighted_draws_keep_base_weights_and_follow_possible_kind_links() {
        let (data, state) = fixture();
        let mut rng = Rng::default();
        rand_fix(&mut rng, 0);
        assert_eq!(
            ego_find_random(&data, &mut rng, &state, ObjectKindId(1), 15),
            Some(EgoItemId(3))
        );
        rand_fix(&mut rng, 100);
        assert_eq!(
            ego_find_random(&data, &mut rng, &state, ObjectKindId(1), 15),
            Some(EgoItemId(4))
        );
        assert_eq!(
            ego_find_random(&data, &mut rng, &state, ObjectKindId(2), 15),
            Some(EgoItemId(4))
        );
        assert_eq!(state.ego_allocations[4].base_weight, 7);
        assert_eq!(state.ego_allocations[6].base_weight, 3);
    }

    #[test]
    fn seeded_egos_match_c_fixture_cases() {
        let (data, state) = fixture();
        for (case, kind, level) in [
            ("shallow-a", 1, 0),
            ("shallow-b", 2, 0),
            ("missing-kind", 3, 0),
            ("early-a", 1, 3),
            ("empty-at-depth", 3, 8),
            ("late-a", 1, 15),
            ("exact-b", 2, 12),
            ("above-second", 1, 6),
            ("beyond-max", 1, 31),
        ] {
            for seed in 0..24 {
                let mut rng = Rng::default();
                rng.rand_value = seed;
                let selected = ego_find_random(&data, &mut rng, &state, ObjectKindId(kind), level);
                let ego = selected.map_or(-1, |id| id.0 as i32);
                println!("ego-allocation {case} {seed} {ego} {}", rng.rand_value);
            }
        }
    }
}
