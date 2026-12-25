//! Replay the numeric curse-table operations recorded by the pinned oracle.

mod common;

use angband::base::rand::{rand_state_init, Rng};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::obj::curse::{
    append_artifact_curse, append_object_curse, copy_curses, curses_are_equal, lookup_curse,
    modify_weight_for_curse, remove_object_curse,
};
use angband::obj::types::{Artifact, Object};
use angband::types::state::{EventBus, Messages, Paths};
use angband_parity::json::JsonValue;
use angband_parity::reference::VectorFile;
use common::{repository_root, TempDir};
use std::ffi::CString;

fn number(value: &JsonValue) -> i32 {
    match value {
        JsonValue::Number(text) => text.parse().expect("an integer in the capture"),
        _ => panic!("expected a numeric capture field"),
    }
}

fn field<'a>(record: &'a JsonValue, key: &str) -> &'a JsonValue {
    record
        .get(key)
        .unwrap_or_else(|| panic!("missing curse field {key}"))
}

fn check_curses(object: &Object, case: &JsonValue, key: &str, name: &str) {
    let active: Vec<_> = object
        .curses
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, curse)| curse.power != 0)
        .map(|(index, curse)| [index as i32, curse.power, curse.timeout])
        .collect();
    let expected: Vec<_> = field(case, key)
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            let tuple = entry.as_array().unwrap();
            assert_eq!(tuple.len(), 3);
            [number(&tuple[0]), number(&tuple[1]), number(&tuple[2])]
        })
        .collect();
    assert_eq!(active, expected, "{name} {key}");
}

fn check_property(data: &GameData, rng: &mut Rng, case: &JsonValue, name: &str) {
    let index = number(field(case, "curse"));
    let curse = &data.curses.records[index as usize];
    let mut foiled = Object {
        flags: curse.conflict_flags,
        ..Object::default()
    };
    let accepted = append_object_curse(data, rng, Some(&mut foiled), index, 20);
    assert_eq!(
        field(case, "accepted_with_conflict_flags"),
        &JsonValue::Bool(accepted),
        "{name}"
    );
    assert_eq!(
        lookup_curse(data, curse.name.as_deref()),
        number(field(case, "lookup")),
        "{name}"
    );
    let weights = field(case, "weights").as_array().unwrap();
    assert_eq!(weights.len(), 4);
    for pair in weights {
        let pair = pair.as_array().unwrap();
        assert_eq!(pair.len(), 2);
        let input = i16::try_from(number(&pair[0])).unwrap();
        assert_eq!(
            i32::from(modify_weight_for_curse(data, index, input)),
            number(&pair[1]),
            "{name} weight {input}"
        );
    }
}

fn check_pair(data: &GameData, rng: &mut Rng, case: &JsonValue, name: &str) {
    let first = number(field(case, "first"));
    let second = number(field(case, "second"));
    let mut object = Object::default();
    let mut artifact = Artifact::default();
    let mut copied = Object::default();

    let initial = append_object_curse(data, rng, Some(&mut object), first, 20);
    let added = append_object_curse(data, rng, Some(&mut object), second, 30);
    let lower = append_object_curse(data, rng, Some(&mut object), first, 10);
    let art_initial = append_artifact_curse(data, Some(&mut artifact), first, 20);
    let art_added = append_artifact_curse(data, Some(&mut artifact), second, 30);
    let template = (!artifact.curses.is_empty()).then_some(artifact.curses.as_slice());
    copy_curses(data, rng, Some(&mut copied), template);
    for (key, actual) in [
        ("initial", initial),
        ("added", added),
        ("lower", lower),
        ("artifact_initial", art_initial),
        ("artifact_added", art_added),
        (
            "equal_to_artifact_copy",
            curses_are_equal(data, Some(&object), Some(&copied)),
        ),
    ] {
        assert_eq!(field(case, key), &JsonValue::Bool(actual), "{name} {key}");
    }
    check_curses(&object, case, "object", name);
    check_curses(&copied, case, "artifact_copy", name);

    let removed = remove_object_curse(
        data,
        &mut Messages::default(),
        &mut EventBus::default(),
        Some(&mut object),
        first,
        false,
    );
    assert_eq!(
        field(case, "removed_first"),
        &JsonValue::Bool(removed),
        "{name}"
    );
    check_curses(&object, case, "remaining", name);
}

#[test]
fn curse_operations_match_all_pinned_cases() {
    let root = repository_root();
    let vector =
        VectorFile::load(&root.join("parity/reference/objects/vec-curse.json.xz")).unwrap();
    let fixture = field(&vector.value, "fixture");
    assert_eq!(vector.name, "vec-curse");
    assert_eq!(vector.case_count, 756);
    assert_eq!(field(fixture, "boundary").as_str(), Some("after-init"));
    let user = TempDir::new("curse-vector");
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
    let flavor = number(field(fixture, "flavor_seed")) as u32;
    let (data, _) =
        GameData::load(&paths, GameSeeds { flavor, randart: 0 }).expect("pinned game data");
    let seed = number(field(fixture, "rng_seed")) as u32;
    let mut rng = Rng::default();
    rng.rand_value = seed;
    rand_state_init(&mut rng, seed);
    rng.rand_quick = false;

    let mut property_cases = 0;
    let mut pair_cases = 0;
    for case in field(&vector.value, "cases").as_array().unwrap() {
        let name = field(case, "name").as_str().unwrap();
        match field(case, "operation").as_str().unwrap() {
            "properties" => {
                check_property(&data, &mut rng, case, name);
                property_cases += 1;
            }
            "pair" => {
                check_pair(&data, &mut rng, case, name);
                pair_cases += 1;
            }
            operation => panic!("unknown curse operation {operation}"),
        }
    }
    assert_eq!((property_cases, pair_cases), (27, 729));
}
