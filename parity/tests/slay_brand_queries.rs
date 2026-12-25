//! Check modifier-set queries against numeric IDs from the pinned object capture.

mod common;

use std::ffi::CString;

use angband::data::gamedata::{GameData, GameSeeds};
use angband::obj::slays::{
    append_brand, append_slay, brand_count, copy_brands, copy_slays, slay_count,
};
use angband::types::state::Paths;
use angband_parity::json::JsonValue;
use angband_parity::reference::VectorFile;
use common::{repository_root, TempDir};

fn selected_ids(case: &JsonValue, field: &str) -> Vec<usize> {
    case.get(field)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|value| match value {
            JsonValue::Number(text) => text.parse().expect("modifier ID in the capture"),
            _ => panic!("expected numeric modifier ID in {field}"),
        })
        .collect()
}

fn check_modifier_ids(
    data: &GameData,
    cases: &[&JsonValue],
    field: &str,
    table_size: usize,
    count: impl Fn(&GameData, &[bool]) -> i32,
    copy: impl Fn(&GameData, &mut Vec<bool>, Option<&[bool]>),
    append: impl Fn(&GameData, &mut Vec<bool>, i32) -> bool,
) -> usize {
    let mut populated = 0;
    for case in cases {
        let ids = selected_ids(case, field);
        populated += usize::from(!ids.is_empty());
        let mut expected = vec![false; table_size];
        let mut inserted = Vec::new();
        for &id in &ids {
            assert_ne!(id, 0, "reserved selector in {field}");
            assert!(id < table_size, "out-of-range selector {id} in {field}");
            assert!(!expected[id], "duplicate selector {id} in {field}");
            expected[id] = true;
            assert!(append(data, &mut inserted, id as i32), "{field} {ids:?}");
        }
        // Each recorded set is already normalized in the C capture.
        let mut copied = Vec::new();
        copy(data, &mut copied, Some(&expected));
        assert_eq!(copied, expected, "{field} {ids:?}");
        assert_eq!(count(data, &expected), ids.len() as i32, "{field} {ids:?}");
        if !ids.is_empty() {
            assert_eq!(inserted, expected, "{field} {ids:?}");
        }
    }
    populated
}

#[test]
fn actual_and_known_modifier_ids_agree_with_the_object_capture() {
    let root = repository_root();
    let user = TempDir::new("slay-brand-queries");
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
    let vector =
        VectorFile::load(&root.join("parity/reference/objects/vec-flags.json.xz")).unwrap();
    let cases: Vec<_> = vector
        .value
        .get("cases")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case.get("available") != Some(&JsonValue::Bool(false)))
        .collect();
    assert_eq!(vector.case_count, 2605);
    assert_eq!(cases.len(), 2604);

    for (field, populated) in [("brands", 224), ("known_brands", 56)] {
        assert_eq!(
            check_modifier_ids(
                &data,
                &cases,
                field,
                data.brands.len(),
                brand_count,
                copy_brands,
                append_brand
            ),
            populated
        );
    }
    for (field, populated) in [("slays", 332), ("known_slays", 83)] {
        assert_eq!(
            check_modifier_ids(
                &data,
                &cases,
                field,
                data.slays.len(),
                slay_count,
                copy_slays,
                append_slay
            ),
            populated
        );
    }
}
