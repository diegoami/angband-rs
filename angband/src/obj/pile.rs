#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Create a new object and return it
/// Port of `src/obj-pile.c:object_new:284-287`.
pub fn object_new() -> crate::obj::types::Object {
    crate::obj::types::Object::default()
}

/// Free up an object
///
/// This doesn't affect any game state outside of the object itself
/// Port of `src/obj-pile.c:object_free:294-300`.
pub fn object_free(obj: crate::obj::types::Object) {
    drop(obj);
}

use crate::base::bitflag::{flag_has, flag_is_equal, flag_off};
use crate::base::rand::randcalc;
use crate::base::types::{loc_offset, rand_loc};
use crate::cave::map::{map_info, square_light_spot, square_note_spot};
use crate::cave::square::{
    square, square_add_door, square_canputitem, square_delete_object, square_destroy_trap,
    square_excise_object, square_excise_pile, square_force_floor, square_holds_object,
    square_in_bounds_fully, square_isempty, square_isfloor, square_isobjectholding, square_istrap,
    square_istrappable, square_isview, square_object, square_pile_mut, square_set_feat,
    square_set_mon, square_trap,
};
use crate::cave::view::los;
use crate::cave::{cave_monster, delist_object, reserve_object_slot, scatter_ext};
use crate::game::cmd::core::cmd_disable_repeat;
use crate::game::message::{msg, sound};
use crate::list::message::MSG_DROP;
use crate::list::mon_race_flags::{RF_UNAWARE, RF_UNIQUE};
use crate::list::mon_temp_flags::MFLAG_CAMOUFLAGE;
use crate::list::options::OPT_BIRTH_STACKING;
use crate::list::origins::ORIGIN_MIXED;
use crate::mon::lore::{get_lore, lore_learn_flag};
use crate::mon::make::delete_monster_idx;
use crate::mon::predicate::{monster_is_camouflaged, monster_is_in_view};
use crate::mon::types::{Monster, MFLAG_SIZE};
use crate::mon::util::update_mon;
use crate::obj::curse::curses_are_equal;
use crate::obj::desc::{object_desc, ODESC_BASE, ODESC_FULL, ODESC_PREFIX};
use crate::obj::gear::{object_is_carried, slot_object};
use crate::obj::ignore::{ignore_item_ok, ignore_known_item_ok};
use crate::obj::knowledge::{object_fully_known, player_know_object};
use crate::obj::tval::{
    tval_can_have_charges, tval_can_have_timeout, tval_has_variable_power, tval_is_ammo,
    tval_is_chest, tval_is_edible, tval_is_light, tval_is_money, tval_is_potion, tval_is_rod,
    tval_is_scroll,
};
use crate::obj::types::{
    DetachedObject, Object, ObjectLocation, EL_INFO_HATES, EL_INFO_IGNORE, OBJ_NOTICE_IMAGINED,
    OF_SIZE,
};
use crate::obj::util::{distribute_charges, object_test};
use crate::player::calcs::{track_object, tracked_object_is};
use crate::player::types::{ChunkId, Player};
use crate::types::cave::{Chunk, GridData, GridLightLevel};
use crate::types::misc::{Aspect, Loc, MonsterId, ObjectContainer, ObjectId, ObjectRef, RF_SIZE};
use crate::types::slots::{self, LinkCursor};
use crate::types::state::{
    CommandQueue, EventBus, GameData, GameState, Log, Messages, Paths, Rng, Ui, VariadicArg,
};
use crate::types::target::Target;
use std::ffi::CStr;

const PU_UPDATE_VIEW: u32 = 0x0000_0020;
const PU_MONSTERS: u32 = 0x0000_0040;
const PR_MONLIST: u32 = 0x0080_0000;
const PR_ITEMLIST: u32 = 0x0100_0000;

// Floor scan modes (`src/obj-pile.h:45-48`).
pub const OFLOOR_TEST: u32 = 0x01;
pub const OFLOOR_SENSE: u32 = 0x02;
pub const OFLOOR_TOP: u32 = 0x04;
pub const OFLOOR_VISIBLE: u32 = 0x08;

// Item source modes (`src/game-input.h:28-31`).
pub const USE_EQUIP: i32 = 0x0001;
pub const USE_INVEN: i32 = 0x0002;
pub const USE_FLOOR: i32 = 0x0004;
pub const USE_QUIVER: i32 = 0x0008;

/// Insert a detached object at the front of a pile.
/// Port of `src/obj-pile.c:pile_insert:167-181`.
pub fn pile_insert(arena: &mut [Option<Object>], pile: &mut Option<ObjectId>, obj: ObjectId) {
    let entry = slots::get(arena, usize::from(obj.0)).expect("inserted object must exist");
    assert!(entry.prev.is_none() && entry.next.is_none());
    let _ = pile_last_item(arena, *pile);
    if let Some(head) = *pile {
        let [entry, first] = slots::get_pair_mut(arena, usize::from(obj.0), usize::from(head.0))
            .expect("inserted object must be distinct from the pile head");
        entry.next = Some(head);
        first.prev = Some(obj);
    }
    *pile = Some(obj);
}

/// Append an object or a complete pile rooted at that object.
/// Port of `src/obj-pile.c:pile_insert_end:188-204`.
pub fn pile_insert_end(arena: &mut [Option<Object>], pile: &mut Option<ObjectId>, obj: ObjectId) {
    assert_ne!(*pile, Some(obj));
    let _ = pile_last_item(arena, Some(obj));
    if let Some(last) = pile_last_item(arena, *pile) {
        let [tail, appended] = slots::get_pair_mut(arena, usize::from(last.0), usize::from(obj.0))
            .expect("both piles must have distinct occupied slots");
        tail.next = Some(obj);
        appended.prev = Some(last);
    } else {
        *pile = Some(obj);
    }
}

/// Remove an object from a pile and leave its arena slot occupied.
/// Port of `src/obj-pile.c:pile_excise:209-243`.
pub fn pile_excise(arena: &mut [Option<Object>], pile: &mut Option<ObjectId>, obj: ObjectId) {
    let _ = pile_last_item(arena, *pile);
    assert!(pile_contains(arena, *pile, Some(obj)));
    let next = unlink_object(arena, obj);
    if *pile == Some(obj) {
        *pile = next;
    }
}

/// Return the last item in a pile and validate the back links.
/// A cycle would revisit a record with a different predecessor, enforcing
/// the invariant from `src/obj-pile.c:pile_check_integrity:124-160`.
/// Port of `src/obj-pile.c:pile_last_item:248-263`.
pub fn pile_last_item(arena: &[Option<Object>], pile: Option<ObjectId>) -> Option<ObjectId> {
    let mut previous = None;
    let mut cursor = LinkCursor::new(pile);
    while let Some(entry) =
        cursor.advance(|id| slots::get(arena, usize::from(id.0)), |obj| obj.next)
    {
        let (id, obj) = entry.expect("pile link must name an occupied slot");
        assert_eq!(obj.prev, previous, "inconsistent back link at {id:?}");
        previous = Some(id);
    }
    previous
}

/// Check whether the pile starting at `top` contains `obj`.
/// Port of `src/obj-pile.c:pile_contains:268-279`.
pub fn pile_contains(
    arena: &[Option<Object>],
    top: Option<ObjectId>,
    obj: Option<ObjectId>,
) -> bool {
    let Some(obj) = obj else {
        return false;
    };
    let mut top = top;
    for _ in 0..arena.len() {
        let Some(id) = top else {
            return false;
        };
        if id == obj {
            return true;
        }
        top = slots::get(arena, usize::from(id.0)).and_then(|entry| entry.next);
    }
    false
}

/// Unlink an occupied record, returning the successor for callers that own the head.
fn unlink_object(arena: &mut [Option<Object>], id: ObjectId) -> Option<ObjectId> {
    let index = usize::from(id.0);
    let obj = arena[index].as_ref().expect("unlinked object must exist");
    let (prev, next) = (obj.prev, obj.next);
    if let Some(prev) = prev {
        assert_eq!(
            arena[usize::from(prev.0)].as_ref().and_then(|obj| obj.next),
            Some(id)
        );
    }
    if let Some(next) = next {
        assert_eq!(
            arena[usize::from(next.0)].as_ref().and_then(|obj| obj.prev),
            Some(id)
        );
    }
    if let Some(prev) = prev {
        arena[usize::from(prev.0)].as_mut().unwrap().next = next;
    }
    if let Some(next) = next {
        arena[usize::from(next.0)].as_mut().unwrap().prev = prev;
    }
    let obj = arena[index].as_mut().unwrap();
    obj.prev = None;
    obj.next = None;
    next
}

