#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::quark::{quark_add, quark_str, Quarks};
use crate::base::rand::{randcalc, Rng};
use crate::base::util::{my_strcat, my_strcpy};
use crate::cave::square::{square_isshop, square_object};
use crate::game::cmd::core::{
    cmd_set_arg_item, cmd_set_arg_number, cmdq_peek, cmdq_push_copy, QueuedCommand,
};
use crate::game::message::msg;
use crate::list::ignore_types::*;
use crate::list::tvals::*;
use crate::mon::types::Monster;
use crate::obj::desc::{object_desc, ODESC_FULL, ODESC_PREFIX};
use crate::obj::gear::{gear_last_item, object_is_carried, object_is_equipped};
use crate::obj::knowledge::{object_fully_known, object_has_rune, player_knows_rune, rune_note};
use crate::obj::tval::tval_is_jewelry;
use crate::obj::types::{
    EgoItem, EgoItemId, Object, ObjectKind, ObjectLocation, Quark, OBJ_NOTICE_ASSESSED,
    OBJ_NOTICE_IGNORE,
};
use crate::obj::util::{check_for_inscrip, objkind_byid};
use crate::player::calcs::{PN_COMBINE, PU_INVEN};
use crate::player::types::Player;
use crate::types::cave::Chunk;
use crate::types::cmd::CmdCode;
use crate::types::misc::{Aspect, Bitflag, ObjectContainer, ObjectId, ObjectRef, RandomValue};
use crate::types::slots;
use crate::types::state::{CommandQueue, EventBus, GameData, GameState, Messages, VariadicArg};
use std::ffi::CStr;

/// An ignore category index from `list::ignore_types`, including `ITYPE_MAX`
/// for an item outside the categories (`obj-ignore.h:ignore_type_t:36-43`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IgnoreType(pub i32);

/// Ignore preferences stored for one game (`obj-ignore.c:107-111`).
#[derive(Default)]
pub struct IgnorePolicy {
    /// One quality level per category, initially `IGNORE_NONE` (0).
    pub quality_levels: [u8; ITYPE_COUNT],
    /// One row per loaded ego index, with one flag per category.
    pub ego_ignores: Vec<[bool; ITYPE_COUNT]>,
}

// `obj-ignore.c:quality_mapping:44-84`. Keep specific rules before fallbacks.
const QUALITY_MAPPING: &[(i32, IgnoreType, &[u8])] = &[
    (TV_SWORD, IgnoreType(ITYPE_GREAT), b"Chaos"),
    (TV_POLEARM, IgnoreType(ITYPE_GREAT), b"Slicing"),
    (TV_HAFTED, IgnoreType(ITYPE_GREAT), b"Disruption"),
    (TV_SWORD, IgnoreType(ITYPE_SHARP), b""),
    (TV_POLEARM, IgnoreType(ITYPE_SHARP), b""),
    (TV_HAFTED, IgnoreType(ITYPE_BLUNT), b""),
    (TV_BOW, IgnoreType(ITYPE_SLING), b"Sling"),
    (TV_BOW, IgnoreType(ITYPE_BOW), b"Bow"),
    (TV_BOW, IgnoreType(ITYPE_CROSSBOW), b"Crossbow"),
    (TV_SHOT, IgnoreType(ITYPE_SHOT), b""),
    (TV_ARROW, IgnoreType(ITYPE_ARROW), b""),
    (TV_BOLT, IgnoreType(ITYPE_BOLT), b""),
    (TV_SOFT_ARMOR, IgnoreType(ITYPE_ROBE), b"Robe"),
    (
        TV_DRAG_ARMOR,
        IgnoreType(ITYPE_BASIC_DRAGON_ARMOR),
        b"Black",
    ),
    (TV_DRAG_ARMOR, IgnoreType(ITYPE_BASIC_DRAGON_ARMOR), b"Blue"),
    (
        TV_DRAG_ARMOR,
        IgnoreType(ITYPE_BASIC_DRAGON_ARMOR),
        b"White",
    ),
    (TV_DRAG_ARMOR, IgnoreType(ITYPE_BASIC_DRAGON_ARMOR), b"Red"),
    (
        TV_DRAG_ARMOR,
        IgnoreType(ITYPE_BASIC_DRAGON_ARMOR),
        b"Green",
    ),
    (
        TV_DRAG_ARMOR,
        IgnoreType(ITYPE_MULTI_DRAGON_ARMOR),
        b"Multi",
    ),
    (
        TV_DRAG_ARMOR,
        IgnoreType(ITYPE_HIGH_DRAGON_ARMOR),
        b"Shining",
    ),
    (TV_DRAG_ARMOR, IgnoreType(ITYPE_HIGH_DRAGON_ARMOR), b"Law"),
    (TV_DRAG_ARMOR, IgnoreType(ITYPE_HIGH_DRAGON_ARMOR), b"Gold"),
    (TV_DRAG_ARMOR, IgnoreType(ITYPE_HIGH_DRAGON_ARMOR), b"Chaos"),
    (
        TV_DRAG_ARMOR,
        IgnoreType(ITYPE_BALANCE_DRAGON_ARMOR),
        b"Balance",
    ),
    (
        TV_DRAG_ARMOR,
        IgnoreType(ITYPE_POWER_DRAGON_ARMOR),
        b"Power",
    ),
    (TV_HARD_ARMOR, IgnoreType(ITYPE_BODY_ARMOR), b""),
    (TV_SOFT_ARMOR, IgnoreType(ITYPE_BODY_ARMOR), b""),
    (TV_CLOAK, IgnoreType(ITYPE_ELVEN_CLOAK), b"Elven"),
    (TV_CLOAK, IgnoreType(ITYPE_CLOAK), b""),
    (TV_SHIELD, IgnoreType(ITYPE_SHIELD), b""),
    (TV_HELM, IgnoreType(ITYPE_HEADGEAR), b""),
    (TV_CROWN, IgnoreType(ITYPE_HEADGEAR), b""),
    (TV_GLOVES, IgnoreType(ITYPE_HANDGEAR), b""),
    (TV_BOOTS, IgnoreType(ITYPE_FEET), b""),
    (TV_DIGGING, IgnoreType(ITYPE_DIGGER), b""),
    (TV_RING, IgnoreType(ITYPE_RING), b""),
    (TV_AMULET, IgnoreType(ITYPE_AMULET), b""),
    (TV_LIGHT, IgnoreType(ITYPE_LIGHT), b""),
];

