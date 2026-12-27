//! Replay the description fields of the synthetic monster presentation capture.

use std::ffi::CStr;
use std::path::Path;

use angband::base::bitflag::flag_on;
use angband::list::mon_temp_flags::MFLAG_VISIBLE;
use angband::mon::desc::monster_desc;
use angband::mon::types::{Monster, MonsterRace, MFLAG_SIZE};
use angband::types::misc::MonsterRaceId;
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};

#[test]
fn synthetic_descriptions_match_the_captured_fields() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("reference/character/vec-mondesc.json.xz");
    let vector = VectorFile::load(&path).unwrap();
    assert_eq!(vector.name, "vec-mondesc");
    assert_eq!(vector.case_count, 20);
    assert_eq!(
        build_engine_pin(&vector.value).unwrap(),
        angband::ENGINE_PIN
    );

    let races = [MonsterRace {
        name: Some(c"unit, fixture".to_owned()),
        ..MonsterRace::default()
    }];

    for case in vector.value.get("cases").unwrap().as_array().unwrap() {
        let name = case.get("name").unwrap().as_str().unwrap();
        let JsonValue::Number(mode) = case.get("mode").unwrap() else {
            panic!("{name} has no numeric mode");
        };
        let JsonValue::Bool(visible) = case.get("visible").unwrap() else {
            panic!("{name} has no boolean visibility");
        };
        let mut mon = Monster {
            race: Some(MonsterRaceId(0)),
            ..Monster::default()
        };
        if *visible {
            flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        }

        let mut desc = [0; 80];
        monster_desc(
            &races,
            true,
            &mut desc,
            80,
            Some(&mon),
            mode.parse().unwrap(),
        );
        let bytes = CStr::from_bytes_until_nul(&desc).unwrap().to_bytes();
        let includes_fixture = bytes
            .windows(b"fixture".len())
            .any(|window| window == b"fixture");
        let starts_uppercase = bytes.first().is_some_and(u8::is_ascii_uppercase);
        let ends_comma = bytes.ends_with(b",");
        for (field, actual) in [
            (
                "description_bytes",
                JsonValue::Number(bytes.len().to_string()),
            ),
            ("includes_fixture_name", JsonValue::Bool(includes_fixture)),
            ("starts_uppercase", JsonValue::Bool(starts_uppercase)),
            ("ends_comma", JsonValue::Bool(ends_comma)),
        ] {
            assert_eq!(case.get(field), Some(&actual), "{name} {field}");
        }
    }
}
