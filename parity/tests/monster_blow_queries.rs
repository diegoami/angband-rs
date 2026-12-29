use std::ffi::CString;

use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::mon::attack::chance_of_monster_hit_base;
use angband::mon::blows::blow_index;
use angband::mon::types::MonsterRace;

mod common;

#[test]
fn monster_blow_queries_match_the_pinned_c_catalog() {
    let user = common::TempDir::new("m6-monster-blow-queries");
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
    let (mut data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut rows = include_str!("fixtures/monster-blow-queries.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("index\tname\tlower_lookup\tlevel\tbase_hit")
    );
    let count = usize::from(data.constants.blow_effects_max);
    for index in 1..count {
        let Some(name) = data.blow_effects[index].name.clone() else {
            continue;
        };
        let lower_name = CString::new(name.to_bytes().to_ascii_lowercase()).unwrap();
        let lookup = blow_index(&mut data, Some(&lower_name));
        assert_eq!(blow_index(&mut data, Some(&name)), lookup);
        for level in [-5, 0, 1, 13, 99] {
            let race = MonsterRace {
                level,
                ..MonsterRace::default()
            };
            let base = chance_of_monster_hit_base(Some(&race), Some(&data.blow_effects[index]));
            let actual = format!(
                "{index}\t{}\t{lookup}\t{level}\t{base}",
                name.to_str().unwrap()
            );
            assert_eq!(rows.next(), Some(actual.as_str()));
        }
    }
    assert_eq!(rows.next(), None);
}