// `obj-ignore.c:quality_choices:88-93`.
const QUALITY_NAMES: [&CStr; ITYPE_COUNT] = {
    let mut names = [c""; ITYPE_COUNT];
    let mut index = 0;
    macro_rules! add_name {
        ($id:ident, $name:literal) => {
            names[index] = match CStr::from_bytes_with_nul(concat!($name, "\0").as_bytes()) {
                Ok(name) => name,
                Err(_) => panic!("an ignore category name contains a NUL"),
            };
            index += 1;
        };
    }
    crate::list_ignore_types_entries!(add_name);
    assert!(index == ITYPE_COUNT);
    names
};

/// Allocate the ignore rows for the loaded ego table
/// (`src/obj-ignore.c:init_ignore:117-125`, static).
pub(crate) fn init_ignore(game_data: &GameData, game_state: &mut GameState) {
    game_state.ignore_policy.ego_ignores = vec![[false; ITYPE_COUNT]; game_data.egos.records.len()];
}

/// Release the ego rows (`src/obj-ignore.c:cleanup_ignore:131-137`, static).
pub(crate) fn cleanup_ignore(game_state: &mut GameState) {
    game_state.ignore_policy.ego_ignores = Vec::new();
}

/// Reset the player's ignore choices for a new game.
/// Port of `src/obj-ignore.c:ignore_birth_init:143-159`.
pub fn ignore_birth_init(game_data: &mut GameData, game_state: &mut GameState) {
    for kind in &mut game_data.object_kinds.records {
        kind.ignore = 0;
    }
    game_state.ignore_policy.quality_levels.fill(0);
    game_state
        .ignore_policy
        .ego_ignores
        .fill([false; ITYPE_COUNT]);
}

fn identifier_matches(name: Option<&CStr>, identifier: &[u8]) -> bool {
    identifier.is_empty()
        || name.is_some_and(|name| {
            name.to_bytes()
                .windows(identifier.len())
                .any(|candidate| candidate == identifier)
        })
}

/// Find the first matching ignore category for an object.
/// Port of `src/obj-ignore.c:ignore_type_of:382-400`.
pub fn ignore_type_of(game_data: &GameData, obj: Option<&Object>) -> IgnoreType {
    let Some(obj) = obj else {
        return IgnoreType(ITYPE_MAX);
    };
    let name = loaded_kind(game_data, obj).and_then(|kind| kind.name.as_deref());
    QUALITY_MAPPING
        .iter()
        .find(|&&(tval, _, identifier)| {
            i32::from(obj.tval) == tval && identifier_matches(name, identifier)
        })
        .map_or(IgnoreType(ITYPE_MAX), |&(_, category, _)| category)
}

