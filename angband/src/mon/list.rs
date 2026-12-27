#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::mon::types::MonsterRace;
use crate::player::types::Player;
use crate::types::misc::MonsterRaceId;
use crate::types::state::{GameData, GameState};

/// Monster list sections (`src/mon-list.h:monster_list_section_t:25-29`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum MonsterListSection {
    Los = 0,
    Esp = 1,
}

impl MonsterListSection {
    pub const COUNT: usize = Self::Esp as usize + 1;
}

/// A race counted by section (`src/mon-list.h:monster_list_entry_t:31-37`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonsterListEntry {
    /// An absent race marks an unused entry.
    pub race: Option<MonsterRaceId>,
    pub count: [u16; MonsterListSection::COUNT],
    pub asleep: [u16; MonsterListSection::COUNT],
    pub dx: [i16; MonsterListSection::COUNT],
    pub dy: [i16; MonsterListSection::COUNT],
    pub attr: u8,
}

/// List entries and collection metadata (`src/mon-list.h:monster_list_t:39-47`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MonsterList {
    /// Includes unused entries. Its length is the C array's `entries_size`.
    pub entries: Vec<MonsterListEntry>,
    pub distinct_entries: u16,
    pub creation_turn: i32,
    pub sorted: bool,
    pub total_entries: [u16; MonsterListSection::COUNT],
    pub total_monsters: [u16; MonsterListSection::COUNT],
}

/// Initialize the monster list module.
/// Port of `src/mon-list.c:monster_list_init:75-78`.
pub fn monster_list_init(game_state: &mut GameState) {
    game_state.monster_list_subwindow = None;
}

// BEGIN GENERATED SIGNATURE STUBS

/// Allocate a new monster list based on the size of the current cave's monster
/// array.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_new:30-48`.
pub fn monster_list_new(monster_bound: u16) -> Option<MonsterList> {
    todo!()
}
/// Free a monster list.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_free:53-65`.
pub fn monster_list_free(list: Option<MonsterList>) {
    todo!()
}
/// Tear down the monster list module.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_finalize:83-86`.
pub fn monster_list_finalize(game_state: &mut GameState) {
    todo!()
}
/// Return a common monster list instance.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_shared_instance:91-98`.
pub fn monster_list_shared_instance(game_state: &mut GameState) -> Option<&mut MonsterList> {
    todo!()
}
/// Zero out the contents of a monster list. If needed, this function will
/// reallocate the entry list if the number of monsters has changed.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_reset:116-133`.
pub fn monster_list_reset(monster_bound: u16, list: Option<&mut MonsterList>) {
    todo!()
}
/// Collect monster information from the current cave's monster list.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_collect:138-222`.
pub fn monster_list_collect(
    game_data: &GameData,
    game_state: &GameState,
    player: &Player,
    list: Option<&mut MonsterList>,
) {
    todo!()
}
/// Standard comparison function for the monster list: sort by depth and then
/// power.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_standard_compare:228-245`.
pub fn monster_list_standard_compare(
    races: &[MonsterRace],
    a: &MonsterListEntry,
    b: &MonsterListEntry,
) -> i32 {
    todo!()
}
/// Comparison function for the monster list: sort by exp
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_compare_exp:250-273`.
pub fn monster_list_compare_exp(
    races: &[MonsterRace],
    player: &Player,
    a: &MonsterListEntry,
    b: &MonsterListEntry,
) -> i32 {
    todo!()
}
/// Sort the monster list with the given sort function.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_sort:278-296`.
pub fn monster_list_sort(
    list: Option<&mut MonsterList>,
    compare: &mut dyn FnMut(&MonsterListEntry, &MonsterListEntry) -> i32,
) {
    todo!()
}
/// Return an color to display a particular list entry with.
///
/// \param entry is the monster list entry to display.
/// \return a color for the monster entry.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_entry_line_color:304-313`.
pub fn monster_list_entry_line_color(
    races: &[MonsterRace],
    player: &Player,
    entry: &MonsterListEntry,
) -> u8 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
