//! Replay every numeric predicate in the synthetic monster query capture.

use std::path::Path;

use angband::base::bitflag::flag_on;
use angband::list::mon_race_flags::{
    RF_INVISIBLE, RF_NONLIVING, RF_PASS_WALL, RF_UNDEAD, RF_UNIQUE,
};
use angband::list::mon_temp_flags::{MFLAG_CAMOUFLAGE, MFLAG_VISIBLE};
use angband::mon::predicate::{
    monster_is_invisible, monster_is_living, monster_is_nonliving, monster_is_obvious,
    monster_is_undead, monster_is_unique, monster_is_visible, monster_passes_walls,
};
use angband::mon::types::{Monster, MonsterRace, MFLAG_SIZE, RF_SIZE};
use angband::types::misc::MonsterRaceId;
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};

#[test]
fn monster_queries_match_all_predicate_vectors() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("reference/character/vec-monutil.json.xz");
    let vector = VectorFile::load(&path).unwrap();
    assert_eq!(vector.name, "vec-monutil");
    assert_eq!(vector.case_count, 32);
    assert_eq!(
        build_engine_pin(&vector.value).unwrap(),
        angband::ENGINE_PIN
    );

    let cases = vector.value.get("cases").unwrap().as_array().unwrap();
    let flags = [
        RF_UNDEAD,
        RF_NONLIVING,
        RF_INVISIBLE,
        RF_PASS_WALL,
        RF_UNIQUE,
    ];
    for (mask, case) in cases.iter().enumerate() {
        assert_eq!(
            case.get("input_mask"),
            Some(&JsonValue::Number(mask.to_string()))
        );
        let mut race = MonsterRace::default();
        for (index, flag) in flags.into_iter().enumerate() {
            if mask & (1 << index) != 0 {
                flag_on(&mut race.flags, RF_SIZE, flag);
            }
        }
        let races = [race];
        let mut mon = Monster {
            race: Some(MonsterRaceId(0)),
            ..Monster::default()
        };
        if mask & 1 != 0 {
            flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        }
        if mask & 2 != 0 {
            flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
        }
        let actual = [
            monster_is_undead(&races, Some(&mon)),
            monster_is_nonliving(&races, Some(&mon)),
            monster_is_living(&races, Some(&mon)),
            monster_is_invisible(&races, Some(&mon)),
            monster_passes_walls(&races, Some(&mon)),
            monster_is_unique(&races, Some(&mon)),
            monster_is_visible(Some(&mon)),
            monster_is_obvious(Some(&mon)),
        ]
        .map(|value| JsonValue::Number(i32::from(value).to_string()));
        assert_eq!(
            case.get("predicates").unwrap().as_array().unwrap(),
            &actual,
            "input mask {mask:#07b}"
        );
    }
}