/// Check every matching category for each kind eligible for an ego item.
/// Port of `src/obj-ignore.c:ego_has_ignore_type:405-423`.
pub fn ego_has_ignore_type(game_data: &GameData, ego: Option<&EgoItem>, itype: IgnoreType) -> bool {
    slots::follow_links(
        ego.and_then(|ego| ego.poss_items),
        |id| game_data.egos.possible_items.get(id.0),
        |item| item.next,
    )
    .filter_map(Result::ok)
    .filter_map(|item| game_data.object_kinds.records.get(item.kidx as usize))
    .any(|kind| {
        QUALITY_MAPPING.iter().any(|&(tval, category, identifier)| {
            kind.tval == tval
                && category == itype
                && identifier_matches(kind.name.as_deref(), identifier)
        })
    })
}

/// Return an ignore category's name.
/// Port of `src/obj-ignore.c:ignore_name_for_type:716-726`.
pub fn ignore_name_for_type(game_state: &mut GameState, r#type: IgnoreType) -> Option<&CStr> {
    if (ITYPE_NONE + 1..ITYPE_MAX).contains(&r#type.0) {
        Some(QUALITY_NAMES[r#type.0 as usize])
    } else {
        Some(c"unknown")
    }
}

/// `obj-ignore.h:IGNORE_IF_AWARE:79`.
const IGNORE_IF_AWARE: u8 = 0x01;
/// `obj-ignore.h:IGNORE_IF_UNAWARE:80`.
const IGNORE_IF_UNAWARE: u8 = 0x02;
/// `player-calcs.h:PN_IGNORE:29`.
pub(crate) const PN_IGNORE: u32 = 0x0000_0002;

/// Return an object kind autoinscription.
/// Port of `src/obj-ignore.c:get_autoinscription:229-237`.
pub fn get_autoinscription<'a>(
    game_state: &'a GameState,
    kind: Option<&'a mut ObjectKind>,
    aware: bool,
) -> Option<&'a CStr> {
    let kind = kind?;
    let note = if aware {
        kind.note_aware
    } else {
        kind.note_unaware
    };
    quark_str(&game_state.quarks, note)
}

/// Remove the autoinscription for the kind's current awareness.
/// Port of `src/obj-ignore.c:remove_autoinscription:294-316`.
pub fn remove_autoinscription(game_data: &mut GameData, kind: i16) -> i32 {
    let Some(kind) = objkind_byid(game_data, i32::from(kind)) else {
        return 0;
    };
    let note = if kind.aware {
        &mut kind.note_aware
    } else {
        &mut kind.note_unaware
    };
    i32::from(std::mem::take(note) != 0)
}

/// Register an object kind autoinscription for the requested awareness.
/// Port of `src/obj-ignore.c:add_autoinscription:322-334`.
pub fn add_autoinscription(
    game_data: &mut GameData,
    game_state: &mut GameState,
    kind: i16,
    inscription: Option<&CStr>,
    aware: bool,
) -> i32 {
    set_kind_autoinscription(game_data, &mut game_state.quarks, kind, inscription, aware)
}

/// Apply a kind note using the caller's borrow of the game's quark table.
pub(crate) fn set_kind_autoinscription(
    game_data: &mut GameData,
    quarks: &mut Quarks,
    kind: i16,
    inscription: Option<&CStr>,
    aware: bool,
) -> i32 {
    let Some(inscription) = inscription else {
        return remove_autoinscription(game_data, kind);
    };
    let Some(kind) = objkind_byid(game_data, i32::from(kind)) else {
        return 0;
    };
    let note = quark_add(quarks, inscription);
    if aware {
        kind.note_aware = note;
    } else {
        kind.note_unaware = note;
    }
    1
}

/// Clear the kind's ignore preferences and schedule ignore processing.
/// Port of `src/obj-ignore.c:kind_ignore_clear:519-523`.
pub fn kind_ignore_clear(player: &mut Player, kind: Option<&mut ObjectKind>) {
    if let Some(kind) = kind {
        kind.ignore = 0;
        player.upkeep.notice |= PN_IGNORE;
    }
}

