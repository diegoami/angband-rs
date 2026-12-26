#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::cave::square::square;
use crate::obj::ignore::ignore_known_item_ok;
use crate::obj::pile::unseen_items_on_grid;
use crate::obj::tval::tval_is_money;
use crate::obj::util::compare_items;
use crate::player::types::Player;
use crate::rules::project::{projectable, PROJECT_NONE};
use crate::types::misc::{Loc, ObjectId};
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

/// Allocate a new object list.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_new:33-51`.
pub fn object_list_new() -> Option<ObjectList> {
    let mut entries = Vec::new();
    entries.try_reserve_exact(ObjectList::MAX_ENTRIES).ok()?;
    entries.resize(ObjectList::MAX_ENTRIES, ObjectListEntry::default());
    Some(ObjectList {
        entries,
        ..ObjectList::default()
    })
}
/// Free an object list.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_free:56-67`.
pub fn object_list_free(list: Option<ObjectList>) {
    drop(list);
}
/// Tear down the object list module.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_finalize:85-88`.
pub fn object_list_finalize(game_state: &mut GameState) {
    object_list_free(game_state.object_list_subwindow.take());
}
/// Return a common object list instance.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_shared_instance:93-100`.
pub fn object_list_shared_instance(game_state: &mut GameState) -> Option<&mut ObjectList> {
    if game_state.object_list_subwindow.is_none() {
        game_state.object_list_subwindow = object_list_new();
    }
    game_state.object_list_subwindow.as_mut()
}
/// Zero out the contents of an object list.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_reset:117-131`.
pub fn object_list_reset(list: Option<&mut ObjectList>) {
    if let Some(list) = list.filter(|list| list.entries.capacity() != 0) {
        list.entries.fill(ObjectListEntry::default());
        *list = ObjectList {
            entries: std::mem::take(&mut list.entries),
            ..ObjectList::default()
        };
    }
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
    let (Some(list), Some(live_id), Some(known_id)) = (list, game_state.cave, player.cave) else {
        return;
    };
    // A default list has no entry allocation, corresponding to C's null entries.
    if list.entries.capacity() == 0 {
        return;
    }
    let Some(known) = game_state.chunk(known_id) else {
        return;
    };
    if game_state.chunk(live_id).is_none() {
        return;
    }
    let object_max = known.obj_max;
    let origin = player.grid;
    let mut empty_entries = list
        .entries
        .iter_mut()
        .filter(|entry| entry.object.is_none());
    for id in (1..object_max).map(ObjectId) {
        let known = game_state.chunk(known_id).expect("the remembered chunk");
        let Some(object) = known
            .object(id)
            .filter(|object| object.grid != Loc::default() && object.kind.is_some())
        else {
            continue;
        };
        let grid = object.grid;
        let live = game_state.chunk(live_id).expect("the chunk in play");
        let Some(base) = live.object(ObjectId(object.oidx)) else {
            continue;
        };
        if square(live, base.grid).is_none() || square(known, base.grid).is_none() {
            continue;
        }
        let section = if projectable(
            game_data,
            game_state,
            player,
            live_id,
            origin,
            grid,
            PROJECT_NONE,
        ) || grid == origin
        {
            ObjectListSection::Los
        } else {
            ObjectListSection::NoLos
        };
        let base_grid = base.grid;
        let money = tval_is_money(Some(base));
        let count = if object.kind == base.kind {
            u16::from(object.number)
        } else {
            1
        };

        // The ignore path observes the live item's grid before either filter
        // and can update remembered terrain or advance the hallucination RNG.
        // `src/obj-list.c:object_list_should_ignore_object:136-150` (static).
        if !unseen_items_on_grid(game_data, game_state, player, rng, base_grid) {
            let live = game_state.chunk(live_id).expect("the observed chunk");
            let object = game_state
                .chunk(known_id)
                .and_then(|known| known.object(id));
            if ignore_known_item_ok(game_data, live, game_state, Some(player), object) {
                continue;
            }
        }
        if money {
            continue;
        }
        let Some(entry) = empty_entries.next() else {
            return;
        };
        // A newly accepted item always gets an empty entry, so the first
        // offset is already the distance recorded for this entry.
        *entry = ObjectListEntry {
            object: Some(id),
            dx: (grid.x - origin.x) as i16,
            dy: (grid.y - origin.y) as i16,
            ..ObjectListEntry::default()
        };
        entry.count[section as usize] = count;
    }

    for entry in list.entries.iter().filter(|entry| entry.object.is_some()) {
        for (index, &count) in entry.count.iter().enumerate() {
            list.total_entries[index] =
                list.total_entries[index].wrapping_add(u16::from(count > 0));
            list.total_objects[index] = list.total_objects[index].wrapping_add(count);
        }
        list.distinct_entries = list.distinct_entries.wrapping_add(1);
    }
    list.creation_turn = game_state.turn;
    list.sorted = false;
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
    let (Some(live_id), Some(known_id)) = (game_state.cave, player.cave) else {
        return 1;
    };
    let resolve = |entry: &ObjectListEntry| {
        let live = game_state.chunk(live_id)?;
        let known = game_state.chunk(known_id)?;
        let id = ObjectId(known.object(entry.object?)?.oidx);
        let grid = live.object(id)?.grid;
        square(live, grid)?;
        square(known, grid)?;
        Some((id, grid))
    };
    let (Some((a_id, a_grid)), Some((b_id, b_grid))) = (resolve(a), resolve(b)) else {
        return 1;
    };

    // compare_items observes both grids left to right before comparing the
    // objects. These observations can update memory and advance the RNG.
    let a_unseen = unseen_items_on_grid(game_data, game_state, player, rng, a_grid);
    let b_unseen = unseen_items_on_grid(game_data, game_state, player, rng, b_grid);
    let mut observations = [a_unseen, b_unseen].into_iter();
    let live = game_state.chunk(live_id).expect("the observed chunk");
    let known = game_state.chunk(known_id).expect("the remembered chunk");
    let a_object = live.object(a_id);
    let b_object = live.object(b_id);
    let a_known = a_object.and_then(|object| known.object(object.known?));
    let b_known = b_object.and_then(|object| known.object(object.known?));
    let result = compare_items(game_data, a_object, b_object, a_known, b_known, &mut |_| {
        observations.next().expect("an observation for each object")
    });
    if result != 0 {
        return result;
    }

    // `src/obj-list.c:object_list_distance_compare:257-270` (static).
    let distance =
        |entry: &ObjectListEntry| i64::from(entry.dy).pow(2) + i64::from(entry.dx).pow(2);
    distance(a).cmp(&distance(b)) as i32
}