/// Unlink an object and clear its tracking reference. The caller owns any pile head.
/// If a listed real object still has a remembered twin, retain the real slot
/// and mark the twin imagined. Otherwise release the slot and clear the caller's ID.
/// Port of `src/obj-pile.c:object_delete:308-355`.
pub fn object_delete(
    container: ObjectContainer,
    tracked: &mut Option<ObjectRef>,
    c: &mut [Option<Object>],
    p_c: Option<&mut [Option<Object>]>,
    obj_address: &mut Option<ObjectId>,
) {
    let Some(id) = *obj_address else {
        return;
    };
    let index = usize::from(id.0);
    let Some(obj) = slots::get(c, index) else {
        *obj_address = None;
        return;
    };
    let known = p_c
        .filter(|_| obj.oidx != 0 && obj.oidx == id.0)
        .and_then(|arena| slots::get_mut(arena, index));
    if known.is_some() {
        assert_eq!(obj.known, Some(id));
    }

    unlink_object(c, id);
    if *tracked == Some(ObjectRef { container, id }) {
        *tracked = None;
    }

    if let Some(known) = known {
        let obj = c[index].as_mut().unwrap();
        obj.grid = Loc::default();
        obj.held_m_idx = 0;
        obj.mimicking_m_idx = 0;
        known.notice |= OBJ_NOTICE_IMAGINED as u8;
    } else {
        object_free(c[index].take().unwrap());
        *obj_address = None;
    }
}

/// Delete the objects in a pile in order, preserving any remembered twins.
/// Port of `src/obj-pile.c:object_pile_free:366-375`.
pub fn object_pile_free(
    container: ObjectContainer,
    tracked: &mut Option<ObjectRef>,
    c: &mut [Option<Object>],
    p_c: Option<&mut [Option<Object>]>,
    obj: Option<ObjectId>,
) {
    let _ = pile_last_item(c, obj);
    let mut p_c = p_c;
    let mut cursor = LinkCursor::new(obj);
    while let Some(entry) = cursor.advance(|id| slots::get(c, usize::from(id.0)), |obj| obj.next) {
        let (id, _) = entry.expect("pile link must name an occupied slot");
        object_delete(container, tracked, c, p_c.as_deref_mut(), &mut Some(id));
    }
}

/// Copy the record and its owned properties with fresh pile links.
/// Port of `src/obj-pile.c:object_copy:713-735`.
pub fn object_copy(dest: &mut Object, src: &Object) {
    *dest = Object {
        kind: src.kind,
        ego: src.ego,
        artifact: src.artifact,
        prev: None,
        next: None,
        known: src.known,
        oidx: src.oidx,
        grid: src.grid,
        tval: src.tval,
        sval: src.sval,
        pval: src.pval,
        weight: src.weight,
        dd: src.dd,
        ds: src.ds,
        ac: src.ac,
        to_a: src.to_a,
        to_h: src.to_h,
        to_d: src.to_d,
        flags: src.flags,
        modifiers: src.modifiers,
        el_info: src.el_info,
        brands: src.brands.clone(),
        slays: src.slays.clone(),
        curses: src.curses.clone(),
        effect: src.effect,
        effect_msg: src.effect_msg.clone(),
        activation: src.activation,
        time: src.time,
        timeout: src.timeout,
        number: src.number,
        notice: src.notice,
        held_m_idx: src.held_m_idx,
        mimicking_m_idx: src.mimicking_m_idx,
        origin: src.origin,
        origin_depth: src.origin_depth,
        origin_race: src.origin_race,
        note: src.note,
    };
}

/// Copy the requested quantity and its share of charges or timeout.
/// Port of `src/obj-pile.c:object_copy_amt:743-769`.
pub fn object_copy_amt(dest: &mut Object, src: &Object, amt: i32) {
    // The average at level zero reads no random state.
    let charge_time = randcalc(&mut Rng::default(), src.time, 0, Aspect::AVERAGE);
    object_copy(dest, src);
    dest.number = amt as u8;
    if tval_can_have_charges(Some(src)) {
        dest.pval = (i32::from(src.pval) * amt / i32::from(src.number)) as i16;
    }
    if tval_can_have_timeout(Some(src)) {
        dest.timeout = i32::from(src.timeout).min(charge_time * amt) as i16;
    }
}

fn split_record(rng: &mut Rng, src: &mut Object, amt: i32) -> Object {
    let mut dest = object_new();
    if amt == 0 {
        // An empty split still receives the zero-quantity charge or timeout share.
        object_copy_amt(&mut dest, src, amt);
    } else {
        object_copy(&mut dest, src);
        distribute_charges(rng, Some(src), Some(&mut dest), amt, true);
        dest.number = amt as u8;
        src.number -= dest.number;
    }
    dest.oidx = 0;
    dest.known = None;
    dest
}

/// Transfer items to a detached stack with its separately owned known record.
/// Port of `src/obj-pile.c:object_split:779-822`.
pub fn object_split(
    game_data: &GameData,
    src: &mut Object,
    src_known: Option<&mut Object>,
    amt: i32,
) -> DetachedObject {
    let original_count = src.number;
    assert!(amt >= 0 && amt < i32::from(original_count));
    // Charge distribution only uses the deterministic average aspect.
    let mut rng = Rng::default();
    let real = split_record(&mut rng, src, amt);
    let known = src_known.map(|known| {
        known.number = original_count;
        split_record(&mut rng, known, amt)
    });
    DetachedObject { real, known }
}

/// Store stacking (`obj-pile.h:object_stack_t:31`).
pub const OSTACK_STORE: u32 = 0x01;
/// Object-list stacking (`obj-pile.h:object_stack_t:33`).
pub const OSTACK_LIST: u32 = 0x04;
/// Floor stacking (`obj-pile.h:object_stack_t:35`).
pub const OSTACK_FLOOR: u32 = 0x10;
/// Quiver stacking (`obj-pile.h:object_stack_t:36`).
pub const OSTACK_QUIVER: u32 = 0x20;

/// Determine whether the objects could stack based on their properties and knowledge.
/// Port of `src/obj-pile.c:object_similar:394-493`.
pub fn object_similar(
    game_data: &GameData,
    player: &Player,
    obj1: &Object,
    known1: Option<&Object>,
    obj2: &Object,
    known2: Option<&Object>,
    mode: u32,
) -> bool {
    let in_list = mode & OSTACK_LIST != 0;
    if std::ptr::eq(obj1, obj2)
        || obj1.kind != obj2.kind
        || obj1.mimicking_m_idx != 0
        || obj2.mimicking_m_idx != 0
        || obj1.artifact.is_some()
        || obj2.artifact.is_some()
        || (in_list
            && (known1.is_none_or(|known| known.kind != obj1.kind)
                || known2.is_none_or(|known| known.kind != obj2.kind)))
    {
        return false;
    }

    let mut equipment = (0..i32::from(player.body.count))
        .filter_map(|index| slot_object(&game_data.bodies.slots, player, index))
        .filter_map(|id| player.gear_object(id));
    if equipment.any(|equipped| std::ptr::eq(equipped, obj1) || std::ptr::eq(equipped, obj2)) {
        return false;
    }

    let element_mask = (EL_INFO_HATES | EL_INFO_IGNORE) as u8;
    if !flag_is_equal(&obj1.flags, &obj2.flags, OF_SIZE)
        || obj1
            .el_info
            .iter()
            .zip(&obj2.el_info)
            .any(|(first, second)| {
                first.res_level != second.res_level
                    || first.flags & element_mask != second.flags & element_mask
            })
    {
        return false;
    }

    let first = Some(obj1);
    if tval_is_chest(first) {
        return false;
    }
    if tval_is_edible(first) || tval_is_potion(first) || tval_is_scroll(first) || tval_is_rod(first)
    {
        return true;
    }
    if tval_can_have_charges(first) || tval_is_money(first) {
        // MAX_PVAL in src/obj-util.h is the largest signed 16-bit value.
        return i32::from(obj1.pval) + i32::from(obj2.pval) <= i32::from(i16::MAX);
    }
    if !tval_has_variable_power(first) {
        return true;
    }

    let same_timeout = if tval_is_light(first) {
        obj1.timeout == obj2.timeout
    } else {
        obj1.timeout == 0 && obj2.timeout == 0
    };
    same_timeout
        && (obj1.ac, obj1.dd, obj1.ds) == (obj2.ac, obj2.dd, obj2.ds)
        && (obj1.to_h, obj1.to_d, obj1.to_a) == (obj2.to_h, obj2.to_d, obj2.to_a)
        && obj1.modifiers == obj2.modifiers
        && obj1.ego == obj2.ego
        && curses_are_equal(game_data, first, Some(obj2))
        && (!in_list
            || object_fully_known(game_data, obj1, known1)
                == object_fully_known(game_data, obj2, known2))
}

