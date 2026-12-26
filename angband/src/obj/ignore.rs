#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::quark::{quark_add, quark_str};
use crate::list::ignore_types::ITYPE_COUNT;
use crate::obj::types::{EgoItem, Object, ObjectKind};
use crate::obj::util::objkind_byid;
use crate::player::types::Player;
use crate::types::state::{GameData, GameState};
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
    let Some(inscription) = inscription else {
        return remove_autoinscription(game_data, kind);
    };
    let Some(kind) = objkind_byid(game_data, i32::from(kind)) else {
        return 0;
    };
    let note = quark_add(&mut game_state.quarks, inscription);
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

// BEGIN GENERATED SIGNATURE STUBS

/// Reset the player's ignore choices for a new game.
/// Port of `src/obj-ignore.c:ignore_birth_init:143-159`.
pub fn ignore_birth_init(
    game_data: &mut crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
/// Put a rune autoinscription on all available objects
/// Port of `src/obj-ignore.c:rune_autoinscribe:193-212`.
pub fn rune_autoinscribe(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    i: i32,
) {
    todo!()
}
/// Put an autoinscription on an object
/// Port of `src/obj-ignore.c:apply_autoinscription:242-288`.
pub fn apply_autoinscription(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Put an autoinscription on all objects on the floor beneath the player
/// Port of `src/obj-ignore.c:autoinscribe_ground:340-347`.
pub fn autoinscribe_ground(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Put an autoinscription on all the player's carried objects
/// Port of `src/obj-ignore.c:autoinscribe_pack:352-359`.
pub fn autoinscribe_pack(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Ignore the flavor of an object
/// Port of `src/obj-ignore.c:object_ignore_flavor_of:370-376`.
pub fn object_ignore_flavor_of(obj: Option<&crate::obj::types::Object>) {
    todo!()
}
/// Find the ignore type of the object, or ITYPE_MAX if none
/// Rust ownership signature.
/// Port of `src/obj-ignore.c:ignore_type_of:382-400`.
pub fn ignore_type_of(game_data: &GameData, obj: Option<&Object>) -> IgnoreType {
    todo!()
}
/// Find whether an ignore type is valid for a given ego item
/// Rust ownership signature.
/// Port of `src/obj-ignore.c:ego_has_ignore_type:405-423`.
pub fn ego_has_ignore_type(game_data: &GameData, ego: Option<&EgoItem>, itype: IgnoreType) -> bool {
    todo!()
}
/// Determine the ignore level of an object
///
/// The main point is when the value is undetermined given current info,
/// return the maximum possible value.
/// Port of `src/obj-ignore.c:ignore_level_of:464-514`.
pub fn ignore_level_of(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    obj: Option<&crate::obj::types::Object>,
) -> u8 {
    todo!()
}
/// Port of `src/obj-ignore.c:ego_ignore:525-530`.
pub fn ego_ignore(
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Port of `src/obj-ignore.c:ego_ignore_clear:532-537`.
pub fn ego_ignore_clear(
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Port of `src/obj-ignore.c:ego_ignore_toggle:539-543`.
pub fn ego_ignore_toggle(
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    e_idx: i32,
    itype: i32,
) {
    todo!()
}
/// Port of `src/obj-ignore.c:ego_is_ignored:545-548`.
pub fn ego_is_ignored(game_state: &crate::types::state::GameState, e_idx: i32, itype: i32) -> bool {
    todo!()
}
/// Determines if an object is already ignored.
/// Port of `src/obj-ignore.c:object_is_ignored:576-617`.
pub fn object_is_ignored(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Determines if an object is eligible for ignoring.
/// Port of `src/obj-ignore.c:ignore_item_ok:622-628`.
pub fn ignore_item_ok(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    p: Option<&crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Determines if the known version of an object is eligible for ignoring.
///
/// This function should only be called on known version of items which have a
/// (real or imaginary) listed base item in the current level
/// Port of `src/obj-ignore.c:ignore_known_item_ok:636-646`.
pub fn ignore_known_item_ok(
    game_data: &crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    p: Option<&crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Drop all {ignore}able items.
/// Port of `src/obj-ignore.c:ignore_drop:651-711`.
pub fn ignore_drop(
    paths: &crate::types::state::Paths,
    game_data: &crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Return the name of an ignore type.
/// Port of `src/obj-ignore.c:ignore_name_for_type:716-726`.
pub fn ignore_name_for_type(
    game_state: &mut crate::types::state::GameState,
    r#type: crate::obj::ignore::IgnoreType,
) -> Option<&std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
