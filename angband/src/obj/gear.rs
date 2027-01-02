#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::quark::{quark_str, Quarks};
use crate::cave::square::square_holds_object;
use crate::game::cmd::core::cmd_disable_repeat;
use crate::game::event::event_signal;
use crate::game::message::{msg, msgt, sound};
use crate::list::elements::ELEM_ACID;
use crate::list::equip_slots::{
    EQUIP_AMULET, EQUIP_BODY_ARMOR, EQUIP_BOOTS, EQUIP_BOW, EQUIP_CLOAK, EQUIP_GLOVES, EQUIP_HAT,
    EQUIP_LIGHT, EQUIP_RING, EQUIP_SHIELD, EQUIP_WEAPON,
};
use crate::list::message::{MSG_CURSED, MSG_QUIVER, MSG_WIELD};
use crate::list::object_flags::OF_STICKY;
use crate::list::options::OPT_ROGUE_LIKE_COMMANDS;
use crate::list::player_flags::{PF_KNOW_MUSHROOM, PF_KNOW_ZAPPER};
use crate::list::tvals::{TV_AMULET, TV_BOOTS, TV_BOW, TV_CLOAK, TV_GLOVES, TV_SHIELD};
use crate::obj::desc::{
    object_desc, ODESC_ALTNUM, ODESC_BASE, ODESC_FULL, ODESC_PREFIX, ODESC_SINGULAR,
};
use crate::obj::ignore::apply_autoinscription;
use crate::obj::knowledge::{object_flavor_aware, object_flavor_is_aware, object_learn_on_wield};
use crate::obj::pile::{
    drop_near, floor_object_for_use, object_absorb, object_absorb_partial, object_mergeable,
    object_similar, object_split, object_stackable, pile_contains, pile_excise, pile_insert_end,
    pile_last_item, OSTACK_QUIVER, OSTACK_STORE,
};
use crate::obj::tval::{
    tval_can_have_charges, tval_is_ammo, tval_is_body_armor, tval_is_head_armor, tval_is_light,
    tval_is_melee_weapon, tval_is_money, tval_is_mushroom, tval_is_ring, tval_is_rod,
    tval_is_zapper,
};
use crate::obj::types::{DetachedObject, Object, ObjectLocation, EL_INFO_IGNORE, OF_SIZE};
use crate::obj::util::{lookup_kind, obj_is_throwing, object_weight_one};
use crate::player::calcs::{calc_inventory, equipped_item_slot, track_object, tracked_object_is};
use crate::player::types::{EquipSlot, Player, PlayerBody, PlayerUpkeep};
use crate::types::event::{EVENT_EQUIPMENT, EVENT_INPUT_FLUSH, EVENT_INVENTORY};
use crate::types::misc::{Loc, ObjectContainer, ObjectId, ObjectRef, PF_SIZE};
use crate::types::slots::{self, LinkCursor};
use crate::types::state::{
    CommandQueue, EventBus, GameData, GameState, Messages, Rng, Ui, VariadicArg,
};
use std::ffi::{c_char, CStr, CString};

/// Inventory and home stacking (`src/obj-pile.h:object_stack_t:32`).
const OSTACK_PACK: u32 = 0x02;
// Upkeep bits from `src/player-calcs.h:28-70`.
const PN_COMBINE: u32 = 0x0000_0001;
const PN_IGNORE: u32 = 0x0000_0002;
const PU_BONUS: u32 = 0x0000_0001;
const PU_UPDATE_VIEW: u32 = 0x0000_0020;
const PU_INVEN: u32 = 0x0000_0200;
const PR_STATS: u32 = 0x0000_0010;
const PR_ARMOR: u32 = 0x0000_0020;
const PR_HP: u32 = 0x0000_0040;
const PR_MANA: u32 = 0x0000_0080;
const PR_SPEED: u32 = 0x0000_0400;
const PR_INVEN: u32 = 0x0004_0000;
const PR_EQUIP: u32 = 0x0008_0000;

fn body_slots<'a>(slots: &'a [EquipSlot], body: &PlayerBody) -> Option<&'a [EquipSlot]> {
    slots.get(body.slots?.0..)?.get(..usize::from(body.count))
}

/// Return the body-relative index of a named equipment slot.
/// Port of `src/obj-gear.c:slot_by_name:51-66`.
pub fn slot_by_name(slots: &[EquipSlot], p: &Player, name: &CStr) -> i32 {
    body_slots(slots, &p.body)
        .and_then(|slots| {
            slots
                .iter()
                .position(|slot| slot.name.as_deref() == Some(name))
        })
        .expect("the named equipment slot exists") as i32
}

/// Pick a slot of the given type, preferring the requested occupancy.
/// `src/obj-gear.c:slot_by_type:71-93` (static).
fn slot_by_type(slots: &[EquipSlot], body: &PlayerBody, slot_type: i32, full: bool) -> i32 {
    let count = i32::from(body.count);
    let Some(slots) = body_slots(slots, body) else {
        return count;
    };
    let mut fallback = count;
    for (index, slot) in slots.iter().enumerate() {
        if i32::from(slot.r#type) != slot_type {
            continue;
        }
        let index = index as i32;
        if slot.obj.is_some() == full {
            return index;
        }
        fallback = fallback.min(index);
    }
    fallback
}

/// Find an equipment slot for the object, preferring an open matching slot.
/// An unavailable category returns the body count. A non-equipment item returns -1.
/// Port of `src/obj-gear.c:wield_slot:341-367`.
pub fn wield_slot(
    game_data: &GameData,
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    let Some(tval) = obj.map(|item| i32::from(item.tval)) else {
        return -1;
    };
    let slot_type = match tval {
        TV_BOW => EQUIP_BOW,
        TV_AMULET => EQUIP_AMULET,
        TV_CLOAK => EQUIP_CLOAK,
        TV_SHIELD => EQUIP_SHIELD,
        TV_GLOVES => EQUIP_GLOVES,
        TV_BOOTS => EQUIP_BOOTS,
        _ if tval_is_melee_weapon(obj) => EQUIP_WEAPON,
        _ if tval_is_ring(obj) => EQUIP_RING,
        _ if tval_is_light(obj) => EQUIP_LIGHT,
        _ if tval_is_body_armor(obj) => EQUIP_BODY_ARMOR,
        _ if tval_is_head_armor(obj) => EQUIP_HAT,
        _ => return -1,
    };
    slot_by_type(&game_data.bodies.slots, &player.body, slot_type, false)
}