/// Determine whether the objects are similar and have compatible inscriptions.
/// Port of `src/obj-pile.c:object_stackable:499-507`.
pub fn object_stackable(
    game_data: &GameData,
    player: &Player,
    obj1: &Object,
    known1: Option<&Object>,
    obj2: &Object,
    known2: Option<&Object>,
    mode: u32,
) -> bool {
    object_similar(game_data, player, obj1, known1, obj2, known2, mode)
        && (obj1.note == 0 || obj2.note == 0 || obj1.note == obj2.note)
}

/// Determine whether the stacks can be joined within the destination's size limits.
/// Port of `src/obj-pile.c:object_mergeable:512-538`.
pub fn object_mergeable(
    game_data: &GameData,
    player: &Player,
    obj1: &Object,
    known1: Option<&Object>,
    obj2: &Object,
    known2: Option<&Object>,
    mode: u32,
) -> bool {
    let total = i32::from(obj1.number) + i32::from(obj2.number);
    if mode & OSTACK_STORE == 0 {
        let base = obj1
            .kind
            .and_then(|kind| game_data.object_kinds.records.get(kind.0 as usize))
            .and_then(|kind| kind.base)
            .and_then(|base| game_data.object_bases.get(base.0 as usize));
        if base.is_none_or(|base| total > base.max_stack) {
            return false;
        }
        if mode & OSTACK_QUIVER != 0 {
            let constants = &game_data.constants;
            let limit = if tval_is_ammo(Some(obj1)) {
                Some(constants.quiver_slot_size)
            } else {
                constants
                    .quiver_slot_size
                    .checked_div(constants.thrown_quiver_mult)
            };
            if limit.is_none_or(|limit| total > i32::from(limit)) {
                return false;
            }
        }
    }

    object_stackable(game_data, player, obj1, known1, obj2, known2, mode)
}

/// Combine stack origins, retaining the sole unique source on a conflict.
/// Port of `src/obj-pile.c:object_origin_combine:543-567`.
pub fn object_origin_combine(game_data: &GameData, obj1: &mut Object, obj2: &Object) {
    if obj1.origin_race == obj2.origin_race {
        if obj1.origin != obj2.origin || obj1.origin_depth != obj2.origin_depth {
            obj1.origin = ORIGIN_MIXED as u8;
        }
        return;
    }

    let is_unique = |obj: &Object| {
        obj.origin_race
            .and_then(|id| game_data.monsters.records.get(id.0 as usize))
            .is_some_and(|race| flag_has(&race.flags, RF_SIZE, RF_UNIQUE))
    };
    match (is_unique(obj1), is_unique(obj2)) {
        (true, false) => (),
        (false, true) => {
            obj1.origin = obj2.origin;
            obj1.origin_depth = obj2.origin_depth;
            obj1.origin_race = obj2.origin_race;
        }
        _ => obj1.origin = ORIGIN_MIXED as u8,
    }
}

/// Remove an amount of an object from the floor, returning a detached object
/// which can be used - it is assumed that the object is being manipulated by
/// given player and is on that player's grid.
///
/// Optionally describe what remains.
/// Rust ownership signature.
/// Port of `src/obj-pile.c:floor_object_for_use:831-880`.
pub fn floor_object_for_use(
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
    let c = game_state.cave.expect("the current floor chunk");
    let known_c = p.cave.expect("the remembered floor chunk");
    let [actual, remembered] = game_state
        .chunk_pair_mut(c, known_c)
        .expect("distinct live and remembered chunks");
    let real =
        slots::get_mut(&mut actual.objects, usize::from(obj.0)).expect("a listed floor object");
    let known_id = real
        .known
        .expect("the floor object has a remembered record");
    debug_assert_eq!(known_id, obj);
    let known = slots::get_mut(&mut remembered.objects, usize::from(known_id.0))
        .expect("a listed remembered object");
    let count = real.number;
    let num = num.min(i32::from(count));
    let whole = num == i32::from(count);
    let mut usable = if whole {
        let grid = real.grid;
        square_excise_object(remembered, grid, known_id);
        let known = delist_object(game_state, p, known_c, known_id)
            .expect("the remembered object can be delisted");
        square_excise_object(
            game_state.chunk_mut(c).expect("the current floor chunk"),
            grid,
            obj,
        );
        let mut real = delist_object(game_state, p, c, obj)
            .expect("the live object can be delisted after its remembered record");
        real.known = None;
        *none_left = true;

        if tracked_object_is(
            &p.upkeep,
            ObjectRef {
                container: ObjectContainer::Chunk,
                id: obj,
            },
        ) {
            track_object(&mut p.upkeep, None);
        }
        cmd_disable_repeat(command_queue);
        DetachedObject {
            real,
            known: Some(known),
        }
    } else {
        object_split(game_data, real, Some(known), num)
    };

    usable.real.grid = Loc::default();
    usable
        .known
        .as_mut()
        .expect("the detached remembered object")
        .grid = Loc::default();

    if message {
        let mut name = [0; 80];
        let max = name.len();
        let (remaining, known) = if whole {
            usable.real.number = 0;
            (&usable.real, usable.known.as_ref())
        } else {
            let remaining = game_state
                .chunk(c)
                .and_then(|chunk| chunk.object(obj))
                .expect("the remaining floor stack");
            let known = game_state
                .chunk(known_c)
                .and_then(|chunk| chunk.object(known_id));
            (remaining, known)
        };
        object_desc(
            game_data,
            game_state,
            &mut name,
            max,
            Some(remaining),
            known,
            ODESC_PREFIX | ODESC_FULL,
            Some(p),
        );
        if whole {
            usable.real.number = count;
        }
        let name = CStr::from_bytes_until_nul(&name).expect("a terminated object description");
        msg(
            messages,
            event_bus,
            Some(c"You see %s."),
            &[VariadicArg::Text(name.to_owned())],
        );
    }

    usable
}

fn scan_limit(items: &[Option<ObjectId>], max_size: i32) -> usize {
    items.len().min(max_size.max(0) as usize)
}

fn scan_matches(tester: Option<&dyn Fn(&Object) -> bool>, obj: &Object) -> bool {
    object_test(None, Some(obj)) && tester.is_none_or(|test| test(obj))
}

/// Observe the grid for unseen items as `src/obj-util.c:is_unknown:402-419` does.
pub(crate) fn unseen_items_on_grid(
    game_data: &GameData,
    game_state: &mut GameState,
    p: &Player,
    rng: &mut Rng,
    grid: Loc,
) -> bool {
    let mut observation = GridData {
        m_idx: 0,
        f_idx: 0,
        first_kind: None,
        trap: None,
        multiple_objects: false,
        unseen_object: false,
        unseen_money: false,
        lighting: GridLightLevel::LIGHTING_LOS,
        in_view: false,
        is_player: false,
        hallucinate: false,
    };
    map_info(game_data, game_state, p, rng, grid, &mut observation);
    observation.unseen_object
}

