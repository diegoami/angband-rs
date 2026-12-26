//! Ordered comparator and map observations shared with the pinned C fixture.

use angband::base::bitflag::flag_on;
use angband::base::color::{COLOUR_L_RED, COLOUR_RED, COLOUR_SLATE, COLOUR_VIOLET, COLOUR_WHITE};
use angband::base::rand::Rng;
use angband::cave::cave_new;
use angband::list::player_timed::{TMD_COUNT, TMD_IMAGE};
use angband::list::square_flags::SQUARE_SEEN;
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::list::tvals::{TV_FLASK, TV_GOLD, TV_HARD_ARMOR, TV_POTION};
use angband::obj::list::{
    object_list_entry_line_attribute, object_list_format_name, object_list_sort,
    object_list_standard_compare, ObjectList, ObjectListEntry,
};
use angband::obj::types::{ArtifactId, Object, ObjectKind};
use angband::player::types::{ChunkId, Player};
use angband::types::cave::{Feature, SQUARE_SIZE};
use angband::types::misc::{Loc, ObjectId, ObjectKindId};
use angband::types::state::{GameData, GameState};
use std::ffi::CStr;

const SIDE: i32 = 9;
const LAST_REAL_SLOT: u16 = 17;
const NORMAL: u32 = 1;
const UNAWARE: u32 = 2;
const WORTHLESS: u32 = 3;
const UNSEEN_ITEM: u32 = 4;
const UNSEEN_GOLD: u32 = 5;
const OFFSETS: [(i16, i16); 6] = [(0, 1), (3, 2), (4, 1), (-1, 2), (5, 5), (2, 2)];

fn report_list(label: &str, list: &ObjectList) {
    print!("object-list-sort list-{label} {}", u8::from(list.sorted));
    for entry in &list.entries {
        print!(" {}:{}:{}", entry.count[0], entry.dx, entry.dy);
    }
    println!();
}

fn callback_sort(label: &str, keys: &[i16], sorted: bool) {
    let mut list = ObjectList {
        entries: keys
            .iter()
            .enumerate()
            .map(|(index, &dx)| ObjectListEntry {
                count: [index as u16 + 1, 0],
                dx,
                dy: -(index as i16),
                ..ObjectListEntry::default()
            })
            .chain(std::iter::once(ObjectListEntry {
                count: [999, 0],
                dx: -100,
                dy: 100,
                ..ObjectListEntry::default()
            }))
            .collect(),
        distinct_entries: keys.len() as u16,
        sorted,
        ..ObjectList::default()
    };
    let mut visits = 0;
    object_list_sort(Some(&mut list), &mut |a, b| {
        let result = a.dx.cmp(&b.dx) as i32;
        println!(
            "object-list-sort trace-{label} {visits} {} {} {result}",
            a.count[0], b.count[0]
        );
        visits += 1;
        result
    });
    assert_eq!(list.sorted, sorted || keys.len() > 1);
    assert_eq!(list.entries[keys.len()].count[0], 999);
    assert_eq!(visits == 0, sorted || keys.len() <= 1);
    if list.sorted && !sorted {
        assert!(list.entries[..keys.len()]
            .windows(2)
            .all(|pair| { (pair[0].dx, pair[0].count[0]) < (pair[1].dx, pair[1].count[0]) }));
    }
    report_list(label, &list);
}

struct Fixture {
    data: GameData,
    state: GameState,
    actor: Player,
    remembered: ChunkId,
    rng: Rng,
}

impl Fixture {
    fn new() -> Self {
        let mut data = GameData {
            features: vec![Feature::default(); FEAT_PERM as usize + 1],
            ..GameData::default()
        };
        data.object_kinds.records = (0..=UNSEEN_GOLD)
            .map(|kidx| ObjectKind {
                kidx,
                tval: match kidx {
                    WORTHLESS => TV_POTION,
                    UNSEEN_GOLD => TV_GOLD,
                    _ => TV_FLASK,
                },
                cost: i32::from(kidx != WORTHLESS),
                aware: kidx != UNAWARE,
                ..ObjectKind::default()
            })
            .collect();
        data.artifacts.unknown_item_kind = Some(ObjectKindId(UNSEEN_ITEM));
        data.artifacts.unknown_gold_kind = Some(ObjectKindId(UNSEEN_GOLD));

        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, SIDE, SIDE).unwrap();
        let remembered = cave_new(&data, &mut state, SIDE, SIDE).unwrap();
        state.cave = Some(live);
        let chunk = state.chunk_mut(live).unwrap();
        chunk.obj_max = LAST_REAL_SLOT;
        for cell in chunk.squares.iter_mut().flatten() {
            cell.feat = FEAT_FLOOR as u8;
            flag_on(&mut cell.info, SQUARE_SIZE, SQUARE_SEEN);
        }
        let known = state.chunk_mut(remembered).unwrap();
        known.obj_max = LAST_REAL_SLOT;
        // The first hallucination roll succeeds from seed zero. A remembered
        // permanent wall cannot use that roll to skip the second draw.
        known.squares[1][2].feat = FEAT_PERM as u8;

