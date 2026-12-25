#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::util::{contains_only_spaces, my_stricmp};
use crate::data::parser::parse_ulong;
use crate::list::tvals::*;
use crate::obj::types::{Object, ObjectKind};
use crate::types::state::GameData;
use std::ffi::{CStr, CString};

// Name table in src/obj-tval.c:361-366.
const TVAL_NAMES: [&CStr; TV_COUNT] = {
    let mut names = [c""; TV_COUNT];
    let mut index = 0;
    macro_rules! add_name {
        ($id:ident, $name:literal) => {
            names[index] = match CStr::from_bytes_with_nul(concat!($name, "\0").as_bytes()) {
                Ok(name) => name,
                Err(_) => panic!("a tval name contains a NUL"),
            };
            index += 1;
        };
    }
    crate::list_tvals_entries!(add_name);
    assert!(index == TV_COUNT);
    names
};

// src/obj-tval.c:de_armour:371-382.
fn de_armour(name: &CStr) -> CString {
    let bytes = name.to_bytes();
    let mut modified = bytes[..bytes.len().min(39)].to_vec();
    if let Some(position) = modified.windows(6).position(|part| part == b"armour") {
        modified[position + 4] = b'r';
        modified.truncate(position + 5);
    }
    CString::new(modified).expect("owned portion of a C string")
}

/// Returns the numeric equivalent tval of the textual tval `name`.
/// Port of `src/obj-tval.c:tval_find_idx:387-408`.
pub fn tval_find_idx(name: Option<&CStr>) -> i32 {
    let Some(name) = name else {
        return -1;
    };
    if let Some((number, suffix)) = parse_ulong(name.to_bytes_with_nul(), 10) {
        let suffix = CStr::from_bytes_with_nul(suffix).expect("C string suffix");
        if number < TV_MAX as u64 && contains_only_spaces(suffix) {
            return number as i32;
        }
        return -1;
    }
    let modified = de_armour(name);
    TVAL_NAMES
        .iter()
        .position(|candidate| my_stricmp(&modified, candidate) == 0)
        .map_or(-1, |index| index as i32)
}

/// Returns the textual equivalent tval of the numeric tval `name`.
/// Port of `src/obj-tval.c:tval_find_name:413-424`.
pub fn tval_find_name<'a>(tval: i32) -> Option<&'a CStr> {
    Some(TVAL_NAMES.get(tval as usize).copied().unwrap_or(c"unknown"))
}

#[test]
fn tval_names_match_the_pinned_numeric_order() {
    for (index, &name) in TVAL_NAMES.iter().enumerate() {
        assert_eq!(tval_find_name(index as i32), Some(name));
        assert_eq!(tval_find_idx(Some(name)), index as i32);
    }
    assert_eq!(tval_find_name(-1), Some(c"unknown"));
    assert_eq!(tval_find_name(TV_MAX), Some(c"unknown"));
}

#[test]
fn tval_lookup_matches_the_c_number_and_armour_rules() {
    use crate::list::tvals::{TV_CHEST, TV_HARD_ARMOR};

    for (name, value) in [
        (c"  +1\t", TV_CHEST),
        (c"-18446744073709551615", TV_CHEST),
        (c"18446744073709551616", -1),
        (c"1\n", -1),
        (c"36", -1),
        (c"1chest", -1),
        (c"1\xff", -1),
        (c"HARD ARMOR", TV_HARD_ARMOR),
        (c"Hard armour with suffix", TV_HARD_ARMOR),
        (c"hard ARMOUR", -1),
        (c"no such type", -1),
    ] {
        assert_eq!(tval_find_idx(Some(name)), value, "{name:?}");
    }
    assert_eq!(tval_find_idx(None), -1);
}

