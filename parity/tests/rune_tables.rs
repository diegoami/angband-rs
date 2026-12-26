mod common;

use angband::base::quark::quark_str;
use angband::data::gamedata::{GameData, GameSeeds};
use angband::data::init::cleanup_angband;
use angband::obj::knowledge::{max_runes, rune_name, rune_note, rune_set_note, rune_variety};
use angband::types::state::Paths;
use angband_parity::json::JsonValue;
use angband_parity::reference::{DataFile, DataKind};
use common::{repository_root, TempDir};
use std::ffi::CString;

#[test]
fn loaded_runes_match_the_after_init_capture() {
    let root = repository_root();
    let user = TempDir::new("rune-tables");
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
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let kind = DataKind::AfterInit;
    let reference = DataFile::load(
        kind,
        &root.join("parity/reference/data").join(kind.filename()),
    )
    .unwrap();
    let mut runes = reference
        .records
        .iter()
        .filter(|row| row.get("table").and_then(JsonValue::as_str) == Some("runes"));
    let summary = runes.next().expect("rune table summary");
    assert_eq!(
        summary.get("count"),
        Some(&JsonValue::Number(max_runes(&state).to_string()))
    );
    for (index, row) in runes.enumerate() {
        let fields = row.get("fields").expect("rune fields");
        let variety = rune_variety(&state, index) as i32;
        let note = rune_note(&state, index);
        let name = rune_name(&state, index).expect("rune name");
        assert_eq!(
            fields.get("variety"),
            Some(&JsonValue::Number(variety.to_string())),
            "rune {index}"
        );
        assert_eq!(
            fields.get("note"),
            Some(&JsonValue::Number(note.to_string())),
            "rune {index}"
        );
        assert_eq!(
            fields.get("name").and_then(JsonValue::as_str),
            Some(name.to_str().unwrap()),
            "rune {index}"
        );
    }

    let inscription = c"test inscription";
    rune_set_note(&mut state, 0, Some(inscription));
    rune_set_note(&mut state, 1, Some(inscription));
    let note = rune_note(&state, 0);
    assert_eq!(quark_str(&state.quarks, note), Some(inscription));
    assert_eq!(rune_note(&state, 1), note);
    rune_set_note(&mut state, 0, None);
    assert_eq!(rune_note(&state, 0), 0);
    assert_eq!(rune_note(&state, 1), note);

    cleanup_angband(&mut paths, &mut data, &mut Default::default(), &mut state);
    assert_eq!(max_runes(&state), 0);
}