/// Get a list of the objects at the player's location.
///
/// Return the number of objects acquired.
/// Rust ownership signature.
/// Port of `src/obj-pile.c:scan_floor:1295-1327`.
pub fn scan_floor(
    game_data: &GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    items: &mut [Option<ObjectId>],
    max_size: i32,
    p: &Player,
    mode: u32,
    tester: Option<&dyn Fn(&Object) -> bool>,
) -> i32 {
    let Some(c) = game_state.cave else {
        return 0;
    };
    let head = game_state
        .chunk(c)
        .and_then(|chunk| square_object(chunk, p.grid));
    let mut pile = LinkCursor::new(head);
    let limit = scan_limit(items, max_size);
    let mut num = 0;
    while num < limit {
        let Some(entry) = pile.advance(
            |id| game_state.chunk(c).and_then(|chunk| chunk.object(id)),
            |obj| obj.next,
        ) else {
            break;
        };
        let (id, obj) = entry.expect("floor pile link must name an occupied slot");
        if (mode & OFLOOR_TEST != 0 && !scan_matches(tester, obj))
            || (mode & OFLOOR_SENSE != 0 && obj.known.is_none())
        {
            continue;
        }

        // The visibility observation can update map memory before the ignore check.
        let grid = obj.grid;
        if mode & OFLOOR_VISIBLE != 0 && !unseen_items_on_grid(game_data, game_state, p, rng, grid)
        {
            let obj = game_state
                .chunk(c)
                .and_then(|chunk| chunk.object(id))
                .expect("the observed floor object");
            let known = p
                .cave
                .and_then(|known| game_state.chunk(known))
                .and_then(|chunk| chunk.object(obj.known?));
            if ignore_item_ok(game_data, game_state, Some(p), Some(obj), known) {
                continue;
            }
        }

        items[num] = Some(id);
        num += 1;
        if mode & OFLOOR_TOP != 0 {
            break;
        }
    }
    num as i32
}

/// Get a list of the known objects at the given location.
///
/// Return the number of objects acquired.
/// Rust ownership signature.
/// Port of `src/obj-pile.c:scan_distant_floor:1334-1359`.
pub fn scan_distant_floor(
    game_data: &GameData,
    game_state: &GameState,
    items: &mut [Option<ObjectId>],
    max_size: i32,
    p: &Player,
    grid: Loc,
) -> i32 {
    let Some(cave) = game_state.cave.and_then(|c| game_state.chunk(c)) else {
        return 0;
    };
    let Some(known) = p.cave.and_then(|c| game_state.chunk(c)) else {
        return 0;
    };
    let mut pile = LinkCursor::new(square_object(known, grid));
    let limit = scan_limit(items, max_size);
    let mut num = 0;
    while num < limit {
        let Some(entry) = pile.advance(|id| known.object(id), |obj| obj.next) else {
            break;
        };
        let (_, obj) = entry.expect("remembered pile link must name an occupied slot");
        if obj.kind == game_data.artifacts.unknown_item_kind
            || ignore_known_item_ok(game_data, cave, game_state, Some(p), Some(obj))
        {
            continue;
        }
        let id = ObjectId(obj.oidx);
        items[num] = cave.object(id).map(|_| id);
        num += 1;
    }
    num as i32
}

/// Get a list of "valid" objects.
///
/// Fills item_list[] with items that are "okay" as defined by the
/// provided tester function, etc.  mode determines what combination of
/// inventory, equipment, quiver and player's floor location should be used
/// when drawing up the list.
///
/// Returns the number of items placed into the list.
///
/// Maximum space that can be used is
/// z_info->pack_size + z_info->quiver_size + player->body.count +
/// z_info->floor_size,
/// though practically speaking much smaller numbers are likely.
/// Rust ownership signature.
/// Port of `src/obj-pile.c:scan_items:1376-1420`.
pub fn scan_items(
    game_data: &GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    item_list: &mut [Option<ObjectRef>],
    item_max: usize,
    p: &Player,
    mode: i32,
    tester: Option<&dyn Fn(&Object) -> bool>,
) -> i32 {
    let item_max = item_max.min(item_list.len());
    let pack_size = if mode & USE_INVEN != 0 {
        usize::from(game_data.constants.pack_size)
    } else {
        0
    };
    let body_count = if mode & USE_EQUIP != 0 {
        i32::from(p.body.count)
    } else {
        0
    };
    let quiver_size = if mode & USE_QUIVER != 0 {
        usize::from(game_data.constants.quiver_size)
    } else {
        0
    };
    let pack = p.upkeep.inven.iter().take(pack_size).flatten().copied();
    let equipment =
        (0..body_count).filter_map(|index| slot_object(&game_data.bodies.slots, p, index));
    let quiver = p.upkeep.quiver.iter().take(quiver_size).flatten().copied();
    let carried = pack.chain(equipment).chain(quiver).filter(|&id| {
        p.gear_object(id)
            .is_some_and(|obj| scan_matches(tester, obj))
    });
    let mut item_num = 0;
    for id in carried.take(item_max) {
        item_list[item_num] = Some(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        });
        item_num += 1;
    }

    // The floor pass observes the map even when there is no space to copy items.
    if mode & USE_FLOOR != 0 {
        let floor_max = game_data.constants.floor_size;
        let mut floor_list = vec![None; usize::from(floor_max)];
        let floor_num = scan_floor(
            game_data,
            game_state,
            rng,
            &mut floor_list,
            i32::from(floor_max),
            p,
            OFLOOR_TEST | OFLOOR_SENSE | OFLOOR_VISIBLE,
            tester,
        );
        for id in floor_list
            .into_iter()
            .take(floor_num as usize)
            .flatten()
            .take(item_max - item_num)
        {
            item_list[item_num] = Some(ObjectRef {
                container: ObjectContainer::Chunk,
                id,
            });
            item_num += 1;
        }
    }
    item_num as i32
}

/// Check if the given item is available for the player to use.
/// Rust ownership signature.
/// Port of `src/obj-pile.c:item_is_available:1426-1432`.
pub fn item_is_available(player: &Player, game_state: &GameState, obj: ObjectRef) -> bool {
    object_is_carried(player, obj)
        || (obj.container == ObjectContainer::Chunk
            && game_state
                .cave
                .and_then(|c| game_state.chunk(c))
                .is_some_and(|cave| {
                    cave.object(obj.id).is_some()
                        && square_holds_object(cave, player.grid, Some(obj.id))
                }))
}

fn stack_record_mut<'a>(
    game_state: &'a mut GameState,
    player: &'a mut Player,
    c: Option<ChunkId>,
    target: &'a mut ObjectLocation<'_>,
) -> Option<(&'a mut Object, Option<&'a mut Object>)> {
    match target {
        ObjectLocation::Listed(ObjectRef { container, id }) => {
            let index = usize::from(id.0);
            match container {
                ObjectContainer::Chunk => {
                    let actual = c.or(game_state.cave)?;
                    let Some(known_id) = game_state.chunk(actual)?.object(*id)?.known else {
                        let chunk = game_state.chunk_mut(actual)?;
                        return Some((slots::get_mut(&mut chunk.objects, index)?, None));
                    };
                    if game_state.cave != Some(actual) {
                        return None;
                    }
                    let [actual, remembered] = game_state.chunk_pair_mut(actual, player.cave?)?;
                    let real = slots::get_mut(&mut actual.objects, index)?;
                    let known = slots::get_mut(&mut remembered.objects, usize::from(known_id.0))?;
                    Some((real, Some(known)))
                }
                ObjectContainer::KnownChunk => {
                    let chunk = game_state.chunk_mut(player.cave?)?;
                    Some((slots::get_mut(&mut chunk.objects, index)?, None))
                }
                ObjectContainer::Gear => player.gear_object_and_known_mut(*id),
                ObjectContainer::KnownGear => {
                    Some((slots::get_mut(&mut player.known_gear_slots, index)?, None))
                }
                ObjectContainer::Stock | ObjectContainer::KnownStock => None,
            }
        }
        ObjectLocation::Stock { store, id } => game_state
            .stores
            .get_mut(store.0)?
            .stock_object_and_known_mut(*id),
        ObjectLocation::Detached(detached) => {
            let detached = detached.as_mut()?;
            Some((&mut detached.real, detached.known.as_mut()))
        }
    }
}

// These are the value fields read by charge distribution and stack blending.
// Copying them allows each arena borrow to end before resolving the next one.
fn stack_merge_fields(obj: &Object) -> Object {
    Object {
        tval: obj.tval,
        number: obj.number,
        pval: obj.pval,
        time: obj.time,
        timeout: obj.timeout,
        note: obj.note,
        origin: obj.origin,
        origin_depth: obj.origin_depth,
        origin_race: obj.origin_race,
        ..Object::default()
    }
}