/// Test a body-relative slot type, using the loaded default body if needed.
/// Port of `src/obj-gear.c:slot_type_is:103-109`.
pub fn slot_type_is(
    game_data: &GameData,
    slots: &[EquipSlot],
    p: Option<&Player>,
    slot: i32,
    r#type: i32,
) -> bool {
    let Ok(index) = usize::try_from(slot) else {
        return false;
    };
    let slots = if let Some(p) = p {
        body_slots(slots, &p.body)
    } else {
        let table = &game_data.bodies;
        table
            .head
            .and_then(|id| table.bodies.get(id.0))
            .and_then(|body| body_slots(&table.slots, body))
    };
    slots
        .and_then(|slots| slots.get(index))
        .is_some_and(|slot| i32::from(slot.r#type) == r#type)
}

/// Get the object in a body-relative slot, if any.
/// Port of `src/obj-gear.c:slot_object:114-125`.
pub fn slot_object(slots: &[EquipSlot], p: &Player, slot: i32) -> Option<ObjectId> {
    let index = usize::try_from(slot).ok()?;
    body_slots(slots, &p.body)?.get(index)?.obj
}

/// Get the object in the named equipment slot, if any.
/// Port of `src/obj-gear.c:equipped_item_by_slot_name:127-135`.
pub fn equipped_item_by_slot_name(
    slots: &[EquipSlot],
    p: &Player,
    name: &CStr,
) -> Option<ObjectId> {
    p.body.slots?;
    slot_object(slots, p, slot_by_name(slots, p, name))
}

/// Find the equipped object's slot, or return the body's slot count.
/// Port of `src/obj-gear.c:object_slot:137-148`.
pub fn object_slot(slots: &[EquipSlot], body: &PlayerBody, obj: ObjectId) -> i32 {
    body_slots(slots, body)
        .and_then(|slots| slots.iter().position(|slot| slot.obj == Some(obj)))
        .map_or(i32::from(body.count), |index| index as i32)
}

/// Test whether the object occupies an equipment slot.
/// Port of `src/obj-gear.c:object_is_equipped:150-153`.
pub fn object_is_equipped(slots: &[EquipSlot], body: &PlayerBody, obj: ObjectId) -> bool {
    object_slot(slots, body, obj) < i32::from(body.count)
}

/// Test whether the reference names a member of the real gear list.
/// Port of `src/obj-gear.c:object_is_carried:155-158`.
pub fn object_is_carried(p: &Player, obj: ObjectRef) -> bool {
    obj.container == ObjectContainer::Gear
        && p.gear_object(obj.id).is_some()
        && pile_contains(&p.gear_slots, p.gear, Some(obj.id))
}

/// Test whether the object is in one of the configured quiver slots.
/// Port of `src/obj-gear.c:object_is_in_quiver:163-174`.
pub fn object_is_in_quiver(game_data: &GameData, p: &Player, obj: ObjectId) -> bool {
    p.upkeep
        .quiver
        .iter()
        .take(usize::from(game_data.constants.quiver_size))
        .any(|&item| item == Some(obj))
}

/// Return the last item in the real gear list.
/// Port of `src/obj-gear.c:gear_last_item:507-510`.
pub fn gear_last_item(p: &Player) -> Option<ObjectId> {
    pile_last_item(&p.gear_slots, p.gear)
}

fn reserve_gear_slot(arena: &mut Vec<Option<Object>>) -> Option<ObjectId> {
    let index = arena
        .iter()
        .position(Option::is_none)
        .unwrap_or(arena.len());
    let id = ObjectId(u16::try_from(index).ok()?);
    if index == arena.len() {
        arena.try_reserve(1).ok()?;
    }
    Some(id)
}

/// Append a detached object and its remembered record to their gear lists.
/// Rust ownership signature.
/// Port of `src/obj-gear.c:gear_insert_end:512-516`.
pub fn gear_insert_end(p: &mut Player, obj: &mut Option<DetachedObject>) -> Option<ObjectId> {
    insert_gear_pair(p, obj, None)
}

fn insert_gear_pair(
    p: &mut Player,
    obj: &mut Option<DetachedObject>,
    after: Option<ObjectId>,
) -> Option<ObjectId> {
    let detached = obj.as_ref()?;
    let known = detached.known.as_ref()?;
    if [&detached.real, known]
        .iter()
        .any(|obj| obj.prev.is_some() || obj.next.is_some())
    {
        return None;
    }

    let known_after = if let Some(after) = after {
        let link = p.gear_object(after)?.known?;
        slots::get(&p.known_gear_slots, usize::from(link.0))?;
        Some(link)
    } else {
        None
    };
    // Both arena slots must be available before taking ownership of the pair.
    let real_id = reserve_gear_slot(&mut p.gear_slots)?;
    let known_id = reserve_gear_slot(&mut p.known_gear_slots)?;
    let DetachedObject { mut real, known } = obj.take().expect("a detached gear object");
    let known = known.expect("a detached remembered gear object");
    real.known = Some(known_id);
    for (arena, head, id, object, after) in [
        (&mut p.gear_slots, &mut p.gear, real_id, real, after),
        (
            &mut p.known_gear_slots,
            &mut p.gear_k,
            known_id,
            known,
            known_after,
        ),
    ] {
        if let Some(slot) = arena.get_mut(usize::from(id.0)) {
            *slot = Some(object);
        } else {
            arena.push(Some(object));
        }
        if let Some(after) = after {
            let prev = slots::get_mut(arena, usize::from(after.0)).expect("the preceding item");
            let next = prev.next.replace(id);
            let object = slots::get_mut(arena, usize::from(id.0)).expect("the inserted item");
            object.prev = Some(after);
            object.next = next;
            if let Some(next) = next {
                slots::get_mut(arena, usize::from(next.0))
                    .expect("the following item")
                    .prev = Some(id);
            }
        } else {
            pile_insert_end(arena, head, id);
        }
    }
    Some(real_id)
}

/// Convert an item to its equipment, quiver, or pack shortcut.
/// Port of `src/obj-gear.c:gear_to_label:443-470`.
pub fn gear_to_label(game_data: &GameData, p: &Player, obj: ObjectId) -> i8 {
    // The letter shortcuts omit the lowercase cardinal movement keys.
    let letters = b"abcdefgimnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let slot = equipped_item_slot(&game_data.bodies.slots, &p.body, Some(obj));
    if slot < i32::from(p.body.count) {
        return letters.get(slot as usize).copied().unwrap_or_default() as i8;
    }

    if let Some(index) = p
        .upkeep
        .quiver
        .iter()
        .take(usize::from(game_data.constants.quiver_size))
        .position(|&item| item == Some(obj))
    {
        return b'0'.wrapping_add(index as u8) as i8;
    }

    p.upkeep
        .inven
        .iter()
        .take(usize::from(game_data.constants.pack_size))
        .position(|&item| item == Some(obj))
        .and_then(|index| letters.get(index))
        .copied()
        .unwrap_or_default() as i8
}

/// Get the total number of objects in the pack or quiver that are like the
/// given object.
///
/// \param p is the player whose inventory is used for the calculation.
/// \param obj is the template for the objects to look for.
/// \param ignore_inscrip if true, ignore the inscriptions when testing whether
/// an object is similar; otherwise, test the inscriptions as well.
/// \param first if not NULL, set to the first stack like obj (by ordering in
/// the quiver or pack with quiver taking precedence over pack; if the pack
/// and quiver haven't been computed, it will be the first non-equipped stack
/// in the gear).
/// Rust ownership signature.
/// Port of `src/obj-gear.c:object_pack_total:189-249`.
pub fn object_pack_total(
    game_data: &GameData,
    p: &Player,
    obj: &Object,
    known: Option<&Object>,
    ignore_inscrip: bool,
    first: Option<&mut Option<ObjectId>>,
) -> u16 {
    let mut total = 0u16;
    let mut first_label = 0u8;
    let mut first = first;
    if let Some(first) = first.as_deref_mut() {
        *first = None;
    }
    let compare = if ignore_inscrip {
        object_similar
    } else {
        object_stackable
    };
    let mut gear = LinkCursor::new(p.gear);
    while let Some(entry) = gear.advance(|id| p.gear_object(id), |obj| obj.next) {
        let (id, cursor) = entry.expect("gear link must name an occupied slot");
        let like = if std::ptr::eq(cursor, obj) {
            // Similarity excludes the template itself, but carried copies count.
            !object_is_equipped(&game_data.bodies.slots, &p.body, id)
        } else {
            let cursor_known = cursor
                .known
                .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)));
            compare(game_data, p, obj, known, cursor, cursor_known, OSTACK_PACK)
        };
        if !like {
            continue;
        }

        total = total.wrapping_add(u16::from(cursor.number));
        if let Some(first) = first.as_deref_mut() {
            let label = gear_to_label(game_data, p, id) as u8;
            // Only digits and lowercase letters can supersede an earlier label.
            let precedes = match label {
                b'a'..=b'z' => {
                    first_label == 0 || (first_label.is_ascii_lowercase() && label < first_label)
                }
                b'0'..=b'9' => {
                    first_label == 0
                        || first_label.is_ascii_lowercase()
                        || (first_label.is_ascii_digit() && label < first_label)
                }
                _ => false,
            };
            if first.is_none() || precedes {
                *first = Some(id);
                first_label = label;
            }
        }
    }
    total
}