/// Return whether the kind is configured to be ignored when aware.
/// Port of `src/obj-ignore.c:kind_is_ignored_aware:550-553`.
pub fn kind_is_ignored_aware(kind: Option<&ObjectKind>) -> bool {
    kind.is_some_and(|kind| kind.ignore & IGNORE_IF_AWARE != 0)
}

/// Return whether the kind is configured to be ignored when unaware.
/// Port of `src/obj-ignore.c:kind_is_ignored_unaware:555-558`.
pub fn kind_is_ignored_unaware(kind: Option<&ObjectKind>) -> bool {
    kind.is_some_and(|kind| kind.ignore & IGNORE_IF_UNAWARE != 0)
}

/// Set the kind's aware ignore preference and schedule ignore processing.
/// Port of `src/obj-ignore.c:kind_ignore_when_aware:560-564`.
pub fn kind_ignore_when_aware(player: &mut Player, kind: Option<&mut ObjectKind>) {
    if let Some(kind) = kind {
        kind.ignore |= IGNORE_IF_AWARE;
        player.upkeep.notice |= PN_IGNORE;
    }
}

/// Set the kind's unaware ignore preference and schedule ignore processing.
/// Port of `src/obj-ignore.c:kind_ignore_when_unaware:566-570`.
pub fn kind_ignore_when_unaware(player: &mut Player, kind: Option<&mut ObjectKind>) {
    if let Some(kind) = kind {
        kind.ignore |= IGNORE_IF_UNAWARE;
        player.upkeep.notice |= PN_IGNORE;
    }
}

// `src/obj-ignore.h:quality ignore levels:51-64`.
const IGNORE_BAD: u8 = 1;
const IGNORE_AVERAGE: u8 = 2;
const IGNORE_GOOD: u8 = 3;
const IGNORE_ALL: u8 = 4;
const IGNORE_MAX: u8 = 5;

fn loaded_kind<'a>(game_data: &'a GameData, obj: &Object) -> Option<&'a ObjectKind> {
    game_data.object_kinds.records.get(obj.kind?.0 as usize)
}

/// Compare a trait with its minimum starting value, capped at zero.
/// `src/obj-ignore.c:cmp_object_trait:434-440` (static).
fn cmp_object_trait(rng: &mut Rng, bonus: i16, base: RandomValue) -> i32 {
    let minimum = randcalc(rng, base, 0, Aspect::MINIMISE).min(0);
    let bonus = i32::from(bonus);
    i32::from(bonus > minimum) - i32::from(bonus < minimum)
}

/// `src/obj-ignore.c:is_object_good:448-456` (static).
fn is_object_good(obj: &Object, kind: &ObjectKind) -> i32 {
    // Minimizing the template values takes no draws from the game's RNG.
    let mut rng = Rng::default();
    4 * cmp_object_trait(&mut rng, obj.to_d, kind.to_d)
        + 2 * cmp_object_trait(&mut rng, obj.to_h, kind.to_h)
        + cmp_object_trait(&mut rng, obj.to_a, kind.to_a)
}

/// Determine the lowest ignore threshold supported by the remembered record.
/// Port of `src/obj-ignore.c:ignore_level_of:464-514`.
pub fn ignore_level_of(game_data: &GameData, obj: Option<&Object>, known: Option<&Object>) -> u8 {
    let (Some(obj), Some(known)) = (obj, known) else {
        return IGNORE_MAX;
    };

    if tval_is_jewelry(Some(obj)) {
        let combat = [known.to_h, known.to_d, known.to_a];
        if known.modifiers.iter().any(|&bonus| bonus > 0) || combat.iter().any(|&bonus| bonus > 0) {
            return IGNORE_AVERAGE;
        }
        return if combat.iter().any(|&bonus| bonus < 0) {
            IGNORE_BAD
        } else {
            IGNORE_AVERAGE
        };
    }

    if !object_fully_known(game_data, obj, Some(known)) {
        return if known.notice & OBJ_NOTICE_ASSESSED as Bitflag != 0 && obj.artifact.is_none() {
            IGNORE_ALL
        } else {
            IGNORE_MAX
        };
    }
    if obj.ego.is_some() {
        return IGNORE_ALL;
    }
    if obj.artifact.is_some() {
        return IGNORE_MAX;
    }
    let Some(kind) = loaded_kind(game_data, obj) else {
        return IGNORE_MAX;
    };
    match is_object_good(obj, kind).cmp(&0) {
        std::cmp::Ordering::Less => IGNORE_BAD,
        std::cmp::Ordering::Equal => IGNORE_AVERAGE,
        std::cmp::Ordering::Greater => IGNORE_GOOD,
    }
}