// src/obj-pile.c:object_absorb_merge:579-609 (static).
fn object_absorb_merge(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: Option<ChunkId>,
    obj1: &mut ObjectLocation<'_>,
    obj2: &mut ObjectLocation<'_>,
    combine_charges_timeouts: bool,
) {
    let source_effect_known = stack_record_mut(game_state, player, c, obj2)
        .expect("an occupied source stack")
        .1
        .map(|known| known.effect.is_some());
    if let Some(source_effect_known) = source_effect_known {
        let (actual, known) =
            stack_record_mut(game_state, player, c, obj1).expect("an occupied destination stack");
        if let Some(known) = known {
            if source_effect_known {
                known.effect = actual.effect;
            }
            let target = match obj1 {
                ObjectLocation::Listed(target) => ObjectLocation::Listed(*target),
                ObjectLocation::Stock { store, id } => ObjectLocation::Stock {
                    store: *store,
                    id: *id,
                },
                ObjectLocation::Detached(detached) => ObjectLocation::Detached(detached),
            };
            player_know_object(game_data, game_state, messages, event_bus, player, target);
        }
    }

    let (source, _) =
        stack_record_mut(game_state, player, c, obj2).expect("an occupied source stack");
    let source = stack_merge_fields(source);
    let (dest, _) =
        stack_record_mut(game_state, player, c, obj1).expect("an occupied destination stack");
    blend_stack_properties(game_data, dest, &source, combine_charges_timeouts);
}

fn blend_stack_properties(
    game_data: &GameData,
    dest: &mut Object,
    source: &Object,
    combine_charges_timeouts: bool,
) {
    if source.note != 0 {
        dest.note = source.note;
    }
    if combine_charges_timeouts {
        if tval_can_have_timeout(Some(dest)) {
            dest.timeout = dest.timeout.wrapping_add(source.timeout);
        }
        if tval_can_have_charges(Some(dest)) || tval_is_money(Some(dest)) {
            let total = i32::from(dest.pval) + i32::from(source.pval);
            dest.pval = total.min(i32::from(i16::MAX)) as i16;
        }
    }
    object_origin_combine(game_data, dest, source);
}

fn stack_limit(game_data: &GameData, dest: &Object) -> i32 {
    let kind = dest.kind.expect("a stack has a loaded base kind");
    let base = game_data.object_kinds.records[kind.0 as usize]
        .base
        .expect("a stack has an object base");
    game_data.object_bases[base.0 as usize].max_stack
}

fn partial_stack_counts(
    game_data: &GameData,
    obj1: &Object,
    obj2: &Object,
    mode1: u32,
    mode2: u32,
) -> (i32, i32) {
    let total = i32::from(obj1.number) + i32::from(obj2.number);
    let pack_limit = || stack_limit(game_data, obj1);
    let quiver_limit = |obj: &Object| {
        let constants = &game_data.constants;
        let multiplier = if tval_is_ammo(Some(obj)) {
            1
        } else {
            i32::from(constants.thrown_quiver_mult)
        };
        i32::from(constants.quiver_slot_size) / multiplier
    };
    if mode1 & OSTACK_QUIVER != 0 {
        let limit = quiver_limit(obj1);
        let remainder = total - limit;
        if mode2 & OSTACK_QUIVER == 0 {
            assert!(remainder < pack_limit());
        }
        (limit, remainder)
    } else if mode2 & OSTACK_QUIVER != 0 {
        let limit = quiver_limit(obj2);
        let remainder = total - limit;
        assert!(remainder < pack_limit());
        (remainder, limit)
    } else {
        let limit = pack_limit();
        (limit, total - limit)
    }
}

/// Merge a smaller stack into a larger stack, leaving two uneven stacks.
/// \param obj1 Is the first of the stacks to combine.  When the stacking
/// limits (from mode1 and mode2) are the same, this stack will be larger
/// when the function returns.
/// \param obj2 Is the second of the stacks to combine.
/// \param mode1 Describes the behavior, most notably the upper limit on size,
/// for the first stack. Can not include OSTACK_STORE, which typically has no
/// limit on the stack size.
/// \param mode2 Describes the behavior, most notable the upper limit on size,
/// for the second stack.  Can not include OSTACK_STORE, which typically has
/// no limit on the stack size.
/// Port of `src/obj-pile.c:object_absorb_partial:624-671`.
pub fn object_absorb_partial(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    obj1: ObjectLocation<'_>,
    obj2: ObjectLocation<'_>,
    mode1: u32,
    mode2: u32,
) {
    assert_eq!((mode1 | mode2) & OSTACK_STORE, 0);
    let mut obj1 = obj1;
    let mut obj2 = obj2;
    let (source, _) =
        stack_record_mut(game_state, player, None, &mut obj2).expect("an occupied source stack");
    let source_address = std::ptr::from_ref(source);
    let mut source = stack_merge_fields(source);
    let (dest, _) = stack_record_mut(game_state, player, None, &mut obj1)
        .expect("an occupied destination stack");
    assert!(
        !std::ptr::eq(source_address, dest),
        "partial stacks must be distinct"
    );
    let (size1, size2) = partial_stack_counts(game_data, dest, &source, mode1, mode2);
    let transfer = i32::from(source.number) - size2;
    // The average recharge time is deterministic at level zero.
    distribute_charges(
        &mut Rng::default(),
        Some(&mut source),
        Some(dest),
        transfer,
        false,
    );
    dest.number = size1 as u8;
    let combine_charges_timeouts = tval_is_money(Some(dest));

    let (actual_source, _) =
        stack_record_mut(game_state, player, None, &mut obj2).expect("an occupied source stack");
    actual_source.pval = source.pval;
    actual_source.timeout = source.timeout;
    actual_source.number = size2 as u8;
    object_absorb_merge(
        game_data,
        game_state,
        player,
        messages,
        event_bus,
        None,
        &mut obj1,
        &mut obj2,
        combine_charges_timeouts,
    );
}

fn retire_stack_slot(
    container: ObjectContainer,
    tracked: &mut Option<ObjectRef>,
    arena: &mut [Option<Object>],
    head: &mut Option<ObjectId>,
    id: ObjectId,
) {
    if *head == Some(id) {
        *head = slots::get(arena, usize::from(id.0))
            .expect("a listed source stack")
            .next;
    }
    object_delete(container, tracked, arena, None, &mut Some(id));
}

fn retire_chunk_stack(
    game_state: &mut GameState,
    player: &mut Player,
    c: ChunkId,
    container: ObjectContainer,
    id: ObjectId,
) {
    let trackable = match container {
        ObjectContainer::Chunk => game_state.cave == Some(c),
        ObjectContainer::KnownChunk => player.cave == Some(c),
        _ => unreachable!("a chunk holds only floor or monster stacks"),
    };
    let chunk = game_state.chunk_mut(c).expect("the source chunk");
    let source = chunk.object(id).expect("a listed source stack");
    let (grid, holder, next) = (source.grid, source.held_m_idx, source.next);
    if grid != Loc::default() && square_holds_object(chunk, grid, Some(id)) {
        square_excise_object(chunk, grid, id);
    } else if let Ok(holder) = usize::try_from(holder) {
        if let Some(monster) = slots::get_mut(&mut chunk.monsters, holder) {
            if monster.held_obj == Some(id) {
                monster.held_obj = next;
            }
        }
    }
    let mut untracked = None;
    let tracked = if trackable {
        &mut player.upkeep.object
    } else {
        &mut untracked
    };
    object_delete(container, tracked, &mut chunk.objects, None, &mut Some(id));
}

fn retire_stack_knowledge(
    game_state: &mut GameState,
    player: &mut Player,
    c: Option<ChunkId>,
    source: &mut ObjectLocation<'_>,
) {
    if let ObjectLocation::Detached(detached) = source {
        detached.as_mut().expect("a detached source stack").known = None;
        return;
    }
    let (source_real, _) =
        stack_record_mut(game_state, player, c, source).expect("an occupied source stack");
    let Some(known) = source_real.known.take() else {
        return;
    };
    match source {
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Chunk,
            ..
        }) => {
            let remembered = player.cave.expect("the remembered chunk");
            retire_chunk_stack(
                game_state,
                player,
                remembered,
                ObjectContainer::KnownChunk,
                known,
            );
        }
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            ..
        }) => {
            retire_stack_slot(
                ObjectContainer::KnownGear,
                &mut player.upkeep.object,
                &mut player.known_gear_slots,
                &mut player.gear_k,
                known,
            );
        }
        _ => unreachable!("a linked remembered stack belongs to a real stack"),
    }
}

