#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::player::types::Player;
use crate::types::misc::ObjectId;
use crate::types::state::{GameData, GameState, Rng};

/// Object list sections (`src/obj-list.h:object_list_section_t:24-28`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum ObjectListSection {
    Los = 0,
    NoLos = 1,
}

impl ObjectListSection {
    pub const COUNT: usize = Self::NoLos as usize + 1;
}

/// A remembered item, counted by section (`src/obj-list.h:30-34`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectListEntry {
    /// A slot in the player's remembered cave.
    pub object: Option<ObjectId>,
    pub count: [u16; ObjectListSection::COUNT],
    pub dx: i16,
    pub dy: i16,
}

/// A reusable object list and its collection metadata (`src/obj-list.h:36-44`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ObjectList {
    /// Includes unused entries. Its length is the C array's `entries_size`.
    pub entries: Vec<ObjectListEntry>,
    pub distinct_entries: u16,
    pub creation_turn: i32,
    pub total_entries: [u16; ObjectListSection::COUNT],
    pub total_objects: [u16; ObjectListSection::COUNT],
    pub sorted: bool,
}

impl ObjectList {
    /// Limit of the C list allocation (`src/obj-list.h:22`).
    pub const MAX_ENTRIES: usize = 2_560;
}

/// Initialize the object list module.
/// Port of `src/obj-list.c:object_list_init:77-80`.
pub fn object_list_init(game_state: &mut GameState) {
    game_state.object_list_subwindow = None;
}

// BEGIN GENERATED SIGNATURE STUBS

/// Allocate a new object list.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_new:33-51`.
pub fn object_list_new() -> Option<ObjectList> {
    todo!()
}
/// Free an object list.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_free:56-67`.
pub fn object_list_free(list: Option<ObjectList>) {
    todo!()
}
/// Tear down the object list module.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_finalize:85-88`.
pub fn object_list_finalize(game_state: &mut GameState) {
    todo!()
}
/// Return a common object list instance.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_shared_instance:93-100`.
pub fn object_list_shared_instance(game_state: &mut GameState) -> Option<&mut ObjectList> {
    todo!()
}
/// Zero out the contents of an object list.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_reset:117-131`.
pub fn object_list_reset(list: Option<&mut ObjectList>) {
    todo!()
}
/// Collect object information from the current cave.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_collect:156-252`.
pub fn object_list_collect(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &Player,
    rng: &mut Rng,
    list: Option<&mut ObjectList>,
) {
    todo!()
}
/// Standard comparison function for the object list. Uses compare_items().
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_standard_compare:275-292`.
pub fn object_list_standard_compare(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &Player,
    rng: &mut Rng,
    a: &ObjectListEntry,
    b: &ObjectListEntry,
) -> i32 {
    todo!()
}
/// Sort the object list with the given sort function.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_sort:297-315`.
pub fn object_list_sort(
    list: Option<&mut ObjectList>,
    compare: &mut dyn FnMut(&ObjectListEntry, &ObjectListEntry) -> i32,
) {
    todo!()
}
/// Return an attribute to display a particular list entry with.
///
/// \param entry is the object list entry to display.
/// \return a term attribute for the object entry.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_entry_line_attribute:323-350`.
pub fn object_list_entry_line_attribute(
    game_data: &GameData,
    game_state: &mut GameState,
    player: &Player,
    rng: &mut Rng,
    entry: Option<&ObjectListEntry>,
) -> u8 {
    todo!()
}
/// Format the object name so that the prefix is right aligned to a common
/// column.
///
/// This uses the default logic of object_desc() in order to handle flavors,
/// artifacts, vowels and so on. It was easier to do this and then use strtok()
/// to break it up than to do anything else.
///
/// \param entry is the object list entry that has a name to be formatted.
/// \param line_buffer is the buffer to format into.
/// \param size is the size of line_buffer.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_format_name:364-439`.
pub fn object_list_format_name(
    game_data: &mut GameData,
    game_state: &GameState,
    player: &Player,
    entry: Option<&ObjectListEntry>,
    line_buffer: &mut [u8],
    size: usize,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