/// Return whether the ego is ignored in the given category.
/// Port of `src/obj-ignore.c:ego_is_ignored:545-548`.
pub fn ego_is_ignored(game_state: &GameState, e_idx: EgoItemId, itype: IgnoreType) -> bool {
    game_state
        .ignore_policy
        .ego_ignores
        .get(e_idx.0 as usize)
        .and_then(|categories| categories.get(itype.0 as usize))
        .copied()
        .unwrap_or(false)
}

/// Toggle one ego and category preference, scheduling a new ignore pass.
/// Port of `src/obj-ignore.c:ego_ignore_toggle:539-543`.
pub fn ego_ignore_toggle(player: &mut Player, game_state: &mut GameState, e_idx: i32, itype: i32) {
    if let Some(ignored) = game_state
        .ignore_policy
        .ego_ignores
        .get_mut(e_idx as usize)
        .and_then(|categories| categories.get_mut(itype as usize))
    {
        *ignored = !*ignored;
        player.upkeep.notice |= PN_IGNORE;
    }
}

/// Determine whether the stored policy ignores an object.
/// Port of `src/obj-ignore.c:object_is_ignored:576-617`.
pub fn object_is_ignored(
    game_data: &GameData,
    game_state: &GameState,
    obj: Option<&Object>,
    known: Option<&Object>,
) -> bool {
    let (Some(obj), Some(known)) = (obj, known) else {
        return false;
    };
    if known.notice & OBJ_NOTICE_IGNORE as Bitflag != 0 {
        return true;
    }
    if obj.artifact.is_some()
        || check_for_inscrip(game_state, Some(obj), Some(c"!k")) != 0
        || check_for_inscrip(game_state, Some(obj), Some(c"!*")) != 0
    {
        return false;
    }

    if let Some(kind) = loaded_kind(game_data, obj) {
        let ignored = if kind.aware {
            kind_is_ignored_aware(Some(kind))
        } else {
            kind_is_ignored_unaware(Some(kind))
        };
        if ignored {
            return true;
        }
    }

    let category = ignore_type_of(game_data, Some(obj));
    let Some(&quality) = game_state
        .ignore_policy
        .quality_levels
        .get(category.0 as usize)
    else {
        return false;
    };
    if known.ego.is_some()
        && obj
            .ego
            .is_some_and(|ego| ego_is_ignored(game_state, ego, category))
    {
        return true;
    }
    if known.notice & OBJ_NOTICE_ASSESSED as Bitflag != 0 && quality == IGNORE_ALL {
        return true;
    }
    ignore_level_of(game_data, Some(obj), Some(known)) <= quality
}

/// Check eligibility while respecting the player's unignore mode.
/// Port of `src/obj-ignore.c:ignore_item_ok:622-628`.
pub fn ignore_item_ok(
    game_data: &GameData,
    game_state: &GameState,
    p: Option<&Player>,
    obj: Option<&Object>,
    known: Option<&Object>,
) -> bool {
    p.is_some_and(|player| player.unignoring == 0)
        && object_is_ignored(game_data, game_state, obj, known)
}

/// Resolve a remembered floor object through its matching live arena slot.
/// Port of `src/obj-ignore.c:ignore_known_item_ok:636-646`.
pub fn ignore_known_item_ok(
    game_data: &GameData,
    chunk: &Chunk<Object, Monster>,
    game_state: &GameState,
    p: Option<&Player>,
    obj: Option<&Object>,
) -> bool {
    let base = obj.and_then(|known| chunk.object(ObjectId(known.oidx)));
    ignore_item_ok(game_data, game_state, p, base, obj)
}