fn retire_stack_source(
    game_state: &mut GameState,
    player: &mut Player,
    c: Option<ChunkId>,
    mut source: ObjectLocation<'_>,
) {
    retire_stack_knowledge(game_state, player, c, &mut source);
    match source {
        ObjectLocation::Detached(detached) => {
            detached.take();
        }
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        }) => {
            retire_stack_slot(
                ObjectContainer::Gear,
                &mut player.upkeep.object,
                &mut player.gear_slots,
                &mut player.gear,
                id,
            );
        }
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Chunk,
            id,
        }) => {
            let c = c.or(game_state.cave).expect("the source chunk");
            retire_chunk_stack(game_state, player, c, ObjectContainer::Chunk, id);
        }
        _ => unreachable!("an absorbed source is a real stack"),
    }
}

fn combine_stack_count(game_data: &GameData, dest: &mut Object, source_count: u8) {
    let total = i32::from(dest.number) + i32::from(source_count);
    dest.number = total.min(stack_limit(game_data, dest)) as u8;
}

/// Merge two stacks into one stack.
/// A listed floor stack uses `c` or the active cave. The real gear and
/// home-stock locations include the remembered-first merge. Gear also
/// aligns the surviving remembered count. The source can be detached or
/// a real gear or chunk stack. The caller handles weight and inventory
/// layout changes appropriate to its own operation.
/// Rust ownership signature.
/// Port of `src/obj-pile.c:object_absorb:676-693`.
pub fn object_absorb(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: Option<ChunkId>,
    obj1: ObjectLocation<'_>,
    obj2: ObjectLocation<'_>,
) {
    let mut obj1 = obj1;
    let mut obj2 = obj2;
    let is_real_stack = |location: &ObjectLocation<'_>| {
        matches!(
            location,
            ObjectLocation::Listed(ObjectRef {
                container: ObjectContainer::Chunk | ObjectContainer::Gear,
                ..
            }) | ObjectLocation::Detached(_)
        )
    };
    assert!(
        is_real_stack(&obj2),
        "the source is a detached, gear, or chunk stack"
    );
    assert!(
        is_real_stack(&obj1) || matches!(obj1, ObjectLocation::Stock { .. }),
        "the destination is a real stack"
    );
    let align_known = matches!(
        obj1,
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            ..
        })
    );
    let known_first = align_known || matches!(obj1, ObjectLocation::Stock { .. });
    let (source, known) =
        stack_record_mut(game_state, player, c, &mut obj2).expect("an occupied source stack");
    let source_address = std::ptr::from_ref(source);
    let count = source.number;
    let source_known = known
        .filter(|_| known_first)
        .map(|known| stack_merge_fields(known));
    let (dest, known) =
        stack_record_mut(game_state, player, c, &mut obj1).expect("an occupied destination stack");
    assert!(
        !std::ptr::eq(source_address, dest),
        "full stacks must be distinct"
    );

    if let (Some(source_known), Some(dest_known)) = (source_known, known) {
        combine_stack_count(game_data, dest_known, source_known.number);
        blend_stack_properties(game_data, dest_known, &source_known, true);
        retire_stack_knowledge(game_state, player, c, &mut obj2);
    }

    let (dest, _) =
        stack_record_mut(game_state, player, c, &mut obj1).expect("an occupied destination stack");
    combine_stack_count(game_data, dest, count);
    object_absorb_merge(
        game_data, game_state, player, messages, event_bus, c, &mut obj1, &mut obj2, true,
    );
    retire_stack_source(game_state, player, c, obj2);

    if align_known {
        let (dest, known) = stack_record_mut(game_state, player, c, &mut obj1)
            .expect("an occupied destination stack");
        if let Some(known) = known {
            known.number = dest.number;
        }
    }
}

/// Wipe an object clean.
/// Rust ownership signature.
/// Port of `src/obj-pile.c:object_wipe:698-707`.
pub fn object_wipe(obj: &mut Object) {
    *obj = Object::default();
}

fn floor_pile(
    chunk: &Chunk<Object, Monster>,
    grid: Loc,
) -> impl Iterator<Item = (ObjectId, &Object)> {
    let mut cursor = LinkCursor::new(square_object(chunk, grid));
    std::iter::from_fn(move || {
        cursor
            .advance(|id| chunk.object(id), |obj| obj.next)
            .map(|entry| entry.expect("a listed floor object"))
    })
}

enum FloorDrop<'a> {
    Detached(&'a mut Option<DetachedObject>),
    Listed(ObjectId),
}

impl FloorDrop<'_> {
    fn objects<'a>(
        &'a self,
        live: &'a Chunk<Object, Monster>,
        memory: Option<&'a Chunk<Object, Monster>>,
    ) -> Option<(&'a Object, Option<&'a Object>)> {
        match self {
            Self::Detached(drop) => {
                let drop = drop.as_ref()?;
                Some((&drop.real, drop.known.as_ref()))
            }
            Self::Listed(id) => {
                let real = live.object(*id)?;
                let known = match real.known {
                    Some(id) => Some(memory?.object(id)?),
                    None => None,
                };
                Some((real, known))
            }
        }
    }

    fn location(&mut self) -> ObjectLocation<'_> {
        match self {
            Self::Detached(drop) => ObjectLocation::Detached(drop),
            Self::Listed(id) => ObjectLocation::Listed(ObjectRef {
                container: ObjectContainer::Chunk,
                id: *id,
            }),
        }
    }
}

/// Combine a dropped item with a floor stack or insert it at the head.
/// On failure the caller retains the detached item.
/// Rust ownership signature.
/// Port of `src/obj-pile.c:floor_carry:905-986`.
pub fn floor_carry(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    drop: &mut Option<DetachedObject>,
    note: Option<&mut bool>,
) -> bool {
    floor_carry_from(
        game_data,
        game_state,
        player,
        rng,
        messages,
        event_bus,
        c,
        grid,
        &mut FloorDrop::Detached(drop),
        note,
    )
}

