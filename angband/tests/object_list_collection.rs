//! Synthetic list collection and observation cases shared with pinned C.

use angband::base::bitflag::flag_on;
use angband::base::rand::Rng;
use angband::cave::cave_new;
use angband::list::player_timed::{TMD_COUNT, TMD_IMAGE};
use angband::list::square_flags::SQUARE_SEEN;
use angband::list::terrain::{FEAT_FLOOR, FEAT_GRANITE};
use angband::list::terrain_flags::{TF_PASSABLE, TF_PROJECT};
use angband::list::tvals::{TV_FLASK, TV_GOLD};
use angband::obj::list::{
    object_list_collect, object_list_finalize, object_list_free, object_list_init, object_list_new,
    object_list_reset, object_list_shared_instance, ObjectList, ObjectListEntry,
};
use angband::obj::pile::pile_insert_end;
use angband::obj::types::{Object, ObjectKind, OBJ_NOTICE_IGNORE, OBJ_NOTICE_IMAGINED};
use angband::player::types::{ChunkId, Player};
use angband::types::cave::{Feature, SQUARE_SIZE, TF_SIZE};
use angband::types::misc::{Loc, ObjectId, ObjectKindId};
use angband::types::state::{GameData, GameState};

const SIDE: i32 = 9;
const MAX_INDEX: u16 = 14;
const SEED: u32 = 321;
const TURN: i32 = 1_234;
const ACTUAL_KIND: u32 = 1;
const GOLD_KIND: u32 = 2;
const UNSEEN_ITEM: u32 = 3;
const UNSEEN_GOLD: u32 = 4;
const ORIGIN: Loc = loc(3, 3);
const REACHABLE: Loc = loc(3, 1);
const BLOCKED: Loc = loc(5, 3);
const CURRENCY: Loc = loc(1, 1);
const IGNORED: Loc = loc(1, 2);
const UNSEEN: Loc = loc(3, 5);
const LIVE_ORPHAN: Loc = loc(0, 0);
const REMEMBERED_ORPHAN: Loc = loc(2, 1);
const LATER_ITEM: Loc = loc(6, 6);
const HELD_ITEM_LIVE_GRID: Loc = loc(2, 6);
const END_SLOT_GRID: Loc = loc(7, 7);
const ZERO_COUNT: Loc = loc(2, 4);
const OBSERVED_GRIDS: [Loc; 12] = [
    CURRENCY,
    IGNORED,
    UNSEEN,
    LIVE_ORPHAN,
    REMEMBERED_ORPHAN,
    LATER_ITEM,
    HELD_ITEM_LIVE_GRID,
    END_SLOT_GRID,
    REACHABLE,
    ORIGIN,
    BLOCKED,
    ZERO_COUNT,
];

const fn loc(x: i32, y: i32) -> Loc {
    Loc { x, y }
}

fn object(kind: u32, real_slot: u16, grid: Loc, number: u8, notice: u8) -> Object {
    Object {
        kind: Some(ObjectKindId(kind)),
        tval: tval(kind) as u8,
        oidx: real_slot,
        grid,
        number,
        notice,
        ..Object::default()
    }
}

fn tval(kind: u32) -> i32 {
    match kind {
        GOLD_KIND | UNSEEN_GOLD => TV_GOLD,
        _ => TV_FLASK,
    }
}

struct Fixture {
    data: GameData,
    state: GameState,
    actor: Player,
    remembered: ChunkId,
    rng: Rng,
}

