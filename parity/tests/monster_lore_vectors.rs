//! Replay the lore fields of the synthetic monster presentation capture.

use std::path::Path;

use angband::base::textblock::{textblock_new, textblock_text};
use angband::mon::lore::lore_append_flavor;
use angband::mon::types::MonsterRace;
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};

#[test]
fn synthetic_lore_matches_the_captured_fields() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("reference/character/vec-mondesc.json.xz");
    let vector = VectorFile::load(&path).unwrap();
    assert_eq!(vector.name, "vec-mondesc");
    assert_eq!(vector.case_count, 20);
    assert_eq!(
        build_engine_pin(&vector.value).unwrap(),
        angband::ENGINE_PIN
    );

    // The oracle appends the same supplied note before iterating display modes.
    let note = c"Synthetic field note.";
    let race = MonsterRace {
        text: Some(note.to_owned()),
        ..MonsterRace::default()
    };
    let mut buffer = textblock_new();
    lore_append_flavor(Some(&mut buffer), Some(&race));
    let text = textblock_text(&buffer);
    let len = text.iter().position(|&ch| ch == 0).unwrap();
    let note: Vec<_> = note
        .to_bytes()
        .iter()
        .map(|&byte| i32::from(byte))
        .collect();
    let includes_note = text[..len].windows(note.len()).any(|window| window == note);
    let len = JsonValue::Number(len.to_string());
    let includes_note = JsonValue::Bool(includes_note);

    for case in vector.value.get("cases").unwrap().as_array().unwrap() {
        let name = case.get("name").unwrap().as_str().unwrap();
        assert_eq!(case.get("lore_chars"), Some(&len), "{name}");
        assert_eq!(
            case.get("includes_fixture_lore"),
            Some(&includes_note),
            "{name}"
        );
    }
}