fn floor_carry_from(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    source: &mut FloorDrop<'_>,
    note: Option<&mut bool>,
) -> bool {
    let Some(chunk) = game_state.chunk(c) else {
        return false;
    };
    if square(chunk, grid).is_none() || !square_isobjectholding(game_data, chunk, grid) {
        return false;
    }

    let remembered = player.cave.filter(|_| game_state.cave == Some(c));
    let memory = remembered.and_then(|id| game_state.chunk(id));
    let Some((incoming, known_incoming)) = source.objects(chunk, memory) else {
        return false;
    };
    let can_observe = memory.is_some();
    let in_view = square_isview(chunk, grid);
    let mut merge = None;
    let mut oldest_ignored = None;
    let mut count = 0;
    for (id, obj) in floor_pile(chunk, grid) {
        let known = memory.and_then(|memory| memory.object(obj.known?));
        if object_mergeable(
            game_data,
            player,
            obj,
            known,
            incoming,
            known_incoming,
            OSTACK_FLOOR,
        ) {
            merge = Some(id);
            break;
        }
        count += 1;
        if ignore_item_ok(game_data, game_state, Some(player), Some(obj), known) {
            oldest_ignored = Some(id);
        }
    }

    let inserted = merge.is_none();
    let id = if let Some(id) = merge {
        object_absorb(
            game_data,
            game_state,
            player,
            messages,
            event_bus,
            Some(c),
            ObjectLocation::Listed(ObjectRef {
                container: ObjectContainer::Chunk,
                id,
            }),
            source.location(),
        );
        id
    } else {
        let full = count >= usize::from(game_data.constants.floor_size)
            || (count != 0 && !player.opts.opt[OPT_BIRTH_STACKING as usize]);
        let replacing = if full {
            let Some(id) = oldest_ignored else {
                return false;
            };
            Some(id)
        } else {
            None
        };
        if known_incoming.is_some()
            && memory.is_none_or(|memory| memory.objects.len() < usize::from(chunk.obj_max))
        {
            return false;
        }
        // Make space or fail before modifying the pile or taking the item.
        // An ignored item without a remembered counterpart can free its slot.
        let id = match source {
            FloorDrop::Listed(id) => *id,
            FloorDrop::Detached(_) => {
                let Some(id) = reserve_object_slot(game_state, player, c, replacing) else {
                    return false;
                };
                id
            }
        };
        if let Some(replacing) = replacing {
            square_delete_object(
                game_data, game_state, player, rng, messages, event_bus, c, grid, replacing, false,
                false,
            );
        }

        let index = usize::from(id.0);
        if let FloorDrop::Detached(drop) = source {
            let DetachedObject { mut real, known } = drop.take().expect("a detached floor item");
            real.oidx = id.0;
            real.known = known.as_ref().map(|_| id);
            if let Some(mut known) = known {
                known.oidx = id.0;
                let memory = game_state
                    .chunk_mut(remembered.expect("the remembered chunk"))
                    .unwrap();
                memory.objects[index] = Some(known);
            }
            game_state.chunk_mut(c).expect("the floor chunk").objects[index] = Some(real);
        }

        let real = game_state
            .chunk_mut(c)
            .and_then(|chunk| slots::get_mut(&mut chunk.objects, index))
            .expect("listed floor item");
        real.grid = grid;
        real.held_m_idx = 0;
        if let Some(known_id) = real.known {
            let memory = game_state
                .chunk_mut(remembered.expect("remembered chunk"))
                .expect("live remembered chunk");
            let known = slots::get_mut(&mut memory.objects, usize::from(known_id.0))
                .expect("listed remembered item");
            known.grid = Loc::default();
            known.held_m_idx = 0;
        }
        let chunk = game_state.chunk_mut(c).expect("the floor chunk");
        let (head, arena) = square_pile_mut(chunk, grid).expect("an in-bounds floor pile");
        pile_insert(arena, head, id);
        id
    };

    if can_observe && (inserted || in_view) {
        square_note_spot(
            game_data, game_state, player, rng, messages, event_bus, c, grid,
        );
    }
    if inserted {
        square_light_spot(game_state, player, event_bus, c, grid);
    }
    if let Some(note) = note {
        let obj = game_state.chunk(c).and_then(|chunk| chunk.object(id));
        let known = remembered
            .and_then(|id| game_state.chunk(id))
            .and_then(|memory| memory.object(obj?.known?));
        if ignore_item_ok(game_data, game_state, Some(player), obj, known) {
            *note = false;
        }
    }
    true
}

/// Score nearby squares in row order, breaking ties with the caller's RNG.
/// `src/obj-pile.c:drop_find_grid:1025-1108` (static).
fn drop_find_grid(
    game_data: &GameData,
    game_state: &GameState,
    player: &Player,
    rng: &mut Rng,
    live: &Chunk<Object, Monster>,
    drop: &Object,
    known_drop: Option<&Object>,
    start: Loc,
    prefer_pile: bool,
) -> Loc {
    let memory = player.cave.and_then(|id| game_state.chunk(id));
    let mut best = start;
    let mut best_score = -1;
    for dy in -3..=3 {
        for dx in -3..=3 {
            let distance = dx * dx + dy * dy;
            let grid = loc_offset(start, dx, dy);
            if distance > 10
                || !square_in_bounds_fully(live, grid)
                || !los(game_data, live, start, grid)
                || !square_isfloor(game_data, live, grid)
                || square_istrap(live, grid)
            {
                continue;
            }

            let mut combine = false;
            let mut shown = 0;
            let mut ignored = 0;
            for (_, obj) in floor_pile(live, grid) {
                let known = memory.and_then(|memory| memory.object(obj.known?));
                combine |= object_mergeable(
                    game_data,
                    player,
                    obj,
                    known,
                    drop,
                    known_drop,
                    OSTACK_FLOOR,
                );
                if ignore_item_ok(game_data, game_state, Some(player), Some(obj), known) {
                    ignored += 1;
                } else {
                    shown += 1;
                }
            }
            shown += i32::from(!combine);
            if (!player.opts.opt[OPT_BIRTH_STACKING as usize] && shown > 1)
                || (shown + ignored > i32::from(game_data.constants.floor_size) && ignored == 0)
            {
                continue;
            }
            let score = 1000 - distance - if prefer_pile { 0 } else { shown * 5 };
            if score < best_score || (score == best_score && rng.one_in_(2)) {
                continue;
            }
            best_score = score;
            best = grid;
        }
    }

    if best_score >= 0 {
        return best;
    }
    if drop.artifact.is_none() {
        return start;
    }
    for attempt in 0..2000 {
        best = if attempt < 1000 {
            let bounce = rand_loc(rng, best, 1, 1);
            Loc {
                x: bounce.x.clamp(0, live.width - 1),
                y: bounce.y.clamp(0, live.height - 1),
            }
        } else {
            // GCC evaluates the arguments to loc() from right to left.
            let y = rng.randint0(live.height);
            let x = rng.randint0(live.width);
            Loc { x, y }
        };
        if square_canputitem(game_data, live, best) {
            return best;
        }
    }
    start
}

/// Drop a detached item on the current level or consume it on breakage
/// or when the floor cannot hold it.
/// Rust ownership signature.
/// Port of `src/obj-pile.c:drop_near:1128-1157`.
pub fn drop_near(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    dropped: &mut Option<DetachedObject>,
    chance: i32,
    grid: Loc,
    verbose: bool,
    prefer_pile: bool,
) {
    drop_near_from(
        game_data,
        game_state,
        player,
        rng,
        messages,
        event_bus,
        c,
        &mut FloorDrop::Detached(dropped),
        chance,
        grid,
        verbose,
        prefer_pile,
    );
}

/// Drop a listed object that has been unlinked from its monster's pile.
/// The previous slot remains the object's identity if it reaches the floor.
pub fn drop_listed_near(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    item: ObjectId,
    chance: i32,
    grid: Loc,
    verbose: bool,
    prefer_pile: bool,
) {
    let Some(object) = game_state.chunk(c).and_then(|chunk| chunk.object(item)) else {
        return;
    };
    assert!(
        object.held_m_idx == 0
            && object.grid == Loc::default()
            && object.prev.is_none()
            && object.next.is_none(),
        "a listed drop must be unlinked from its prior pile"
    );
    drop_near_from(
        game_data,
        game_state,
        player,
        rng,
        messages,
        event_bus,
        c,
        &mut FloorDrop::Listed(item),
        chance,
        grid,
        verbose,
        prefer_pile,
    );
}

fn drop_near_from(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    source: &mut FloorDrop<'_>,
    chance: i32,
    grid: Loc,
    verbose: bool,
    prefer_pile: bool,
) {
    let Some(live) = game_state.chunk(c) else {
        return;
    };
    if game_state.cave != Some(c) || !square_in_bounds_fully(live, grid) {
        return;
    }
    let memory = player.cave.and_then(|id| game_state.chunk(id));
    let Some((drop, known)) = source.objects(live, memory) else {
        return;
    };
    let number = drop.number;
    let known_at_loss = known.is_some();
    let mut note =
        verbose && !ignore_item_ok(game_data, game_state, Some(player), Some(drop), known);
    let mut name = [0; 80];
    let size = name.len();
    object_desc(
        game_data,
        game_state,
        &mut name,
        size,
        Some(drop),
        known,
        ODESC_BASE,
        Some(player),
    );

    let broke = drop.artifact.is_none() && rng.randint0(100) < chance;
    if !broke {
        let best = drop_find_grid(
            game_data,
            game_state,
            player,
            rng,
            live,
            drop,
            known,
            grid,
            prefer_pile,
        );
        if floor_carry_from(
            game_data,
            game_state,
            player,
            rng,
            messages,
            event_bus,
            c,
            best,
            source,
            Some(&mut note),
        ) {
            sound(player, event_bus, MSG_DROP);
            if note
                && game_state
                    .chunk(c)
                    .and_then(|chunk| square(chunk, best))
                    .is_some_and(|square| square.mon < 0)
            {
                msg(
                    messages,
                    event_bus,
                    Some(c"You feel something roll beneath your feet."),
                    &[],
                );
            }
            return;
        }
    }

    // The C describes the loss only when a known record exists.
    // `src/obj-pile.c:floor_carry_fail:992-1011` (static).
    retire_stack_source(game_state, player, Some(c), source.location());
    if known_at_loss {
        let verb = match (broke, number == 1) {
            (true, true) => c"breaks",
            (true, false) => c"break",
            (false, true) => c"disappears",
            (false, false) => c"disappear",
        };
        let name = CStr::from_bytes_until_nul(&name).expect("a terminated description");
        msg(
            messages,
            event_bus,
            Some(c"The %s %s."),
            &[
                VariadicArg::Text(name.to_owned()),
                VariadicArg::Text(verb.to_owned()),
            ],
        );
    }
}

