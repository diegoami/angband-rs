//! Check chest-table helpers against the captured numeric evidence.

mod common;

use std::collections::BTreeMap;
use std::ffi::CString;

use angband::base::rand::{rand_state_init, Rng};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::list::tvals::TV_CHEST;
use angband::obj::chest::{chest_trap_name, pick_chest_traps};
use angband::obj::types::{ChestTrap, Object, ObjectKind};
use angband::types::misc::ObjectKindId;
use angband::types::state::Paths;
use angband_parity::json::JsonValue;
use angband_parity::reference::VectorFile;
use common::{repository_root, TempDir};

fn field(record: &JsonValue, key: &str) -> i32 {
    match record.get(key) {
        Some(JsonValue::Number(text)) => text.parse().expect("an integer in the capture"),
        _ => panic!("missing numeric field {key}"),
    }
}

fn cases(vector: &VectorFile) -> &[JsonValue] {
    vector.value.get("cases").unwrap().as_array().unwrap()
}

fn check_captured_masks(data: &GameData, make: &VectorFile) {
    let traps = &data.chest_traps.records[1..];
    let mut checked = 0;
    for (index, case) in cases(make).iter().enumerate() {
        let object = case.get("object").unwrap();
        if object == &JsonValue::Null || field(object, "tval") != TV_CHEST {
            continue;
        }
        let kind = &data.object_kinds.records[field(object, "kind") as usize];
        assert_eq!((kind.tval, kind.sval), (TV_CHEST, field(object, "sval")));
        let eligible = traps.iter().filter(|trap| trap.level <= kind.level).count();
        let prefix_mask = traps
            .iter()
            .take(eligible.max(1))
            .fold(0, |mask, trap| mask | trap.pval);
        let mask = field(object, "pval");
        let max_picks = match kind.level {
            ..=5 => 1,
            6..=45 => 2,
            _ => 4,
        };
        assert!(mask > 0, "capture case {index} has an empty mask");
        if mask != data.chest_traps.records[0].pval {
            assert_eq!(mask & !prefix_mask, 0, "capture case {index}");
            assert!(mask.count_ones() <= max_picks, "capture case {index}");
        }
        checked += 1;
    }
    assert_eq!(checked, 26);
}

fn check_captured_label_lengths(data: &GameData, descriptions: &VectorFile) {
    let mut groups = BTreeMap::<_, BTreeMap<_, _>>::new();
    let mut chest_rows = 0;
    for case in cases(descriptions) {
        if case.get("source").and_then(JsonValue::as_str) != Some("chest") {
            continue;
        }
        chest_rows += 1;
        if field(case, "knowledge") == 3 {
            let key = (
                field(case, "kind"),
                field(case, "count"),
                field(case, "mode"),
            );
            let previous = groups
                .entry(key)
                .or_default()
                .insert(field(case, "pval"), field(case, "bytes"));
            assert!(previous.is_none());
        }
    }
    assert_eq!(chest_rows, 144);
    assert_eq!(groups.len(), 6);
    for ((kind, _, _), lengths) in groups {
        assert_eq!(lengths.len(), 6);
        let length_base = lengths[&0];
        let mut object = Object {
            kind: Some(ObjectKindId(kind as u32)),
            ..Object::default()
        };
        let label_base = chest_trap_name(data, Some(&object))
            .unwrap()
            .to_bytes()
            .len() as i32;
        // Only the label varies within this fully known group.
        for (pval, length) in lengths {
            object.pval = pval as i16;
            let label = chest_trap_name(data, Some(&object)).unwrap().to_bytes();
            assert_eq!(
                label.len() as i32 - label_base,
                length - length_base,
                "kind {kind}, pval {pval}"
            );
        }
    }
}

#[test]
fn chest_tables_agree_with_the_captured_masks_and_label_lengths() {
    let root = repository_root();
    let user = TempDir::new("chest-table-queries");
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, _) = GameData::load(
        &paths,
        GameSeeds {
            flavor: 1,
            randart: 0,
        },
    )
    .expect("pinned data");
    let references = root.join("parity/reference/objects");
    let make = VectorFile::load(&references.join("vec-make.json.xz")).unwrap();
    let descriptions = VectorFile::load(&references.join("vec-objdesc.json.xz")).unwrap();
    check_captured_masks(&data, &make);
    check_captured_label_lengths(&data, &descriptions);
}

#[test]
fn seeded_selection_matches_the_pinned_c_routine() {
    let mut data = GameData::default();
    // Keep an out-of-order level to distinguish counting the eligible entries
    // and indexing the prefix from selecting only from the eligible entries.
    data.chest_traps.records = [(0, 1), (0, 2), (46, 4), (5, 8), (6, 16), (45, 32), (64, 64)]
        .into_iter()
        .map(|(level, pval)| ChestTrap {
            level,
            pval,
            ..ChestTrap::default()
        })
        .collect();
    let object = Object {
        kind: Some(ObjectKindId(1)),
        ..Object::default()
    };
    // A standalone fixture links pick_chest_traps and Rand_div from the pin.
    // Columns are kind level, WELL seed, selected mask, and final WELL index.
    for (level, seed, mask, index) in [
        (5, 3, 1, 31),    // Lock only.
        (5, 1, 4, 30),    // Selection from the unfiltered prefix.
        (6, 0, 4, 29),    // Second roll misses.
        (6, 38, 2, 28),   // Second pick repeats the first.
        (6, 30, 10, 28),  // Second pick contributes a distinct bit.
        (45, 1, 24, 28),  // Last level without the third roll.
        (46, 0, 8, 28),   // Third roll misses.
        (46, 32, 22, 25), // Third pick hits and fourth roll misses.
        (64, 0, 76, 27),  // Guaranteed second and third picks.
        (64, 32, 46, 26), // Fourth pick contributes a distinct bit.
    ] {
        data.object_kinds.records = vec![
            ObjectKind::default(),
            ObjectKind {
                level,
                ..ObjectKind::default()
            },
        ];
        let mut rng = Rng::default();
        rng.rand_quick = false;
        rand_state_init(&mut rng, seed);
        assert_eq!(
            (pick_chest_traps(&data, &mut rng, &object), rng.state_i),
            (mask, index),
            "level {level}, seed {seed}"
        );
    }
}

#[test]
fn unavailable_kind_leaves_selection_empty_without_a_draw() {
    let data = GameData::default();
    let initial_rng = Rng::default();
    let mut rng = initial_rng.clone();
    for kind in [None, Some(ObjectKindId(1))] {
        let object = Object {
            kind,
            ..Object::default()
        };
        assert_eq!(pick_chest_traps(&data, &mut rng, &object), 0);
    }
    assert_eq!(rng, initial_rng);
    assert!(chest_trap_name(&data, None).is_none());
}