/// Sort the object list with the given sort function.
/// Rust ownership signature.
/// Port of `src/obj-list.c:object_list_sort:297-315`.
pub fn object_list_sort(
    list: Option<&mut ObjectList>,
    compare: &mut dyn FnMut(&ObjectListEntry, &ObjectListEntry) -> i32,
) {
    let Some(list) = list else { return };
    if list.sorted || list.distinct_entries <= 1 {
        return;
    }
    let Some(entries) = list.entries.get_mut(..usize::from(list.distinct_entries)) else {
        return;
    };
    let mut scratch = vec![ObjectListEntry::default(); entries.len()];
    sort_list_entries(entries, &mut scratch, compare);
    list.sorted = true;
}

// Match the pinned glibc qsort traversal through `src/z-util.c:sort:2040-2044`
// for C object-list records. The comparator can have observable side effects.
fn sort_list_entries(
    entries: &mut [ObjectListEntry],
    scratch: &mut [ObjectListEntry],
    compare: &mut dyn FnMut(&ObjectListEntry, &ObjectListEntry) -> i32,
) {
    if entries.len() <= 1 {
        return;
    }
    let middle = entries.len() / 2;
    let (left, right) = entries.split_at_mut(middle);
    let (left_scratch, right_scratch) = scratch.split_at_mut(middle);
    sort_list_entries(left, left_scratch, compare);
    sort_list_entries(right, right_scratch, compare);

    let (mut front_left, mut front_right) = (0, 0);
    while front_left < left.len() && front_right < right.len() {
        let output = &mut scratch[front_left + front_right];
        if compare(&left[front_left], &right[front_right]) <= 0 {
            *output = left[front_left];
            front_left += 1;
        } else {
            *output = right[front_right];
            front_right += 1;
        }
    }
    let (left_tail, right_tail) =
        scratch[front_left + front_right..].split_at_mut(left.len() - front_left);
    left_tail.copy_from_slice(&left[front_left..]);
    right_tail.copy_from_slice(&right[front_right..]);
    entries.copy_from_slice(scratch);
}

// BEGIN GENERATED SIGNATURE STUBS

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
