//! Compare each initialized ego allocation row with the pinned C table.

mod common;

use angband::data::gamedata::{GameData, GameSeeds};
use angband::data::init::cleanup_angband;
use angband::types::state::Paths;
use angband_parity::json::JsonValue;
use angband_parity::reference::{DataFile, DataKind};
use common::cave_capture::{number, object};
use common::{repository_root, TempDir};
use std::ffi::CString;

#[test]
fn initialized_ego_allocation_rows_match_in_order() {
    let root = repository_root();
    let user = TempDir::new("after-init-ego-allocations");
    let mut paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).expect("pinned data");
    let kind = DataKind::AfterInit;
    let reference = DataFile::load(
        kind,
        &root.join("parity/reference/data").join(kind.filename()),
    )
    .expect("the pinned after-init dump");
    let table: Vec<_> = reference
        .records
        .iter()
        .filter(|row| row.get("table").and_then(JsonValue::as_str) == Some("alloc_ego_table"))
        .collect();
    let (summary, rows) = table.split_first().expect("ego allocation summary");
    assert_eq!(
        summary.get("record").and_then(JsonValue::as_str),
        Some("table")
    );
    assert_eq!(summary.get("count"), Some(&number(106)));
    assert_eq!(rows.len(), 106);
    assert_eq!(state.ego_allocations.len(), rows.len());

    for (index, (row, entry)) in rows.iter().zip(&state.ego_allocations).enumerate() {
        assert_eq!(row.get("record").and_then(JsonValue::as_str), Some("entry"));
        assert_eq!(row.get("index"), Some(&number(index as i64)));
        let fields = object(vec![
            ("index", number(i64::from(entry.ego.0))),
            ("level", number(i64::from(entry.min_depth))),
            ("prob1", number(i64::from(entry.base_weight))),
            ("prob2", number(i64::from(entry.base_weight))),
            ("prob3", number(i64::from(entry.base_weight))),
        ]);
        assert_eq!(
            row.get("fields"),
            Some(&fields),
            "ego allocation row {index}"
        );
    }

    cleanup_angband(&mut paths, &mut data, &mut Default::default(), &mut state);
    assert!(state.ego_allocations.is_empty());
}