/// Count carried pack stacks plus the combined capacity used by quivered items.
/// Port of `src/obj-gear.c:pack_slots_used:257-296`.
pub fn pack_slots_used(
    game_data: &crate::types::state::GameData,
    p: Option<&crate::player::types::Player>,
) -> i32 {
    let Some(p) = p else {
        return 0;
    };
    let mut pack_slots = 0;
    let mut quiver_units = 0;
    let mut gear = LinkCursor::new(p.gear);
    while let Some(entry) = gear.advance(|id| p.gear_object(id), |obj| obj.next) {
        let (id, obj) = entry.expect("gear link must name an occupied slot");
        if object_is_equipped(&game_data.bodies.slots, &p.body, id) {
            continue;
        }
        let ammo = tval_is_ammo(Some(obj));
        if (ammo || obj_is_throwing(Some(obj))) && object_is_in_quiver(game_data, p, id) {
            let multiplier = if ammo {
                1
            } else {
                i32::from(game_data.constants.thrown_quiver_mult)
            };
            quiver_units += i32::from(obj.number) * multiplier;
        } else {
            pack_slots += 1;
        }
    }
    if quiver_units != 0 {
        let capacity = i32::from(game_data.constants.quiver_slot_size);
        pack_slots += quiver_units / capacity + i32::from(quiver_units % capacity != 0);
    }
    pack_slots
}

/// Check whether the player uses exactly the configured pack capacity.
/// Port of `src/obj-gear.c:pack_is_full:1328-1331`.
pub fn pack_is_full(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
) -> bool {
    pack_slots_used(game_data, Some(player)) == i32::from(game_data.constants.pack_size)
}

/// Check whether the player exceeds the configured pack capacity.
/// Port of `src/obj-gear.c:pack_is_overfull:1337-1340`.
pub fn pack_is_overfull(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
) -> bool {
    pack_slots_used(game_data, Some(player)) > i32::from(game_data.constants.pack_size)
}

/// Read the first fire or throw shortcut for ammunition or a throwing item.
/// Port of `src/obj-gear.c:preferred_quiver_slot:1396-1427`.
pub fn preferred_quiver_slot(player: &Player, quarks: &Quarks, obj: &Object) -> i32 {
    if !tval_is_ammo(Some(obj)) && !obj_is_throwing(Some(obj)) {
        return -1;
    }
    let Some(note) = quark_str(quarks, obj.note) else {
        return -1;
    };
    let fire = if player.opts.opt[OPT_ROGUE_LIKE_COMMANDS as usize] {
        b't'
    } else {
        b'f'
    };

    // The pinned query subtracts '0' from the next C char, even if it is NUL.
    note.to_bytes_with_nul()
        .windows(3)
        .find(|window| window[0] == b'@' && (window[1] == fire || window[1] == b'v'))
        .map_or(-1, |window| {
            i32::from(window[2] as c_char) - i32::from(b'0')
        })
}

/// Count the items the quiver can absorb while reserving any additional pack slots.
/// `src/obj-gear.c:quiver_absorb_num:649-744` (static).
fn quiver_absorb_num(
    game_data: &GameData,
    quarks: &Quarks,
    p: &Player,
    obj: &Object,
    known: Option<&Object>,
    n_add_pack: &mut i32,
    n_to_quiver: &mut i32,
) {
    *n_to_quiver = 0;
    let ammo = tval_is_ammo(Some(obj));
    if !ammo && !obj_is_throwing(Some(obj)) {
        return;
    }

    let constants = &game_data.constants;
    let slot_size = i32::from(constants.quiver_slot_size);
    let thrown_mult = i32::from(constants.thrown_quiver_mult);
    let desired_slot = preferred_quiver_slot(p, quarks, obj);
    let mut quiver_count = 0;
    let mut space_free = 0;
    let mut n_empty = 0;
    let mut displaces = false;
    for i in 0..usize::from(constants.quiver_size) {
        let quiver_obj = slots::get(&p.upkeep.quiver, i).and_then(|&id| p.gear_object(id));
        let Some(quiver_obj) = quiver_obj else {
            n_empty += 1;
            if ammo || desired_slot == i as i32 {
                space_free += slot_size;
            }
            continue;
        };

        let mult = if tval_is_ammo(Some(quiver_obj)) {
            1
        } else {
            thrown_mult
        };
        let used = i32::from(quiver_obj.number) * mult;
        quiver_count += used;
        let quiver_known = quiver_obj
            .known
            .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)));
        if object_stackable(
            game_data,
            p,
            quiver_obj,
            quiver_known,
            obj,
            known,
            OSTACK_PACK,
        ) {
            debug_assert!(used <= slot_size);
            space_free += slot_size - used;
        } else if desired_slot == i as i32
            && preferred_quiver_slot(p, quarks, quiver_obj) != desired_slot
        {
            debug_assert!(used <= slot_size);
            displaces = true;
            // Ammo already counts the empty slot the displaced stack would occupy.
            space_free += if ammo { slot_size - used } else { slot_size };
        }
    }

    if space_free == 0 || (displaces && n_empty == 0) {
        return;
    }
    let mult = if ammo { 1 } else { thrown_mult };
    let remainder = quiver_count % slot_size;
    let room_in_partial_slot = if remainder == 0 {
        0
    } else {
        slot_size - remainder
    };
    let limit_from_pack = room_in_partial_slot + (*n_add_pack).max(0) * slot_size;
    *n_to_quiver = i32::from(obj.number).min(space_free.min(limit_from_pack) / mult);
    *n_add_pack -= (*n_to_quiver * mult + slot_size - 1 - remainder) / slot_size;
}

/// Calculate how much of an item can be carried in the inventory or quiver.
/// Rust ownership signature.
/// Port of `src/obj-gear.c:inven_carry_num:749-780`.
pub fn inven_carry_num(
    game_data: &GameData,
    quarks: &Quarks,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &Player,
    obj: &Object,
    known: Option<&Object>,
) -> i32 {
    let pack_size = game_data.constants.pack_size;
    let mut n_free_slot = i32::from(pack_size) - pack_slots_used(game_data, Some(p));
    let number = i32::from(obj.number);
    if tval_is_money(Some(obj))
        && lookup_kind(
            &game_data.object_kinds.records,
            messages,
            event_bus,
            i32::from(obj.tval),
            i32::from(obj.sval),
        )
        .is_some()
    {
        return number;
    }

    let mut num_to_quiver = 0;
    quiver_absorb_num(
        game_data,
        quarks,
        p,
        obj,
        known,
        &mut n_free_slot,
        &mut num_to_quiver,
    );
    if num_to_quiver == number || n_free_slot > 0 {
        return number;
    }

    let mut num_left = number - num_to_quiver;
    for i in 0..usize::from(pack_size) {
        let Some(inven_obj) = slots::get(&p.upkeep.inven, i).and_then(|&id| p.gear_object(id))
        else {
            continue;
        };
        let inven_known = inven_obj
            .known
            .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)));
        if object_stackable(
            game_data,
            p,
            inven_obj,
            inven_known,
            obj,
            known,
            OSTACK_PACK,
        ) {
            let base = inven_obj
                .kind
                .and_then(|kind| game_data.object_kinds.records.get(kind.0 as usize))
                .and_then(|kind| kind.base)
                .and_then(|base| game_data.object_bases.get(base.0 as usize))
                .expect("a stackable inventory object must have a kind with a base");
            num_left -= base.max_stack - i32::from(inven_obj.number);
            if num_left <= 0 {
                break;
            }
        }
    }
    number - num_left.max(0)
}