/// Schedule drops for ignored gear, starting at the end of the gear list.
/// Rust ownership signature.
/// Port of `src/obj-ignore.c:ignore_drop:651-711`.
pub fn ignore_drop(
    game_data: &GameData,
    game_state: &mut GameState,
    command_queue: &mut CommandQueue,
    p: &mut Player,
    confirm: &mut ConfirmDrop<'_>,
) {
    let mut next = gear_last_item(p);
    while let Some(id) = next {
        let obj = p.gear_object(id).expect("a listed gear item");
        debug_assert!(obj.kind.is_some());
        next = obj.prev;
        let known = obj
            .known
            .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)));
        if !ignore_item_ok(game_data, game_state, Some(p), Some(obj), known)
            || check_for_inscrip(game_state, Some(obj), Some(c"!d")) != 0
            || check_for_inscrip(game_state, Some(obj), Some(c"!*")) != 0
        {
            continue;
        }

        if object_is_equipped(&game_data.bodies.slots, &p.body, id)
            && !confirm(game_data, game_state, p, id, c"Really take off and drop")
        {
            let mut buffer = [0; 1024];
            let inscription = if let Some(note) = quark_str(&game_state.quarks, obj.note) {
                let size = buffer.len();
                my_strcpy(&mut buffer, note, size);
                my_strcat(&mut buffer, c"!d", size);
                CStr::from_bytes_until_nul(&buffer).expect("a terminated inscription")
            } else {
                c"!d"
            };
            let note = quark_add(&mut game_state.quarks, inscription);
            slots::get_mut(&mut p.gear_slots, usize::from(id.0))
                .expect("a listed gear item")
                .note = note;
            continue;
        }

        if game_state
            .cave
            .and_then(|id| game_state.chunk(id))
            .is_some_and(|chunk| !square_isshop(game_data, chunk, p.grid))
        {
            let quantity = i32::from(obj.number);
            p.upkeep.dropping = true;
            // The C still edits the most recent slot if the insertion fails.
            cmdq_push_copy(
                command_queue,
                QueuedCommand {
                    code: CmdCode::CMD_DROP,
                    ..QueuedCommand::default()
                },
            );
            let drop = cmdq_peek(command_queue);
            cmd_set_arg_item(
                drop,
                c"item",
                Some(ObjectRef {
                    container: ObjectContainer::Gear,
                    id,
                }),
            );
            cmd_set_arg_number(drop, c"quantity", quantity);
            drop.background_command = 2;
        }
    }

    p.upkeep.update |= PU_INVEN;
    p.upkeep.notice |= PN_COMBINE;
}

fn autoinscription_pair<'a>(
    game_state: &'a GameState,
    p: &'a Player,
    target: &'a ObjectLocation<'_>,
) -> Option<(&'a Object, Option<&'a Object>)> {
    match target {
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Chunk,
            id,
        }) => {
            let real = game_state.chunk(game_state.cave?)?.object(*id)?;
            let known = real
                .known
                .and_then(|id| game_state.chunk(p.cave?)?.object(id));
            Some((real, known))
        }
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        }) => {
            let real = p.gear_object(*id)?;
            let known = real
                .known
                .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)));
            Some((real, known))
        }
        ObjectLocation::Stock { store, id } => {
            let store = game_state.stores.get(store.0)?;
            let real = store.stock_object(*id)?;
            let known = real
                .known
                .and_then(|id| slots::get(&store.known_stock_slots, usize::from(id.0)));
            Some((real, known))
        }
        ObjectLocation::Detached(detached) => {
            let detached = detached.as_ref()?;
            Some((&detached.real, detached.known.as_ref()))
        }
        ObjectLocation::Listed(_) => None,
    }
}

fn autoinscription_object_mut<'a>(
    game_state: &'a mut GameState,
    p: &'a mut Player,
    target: &'a mut ObjectLocation<'_>,
) -> Option<&'a mut Object> {
    match target {
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Chunk,
            id,
        }) => {
            let chunk = game_state.chunk_mut(game_state.cave?)?;
            slots::get_mut(&mut chunk.objects, usize::from(id.0))
        }
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        }) => slots::get_mut(&mut p.gear_slots, usize::from(id.0)),
        ObjectLocation::Stock { store, id } => {
            let stock = &mut game_state.stores.get_mut(store.0)?.stock_slots;
            slots::get_mut(stock, usize::from(id.0))
        }
        ObjectLocation::Detached(detached) => detached.as_mut().map(|detached| &mut detached.real),
        ObjectLocation::Listed(_) => None,
    }
}

// src/obj-ignore.c:rune_add_autoinscription:172-188 (static).
fn rune_add_autoinscription(quarks: &mut Quarks, note: &mut Quark, inscription: Quark) {
    let Some(inscription) = quark_str(quarks, inscription) else {
        return;
    };
    let current = quark_str(quarks, *note);
    let pattern = inscription.to_bytes();
    if current.is_some_and(|text| {
        pattern.is_empty()
            || text
                .to_bytes()
                .windows(pattern.len())
                .any(|part| part == pattern)
    }) {
        return;
    }

    const CAPACITY: usize = 80;
    let mut buffer = [0; CAPACITY];
    if let Some(current) = current {
        my_strcpy(&mut buffer, current, CAPACITY);
    }
    my_strcat(&mut buffer, inscription, CAPACITY);
    let appended = CStr::from_bytes_until_nul(&buffer).expect("bounded inscription");
    *note = quark_add(quarks, appended);
}