        for index in 1..=7 {
            let id = ObjectId(index);
            let real_id = ObjectId(index + 10);
            let actual_kind = match index {
                2 => UNAWARE,
                6 => WORTHLESS,
                _ => NORMAL,
            };
            let known_kind = if index == 1 { UNSEEN_ITEM } else { actual_kind };
            let artifact = (index == 5).then_some(ArtifactId(1));
            let x = i32::from(index);
            let grid = Loc { x, y: 1 };
            let known_grid = Loc {
                x,
                y: if index == 1 { 1 } else { 2 },
            };
            let object = |kind, grid| Object {
                kind: Some(ObjectKindId(kind)),
                tval: data.object_kinds.records[kind as usize].tval as u8,
                grid,
                oidx: real_id.0,
                number: 1,
                artifact,
                ..Object::default()
            };
            let known = state.chunk_mut(remembered).unwrap();
            known.objects[usize::from(index)] = Some(object(known_kind, known_grid));
            known.squares[known_grid.y as usize][usize::from(index)].obj = Some(id);
            // Slot 7 is a remembered record whose live object has vanished.
            if index != 7 {
                let live = state.chunk_mut(live).unwrap();
                live.objects[usize::from(real_id.0)] = Some(Object {
                    known: Some(id),
                    ..object(actual_kind, grid)
                });
                live.squares[1][usize::from(index)].obj = Some(real_id);
            }
        }
        let mut actor = Player {
            cave: Some(remembered),
            timed: vec![0; TMD_COUNT],
            ..Player::default()
        };
        actor.timed[TMD_IMAGE as usize] = 1;
        Self {
            data,
            state,
            actor,
            remembered,
            rng: Rng::default(),
        }
    }

    fn observed(&self) -> u32 {
        let row = &self.state.chunk(self.remembered).unwrap().squares[1];
        (1..=6).fold(0, |mask, x| {
            mask | (u32::from(row[x].feat == FEAT_FLOOR as u8) << (x - 1))
        })
    }

    fn compare(&mut self, a: &ObjectListEntry, b: &ObjectListEntry) -> i32 {
        object_list_standard_compare(
            &self.data,
            &mut self.state,
            &self.actor,
            &mut self.rng,
            a,
            b,
        )
    }
}

fn entry(index: u16) -> ObjectListEntry {
    let (dx, dy) = OFFSETS
        .get(usize::from(index - 1))
        .copied()
        .unwrap_or_default();
    ObjectListEntry {
        object: Some(ObjectId(index)),
        count: [index, 0],
        dx,
        dy,
    }
}

fn standard_comparison(label: &str, a: ObjectListEntry, b: ObjectListEntry) -> (i32, u32, u32) {
    let mut fixture = Fixture::new();
    let result = fixture.compare(&a, &b);
    let after = fixture.rng.rand_value;
    let observed = fixture.observed();
    println!("object-list-sort compare-{label} {result} {after} {observed}");
    (result, after, observed)
}

fn standard_sort() {
    let mut fixture = Fixture::new();
    let mut list = ObjectList {
        entries: (1..=6).map(entry).collect(),
        distinct_entries: 6,
        ..ObjectList::default()
    };
    let mut visits = Vec::new();
    object_list_sort(Some(&mut list), &mut |a, b| {
        let before = fixture.rng.rand_value;
        let result = fixture.compare(a, b);
        let ordinal = visits.len();
        visits.push((a.count[0], b.count[0]));
        println!(
            "object-list-sort map-visit {ordinal} {} {} {result} {before} {} {}",
            a.count[0],
            b.count[0],
            fixture.rng.rand_value,
            fixture.observed()
        );
        result
    });
    // Keep an ordered C trace in the regular Rust test so a change in traversal
    // is caught even when the companion fixture is not run.
    assert_eq!(
        visits,
        [
            (2, 3),
            (1, 2),
            (1, 3),
            (5, 6),
            (4, 5),
            (4, 6),
            (2, 5),
            (2, 4),
            (3, 4),
            (3, 6),
            (1, 6)
        ]
    );
    assert_eq!(
        list.entries
            .iter()
            .map(|entry| entry.count[0])
            .collect::<Vec<_>>(),
        [5, 2, 4, 3, 6, 1]
    );
    assert_eq!(fixture.rng.rand_value, 3_939_628_324);
    assert_eq!(fixture.observed(), 63);
    report_list("standard", &list);
}