#[test]
fn item_classifiers_keep_ammunition_devices_and_edibles_distinct() {
    let shot = Object {
        tval: TV_SHOT as u8,
        ..Object::default()
    };
    assert!(tval_is_ammo(Some(&shot)));
    assert!(tval_is_weapon(Some(&shot)));
    assert!(tval_has_variable_power(Some(&shot)));
    assert!(!tval_is_sharp_missile(Some(&shot)));
    assert!(!tval_is_wearable(Some(&shot)));

    let rod = Object {
        tval: TV_ROD as u8,
        ..Object::default()
    };
    assert!(tval_can_have_timeout(Some(&rod)));
    assert!(tval_can_have_failure(Some(&rod)));
    assert!(!tval_can_have_charges(Some(&rod)));

    let potion = Object {
        tval: TV_POTION as u8,
        ..Object::default()
    };
    assert!(tval_can_have_nourishment(Some(&potion)));
    assert!(tval_is_useable(Some(&potion)));
    assert!(!tval_is_edible(Some(&potion)));
    assert!(!tval_is_useable(None));
    assert!(!tval_is_wearable(None));
    assert!(!tval_is_book_k(None));
}

#[test]
fn subtype_listing_preserves_order_and_respects_both_limits() {
    let mut data = GameData::default();
    let kind = |tval, sval| ObjectKind {
        tval,
        sval,
        ..ObjectKind::default()
    };
    data.object_kinds.records = vec![kind(TV_RING, 4), kind(TV_LIGHT, 2), kind(TV_RING, 1)];
    let name = tval_find_name(TV_RING);
    assert_eq!(tval_sval_count(&data, name), 2);
    assert_eq!(tval_sval_count(&data, None), 0);
    let mut list = [-1; 3];
    assert_eq!(tval_sval_list(&data, name, &mut list, -1), 0);
    assert_eq!(list, [-1; 3]);
    assert_eq!(tval_sval_list(&data, name, &mut list, 1), 1);
    assert_eq!(list, [4, -1, -1]);
    assert_eq!(tval_sval_list(&data, name, &mut list[..2], 100), 2);
    assert_eq!(list, [4, 1, -1]);
}

fn object_type(obj: Option<&Object>) -> Option<i32> {
    obj.map(|obj| i32::from(obj.tval))
}