impl Fixture {
    fn new(hallucinating: bool, unignoring: bool) -> Self {
        let mut data = GameData {
            features: vec![Feature::default(); FEAT_GRANITE as usize + 1],
            ..GameData::default()
        };
        data.constants.max_range = 18;
        for flag in [TF_PASSABLE, TF_PROJECT] {
            flag_on(&mut data.features[FEAT_FLOOR as usize].flags, TF_SIZE, flag);
        }
        data.object_kinds.records = (0..5)
            .map(|kidx| ObjectKind {
                kidx,
                tval: tval(kidx),
                ..ObjectKind::default()
            })
            .collect();
        data.artifacts.unknown_item_kind = Some(ObjectKindId(UNSEEN_ITEM));
        data.artifacts.unknown_gold_kind = Some(ObjectKindId(UNSEEN_GOLD));

        let mut state = GameState {
            turn: TURN,
            ..GameState::default()
        };
        let live = cave_new(&data, &mut state, SIDE, SIDE).unwrap();
        let remembered = cave_new(&data, &mut state, SIDE, SIDE).unwrap();
        state.cave = Some(live);
        let actual = state.chunk_mut(live).unwrap();
        actual.obj_max = MAX_INDEX;
        for cell in actual.squares.iter_mut().flatten() {
            cell.feat = FEAT_FLOOR as u8;
            flag_on(&mut cell.info, SQUARE_SIZE, SQUARE_SEEN);
        }
        actual.squares[3][4].feat = FEAT_GRANITE as u8;
        state.chunk_mut(remembered).unwrap().obj_max = MAX_INDEX;

        for (remembered_slot, mut real, memory) in [
            (
                1,
                object(ACTUAL_KIND, 1, ORIGIN, 9, 0),
                object(ACTUAL_KIND, 1, ORIGIN, 3, 0),
            ),
            (
                2,
                object(ACTUAL_KIND, 12, REACHABLE, 22, 0),
                object(ACTUAL_KIND, 12, REACHABLE, 5, 0),
            ),
            (
                3,
                object(ACTUAL_KIND, 3, BLOCKED, 2, 0),
                object(ACTUAL_KIND, 3, BLOCKED, 2, 0),
            ),
            (
                4,
                object(GOLD_KIND, 4, CURRENCY, 8, 0),
                object(UNSEEN_GOLD, 4, CURRENCY, 8, 0),
            ),
            (
                5,
                object(ACTUAL_KIND, 5, IGNORED, 7, 0),
                object(ACTUAL_KIND, 5, IGNORED, 7, OBJ_NOTICE_IGNORE as u8),
            ),
            (
                6,
                object(ACTUAL_KIND, 6, UNSEEN, 9, 0),
                object(UNSEEN_ITEM, 6, UNSEEN, 9, OBJ_NOTICE_IGNORE as u8),
            ),
            (
                7,
                object(ACTUAL_KIND, 7, UNSEEN, 4, 0),
                object(ACTUAL_KIND, 7, UNSEEN, 4, OBJ_NOTICE_IGNORE as u8),
            ),
            (
                8,
                object(ACTUAL_KIND, 8, LIVE_ORPHAN, 7, 0),
                object(
                    ACTUAL_KIND,
                    8,
                    REMEMBERED_ORPHAN,
                    7,
                    OBJ_NOTICE_IMAGINED as u8,
                ),
            ),
            (
                9,
                object(ACTUAL_KIND, 9, HELD_ITEM_LIVE_GRID, 1, 0),
                object(ACTUAL_KIND, 9, LIVE_ORPHAN, 1, 0),
            ),
            (
                10,
                object(ACTUAL_KIND, 10, LATER_ITEM, 6, 0),
                object(ACTUAL_KIND, 10, LATER_ITEM, 6, 0),
            ),
            (
                11,
                object(ACTUAL_KIND, 11, ZERO_COUNT, 1, 0),
                object(ACTUAL_KIND, 11, ZERO_COUNT, 0, 0),
            ),
            (
                14,
                object(ACTUAL_KIND, 14, END_SLOT_GRID, 1, 0),
                object(ACTUAL_KIND, 14, END_SLOT_GRID, 1, 0),
            ),
        ] {
            let base_id = real.oidx;
            assert_eq!(memory.oidx, base_id);
            real.known = Some(ObjectId(remembered_slot));
            for (chunk_id, id, object) in
                [(live, base_id, real), (remembered, remembered_slot, memory)]
            {
                let chunk = state.chunk_mut(chunk_id).unwrap();
                let grid = object.grid;
                chunk.objects[usize::from(id)] = Some(object);
                if grid != LIVE_ORPHAN {
                    pile_insert_end(
                        &mut chunk.objects,
                        &mut chunk.squares[grid.y as usize][grid.x as usize].obj,
                        ObjectId(id),
                    );
                }
            }
        }
        let mut actor = Player {
            grid: ORIGIN,
            cave: Some(remembered),
            timed: vec![0; TMD_COUNT],
            unignoring: u8::from(unignoring),
            ..Player::default()
        };
        actor.timed[TMD_IMAGE as usize] = i16::from(hallucinating);
        let mut rng = Rng::default();
        rng.rand_value = SEED;
        Self {
            data,
            state,
            actor,
            remembered,
            rng,
        }
    }

