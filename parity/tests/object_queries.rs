//! Compare object queries with the numeric fields in the pinned captures.

mod common;

use angband::base::bitflag::flag_has;
use angband::data::gamedata::{GameData, GameSeeds};
use angband::list::object_flags::OF_MAX;
use angband::list::tvals::TV_MAX;
use angband::obj::properties::{create_obj_flag_mask, lookup_obj_property};
use angband::obj::tval::{tval_find_idx, tval_find_name, tval_sval_count, tval_sval_list};
use angband::obj::types::{OBJ_PROPERTY_FLAG, OFT_MAX, OF_SIZE};
use angband::types::state::Paths;
use angband_parity::json::JsonValue;
use angband_parity::reference::{DataFile, DataKind, VectorFile};
use common::{repository_root, TempDir};
use std::collections::BTreeSet;
use std::ffi::CString;

fn number(value: &JsonValue) -> i32 {
    match value {
        JsonValue::Number(text) => text.parse().expect("an integer in the capture"),
        _ => panic!("expected a numeric capture field"),
    }
}

fn field(record: &JsonValue, key: &str) -> i32 {
    number(
        record
            .get(key)
            .unwrap_or_else(|| panic!("missing field {key}")),
    )
}

fn table<'a>(dump: &'a DataFile, name: &'static str) -> impl Iterator<Item = &'a JsonValue> + 'a {
    dump.records
        .iter()
        .filter(move |record| record.get("table").and_then(JsonValue::as_str) == Some(name))
        .filter_map(|record| record.get("fields"))
}

fn check_flags(data: &GameData, dump: &DataFile, vector: &VectorFile) {
    let properties: Vec<_> = table(dump, "object_properties")
        .filter(|property| field(property, "type") == OBJ_PROPERTY_FLAG as i32)
        .collect();
    let mut observed = BTreeSet::new();
    let mut populated = 0;
    for case in vector.value.get("cases").unwrap().as_array().unwrap() {
        if case.get("available") == Some(&JsonValue::Bool(false)) {
            continue;
        }
        populated += 1;
        for key in ["flags", "known_flags"] {
            observed.extend(
                case.get(key)
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(number),
            );
        }
    }
    assert_eq!(vector.case_count, 2605);
    assert_eq!(populated, 2604);
    assert_eq!(observed.len(), 34);
    for flag in observed {
        let expected = properties
            .iter()
            .find(|row| field(row, "index") == flag)
            .unwrap();
        let actual = lookup_obj_property(data, OBJ_PROPERTY_FLAG as i32, flag).unwrap();
        assert_eq!(actual.subtype, field(expected, "subtype"), "flag {flag}");
        assert_eq!(actual.id_type, field(expected, "id_type"), "flag {flag}");
    }

    for (by_id, key) in [(false, "subtype"), (true, "id_type")] {
        let selectors: BTreeSet<_> = properties.iter().map(|row| field(row, key)).collect();
        for selector in selectors {
            let expected: BTreeSet<_> = properties
                .iter()
                .filter(|row| field(row, key) == selector)
                .map(|row| field(row, "index"))
                .collect();
            let mut mask = [u8::MAX; OF_SIZE];
            create_obj_flag_mask(data, &mut mask, by_id, &[selector, OFT_MAX as i32]);
            let actual: BTreeSet<_> = (1..OF_MAX)
                .filter(|&flag| flag_has(&mask, OF_SIZE, flag))
                .collect();
            assert_eq!(actual, expected, "{key} {selector}");
        }
    }
}

fn check_allocated_subtypes(data: &GameData, dump: &DataFile, vector: &VectorFile) {
    let kinds: Vec<_> = table(dump, "objects")
        .map(|row| (field(row, "tval"), field(row, "sval")))
        .collect();
    let mut made = 0;
    for case in vector.value.get("cases").unwrap().as_array().unwrap() {
        let requested = field(case, "requested_tval");
        assert_eq!(tval_find_idx(tval_find_name(requested)), requested);
        let object = case.get("object").unwrap();
        if object == &JsonValue::Null {
            continue;
        }
        made += 1;
        let index = usize::try_from(field(object, "kind")).unwrap();
        let captured = (field(object, "tval"), field(object, "sval"));
        assert_eq!(captured, kinds[index], "captured kind {index}");
        let loaded = &data.object_kinds.records[index];
        assert_eq!(captured, (loaded.tval, loaded.sval), "loaded kind {index}");
    }
    assert_eq!(vector.case_count, 1024);
    assert_eq!(made, 920);

    for tval in 0..TV_MAX {
        let expected: Vec<_> = kinds
            .iter()
            .filter_map(|&(kind_tval, sval)| (tval != 0 && kind_tval == tval).then_some(sval))
            .collect();
        let name = tval_find_name(tval);
        assert_eq!(
            tval_sval_count(data, name),
            expected.len() as i32,
            "tval {tval}"
        );
        let mut actual = vec![-1; expected.len() + 1];
        let cap = actual.len() as i32;
        assert_eq!(
            tval_sval_list(data, name, &mut actual, cap),
            expected.len() as i32,
            "tval {tval}"
        );
        assert_eq!(actual.pop(), Some(-1), "tval {tval}");
        assert_eq!(actual, expected, "tval {tval}");
    }
}

#[test]
fn masks_and_subtypes_agree_with_the_object_captures() {
    let root = repository_root();
    let user = TempDir::new("object-queries");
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
    let reference = root.join("parity/reference");
    let dump = DataFile::load(
        DataKind::AfterStoreInit,
        &reference.join("data/data-after-store-init.jsonl"),
    )
    .unwrap();
    let flags = VectorFile::load(&reference.join("objects/vec-flags.json.xz")).unwrap();
    let make = VectorFile::load(&reference.join("objects/vec-make.json.xz")).unwrap();
    check_flags(&data, &dump, &flags);
    check_allocated_subtypes(&data, &dump, &make);
}
