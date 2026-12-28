use std::collections::BTreeSet;
use std::ffi::CString;

use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::mon_spells::{RSF_MAX, RSF_NONE};
use angband::mon::spell::mon_spell_lore_description;
use angband::mon::types::MonsterRace;

mod common;

#[test]
fn loaded_spell_descriptions_match_the_pinned_thresholds() {
    let user = common::TempDir::new("m6-spell-lore");
    let paths = Paths {
        gamedata: CString::new(
            common::repository_root()
                .join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut lines = include_str!("fixtures/monster-spell-lore.tsv").lines();
    assert_eq!(lines.next(), Some("spell\tpower\ttext_hex"));
    let rows: Vec<_> = lines.collect();
    assert_eq!(rows.len(), 225);
    let mut valid = BTreeSet::new();
    let mut invalid = BTreeSet::new();
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [index, power, expected] = fields.as_slice() else {
            panic!("bad oracle row {row:?}");
        };
        let index: i32 = index.parse().unwrap();
        let race = MonsterRace {
            spell_power: power.parse().unwrap(),
            ..MonsterRace::default()
        };
        let actual = mon_spell_lore_description(&data, index, Some(&race));
        if index > RSF_NONE && index < RSF_MAX {
            valid.insert(index);
        } else {
            invalid.insert(index);
        }
        let expected = if *expected == "-" {
            None
        } else if *expected == "=" {
            Some(Vec::new())
        } else {
            assert_eq!(expected.len() % 2, 0);
            Some(
                (0..expected.len())
                    .step_by(2)
                    .map(|offset| u8::from_str_radix(&expected[offset..offset + 2], 16).unwrap())
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(
            actual.map(|text| text.to_bytes()),
            expected.as_deref(),
            "{row}"
        );
    }
    assert_eq!(invalid, BTreeSet::from([-1, RSF_NONE, RSF_MAX]));
    assert_eq!(
        valid,
        data.monster_spells
            .records
            .iter()
            .map(|spell| i32::from(spell.index))
            .collect()
    );
}