// src/obj-ignore.c:runes_autoinscribe:217-224 (static).
fn runes_autoinscribe(
    game_data: &GameData,
    game_state: &mut GameState,
    p: &Player,
    target: &ObjectLocation<'_>,
    note: &mut Quark,
) {
    let Some((obj, _)) = autoinscription_pair(game_state, p, target) else {
        return;
    };
    let inscriptions: Vec<_> = (0..game_state.runes.len())
        .filter(|&i| {
            object_has_rune(game_data, game_state, obj, i as i32)
                && player_knows_rune(game_data, game_state, p, i)
        })
        .map(|i| rune_note(game_state, i))
        .filter(|&inscription| inscription != 0)
        .collect();
    // Intern each step so later inscriptions see the current note and quark order.
    for inscription in inscriptions {
        rune_add_autoinscription(&mut game_state.quarks, note, inscription);
    }
}

/// Put an autoinscription on an object.
/// Port of `src/obj-ignore.c:apply_autoinscription:242-288`.
pub fn apply_autoinscription(
    game_data: &mut GameData,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) -> i32 {
    let mut obj = obj;
    let Some((actual, _)) = autoinscription_pair(game_state, p, &obj) else {
        return 0;
    };
    let Some(kind) = loaded_kind(game_data, actual) else {
        return 0;
    };
    let kind_note = if kind.aware {
        kind.note_aware
    } else {
        kind.note_unaware
    };
    let original = actual.note;
    let mut note = original;
    let quarks = &game_state.quarks;
    let current = quark_str(quarks, original);
    if kind.aware
        && current.is_some()
        && current == quark_str(quarks, kind.note_unaware)
        && current != quark_str(quarks, kind_note)
    {
        note = 0;
    }

    runes_autoinscribe(game_data, game_state, p, &obj, &mut note);
    if note != original {
        autoinscription_object_mut(game_state, p, &mut obj)
            .expect("the same inscription target")
            .note = note;
    }

    let Some(inscription) = quark_str(&game_state.quarks, kind_note) else {
        return 0;
    };
    if note != 0 || !matches!(&obj, ObjectLocation::Listed(target) if object_is_carried(p, *target))
    {
        return 0;
    }
    let assigned_note = if inscription.to_bytes().is_empty() {
        0
    } else {
        kind_note
    };
    let (actual, known) = autoinscription_pair(game_state, p, &obj).expect("carried item");
    if ignore_item_ok(game_data, game_state, Some(p), Some(actual), known) {
        return 0;
    }

    const CAPACITY: usize = 80;
    let mut name = [0; CAPACITY];
    object_desc(
        game_data,
        game_state,
        &mut name,
        CAPACITY,
        Some(actual),
        known,
        ODESC_PREFIX | ODESC_FULL,
        Some(p),
    );
    autoinscription_object_mut(game_state, p, &mut obj)
        .expect("carried item")
        .note = assigned_note;
    let name = CStr::from_bytes_until_nul(&name).expect("bounded object description");
    msg(
        messages,
        event_bus,
        Some(c"You autoinscribe %s."),
        &[VariadicArg::Text(name.to_owned())],
    );
    1
}

/// Put an autoinscription on all objects on the floor beneath the player.
/// Port of `src/obj-ignore.c:autoinscribe_ground:340-347`.
pub fn autoinscribe_ground(
    game_data: &mut GameData,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    p: &mut Player,
) {
    let Some(cave) = game_state.cave else {
        return;
    };
    let mut next = game_state
        .chunk(cave)
        .and_then(|chunk| square_object(chunk, p.grid));
    while let Some(id) = next {
        let Some(actual) = game_state.chunk(cave).and_then(|chunk| chunk.object(id)) else {
            break;
        };
        next = actual.next;
        let target = ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Chunk,
            id,
        });
        apply_autoinscription(game_data, messages, event_bus, game_state, p, target);
    }
}