/// Port of `src/obj-tval.c:tval_is_staff:24-27`.
pub fn tval_is_staff(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_STAFF)
}
/// Port of `src/obj-tval.c:tval_is_wand:29-32`.
pub fn tval_is_wand(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_WAND)
}
/// Port of `src/obj-tval.c:tval_is_rod:34-37`.
pub fn tval_is_rod(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_ROD)
}
/// Port of `src/obj-tval.c:tval_is_potion:39-42`.
pub fn tval_is_potion(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_POTION)
}
/// Port of `src/obj-tval.c:tval_is_scroll:44-47`.
pub fn tval_is_scroll(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_SCROLL)
}
/// Port of `src/obj-tval.c:tval_is_food:49-52`.
pub fn tval_is_food(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_FOOD)
}
/// Port of `src/obj-tval.c:tval_is_food_k:54-57`.
pub fn tval_is_food_k(kind: Option<&ObjectKind>) -> bool {
    kind.is_some_and(|kind| kind.tval == TV_FOOD)
}
/// Port of `src/obj-tval.c:tval_is_mushroom:59-62`.
pub fn tval_is_mushroom(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_MUSHROOM)
}
/// Port of `src/obj-tval.c:tval_is_mushroom_k:64-67`.
pub fn tval_is_mushroom_k(kind: Option<&ObjectKind>) -> bool {
    kind.is_some_and(|kind| kind.tval == TV_MUSHROOM)
}
/// Port of `src/obj-tval.c:tval_is_light:69-72`.
pub fn tval_is_light(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_LIGHT)
}
/// Port of `src/obj-tval.c:tval_is_light_k:74-77`.
pub fn tval_is_light_k(kind: Option<&ObjectKind>) -> bool {
    kind.is_some_and(|kind| kind.tval == TV_LIGHT)
}
/// Port of `src/obj-tval.c:tval_is_ring:79-82`.
pub fn tval_is_ring(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_RING)
}
/// Port of `src/obj-tval.c:tval_is_chest:84-87`.
pub fn tval_is_chest(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_CHEST)
}
/// Port of `src/obj-tval.c:tval_is_fuel:89-92`.
pub fn tval_is_fuel(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_FLASK)
}
/// Port of `src/obj-tval.c:tval_is_money:94-97`.
pub fn tval_is_money(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_GOLD)
}
/// Port of `src/obj-tval.c:tval_is_money_k:99-102`.
pub fn tval_is_money_k(kind: Option<&ObjectKind>) -> bool {
    kind.is_some_and(|kind| kind.tval == TV_GOLD)
}
/// Port of `src/obj-tval.c:tval_is_digger:104-107`.
pub fn tval_is_digger(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_DIGGING)
}
/// Port of `src/obj-tval.c:tval_can_have_nourishment:109-113`.
pub fn tval_can_have_nourishment(obj: Option<&Object>) -> bool {
    tval_is_edible(obj) || tval_is_potion(obj)
}
/// Port of `src/obj-tval.c:tval_can_have_charges:115-118`.
pub fn tval_can_have_charges(obj: Option<&Object>) -> bool {
    tval_is_zapper(obj)
}
/// Port of `src/obj-tval.c:tval_can_have_timeout:120-123`.
pub fn tval_can_have_timeout(obj: Option<&Object>) -> bool {
    tval_is_rod(obj)
}
/// Port of `src/obj-tval.c:tval_is_body_armor:125-135`.
pub fn tval_is_body_armor(obj: Option<&Object>) -> bool {
    matches!(
        object_type(obj),
        Some(TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR)
    )
}
/// Port of `src/obj-tval.c:tval_is_head_armor:137-140`.
pub fn tval_is_head_armor(obj: Option<&Object>) -> bool {
    matches!(object_type(obj), Some(TV_HELM | TV_CROWN))
}
/// Port of `src/obj-tval.c:tval_is_ammo:142-152`.
pub fn tval_is_ammo(obj: Option<&Object>) -> bool {
    matches!(object_type(obj), Some(TV_SHOT | TV_ARROW | TV_BOLT))
}
/// Port of `src/obj-tval.c:tval_is_sharp_missile:154-163`.
pub fn tval_is_sharp_missile(obj: Option<&Object>) -> bool {
    matches!(object_type(obj), Some(TV_ARROW | TV_BOLT))
}
/// Port of `src/obj-tval.c:tval_is_bolt:165-168`.
pub fn tval_is_bolt(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_BOLT)
}
/// Port of `src/obj-tval.c:tval_is_launcher:170-173`.
pub fn tval_is_launcher(obj: Option<&Object>) -> bool {
    object_type(obj) == Some(TV_BOW)
}
/// Port of `src/obj-tval.c:tval_is_useable:175-189`.
pub fn tval_is_useable(obj: Option<&Object>) -> bool {
    tval_can_have_failure(obj) || tval_can_have_nourishment(obj) || tval_is_scroll(obj)
}
/// Port of `src/obj-tval.c:tval_can_have_failure:191-201`.
pub fn tval_can_have_failure(obj: Option<&Object>) -> bool {
    tval_can_have_charges(obj) || tval_can_have_timeout(obj)
}
/// Port of `src/obj-tval.c:tval_is_jewelry:203-206`.
pub fn tval_is_jewelry(obj: Option<&Object>) -> bool {
    matches!(object_type(obj), Some(TV_RING | TV_AMULET))
}
/// Port of `src/obj-tval.c:tval_is_weapon:208-223`.
pub fn tval_is_weapon(obj: Option<&Object>) -> bool {
    tval_is_melee_weapon(obj) || tval_is_launcher(obj) || tval_is_ammo(obj)
}
/// Port of `src/obj-tval.c:tval_is_armor:225-241`.
pub fn tval_is_armor(obj: Option<&Object>) -> bool {
    tval_is_body_armor(obj)
        || tval_is_head_armor(obj)
        || matches!(
            object_type(obj),
            Some(TV_SHIELD | TV_CLOAK | TV_BOOTS | TV_GLOVES)
        )
}
/// Port of `src/obj-tval.c:tval_is_melee_weapon:243-254`.
pub fn tval_is_melee_weapon(obj: Option<&Object>) -> bool {
    matches!(
        object_type(obj),
        Some(TV_SWORD | TV_HAFTED | TV_POLEARM | TV_DIGGING)
    )
}
/// Port of `src/obj-tval.c:tval_has_variable_power:256-283`.
pub fn tval_has_variable_power(obj: Option<&Object>) -> bool {
    tval_is_wearable(obj) || tval_is_ammo(obj)
}
/// Port of `src/obj-tval.c:tval_is_wearable:285-309`.
pub fn tval_is_wearable(obj: Option<&Object>) -> bool {
    tval_is_launcher(obj)
        || tval_is_melee_weapon(obj)
        || tval_is_armor(obj)
        || tval_is_light(obj)
        || tval_is_jewelry(obj)
}
/// Port of `src/obj-tval.c:tval_is_edible:311-320`.
pub fn tval_is_edible(obj: Option<&Object>) -> bool {
    matches!(object_type(obj), Some(TV_FOOD | TV_MUSHROOM))
}
/// Port of `src/obj-tval.c:tval_can_have_flavor_k:322-337`.
pub fn tval_can_have_flavor_k(kind: Option<&ObjectKind>) -> bool {
    kind.is_some_and(|kind| {
        matches!(
            kind.tval,
            TV_AMULET | TV_RING | TV_STAFF | TV_WAND | TV_ROD | TV_POTION | TV_MUSHROOM | TV_SCROLL
        )
    })
}
/// Port of `src/obj-tval.c:tval_is_book_k:339-351`.
pub fn tval_is_book_k(kind: Option<&ObjectKind>) -> bool {
    kind.is_some_and(|kind| {
        matches!(
            kind.tval,
            TV_MAGIC_BOOK | TV_PRAYER_BOOK | TV_NATURE_BOOK | TV_SHADOW_BOOK | TV_OTHER_BOOK
        )
    })
}
/// Port of `src/obj-tval.c:tval_is_zapper:353-356`.
pub fn tval_is_zapper(obj: Option<&Object>) -> bool {
    matches!(object_type(obj), Some(TV_WAND | TV_STAFF))
}
/// Subtypes in their loaded kind-table order. Type zero is reserved.
fn subtypes(game_data: &GameData, tval: i32) -> impl Iterator<Item = i32> + '_ {
    game_data
        .object_kinds
        .records
        .iter()
        .filter(move |kind| tval > 0 && kind.tval == tval)
        .map(|kind| kind.sval)
}

/// Count loaded subtypes of the named item type.
/// Port of `src/obj-tval.c:tval_sval_count:429-445`.
pub fn tval_sval_count(game_data: &GameData, name: Option<&CStr>) -> i32 {
    subtypes(game_data, tval_find_idx(name)).count() as i32
}
/// Write loaded subtypes in table order, up to `max_size` and the buffer length.
/// Port of `src/obj-tval.c:tval_sval_list:451-469`.
pub fn tval_sval_list(
    game_data: &GameData,
    name: Option<&CStr>,
    list: &mut [i32],
    max_size: i32,
) -> i32 {
    let limit = usize::try_from(max_size)
        .unwrap_or_default()
        .min(list.len());
    let mut count = 0;
    for (slot, subtype) in list[..limit]
        .iter_mut()
        .zip(subtypes(game_data, tval_find_idx(name)))
    {
        *slot = subtype;
        count += 1;
    }
    count
}