/// Check if we have space for some of an item in the pack.
/// Rust ownership signature.
/// Port of `src/obj-gear.c:inven_carry_okay:785-788`.
pub fn inven_carry_okay(
    game_data: &GameData,
    quarks: &Quarks,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    player: &Player,
    obj: &Object,
    known: Option<&Object>,
) -> bool {
    inven_carry_num(game_data, quarks, messages, event_bus, player, obj, known) > 0
}

fn mark_gear_changed(upkeep: &mut PlayerUpkeep) {
    upkeep.update |= PU_BONUS;
    upkeep.notice |= PN_COMBINE;
    upkeep.redraw |= PR_INVEN | PR_EQUIP;
}

/// Unlink a gear pair, then rebuild the inventory around the remaining gear.
/// `src/obj-gear.c:gear_excise_object:478-505` (static).
fn gear_excise_object(
    game_data: &mut GameData,
    game_state: &GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectId,
) -> DetachedObject {
    let real = p.gear_object(obj).expect("a listed gear object");
    let known_id = real.known.expect("a remembered gear link");
    let weight = i32::from(real.number) * i32::from(object_weight_one(game_data, Some(real)));
    pile_excise(&mut p.known_gear_slots, &mut p.gear_k, known_id);
    pile_excise(&mut p.gear_slots, &mut p.gear, obj);
    p.upkeep.total_weight -= weight;

    let body_count = usize::from(p.body.count);
    let body = p.body.slots.and_then(|id| {
        game_data
            .bodies
            .slots
            .get_mut(id.0..)?
            .get_mut(..body_count)
    });
    if let Some(body) = body {
        for slot in body {
            if slot.obj == Some(obj) {
                slot.obj = None;
                p.upkeep.equip_cnt -= 1;
            }
        }
    }
    // Keep the unlinked IDs reserved through inventory rebuild: it can split
    // other stacks while the old inventory and tracking still refer to these IDs.
    calc_inventory(game_data, game_state, messages, event_bus, p);
    mark_gear_changed(&mut p.upkeep);

    let mut real = p.gear_slots[usize::from(obj.0)]
        .take()
        .expect("the real gear object");
    let known = p.known_gear_slots[usize::from(known_id.0)]
        .take()
        .expect("the remembered gear object");
    real.known = None;
    DetachedObject {
        real,
        known: Some(known),
    }
}

/// Remove an amount of an object from the inventory or quiver, returning
/// a detached object which can be used.
///
/// Optionally describe what remains.
/// Rust ownership signature.
/// Port of `src/obj-gear.c:gear_object_for_use:524-634`.
pub fn gear_object_for_use(
    game_data: &mut GameData,
    game_state: &mut GameState,
    command_queue: &mut CommandQueue,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectId,
    num: i32,
    message: bool,
    none_left: &mut bool,
) -> DetachedObject {
    let label = gear_to_label(game_data, p, obj);
    let (real, known) = p
        .gear_object_and_known_mut(obj)
        .expect("a listed gear pair");
    let known = known.expect("a remembered gear object");
    let known_id = real.known.expect("a remembered gear link");
    let artifact = known.artifact.is_some();
    let count = i32::from(real.number);
    let num = num.min(count);
    let whole = num == count;
    let split = if whole {
        None
    } else {
        let weight = i32::from(object_weight_one(game_data, Some(real)));
        let split = object_split(game_data, real, Some(known), num);
        p.upkeep.total_weight -= num * weight;
        Some(split)
    };

    let mut name = [0; 80];
    let mut first_remainder = None;
    if message {
        let real = p.gear_object(obj).expect("a listed gear object");
        let known = slots::get(&p.known_gear_slots, usize::from(known_id.0));
        let mode = if whole && artifact {
            ODESC_FULL | ODESC_SINGULAR
        } else {
            let mut total = if object_is_equipped(&game_data.bodies.slots, &p.body, obj)
                || tval_can_have_charges(Some(real))
                || tval_is_rod(Some(real))
                || real.timeout > 0
            {
                u16::from(real.number)
            } else {
                object_pack_total(game_data, p, real, known, false, Some(&mut first_remainder))
            };
            if whole {
                total -= num as u16;
            }
            // After a split, the aggregate still includes the first stack.
            first_remainder = first_remainder.filter(|&id| {
                total > u16::from(p.gear_object(id).expect("a matching gear stack").number)
            });
            ODESC_PREFIX | ODESC_FULL | ODESC_ALTNUM | (u32::from(total) << 16)
        };
        let max = name.len();
        object_desc(
            game_data,
            game_state,
            &mut name,
            max,
            Some(real),
            known,
            mode,
            Some(p),
        );
    }

    let usable = if let Some(split) = split {
        split
    } else {
        let usable = gear_excise_object(game_data, game_state, messages, event_bus, p, obj);
        *none_left = true;
        if tracked_object_is(
            &p.upkeep,
            ObjectRef {
                container: ObjectContainer::Gear,
                id: obj,
            },
        ) {
            track_object(&mut p.upkeep, None);
        }
        cmd_disable_repeat(command_queue);
        usable
    };

    mark_gear_changed(&mut p.upkeep);

    if message {
        let (format, label) = if artifact {
            (c"You no longer have the %s (%c).", label)
        } else if let Some(first) = first_remainder {
            (c"You have %s (1st %c).", gear_to_label(game_data, p, first))
        } else {
            (c"You have %s (%c).", label)
        };
        let name = CStr::from_bytes_until_nul(&name).expect("a terminated object description");
        msg(
            messages,
            event_bus,
            Some(format),
            &[
                VariadicArg::Text(name.to_owned()),
                VariadicArg::Signed(i64::from(label)),
            ],
        );
    }
    usable
}

/// Test compatibility and the destination's space for a partial merge.
/// `src/obj-gear.c:inven_can_stack_partial:1183-1236` (static).
fn inven_can_stack_partial(
    game_data: &GameData,
    quarks: &Quarks,
    p: &Player,
    obj1: (&Object, Option<&Object>),
    obj2: (&Object, Option<&Object>),
    mode1: u32,
    mode2: u32,
) -> bool {
    let mode = mode1 | mode2;
    let (dest, dest_known) = obj1;
    let (source, source_known) = obj2;
    if !object_stackable(game_data, p, dest, dest_known, source, source_known, mode) {
        return false;
    }
    if mode & OSTACK_STORE != 0 {
        return true;
    }

    let constants = &game_data.constants;
    if mode1 & OSTACK_QUIVER == 0 {
        let kind = dest.kind.expect("a loaded destination kind");
        let base = game_data.object_kinds.records[kind.0 as usize]
            .base
            .expect("a loaded destination base");
        return i32::from(dest.number) != game_data.object_bases[base.0 as usize].max_stack;
    }
    let mult = if tval_is_ammo(Some(dest)) {
        1
    } else {
        i32::from(constants.thrown_quiver_mult)
    };
    let limit = i32::from(constants.quiver_slot_size) / mult;
    if i32::from(dest.number) == limit {
        return false;
    }
    if mode2 & !OSTACK_QUIVER != 0 {
        let mut free_pack_slots =
            i32::from(constants.pack_size) - pack_slots_used(game_data, Some(p));
        let mut into_quiver = 0;
        quiver_absorb_num(
            game_data,
            quarks,
            p,
            source,
            source_known,
            &mut free_pack_slots,
            &mut into_quiver,
        );
        return into_quiver > 0;
    }
    true
}