    fn collect(&mut self, list: &mut ObjectList) -> u16 {
        object_list_collect(
            &self.data,
            &mut self.state,
            &self.actor,
            &mut self.rng,
            Some(list),
        );
        let known = self.state.chunk(self.remembered).unwrap();
        OBSERVED_GRIDS
            .iter()
            .enumerate()
            .fold(0, |mask, (index, grid)| {
                let observed =
                    known.squares[grid.y as usize][grid.x as usize].feat == FEAT_FLOOR as u8;
                mask | (u16::from(observed) << index)
            })
    }
}

fn with_capacity(capacity: usize) -> ObjectList {
    let mut list = object_list_new().unwrap();
    list.entries.truncate(capacity);
    list.sorted = true;
    list
}

fn report(label: &str, list: &ObjectList, observations: u16, rng: &Rng) {
    print!(
        "object-list {label} {} {} {}:{} {}:{} {} {} {observations}",
        list.distinct_entries,
        list.creation_turn,
        list.total_entries[0],
        list.total_entries[1],
        list.total_objects[0],
        list.total_objects[1],
        u8::from(list.sorted),
        rng.rand_value,
    );
    for entry in &list.entries {
        if let Some(id) = entry.object {
            print!(
                " {}:{}:{}:{}:{}",
                id.0, entry.count[0], entry.count[1], entry.dx, entry.dy
            );
        } else {
            print!(" _");
        }
    }
    println!();
}

const fn entry(id: u16, count: [u16; 2], dx: i16, dy: i16) -> ObjectListEntry {
    ObjectListEntry {
        object: Some(ObjectId(id)),
        count,
        dx,
        dy,
    }
}

const ACCEPTED: [ObjectListEntry; 8] = [
    entry(1, [3, 0], 0, 0),
    entry(2, [5, 0], 0, -2),
    entry(3, [0, 2], 2, 0),
    entry(6, [1, 0], 0, 2),
    entry(7, [4, 0], 0, 2),
    entry(8, [7, 0], -1, -2),
    entry(10, [6, 0], 3, 3),
    entry(11, [0, 0], -1, 1),
];

#[test]
fn collects_remembered_slots_in_order_with_sections_and_observations() {
    for (label, hallucinating, expected_rng) in [
        ("complete", false, SEED),
        ("hallucinating", true, 4_084_007_199),
    ] {
        let mut fixture = Fixture::new(hallucinating, false);
        let mut list = with_capacity(12);
        let observations = fixture.collect(&mut list);
        report(label, &list, observations, &fixture.rng);
        assert_eq!(&list.entries[..ACCEPTED.len()], &ACCEPTED);
        assert!(list.entries[ACCEPTED.len()..]
            .iter()
            .all(|entry| entry.object.is_none()));
        assert_eq!(
            (list.distinct_entries, list.creation_turn, list.sorted),
            (8, TURN, false)
        );
        assert_eq!(list.total_entries, [6, 1]);
        assert_eq!(list.total_objects, [26, 2]);
        assert_eq!(observations, 3887);
        assert_eq!(fixture.rng.rand_value, expected_rng);
    }
}

#[test]
fn full_lists_observe_the_overflow_item_without_finishing_metadata() {
    for (label, capacity, expected_observations, expected_rng) in [
        ("full", 3, 1799, 1_768_516_547),
        ("zero-capacity", 0, 512, SEED),
    ] {
        let mut fixture = Fixture::new(true, false);
        let mut list = with_capacity(capacity);
        list.creation_turn = 77;
        list.distinct_entries = 19;
        list.total_entries = [8, 9];
        list.total_objects = [10, 11];
        let observations = fixture.collect(&mut list);
        report(label, &list, observations, &fixture.rng);
        assert_eq!(&list.entries, &ACCEPTED[..capacity]);
        assert_eq!(
            (list.distinct_entries, list.creation_turn, list.sorted),
            (19, 77, true)
        );
        assert_eq!(list.total_entries, [8, 9]);
        assert_eq!(list.total_objects, [10, 11]);
        assert_eq!(observations, expected_observations);
        assert_eq!(fixture.rng.rand_value, expected_rng);
    }
}

