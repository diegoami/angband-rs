//! Compare the initialized Rust ignore preferences with the pinned C tables.

mod common;

use angband::data::gamedata::{GameData, GameSeeds};
use angband::obj::ignore::IgnorePolicy;
use angband::types::state::Paths;
use angband_parity::diff::{json_difference_ordered_with, Difference};
use angband_parity::json::JsonValue;
use angband_parity::reference::{DataFile, DataKind};
use common::cave_capture::{number, object, text};
use common::{repository_root, TempDir};
use std::ffi::CString;

const QUALITY_COUNT: usize = 27;
const EGO_PREFERENCE_COUNT: usize = 2_916;

fn table(name: &str, values: impl Iterator<Item = JsonValue>) -> Vec<JsonValue> {
    let values: Vec<_> = values.collect();
    let mut records = vec![object(vec![
        ("record", text("table")),
        ("table", text(name)),
        ("count", number(values.len() as i64)),
    ])];
    records.extend(values.into_iter().enumerate().map(|(index, fields)| {
        object(vec![
            ("record", text("entry")),
            ("table", text(name)),
            ("index", number(index as i64)),
            ("fields", fields),
        ])
    }));
    records
}

// engine/frontend/dump_data.c:dump_ignore_data:3538-3562.
fn ignore_difference(reference: &DataFile, policy: &IgnorePolicy) -> Option<Difference> {
    let mut actual = table(
        "ego_ignore",
        policy
            .ego_ignores
            .iter()
            .enumerate()
            .flat_map(|(ego, row)| {
                row.iter().enumerate().map(move |(category, &ignored)| {
                    object(vec![
                        ("ego", number(ego as i64)),
                        ("type", number(category as i64)),
                        ("ignored", JsonValue::Bool(ignored)),
                    ])
                })
            }),
    );
    actual.extend(table(
        "ignore_level",
        policy
            .quality_levels
            .iter()
            .map(|&level| object(vec![("value", number(i64::from(level)))])),
    ));

    let expected: Vec<_> = reference
        .records
        .iter()
        .filter(|row| {
            matches!(
                row.get("table").and_then(JsonValue::as_str),
                Some("ego_ignore" | "ignore_level")
            )
        })
        .collect();
    assert_eq!(expected.len(), 2 + QUALITY_COUNT + EGO_PREFERENCE_COUNT);
    assert_eq!(
        actual.len(),
        expected.len(),
        "after-init ignore table row count"
    );

    expected
        .into_iter()
        .zip(&actual)
        .find_map(|(expected, actual)| {
            let name = actual.get("table").and_then(JsonValue::as_str).unwrap();
            let path = match actual.get("index") {
                Some(index) => format!("{name}[{}]", index.to_compact_string()),
                None => format!("{name}.summary"),
            };
            json_difference_ordered_with(expected, actual, &path, &|_| false).map(
                |mut difference| {
                    difference.context = "after-init".to_owned();
                    difference
                },
            )
        })
}

#[test]
fn initialized_ignore_tables_match_and_report_a_changed_preference() {
    let root = repository_root();
    let user = TempDir::new("after-init-ignore");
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
    let (data, mut state) = GameData::load(&paths, GameSeeds::default()).expect("pinned data");
    let policy = &mut state.ignore_policy;
    assert_eq!(policy.quality_levels.len(), QUALITY_COUNT);
    assert_eq!(policy.ego_ignores.len(), usize::from(data.constants.e_max));
    assert_eq!(
        policy.ego_ignores.as_flattened().len(),
        EGO_PREFERENCE_COUNT
    );

    let kind = DataKind::AfterInit;
    let reference = DataFile::load(
        kind,
        &root.join("parity/reference/data").join(kind.filename()),
    )
    .expect("the pinned after-init dump");
    if let Some(difference) = ignore_difference(&reference, policy) {
        panic!("{difference}");
    }

    let (ego, category) = (3, 4);
    policy.ego_ignores[ego][category] = true;
    let difference = ignore_difference(&reference, policy).expect("changed ego preference");
    assert_eq!(
        difference,
        Difference::new(
            "after-init",
            format!(
                "ego_ignore[{}].fields.ignored",
                ego * QUALITY_COUNT + category
            ),
            "false",
            "true",
        ),
    );
}