fn gear_stack_mode(game_data: &GameData, p: &Player, id: ObjectId) -> u32 {
    if object_is_in_quiver(game_data, p, id) {
        OSTACK_QUIVER
    } else {
        OSTACK_PACK
    }
}

fn gear_stack_location(container: ObjectContainer, id: ObjectId) -> ObjectLocation<'static> {
    ObjectLocation::Listed(ObjectRef { container, id })
}

/// Combine items in the pack, confirming no blank objects or gold
/// Rust ownership signature.
/// Port of `src/obj-gear.c:combine_pack:1242-1323`.
pub fn combine_pack(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    p: &mut Player,
) {
    let mut combined = false;
    let mut next = gear_last_item(p);
    while let Some(source_id) = next {
        let source = p.gear_object(source_id).expect("a listed source stack");
        debug_assert!(source.kind.is_some() && !tval_is_money(Some(source)));
        // A full merge frees this slot, so save its predecessor first.
        next = source.prev;
        let source_known = source
            .known
            .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)));
        let source_mode = gear_stack_mode(game_data, p, source_id);
        let mut earlier = LinkCursor::new(p.gear);
        while let Some(entry) = earlier.advance(|id| p.gear_object(id), |obj| obj.next) {
            let (dest_id, dest) = entry.expect("a listed destination stack");
            if dest_id == source_id {
                break;
            }
            debug_assert!(dest.kind.is_some());
            let dest_known = dest
                .known
                .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)));
            let dest_mode = gear_stack_mode(game_data, p, dest_id);
            if object_mergeable(
                game_data,
                p,
                dest,
                dest_known,
                source,
                source_known,
                dest_mode,
            ) {
                object_absorb(
                    game_data,
                    game_state,
                    p,
                    messages,
                    event_bus,
                    None,
                    gear_stack_location(ObjectContainer::Gear, dest_id),
                    gear_stack_location(ObjectContainer::Gear, source_id),
                );
                combined = true;
                break;
            }
            if inven_can_stack_partial(
                game_data,
                &game_state.quarks,
                p,
                (dest, dest_known),
                (source, source_known),
                dest_mode,
                source_mode,
            ) {
                let dest_known = dest.known.expect("a remembered destination");
                let source_known = source.known.expect("a remembered source");
                object_absorb_partial(
                    game_data,
                    game_state,
                    p,
                    messages,
                    event_bus,
                    gear_stack_location(ObjectContainer::KnownGear, dest_known),
                    gear_stack_location(ObjectContainer::KnownGear, source_known),
                    dest_mode,
                    source_mode,
                );
                object_absorb_partial(
                    game_data,
                    game_state,
                    p,
                    messages,
                    event_bus,
                    gear_stack_location(ObjectContainer::Gear, dest_id),
                    gear_stack_location(ObjectContainer::Gear, source_id),
                    dest_mode,
                    source_mode,
                );
                for id in [dest_id, source_id] {
                    let (real, known) =
                        p.gear_object_and_known_mut(id).expect("a listed gear pair");
                    known.expect("a remembered gear stack").number = real.number;
                }
                break;
            }
        }
    }

    calc_inventory(game_data, game_state, messages, event_bus, p);
    event_signal(event_bus, EVENT_INVENTORY);
    event_signal(event_bus, EVENT_EQUIPMENT);
    if combined {
        msg(
            messages,
            event_bus,
            Some(c"You combine some items in your pack."),
            &[],
        );
        cmd_disable_repeat(command_queue);
    }
}

// Inventory is the first dispatch in src/player-calcs.c:update_stuff:2571-2574.
// Other upkeep bits remain pending for the full dispatcher.
fn rebuild_pending_inventory(
    game_data: &GameData,
    game_state: &GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
) {
    if p.upkeep.update & PU_INVEN != 0 {
        p.upkeep.update &= !PU_INVEN;
        calc_inventory(game_data, game_state, messages, event_bus, p);
    }
}

fn inventory_description(
    game_data: &mut GameData,
    game_state: &GameState,
    p: &Player,
    obj: &Object,
    known: Option<&Object>,
    mode: u32,
) -> CString {
    let mut name = [0; 80];
    let max = name.len();
    object_desc(
        game_data,
        game_state,
        &mut name,
        max,
        Some(obj),
        known,
        mode,
        Some(p),
    );
    CStr::from_bytes_until_nul(&name)
        .expect("a bounded object description")
        .to_owned()
}

fn specific_stack_description(obj: &Object) -> bool {
    tval_can_have_charges(Some(obj)) || tval_is_rod(Some(obj)) || obj.timeout > 0
}

