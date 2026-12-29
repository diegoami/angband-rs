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

#[test]
fn awareness_and_companions_match_oracle_text_and_colors() {
    use angband::base::bitflag::flag_on;
    use angband::base::textblock::textblock_attrs;
    use angband::list::mon_race_flags::{RF_FEMALE, RF_GROUP_AI, RF_MALE};
    use angband::mon::lore::{lore_append_awareness, lore_append_friends, monster_flags_known};
    use angband::mon::types::{MonsterFriendsBaseId, MonsterFriendsId, MonsterLore};
    use angband::types::misc::RF_SIZE;

    fn decode_hex(encoded: &str) -> Vec<u8> {
        if encoded == "-" {
            return Vec::new();
        }
        assert_eq!(encoded.len() % 2, 0);
        (0..encoded.len())
            .step_by(2)
            .map(|offset| u8::from_str_radix(&encoded[offset..offset + 2], 16).unwrap())
            .collect()
    }

    let mut lines = include_str!("fixtures/monster-lore-phrases.tsv").lines();
    assert_eq!(
        lines.next(),
        Some("sleep\thearing\tsex\tsleep_known\tcompanions\tgroup_known\ttext_hex\tattrs_hex")
    );
    let rows: Vec<_> = lines.collect();
    assert_eq!(rows.len(), 53);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [sleep, hearing, sex, sleep_known, companions, group_known, text_hex, attrs_hex] =
            fields.as_slice()
        else {
            panic!("bad oracle row {row:?}");
        };
        let sex: u8 = sex.parse().unwrap();
        let companions: u8 = companions.parse().unwrap();
        let mut race = MonsterRace {
            sleep: sleep.parse().unwrap(),
            hearing: hearing.parse().unwrap(),
            friends: (companions & 1 != 0).then_some(MonsterFriendsId(0)),
            friends_base: (companions & 2 != 0).then_some(MonsterFriendsBaseId(0)),
            ..MonsterRace::default()
        };
        if sex & 1 != 0 {
            flag_on(&mut race.flags, RF_SIZE, RF_MALE);
        }
        if sex & 2 != 0 {
            flag_on(&mut race.flags, RF_SIZE, RF_FEMALE);
        }
        flag_on(&mut race.flags, RF_SIZE, RF_GROUP_AI);
        let mut lore = MonsterLore {
            sleep_known: *sleep_known == "1",
            ..MonsterLore::default()
        };
        if *group_known == "1" {
            flag_on(&mut lore.flags, RF_SIZE, RF_GROUP_AI);
        }

        let mut known = [0; RF_SIZE];
        monster_flags_known(Some(&lore), Some(&race), &mut known);
        let mut block = textblock_new();
        lore_append_awareness(Some(&mut block), Some(&race), Some(&lore), &mut known);
        lore_append_friends(Some(&mut block), Some(&race), Some(&lore), &mut known);

        let expected = decode_hex(text_hex);
        let text = textblock_text(&block);
        let len = text.iter().position(|&ch| ch == 0).unwrap();
        let actual: Vec<_> = text[..len]
            .iter()
            .map(|&ch| u8::try_from(ch).unwrap())
            .collect();
        assert_eq!(actual, expected, "text for {row:?}");
        assert_eq!(
            textblock_attrs(&block)[..len],
            decode_hex(attrs_hex),
            "colors for {row:?}"
        );
    }
}
