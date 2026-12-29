use std::collections::BTreeSet;
use std::ffi::CString;

use angband::base::rand::{rand_state_init, Rng};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::mon_spells::{RSF_MAX, RSF_NONE};
use angband::mon::spell::{breath_dam, mon_spell_is_innate, mon_spell_lore_damage};
use angband::mon::types::{MonsterBlow, MonsterRace};
use angband::types::misc::RandomValue;

mod common;

#[test]
fn spell_lore_damage_and_rng_match_the_pinned_catalogues() {
    let user = common::TempDir::new("m6-spell-lore-damage");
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
    let synthetic = MonsterRace {
        avg_hp: 9000,
        spell_power: 112,
        level: 52,
        blow: (0..i32::from(data.constants.mon_blows_max))
            .map(|index| MonsterBlow {
                dice: RandomValue {
                    base: 1 + index,
                    dice: 1 + index,
                    sides: 4 + index,
                    m_bonus: index,
                },
                ..MonsterBlow::default()
            })
            .collect(),
        ..MonsterRace::default()
    };
    let mut rng = Rng::default();
    rand_state_init(&mut rng, 0x62fa_68ef);
    rng.rand_quick = false;
    let mut valid = BTreeSet::new();
    let mut invalid = BTreeSet::new();
    let rows = include_str!("fixtures/monster-lore-damage.tsv").lines();
    assert_eq!(rows.clone().count(), 1466);
    for row in rows {
        let (kind, fields) = row.split_once('\t').unwrap();
        let values: Vec<i32> = fields
            .split('\t')
            .map(|field| field.parse().unwrap())
            .collect();
        match (kind, values.as_slice()) {
            ("spell", &[race_id, index, known, innate, expected, next]) => {
                let race = if race_id == 0 {
                    &synthetic
                } else {
                    &data.monsters.records[race_id as usize]
                };
                if index > RSF_NONE && index < RSF_MAX {
                    valid.insert(index);
                } else {
                    invalid.insert(index);
                }
                assert_eq!(mon_spell_is_innate(index), innate != 0, "{row}");
                assert_eq!(
                    mon_spell_lore_damage(&data, &mut rng, index, Some(race), known != 0),
                    expected,
                    "{row}"
                );
                assert_eq!(rng.randint0(100_000), next, "RNG after {row}");
            }
            ("breath", &[projection, hp, expected]) => {
                assert_eq!(breath_dam(&data, projection, hp), expected, "{row}");
            }
            _ => panic!("invalid C oracle row {row:?}"),
        }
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