/// Add an item to the players inventory.
///
/// If the new item can combine with an existing item in the inventory,
/// it will do so, using object_mergeable() and object_absorb(), else,
/// the item will be placed into the first available gear array index.
///
/// This function can be used to "over-fill" the player's pack, but only
/// once, and such an action must trigger the "overflow" code immediately.
/// Note that when the pack is being "over-filled", the new item must be
/// placed into the "overflow" slot, and the "overflow" must take place
/// before the pack is reordered, but (optionally) after the pack is
/// combined.  This may be tricky.  See "dungeon.c" for info.
///
/// Note that this code removes any location information from the object once
/// it is placed into the inventory, but takes no responsibility for removing
/// the object from any other pile it was in.
/// Rust ownership signature.
/// Port of `src/obj-gear.c:inven_carry:821-925`.
pub fn inven_carry(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: &mut Option<DetachedObject>,
    absorb: bool,
    message: bool,
) -> Option<ObjectId> {
    let incoming = obj.as_ref()?;
    let weight = i32::from(incoming.real.number)
        * i32::from(object_weight_one(game_data, Some(&incoming.real)));
    let mut merge = None;
    if absorb {
        let mut gear = LinkCursor::new(p.gear);
        while let Some(Ok((id, real))) = gear.advance(|id| p.gear_object(id), |real| real.next) {
            if object_is_equipped(&game_data.bodies.slots, &p.body, id) {
                continue;
            }
            let known = real
                .known
                .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)));
            if object_mergeable(
                game_data,
                p,
                real,
                known,
                &incoming.real,
                incoming.known.as_ref(),
                gear_stack_mode(game_data, p, id),
            ) {
                merge = Some(id);
                break;
            }
        }
    }

    let id = if let Some(id) = merge {
        p.upkeep.total_weight += weight;
        object_absorb(
            game_data,
            game_state,
            p,
            messages,
            event_bus,
            None,
            gear_stack_location(ObjectContainer::Gear, id),
            ObjectLocation::Detached(obj),
        );
        id
    } else {
        assert!(pack_slots_used(game_data, Some(p)) <= i32::from(game_data.constants.pack_size));
        let id = gear_insert_end(p, obj)?;
        apply_autoinscription(
            game_data,
            messages,
            event_bus,
            game_state,
            p,
            gear_stack_location(ObjectContainer::Gear, id),
        );
        let (real, known) = p
            .gear_object_and_known_mut(id)
            .expect("a newly inserted gear pair");
        real.held_m_idx = 0;
        real.grid = Loc::default();
        known.expect("a new remembered gear object").grid = Loc::default();
        p.upkeep.total_weight += weight;
        p.upkeep.notice |= PN_COMBINE;

        let real = p.gear_object(id).expect("a newly inserted gear item");
        if !object_flavor_is_aware(game_data, real) {
            let mushroom = flag_has(&p.state.pflags, PF_SIZE, PF_KNOW_MUSHROOM)
                && tval_is_mushroom(Some(real));
            let zapper =
                flag_has(&p.state.pflags, PF_SIZE, PF_KNOW_ZAPPER) && tval_is_zapper(Some(real));
            if mushroom || zapper {
                object_flavor_aware(
                    game_data,
                    game_state,
                    event_bus,
                    p,
                    gear_stack_location(ObjectContainer::Gear, id),
                );
                if mushroom {
                    msg(
                        messages,
                        event_bus,
                        Some(c"You identify the mushroom."),
                        &[],
                    );
                }
            }
        }
        id
    };

    p.upkeep.update |= PU_BONUS | PU_INVEN;
    p.upkeep.redraw |= PR_INVEN;
    rebuild_pending_inventory(game_data, game_state, messages, event_bus, p);
    if message {
        let real = p.gear_object(id).expect("the carried item");
        let known = real
            .known
            .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)));
        let mut first = None;
        let total = if specific_stack_description(real) {
            first = Some(id);
            u16::from(real.number)
        } else {
            object_pack_total(game_data, p, real, known, false, Some(&mut first))
        };
        let first = first.expect("the first matching carried item");
        let first_number = u16::from(
            p.gear_object(first)
                .expect("the matching carried item")
                .number,
        );
        assert!(total >= first_number);
        let mode = ODESC_PREFIX | ODESC_FULL | ODESC_ALTNUM | (u32::from(total) << 16);
        let name = inventory_description(game_data, game_state, p, real, known, mode);
        let format = if total > first_number {
            c"You have %s (1st %c)."
        } else {
            assert_eq!(first, id);
            c"You have %s (%c)."
        };
        msg(
            messages,
            event_bus,
            Some(format),
            &[
                VariadicArg::Text(name),
                VariadicArg::Signed(i64::from(gear_to_label(game_data, p, first))),
            ],
        );
    }
    if object_is_in_quiver(game_data, p, id) {
        sound(p, event_bus, MSG_QUIVER);
    }
    Some(id)
}
/// Wield or wear a single item from the pack or floor
/// Rust ownership signature.
/// Port of `src/obj-gear.c:inven_wield:931-1021`.
pub fn inven_wield(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    ui: &mut dyn Ui,
    obj: ObjectRef,
    slot: i32,
) {
    let Some(slot_index) = player.body.slots.and_then(|start| {
        let slot = usize::try_from(slot).ok()?;
        (slot < usize::from(player.body.count)).then_some(start.0 + slot)
    }) else {
        return;
    };
    let old = game_data.bodies.slots[slot_index].obj;
    let carried = object_is_carried(player, obj);
    let source = if carried {
        player.gear_object(obj.id)
    } else if obj.container == ObjectContainer::Chunk {
        game_state
            .cave
            .and_then(|c| game_state.chunk(c))
            .and_then(|chunk| {
                square_holds_object(chunk, player.grid, Some(obj.id))
                    .then(|| chunk.object(obj.id))
                    .flatten()
            })
    } else {
        None
    };
    let Some(source) = source else {
        return;
    };
    let split = source.number > 1;
    if (!carried || split)
        && (reserve_gear_slot(&mut player.gear_slots).is_none()
            || reserve_gear_slot(&mut player.known_gear_slots).is_none())
    {
        return;
    }
    player.upkeep.equip_cnt += i32::from(old.is_none());
    player.upkeep.energy_use = i32::from(game_data.constants.move_energy);
    let mut none_left = false;
    let wielded = if carried {
        if split {
            let single = gear_object_for_use(
                game_data,
                game_state,
                command_queue,
                messages,
                event_bus,
                player,
                obj.id,
                1,
                false,
                &mut none_left,
            );
            player.upkeep.total_weight +=
                i32::from(object_weight_one(game_data, Some(&single.real)));
            insert_gear_pair(player, &mut Some(single), Some(obj.id))
                .expect("the reserved split slots")
        } else {
            obj.id
        }
    } else {
        let single = floor_object_for_use(
            game_data,
            game_state,
            command_queue,
            messages,
            event_bus,
            player,
            obj.id,
            1,
            false,
            &mut none_left,
        );
        inven_carry(
            game_data,
            game_state,
            messages,
            event_bus,
            player,
            &mut Some(single),
            false,
            false,
        )
        .expect("the reserved slots for a floor item")
    };
    game_data.bodies.slots[slot_index].obj = Some(wielded);
    object_learn_on_wield(
        game_data,
        game_state,
        messages,
        event_bus,
        player,
        gear_stack_location(ObjectContainer::Gear, wielded),
    );
    let real = player.gear_object(wielded).expect("the wielded item");
    let known = real
        .known
        .and_then(|id| slots::get(&player.known_gear_slots, usize::from(id.0)));
    let format = if tval_is_melee_weapon(Some(real)) {
        c"You are wielding %s (%c)."
    } else if i32::from(real.tval) == TV_BOW {
        c"You are shooting with %s (%c)."
    } else if tval_is_light(Some(real)) {
        c"Your light source is %s (%c)."
    } else {
        c"You are wearing %s (%c)."
    };
    let name = inventory_description(
        game_data,
        game_state,
        player,
        real,
        known,
        ODESC_PREFIX | ODESC_FULL,
    );
    msgt(
        player,
        messages,
        event_bus,
        MSG_WIELD as u32,
        Some(format),
        &[
            VariadicArg::Text(name),
            VariadicArg::Signed(i64::from(gear_to_label(game_data, player, wielded))),
        ],
    );
    if flag_has(&real.flags, OF_SIZE, OF_STICKY) {
        msgt(
            player,
            messages,
            event_bus,
            MSG_CURSED as u32,
            Some(c"The equipped item is stuck."),
            &[],
        );
    }

    combine_pack(
        game_data,
        game_state,
        messages,
        command_queue,
        event_bus,
        player,
    );
    pack_overflow(
        game_data,
        game_state,
        player,
        rng,
        messages,
        command_queue,
        event_bus,
        ui,
        old,
    );
    player.upkeep.notice |= PN_IGNORE;
    player.upkeep.update |= PU_BONUS | PU_INVEN | PU_UPDATE_VIEW;
    player.upkeep.redraw |= PR_INVEN | PR_EQUIP | PR_ARMOR | PR_STATS | PR_HP | PR_MANA | PR_SPEED;
    rebuild_pending_inventory(game_data, game_state, messages, event_bus, player);
    cmd_disable_repeat(command_queue);
}
/// Take off a non-cursed equipment item
///
/// Note that taking off an item when "full" may cause that item
/// to fall to the ground.
///
/// Note also that this function does not try to combine the taken off item
/// with other inventory items - that must be done by the calling function.
/// Rust ownership signature.
/// Port of `src/obj-gear.c:inven_takeoff:1033-1068`.
pub fn inven_takeoff(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    obj: ObjectId,
) {
    let slot = equipped_item_slot(&game_data.bodies.slots, &player.body, Some(obj));
    if slot == i32::from(player.body.count) {
        return;
    }
    let real = player.gear_object(obj).expect("an equipped item");
    let known = real
        .known
        .and_then(|id| slots::get(&player.known_gear_slots, usize::from(id.0)));
    let name = inventory_description(
        game_data,
        game_state,
        player,
        real,
        known,
        ODESC_PREFIX | ODESC_FULL,
    );
    let index = player.body.slots.expect("the equipped body slots").0 + slot as usize;
    let entry = &mut game_data.bodies.slots[index];
    let act = match i32::from(entry.r#type) {
        EQUIP_WEAPON => c"You were wielding",
        EQUIP_BOW | EQUIP_LIGHT => c"You were holding",
        _ => c"You were wearing",
    };
    entry.obj = None;
    player.upkeep.equip_cnt -= 1;
    player.upkeep.update |= PU_BONUS | PU_INVEN | PU_UPDATE_VIEW;
    player.upkeep.notice |= PN_IGNORE;
    rebuild_pending_inventory(game_data, game_state, messages, event_bus, player);
    msgt(
        player,
        messages,
        event_bus,
        MSG_WIELD as u32,
        Some(c"%s %s (%c)."),
        &[
            VariadicArg::Text(act.to_owned()),
            VariadicArg::Text(name),
            VariadicArg::Signed(i64::from(gear_to_label(game_data, player, obj))),
        ],
    );
}
/// Drop (some of) a non-cursed inventory/equipment item "near" the current
/// location
///
/// There are two cases here - a single object or entire stack is being dropped,
/// or part of a stack is being split off and dropped
/// Rust ownership signature.
/// Port of `src/obj-gear.c:inven_drop:1078-1177`.
pub fn inven_drop(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    obj: ObjectId,
    amt: i32,
) {
    let Some(c) = game_state.cave else {
        return;
    };
    if amt <= 0
        || !object_is_carried(
            player,
            ObjectRef {
                container: ObjectContainer::Gear,
                id: obj,
            },
        )
    {
        return;
    }
    let label = gear_to_label(game_data, player, obj);
    let quiver = object_is_in_quiver(game_data, player, obj);
    let equipped = object_is_equipped(&game_data.bodies.slots, &player.body, obj);
    if equipped {
        inven_takeoff(game_data, game_state, player, rng, messages, event_bus, obj);
    }
    let mut none_left = false;
    let dropped = gear_object_for_use(
        game_data,
        game_state,
        command_queue,
        messages,
        event_bus,
        player,
        obj,
        amt,
        false,
        &mut none_left,
    );
    let name = inventory_description(
        game_data,
        game_state,
        player,
        &dropped.real,
        dropped.known.as_ref(),
        ODESC_PREFIX | ODESC_FULL,
    );
    msg(
        messages,
        event_bus,
        Some(c"You drop %s (%c)."),
        &[
            VariadicArg::Text(name),
            VariadicArg::Signed(i64::from(label)),
        ],
    );

    if dropped.real.artifact.is_some() {
        let name = inventory_description(
            game_data,
            game_state,
            player,
            &dropped.real,
            dropped.known.as_ref(),
            ODESC_FULL | ODESC_SINGULAR,
        );
        msg(
            messages,
            event_bus,
            Some(c"You no longer have the %s (%c)."),
            &[
                VariadicArg::Text(name),
                VariadicArg::Signed(i64::from(label)),
            ],
        );
    } else {
        let (real, known) = if none_left {
            (&dropped.real, dropped.known.as_ref())
        } else {
            let real = player.gear_object(obj).expect("the surviving stack");
            let known = real
                .known
                .and_then(|id| slots::get(&player.known_gear_slots, usize::from(id.0)));
            (real, known)
        };
        let mut first = None;
        let total = if equipped || specific_stack_description(real) {
            if none_left {
                0
            } else {
                u16::from(real.number)
            }
        } else {
            object_pack_total(game_data, player, real, known, false, Some(&mut first))
        };
        let (desc, desc_known) = if total == 0 {
            (&dropped.real, dropped.known.as_ref())
        } else {
            (real, known)
        };
        let mode = ODESC_PREFIX | ODESC_FULL | ODESC_ALTNUM | (u32::from(total) << 16);
        let name = inventory_description(game_data, game_state, player, desc, desc_known, mode);
        let (format, label) = if let Some(first) = first {
            let first_number =
                u16::from(player.gear_object(first).expect("a remainder stack").number);
            (
                if total > first_number {
                    c"You have %s (1st %c)."
                } else {
                    c"You have %s (%c)."
                },
                gear_to_label(game_data, player, first),
            )
        } else {
            (c"You have %s (%c).", label)
        };
        msg(
            messages,
            event_bus,
            Some(format),
            &[
                VariadicArg::Text(name),
                VariadicArg::Signed(i64::from(label)),
            ],
        );
    }

    let grid = player.grid;
    drop_near(
        game_data,
        game_state,
        player,
        rng,
        messages,
        event_bus,
        c,
        &mut Some(dropped),
        0,
        grid,
        false,
        true,
    );
    if quiver {
        sound(player, event_bus, MSG_QUIVER);
    }
    event_signal(event_bus, EVENT_INVENTORY);
    event_signal(event_bus, EVENT_EQUIPMENT);
}
/// Overflow an item from the pack, if it is overfull.
/// Rust ownership signature.
/// Port of `src/obj-gear.c:pack_overflow:1345-1389`.
pub fn pack_overflow(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    ui: &mut dyn Ui,
    obj: Option<ObjectId>,
) {
    if !pack_is_overfull(game_data, player) {
        return;
    }
    let Some(c) = game_state.cave else {
        return;
    };
    // The full disturbance dispatcher owns active resting/running and the
    // command queue. The idle overflow path flushes input.
    event_signal(event_bus, EVENT_INPUT_FLUSH);
    msg(messages, event_bus, Some(c"Your pack overflows!"), &[]);

    let id = obj
        .filter(|&id| player.gear_object(id).is_some())
        .or_else(|| {
            player
                .upkeep
                .inven
                .iter()
                .take(usize::from(game_data.constants.pack_size) + 1)
                .take_while(|slot| slot.is_some())
                .last()
                .copied()
                .flatten()
        })
        .expect("an inventory item to drop at overflow");
    let real = player.gear_object(id).expect("the overflow item");
    let known = real
        .known
        .and_then(|id| slots::get(&player.known_gear_slots, usize::from(id.0)));
    let name = inventory_description(
        game_data,
        game_state,
        player,
        real,
        known,
        ODESC_PREFIX | ODESC_FULL,
    );
    msg(
        messages,
        event_bus,
        Some(c"You drop %s."),
        &[VariadicArg::Text(name.clone())],
    );

    let amt = i32::from(real.number);
    let mut none_left = false;
    let dropped = gear_object_for_use(
        game_data,
        game_state,
        command_queue,
        messages,
        event_bus,
        player,
        id,
        amt,
        false,
        &mut none_left,
    );
    let grid = player.grid;
    drop_near(
        game_data,
        game_state,
        player,
        rng,
        messages,
        event_bus,
        c,
        &mut Some(dropped),
        0,
        grid,
        false,
        true,
    );
    msg(
        messages,
        event_bus,
        Some(c"You no longer have %s."),
        &[VariadicArg::Text(name)],
    );

    // The pack-combine portion of notice_stuff (player-calcs.c:2548-2552).
    if player.upkeep.notice & PN_COMBINE != 0 {
        player.upkeep.notice &= !PN_COMBINE;
        combine_pack(
            game_data,
            game_state,
            messages,
            command_queue,
            event_bus,
            player,
        );
    }
    rebuild_pending_inventory(game_data, game_state, messages, event_bus, player);
}