/// Put an autoinscription on all the player's carried objects.
/// Port of `src/obj-ignore.c:autoinscribe_pack:352-359`.
pub fn autoinscribe_pack(
    game_data: &mut GameData,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    p: &mut Player,
) {
    let mut next = p.gear;
    while let Some(id) = next {
        let Some(actual) = p.gear_object(id) else {
            break;
        };
        next = actual.next;
        let target = ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        });
        apply_autoinscription(game_data, messages, event_bus, game_state, p, target);
    }
}

/// Host confirmation for taking off and dropping an equipped ignored item.
pub type ConfirmDrop<'a> = dyn FnMut(&GameData, &GameState, &Player, ObjectId, &CStr) -> bool + 'a;

/// Ignore the flavor of an object
/// Port of `src/obj-ignore.c:object_ignore_flavor_of:370-376`.
pub fn object_ignore_flavor_of(game_data: &mut GameData, obj: Option<&Object>) {
    let Some(obj) = obj else {
        return;
    };
    let Some(kind_id) = obj.kind else {
        return;
    };
    let Some(kind) = game_data.object_kinds.records.get_mut(kind_id.0 as usize) else {
        return;
    };
    if kind.aware {
        kind.ignore |= IGNORE_IF_AWARE;
    } else {
        kind.ignore |= IGNORE_IF_UNAWARE;
    }
}

/// Ignore an object's ego item in its ignore category.
/// Port of `src/obj-ignore.c:ego_ignore:525-530`.
pub fn ego_ignore(
    game_data: &GameData,
    player: &mut Player,
    game_state: &mut GameState,
    obj: Option<&Object>,
) {
    let Some(obj) = obj else {
        return;
    };
    let e_idx = obj.ego.expect("object has an ego item").0 as usize;
    let itype = ignore_type_of(game_data, Some(obj)).0 as usize;
    if let Some(ignored) = game_state
        .ignore_policy
        .ego_ignores
        .get_mut(e_idx)
        .and_then(|row| row.get_mut(itype))
    {
        *ignored = true;
    }
    player.upkeep.notice |= PN_IGNORE;
}

/// Clear ignoring an object's ego item in its ignore category.
/// Port of `src/obj-ignore.c:ego_ignore_clear:532-537`.
pub fn ego_ignore_clear(
    game_data: &GameData,
    player: &mut Player,
    game_state: &mut GameState,
    obj: Option<&Object>,
) {
    let Some(obj) = obj else {
        return;
    };
    let e_idx = obj.ego.expect("object has an ego item").0 as usize;
    let itype = ignore_type_of(game_data, Some(obj)).0 as usize;
    if let Some(ignored) = game_state
        .ignore_policy
        .ego_ignores
        .get_mut(e_idx)
        .and_then(|row| row.get_mut(itype))
    {
        *ignored = false;
    }
    player.upkeep.notice |= PN_IGNORE;
}

/// Put a rune autoinscription on all available objects.
/// Rust ownership signature.
/// Port of `src/obj-ignore.c:rune_autoinscribe:193-212`.
pub fn rune_autoinscribe(game_data: &GameData, game_state: &mut GameState, p: &mut Player, i: i32) {
    // Check the player knows the rune
    let Ok(rune) = usize::try_from(i) else {
        return;
    };
    if !player_knows_rune(game_data, game_state, p, rune) {
        return;
    }
    let inscription = rune_note(game_state, rune);

    // Autoinscribe each object on the ground
    if let Some(cave) = game_state.cave {
        let mut next = game_state
            .chunk(cave)
            .and_then(|chunk| square_object(chunk, p.grid));
        while let Some(id) = next {
            let Some(obj) = game_state.chunk(cave).and_then(|chunk| chunk.object(id)) else {
                break;
            };
            next = obj.next;
            if object_has_rune(game_data, game_state, obj, i) {
                let mut note = obj.note;
                rune_add_autoinscription(&mut game_state.quarks, &mut note, inscription);
                let chunk = game_state.chunk_mut(cave).expect("the active dungeon");
                slots::get_mut(&mut chunk.objects, usize::from(id.0))
                    .expect("the floor object")
                    .note = note;
            }
        }
    }

    // Autoinscribe each object in the inventory
    let mut next = p.gear;
    while let Some(id) = next {
        let Some(obj) = p.gear_object(id) else {
            break;
        };
        next = obj.next;
        if object_has_rune(game_data, game_state, obj, i) {
            let mut note = obj.note;
            rune_add_autoinscription(&mut game_state.quarks, &mut note, inscription);
            p.gear_object_and_known_mut(id)
                .expect("the carried item")
                .0
                .note = note;
        }
    }
}