#[test]
fn list_without_entry_storage_leaves_metadata_and_terrain_alone() {
    let mut fixture = Fixture::new(true, false);
    let mut list = ObjectList {
        creation_turn: 77,
        distinct_entries: 19,
        total_entries: [8, 9],
        total_objects: [10, 11],
        sorted: true,
        ..ObjectList::default()
    };
    object_list_reset(Some(&mut list));
    let observations = fixture.collect(&mut list);
    report("absent-storage", &list, observations, &fixture.rng);
    assert_eq!(
        (list.distinct_entries, list.creation_turn, list.sorted),
        (19, 77, true)
    );
    assert_eq!(list.total_entries, [8, 9]);
    assert_eq!(list.total_objects, [10, 11]);
    assert_eq!(observations, 0);
    assert_eq!(fixture.rng.rand_value, SEED);
}

#[test]
fn retains_entries_uses_open_slots_and_accumulates_wrapping_totals() {
    let mut fixture = Fixture::new(false, false);
    let mut list = with_capacity(12);
    let retained = entry(1, [u16::MAX, 9], -8, 11);
    list.entries[1] = retained;
    list.total_entries = [u16::MAX, 10];
    list.total_objects = [u16::MAX, 11];
    list.distinct_entries = u16::MAX;
    let observations = fixture.collect(&mut list);
    report("retained", &list, observations, &fixture.rng);
    assert_eq!(list.entries[0], ACCEPTED[0]);
    assert_eq!(list.entries[1], retained);
    assert_eq!(&list.entries[2..9], &ACCEPTED[1..]);
    assert_eq!(list.distinct_entries, 8);
    assert_eq!(list.total_entries, [6, 12]);
    assert_eq!(list.total_objects, [24, 22]);
}

#[test]
fn unignore_can_admit_marked_items_and_keeps_currency_out() {
    let mut fixture = Fixture::new(false, true);
    let mut list = with_capacity(12);
    let observations = fixture.collect(&mut list);
    report("unignoring", &list, observations, &fixture.rng);
    assert_eq!(&list.entries[..3], &ACCEPTED[..3]);
    assert_eq!(list.entries[3], entry(5, [7, 0], -2, -1));
    assert_eq!(&list.entries[4..9], &ACCEPTED[3..]);
    assert_eq!(list.total_objects, [33, 2]);
}

#[test]
fn owns_and_resets_the_shared_list() {
    let mut state = GameState::default();
    object_list_init(&mut state);
    let shared = object_list_shared_instance(&mut state).unwrap();
    assert_eq!(shared.entries.len(), ObjectList::MAX_ENTRIES);
    let entries_ptr = shared.entries.as_ptr();
    shared.entries[3] = ACCEPTED[0];
    shared.creation_turn = TURN;
    shared.distinct_entries = 1;
    shared.total_entries = [1, 2];
    shared.total_objects = [3, 4];
    shared.sorted = true;
    let shared = object_list_shared_instance(&mut state).unwrap();
    let same_storage = shared.entries.as_ptr() == entries_ptr;
    let reused = shared.entries[3] == ACCEPTED[0];
    object_list_reset(Some(shared));
    let reset = shared
        .entries
        .iter()
        .all(|entry| *entry == ObjectListEntry::default())
        && shared.total_entries == [0, 0]
        && shared.total_objects == [0, 0]
        && shared.distinct_entries == 0
        && shared.creation_turn == 0
        && !shared.sorted;
    println!(
        "object-list lifecycle {} {} {} {}",
        shared.entries.len(),
        u8::from(same_storage),
        u8::from(reused),
        u8::from(reset)
    );
    assert!(same_storage && reused && reset);
    assert_eq!(shared.entries.as_ptr(), entries_ptr);
    object_list_finalize(&mut state);
    assert!(state.object_list_subwindow.is_none());
    object_list_finalize(&mut state);
    assert!(object_list_shared_instance(&mut state).is_some());
    object_list_reset(None);
    object_list_free(None);
}