/// Try to damage a worn armour enchantment. Damage or resistance absorbs some acid.
/// Port of `src/obj-gear.c:minus_ac:376-438`.
pub fn minus_ac(
    game_data: &mut GameData,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    p: Option<&mut Player>,
) -> bool {
    let Some(player) = p.filter(|player| player.gear.is_some()) else {
        return false;
    };
    let Some(slots) = body_slots(&game_data.bodies.slots, &player.body) else {
        return false;
    };
    // Empty armour slots participate in selection, with a possible draw at each slot.
    let armour_slots = slots.iter().filter(|slot| {
        !matches!(
            i32::from(slot.r#type),
            EQUIP_WEAPON | EQUIP_BOW | EQUIP_RING | EQUIP_AMULET | EQUIP_LIGHT
        )
    });
    let mut remaining = armour_slots.clone().count() as i32;
    let selected = armour_slots.rev().find(|_| {
        let picked = rng.one_in_(remaining);
        remaining -= 1;
        picked
    });
    let Some(id) = selected.and_then(|slot| slot.obj) else {
        return false;
    };
    let Some(item) = player
        .gear_object(id)
        .filter(|item| i32::from(item.ac) + i32::from(item.to_a) > 0)
    else {
        return false;
    };
    let known = item
        .known
        .and_then(|id| slots::get(&player.known_gear_slots, usize::from(id.0)));
    let name = inventory_description(game_data, game_state, player, item, known, ODESC_BASE);
    if i32::from(item.el_info[ELEM_ACID as usize].flags) & EL_INFO_IGNORE != 0 {
        msg(
            messages,
            event_bus,
            Some(c"Your %s is unaffected!"),
            &[VariadicArg::Text(name)],
        );
    } else {
        msg(
            messages,
            event_bus,
            Some(c"Your %s is damaged!"),
            &[VariadicArg::Text(name)],
        );
        let enchantment_known = player.obj_k.as_deref().is_some_and(|known| known.to_a != 0);
        let (item, known) = player
            .gear_object_and_known_mut(id)
            .expect("the equipped item has valid gear links");
        item.to_a -= 1;
        if let Some(known) = known.filter(|_| enchantment_known) {
            known.to_a = item.to_a;
        }
        player.upkeep.update |= PU_BONUS;
        player.upkeep.redraw |= PR_EQUIP;
    }
    true
}

/// Describe the charges on an item in the inventory.
/// Port of `src/obj-gear.c:inven_item_charges:793-801`.
pub fn inven_item_charges(
    game_data: &GameData,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    obj: &Object,
) {
    use crate::game::message::msg;
    use crate::obj::knowledge::object_flavor_is_aware;
    use crate::obj::tval::tval_can_have_charges;
    use crate::types::state::VariadicArg::{Signed, Text};

    /* Require staff/wand */
    if tval_can_have_charges(Some(obj)) && object_flavor_is_aware(game_data, obj) {
        let plural = if obj.pval == 1 { c"" } else { c"s" };
        msg(
            messages,
            event_bus,
            Some(c"You have %d charge%s remaining."),
            &[Signed(i64::from(obj.pval)), Text(plural.to_owned())],
        );
    }
}

struct SlotInfo {
    name_in_desc: bool,
    mention: &'static CStr,
    heavy_describe: &'static CStr,
    describe: &'static CStr,
}

const fn cstr(bytes: &'static [u8]) -> &'static CStr {
    match CStr::from_bytes_with_nul(bytes) {
        Ok(value) => value,
        Err(_) => panic!("static slot string is NUL-terminated"),
    }
}

const SLOT_TABLE: &[SlotInfo] = {
    macro_rules! entry {
        ($slot:ident, $acid_v:expr, $name:expr, $mention:expr, $heavy:expr, $desc:expr) => {
            SlotInfo {
                name_in_desc: $name,
                mention: cstr(concat!($mention, "\0").as_bytes()),
                heavy_describe: cstr(concat!($heavy, "\0").as_bytes()),
                describe: cstr(concat!($desc, "\0").as_bytes()),
            }
        };
    }
    &[
        entry!(NONE, false, false, "", "", ""),
        entry!(
            WEAPON,
            false,
            false,
            "Wielding",
            "just lifting",
            "attacking monsters with"
        ),
        entry!(
            BOW,
            false,
            false,
            "Shooting",
            "just holding",
            "shooting missiles with"
        ),
        entry!(RING, false, true, "On %s", "", "wearing on your %s"),
        entry!(
            AMULET,
            false,
            true,
            "Around %s",
            "",
            "wearing around your %s"
        ),
        entry!(
            LIGHT,
            false,
            false,
            "Light source",
            "",
            "using to light your way"
        ),
        entry!(BODY_ARMOR, true, true, "On %s", "", "wearing on your %s"),
        entry!(CLOAK, true, true, "On %s", "", "wearing on your %s"),
        entry!(SHIELD, true, true, "On %s", "", "wearing on your %s"),
        entry!(HAT, true, true, "On %s", "", "wearing on your %s"),
        entry!(GLOVES, true, true, "On %s", "", "wearing on your %s"),
        entry!(BOOTS, true, true, "On %s", "", "wearing on your %s"),
    ]
};

/// Return a string mentioning how a given item is carried
/// Port of `src/obj-gear.c:equip_mention:301-313`.
pub fn equip_mention<'a>(
    slots: &[EquipSlot],
    format_buffer: &'a mut crate::base::form::FormatBuffer,
    p: Option<&Player>,
    slot: i32,
) -> Option<&'a CStr> {
    use crate::base::form::format as format_buf;
    use crate::types::state::VariadicArg::Text;

    let player = p?;
    let slot_entry = &slots[player.body.slots?.0 + slot as usize];
    let slot_type = slot_entry.r#type as usize;
    let info = &SLOT_TABLE[slot_type];

    /* Heavy (preserves exact C check against EQUIP_WEAPON for both flags) */
    if (slot_type as i32 == EQUIP_WEAPON && player.state.heavy_wield)
        || (slot_type as i32 == EQUIP_WEAPON && player.state.heavy_shoot)
    {
        Some(info.heavy_describe)
    } else if info.name_in_desc {
        let name = slot_entry.name.as_deref().unwrap_or(c"").to_owned();
        Some(format_buf(format_buffer, Some(info.mention), &[Text(name)]))
    } else {
        Some(info.mention)
    }
}

/// Return a string describing how a given item is being worn.
/// Currently, only used for items in the equipment, not inventory.
/// Port of `src/obj-gear.c:equip_describe:320-332`.
pub fn equip_describe<'a>(
    slots: &[EquipSlot],
    format_buffer: &'a mut crate::base::form::FormatBuffer,
    p: Option<&Player>,
    slot: i32,
) -> Option<&'a CStr> {
    use crate::base::form::format as format_buf;
    use crate::types::state::VariadicArg::Text;

    let player = p?;
    let slot_entry = &slots[player.body.slots?.0 + slot as usize];
    let slot_type = slot_entry.r#type as usize;
    let info = &SLOT_TABLE[slot_type];

    /* Heavy (preserves exact C check against EQUIP_WEAPON for both flags) */
    if (slot_type as i32 == EQUIP_WEAPON && player.state.heavy_wield)
        || (slot_type as i32 == EQUIP_WEAPON && player.state.heavy_shoot)
    {
        Some(info.heavy_describe)
    } else if info.name_in_desc {
        let name = slot_entry.name.as_deref().unwrap_or(c"").to_owned();
        Some(format_buf(
            format_buffer,
            Some(info.describe),
            &[Text(name)],
        ))
    } else {
        Some(info.describe)
    }
}