/// Runtime inputs required to update or delete a displaced mimic.
pub(crate) struct PushMimicContext<'a> {
    pub paths: &'a Paths,
    pub command_queue: &'a mut CommandQueue,
    pub target: &'a mut Target,
    pub ui: &'a mut dyn Ui,
    pub log: &'a mut dyn Log,
}

/// Push ordinary floor objects off a square before restoring its terrain.
///
/// The compatibility entry point has no command or target state. A pile
/// containing a mimic requires `push_objects` with that state. This entry
/// rejects such a pile before changing it.
/// Port of `src/obj-pile.c:push_object:1166-1270`.
pub fn push_object(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    grid: Loc,
) {
    push_objects(
        game_data, game_state, player, rng, messages, event_bus, grid, None,
    );
}

pub(crate) fn push_objects(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    grid: Loc,
    mut mimics: Option<PushMimicContext<'_>>,
) {
    let Some(c) = game_state.cave else {
        return;
    };
    let chunk = game_state.chunk(c).expect("a current level");
    let old_feat = i32::from(square(chunk, grid).expect("an in-bounds grid").feat);
    let had_trap = square_trap(chunk, grid).is_some();
    let memory = player.cave.and_then(|id| game_state.chunk(id));

    let detached_copy = |source: &Object| {
        let mut copy = Object::default();
        object_copy(&mut copy, source);
        copy.known = None;
        copy.oidx = 0;
        copy.grid = Loc::default();
        copy
    };
    let queue: Vec<_> = floor_pile(chunk, grid)
        .map(|(_, object)| {
            assert!(
                object.mimicking_m_idx == 0 || mimics.is_some(),
                "pushing a mimic requires command and target state"
            );
            DetachedObject {
                real: detached_copy(object),
                known: object.known.map(|id| {
                    detached_copy(
                        memory
                            .and_then(|memory| memory.object(id))
                            .expect("a remembered object"),
                    )
                }),
            }
        })
        .collect();
    square_excise_pile(game_state, player, c, grid);

    square_force_floor(
        game_data, player, rng, messages, event_bus, game_state, c, grid,
    );
    square_add_door(
        game_data, player, rng, messages, event_bus, game_state, c, grid, false,
    );

    for object in queue {
        let mimic = MonsterId(object.real.mimicking_m_idx);
        let mut dropped = Some(object);
        if mimic.0 == 0 {
            drop_near(
                game_data,
                game_state,
                player,
                rng,
                messages,
                event_bus,
                c,
                &mut dropped,
                0,
                grid,
                false,
                false,
            );
        } else {
            push_mimic(
                game_data,
                game_state,
                player,
                rng,
                messages,
                event_bus,
                c,
                grid,
                mimic,
                &mut dropped,
                mimics.as_mut().expect("mimic runtime was checked"),
            );
        }
    }

    square_set_feat(
        game_data, player, rng, messages, event_bus, game_state, c, grid, old_feat,
    );
    if had_trap && !square_istrappable(game_data, game_state.chunk(c).unwrap(), grid) {
        square_destroy_trap(game_state, player, event_bus, c, grid);
    }
}

fn push_mimic(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    mimic: MonsterId,
    dropped: &mut Option<DetachedObject>,
    ctx: &mut PushMimicContext<'_>,
) {
    let index = usize::try_from(mimic.0).expect("a positive monster index");
    let chunk = game_state.chunk_mut(c).expect("the current level");
    let monster = slots::get_mut(&mut chunk.monsters, index).expect("a live mimic");
    assert_eq!(monster.grid, grid);
    monster.mimicked_obj = None;

    for distance in 1..4 {
        let mut destination = [Loc::default()];
        let found = scatter_ext(
            game_data,
            rng,
            game_state.chunk(c).unwrap(),
            &mut destination,
            1,
            grid,
            distance,
            true,
            Some(&|chunk, position| square_isempty(game_data, chunk, position)),
        );
        let [destination] = destination;
        let mut note = true;
        if found > 0
            && floor_carry(
                game_data,
                game_state,
                player,
                rng,
                messages,
                event_bus,
                c,
                destination,
                dropped,
                Some(&mut note),
            )
        {
            move_pushed_mimic(
                game_data,
                game_state,
                player,
                rng,
                messages,
                event_bus,
                c,
                grid,
                destination,
                mimic,
                ctx.command_queue,
            );
            return;
        }
    }

    delete_monster_idx(
        ctx.paths,
        game_data,
        player,
        rng,
        messages,
        ctx.command_queue,
        event_bus,
        ctx.target,
        game_state,
        ctx.ui,
        ctx.log,
        c,
        mimic,
    );
    dropped.take();
}

/// The push path of `src/mon-util.c:monster_swap:570-681` swaps a mimic
/// with an unoccupied square after clearing its disguise link.
fn move_pushed_mimic(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    origin: Loc,
    destination: Loc,
    mimic: MonsterId,
    command_queue: &mut CommandQueue,
) {
    let chunk = game_state.chunk_mut(c).expect("the current level");
    let index = i32::from(mimic.0);
    assert_eq!(square(chunk, origin).unwrap().mon, index as i16);
    assert_eq!(square(chunk, destination).unwrap().mon, 0);
    square_set_mon(chunk, origin, 0);
    square_set_mon(chunk, destination, index);
    let monster = cave_monster(chunk, index).expect("the live mimic");
    let race_id = monster.race.expect("the live mimic's race");
    let race = &game_data.monsters.records[race_id.0 as usize];
    let has_light = race.light != 0;
    let reveal = monster_is_camouflaged(Some(monster))
        && (monster_is_in_view(Some(monster)) || los(game_data, chunk, player.grid, destination));
    if reveal {
        // With the disguise link cleared, become_aware has no object to delete.
        let monster = slots::get_mut(&mut chunk.monsters, index as usize).unwrap();
        flag_off(&mut monster.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
        lore_learn_flag(
            &game_data.constants,
            get_lore(&mut game_state.lore, race_id),
            Some(player),
            Some(race),
            RF_UNAWARE,
        );
        if has_light {
            player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
        }
        player.upkeep.redraw |= PR_MONLIST | PR_ITEMLIST;
        square_note_spot(
            game_data, game_state, player, rng, messages, event_bus, c, origin,
        );
        square_light_spot(game_state, player, event_bus, c, origin);
    }

    let chunk = game_state.chunk_mut(c).unwrap();
    let monster = slots::get_mut(&mut chunk.monsters, index as usize).unwrap();
    monster.grid = destination;
    update_mon(
        game_data,
        player,
        command_queue,
        event_bus,
        game_state,
        mimic,
        c,
        true,
    );
    if has_light {
        player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
    }
    player.upkeep.redraw |= PR_MONLIST;
    square_light_spot(game_state, player, event_bus, c, origin);
    square_light_spot(game_state, player, event_bus, c, destination);

    let chunk = game_state.chunk_mut(c).unwrap();
    let disguise = square_object(chunk, destination).expect("the newly carried disguise");
    slots::get_mut(&mut chunk.monsters, index as usize)
        .unwrap()
        .mimicked_obj = Some(disguise);
}

/// Describe the charges on an item on the floor.
/// Port of `src/obj-pile.c:floor_item_charges:1275-1286`.
pub fn floor_item_charges(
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
    if !tval_can_have_charges(Some(obj)) {
        return;
    }

    /* Require known item */
    if !object_flavor_is_aware(game_data, obj) {
        return;
    }

    /* Print a message */
    let (verb, plural) = if obj.pval != 1 {
        (c"are", c"s")
    } else {
        (c"is", c"")
    };
    msg(
        messages,
        event_bus,
        Some(c"There %s %d charge%s remaining."),
        &[
            Text(verb.to_owned()),
            Signed(i64::from(obj.pval)),
            Text(plural.to_owned()),
        ],
    );
}