#[test]
fn list_entry_attributes_observe_live_squares_before_classification() {
    for (index, expected, after) in [
        (1, COLOUR_RED, 12_345),
        (2, COLOUR_L_RED, 3_554_416_254),
        (3, COLOUR_WHITE, 12_345),
        (5, COLOUR_VIOLET, 12_345),
        (6, COLOUR_SLATE, 12_345),
    ] {
        let mut f = Fixture::new();
        let attribute = object_list_entry_line_attribute(
            &f.data,
            &mut f.state,
            &f.actor,
            &mut f.rng,
            Some(&entry(index)),
        );
        println!(
            "object-list-display attribute-{index} {attribute} {} {}",
            f.rng.rand_value,
            f.observed()
        );
        assert_eq!(attribute, expected);
        assert_eq!(f.rng.rand_value, after);
        assert_eq!(f.observed(), 1 << (index - 1));
    }

    let mut f = Fixture::new();
    for entry in [None, Some(entry(7))] {
        assert_eq!(
            object_list_entry_line_attribute(
                &f.data,
                &mut f.state,
                &f.actor,
                &mut f.rng,
                entry.as_ref()
            ),
            COLOUR_WHITE
        );
    }
    assert_eq!(f.rng.rand_value, 0);
    assert_eq!(f.observed(), 0);
}

#[test]
fn list_entry_names_use_section_counts_and_bounded_prefixes() {
    let mut f = Fixture::new();
    f.data.object_kinds.records[NORMAL as usize].name = Some(c"& Sample Flask~".into());
    f.actor.grid = Loc { x: 3, y: 2 };
    let mut entry = entry(3);
    entry.count = [1, 1234];
    for (case, size, expected) in [
        ("article", 24, &b"  a Sample Flask"[..]),
        ("distant-count", 24, &b"123 Sample Flasks"[..]),
        ("short-buffer", 9, &b"123 Samp"[..]),
        ("singular-armor", 24, &b"    Sample Guard"[..]),
    ] {
        if case == "distant-count" {
            f.actor.grid = Loc { x: 1, y: 2 };
        } else if case == "singular-armor" {
            f.actor.grid = Loc { x: 3, y: 2 };
            let kind = &mut f.data.object_kinds.records[NORMAL as usize];
            kind.name = Some(c"Sample Guard~".into());
            kind.tval = TV_HARD_ARMOR;
            let live = f.state.cave.unwrap();
            for (chunk, slot) in [(live, 13), (f.remembered, 3)] {
                f.state.chunk_mut(chunk).unwrap().objects[slot]
                    .as_mut()
                    .unwrap()
                    .tval = TV_HARD_ARMOR as u8;
            }
        }
        let mut buffer = [b'?'; 24];
        object_list_format_name(
            &mut f.data,
            &f.state,
            &f.actor,
            Some(&entry),
            &mut buffer,
            size,
        );
        let bytes = CStr::from_bytes_until_nul(&buffer).unwrap().to_bytes();
        print!("object-list-display name-{case} ");
        for byte in bytes {
            print!("{byte:02x}");
        }
        println!();
        assert_eq!(bytes, expected);
        assert_eq!(&buffer[size..], &[b'?'; 24][size..]);
    }
    assert!(f.data.object_kinds.records[NORMAL as usize].everseen);

    let mut buffer = [b'?'; 8];
    object_list_format_name(&mut f.data, &f.state, &f.actor, None, &mut buffer, 8);
    object_list_format_name(
        &mut f.data,
        &f.state,
        &f.actor,
        Some(&entry),
        &mut buffer,
        0,
    );
    assert_eq!(buffer, [b'?'; 8]);
}

#[test]
fn pinned_comparator_trace_and_observations() {
    callback_sort("ascending", &[-3, -2, -1, 0, 1, 2, 3], false);
    callback_sort("reversed", &[7, 6, 5, 4, 3, 2, 1, 0], false);
    callback_sort("equal", &[4; 7], false);
    callback_sort("mixed", &[0, -4, 3, 2, -4, 3, 2, 1, 0], false);
    let large: Vec<i16> = (0..73).map(|i| (i * 13 + 19) % 17 - 8).collect();
    callback_sort("large", &large, false);
    callback_sort("empty", &[], false);
    callback_sort("single", &[1], false);
    callback_sort("sorted", &[3, 2, 1], true);

    object_list_sort(None, &mut |_, _| panic!("a list is absent"));
    let mut unallocated = ObjectList {
        distinct_entries: 2,
        ..ObjectList::default()
    };
    object_list_sort(Some(&mut unallocated), &mut |_, _| {
        panic!("storage is absent")
    });
    assert!(!unallocated.sorted);
    report_list("unallocated", &unallocated);

    assert_eq!(
        standard_comparison("forward", entry(1), entry(2)),
        (1, 2_802_067_423, 3)
    );
    assert_eq!(
        standard_comparison("reverse", entry(2), entry(1)),
        (-1, 3_596_950_572, 3)
    );
    assert_eq!(
        standard_comparison("missing", entry(2), entry(7)),
        (1, 0, 0)
    );
    let (distance, _, _) = standard_comparison("near", entry(3), entry(4));
    assert_eq!(distance, 1);
    let (distance, _, _) = standard_comparison(
        "tie",
        entry(3),
        ObjectListEntry {
            dx: -4,
            dy: -1,
            ..entry(4)
        },
    );
    assert_eq!(distance, 0);
    standard_sort();
}
