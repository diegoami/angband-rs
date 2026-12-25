//! Check modifier-set queries against numeric IDs from the pinned object capture.

mod common;

use std::ffi::CString;

use angband::base::bitflag::flag_on;
use angband::data::gamedata::{GameData, GameSeeds};
use angband::list::options::OPT_BIRTH_PERCENT_DAMAGE;
use angband::mon::types::{Monster, MonsterBase, MonsterRace, RF_SIZE};
use angband::obj::slays::{
    append_brand, append_slay, brand_count, copy_brands, copy_slays, get_monster_brand_multiplier,
    improve_attack_modifier, player_has_temporary_brand, player_has_temporary_slay,
    same_monsters_slain, slay_count,
};
use angband::obj::types::Object;
use angband::player::types::Player;
use angband::types::misc::{MonsterBaseId, MonsterRaceId};
use angband::types::state::Paths;
use angband_parity::json::JsonValue;
use angband_parity::reference::VectorFile;
use common::{repository_root, TempDir};

fn selected_ids(case: &JsonValue, field: &str) -> Vec<usize> {
    case.get(field)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|value| match value {
            JsonValue::Number(text) => text.parse().expect("modifier ID in the capture"),
            _ => panic!("expected numeric modifier ID in {field}"),
        })
        .collect()
}

fn check_modifier_ids(
    data: &GameData,
    cases: &[&JsonValue],
    field: &str,
    table_size: usize,
    count: impl Fn(&GameData, &[bool]) -> i32,
    copy: impl Fn(&GameData, &mut Vec<bool>, Option<&[bool]>),
    append: impl Fn(&GameData, &mut Vec<bool>, i32) -> bool,
) -> usize {
    let mut populated = 0;
    for case in cases {
        let ids = selected_ids(case, field);
        populated += usize::from(!ids.is_empty());
        let mut expected = vec![false; table_size];
        let mut inserted = Vec::new();
        for &id in &ids {
            assert_ne!(id, 0, "reserved selector in {field}");
            assert!(id < table_size, "out-of-range selector {id} in {field}");
            assert!(!expected[id], "duplicate selector {id} in {field}");
            expected[id] = true;
            assert!(append(data, &mut inserted, id as i32), "{field} {ids:?}");
        }
        // Each recorded set is already normalized in the C capture.
        let mut copied = Vec::new();
        copy(data, &mut copied, Some(&expected));
        assert_eq!(copied, expected, "{field} {ids:?}");
        assert_eq!(count(data, &expected), ids.len() as i32, "{field} {ids:?}");
        if !ids.is_empty() {
            assert_eq!(inserted, expected, "{field} {ids:?}");
        }
    }
    populated
}

fn check_loaded_identity_and_timing(data: &GameData) {
    for (left, first) in data.slays.iter().enumerate() {
        for (right, second) in data.slays.iter().enumerate() {
            assert_eq!(
                same_monsters_slain(data, left as i32, right as i32),
                first.race_flag == second.race_flag && first.base == second.base,
                "slays {left} and {right}",
            );
        }
    }

    let effects = &data.timed_effects.records;
    let mut player = Player {
        timed: vec![0; effects.len()],
        ..Player::default()
    };
    for active in std::iter::once(None).chain(effects.iter().enumerate().map(Some)) {
        if let Some((index, _)) = active {
            player.timed[index] = 4;
        }
        let expected = active.map(|(_, record)| (record.temp_brand, record.temp_slay));
        for id in 1..data.brands.len() as i32 {
            assert_eq!(
                player_has_temporary_brand(data, Some(&player), id),
                expected.is_some_and(|(brand, _)| id == brand),
                "temporary brand {id} with active effect {:?}",
                active.map(|(index, _)| index),
            );
        }
        for id in 1..data.slays.len() as i32 {
            assert_eq!(
                player_has_temporary_slay(data, Some(&player), id),
                expected.is_some_and(|(_, slay)| id == slay),
                "temporary slay {id} with active effect {:?}",
                active.map(|(index, _)| index),
            );
        }
        if let Some((index, _)) = active {
            player.timed[index] = 0;
        }
    }
}

fn check_loaded_brand_multipliers(data: &mut GameData, monster: &Monster) {
    let race_id = monster.race.unwrap().0 as usize;
    for (id, brand) in data.brands.iter().enumerate().skip(1) {
        data.monsters.records[race_id].flags.fill(0);
        for vulnerable in [false, true] {
            if vulnerable {
                if brand.vuln_flag == 0 {
                    continue;
                }
                flag_on(
                    &mut data.monsters.records[race_id].flags,
                    RF_SIZE,
                    brand.vuln_flag,
                );
            }
            let expected = if vulnerable {
                [2 * brand.multiplier, 2 * brand.o_multiplier - 10]
            } else {
                [brand.multiplier, brand.o_multiplier]
            };
            for (percent, expected) in [(false, expected[0]), (true, expected[1])] {
                assert_eq!(
                    get_monster_brand_multiplier(data, Some(monster), Some(brand), percent),
                    expected,
                    "brand {id}, vulnerable {vulnerable}, percentage damage {percent}",
                );
            }
        }
    }
    data.monsters.records[race_id].flags.fill(0);
}

fn check_loaded_pairs(data: &GameData, monster: &Monster) {
    let candidates: Vec<_> = (1..data.brands.len())
        .map(|id| (id, 0))
        .chain((1..data.slays.len()).map(|id| (0, id)))
        .collect();
    let mut player = Player::default();
    for percent in [false, true] {
        player.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize] = percent;
        let score = |id: usize| {
            if id == 0 {
                return 0;
            }
            let brand = &data.brands[id];
            if percent {
                brand.o_multiplier
            } else {
                brand.multiplier
            }
        };
        for (position, &first) in candidates.iter().enumerate() {
            for &second in &candidates[position..] {
                let mut object = Object {
                    brands: vec![false; data.brands.len()],
                    slays: vec![false; data.slays.len()],
                    ..Object::default()
                };
                for (brand, slay) in [first, second] {
                    object.brands[brand] = brand != 0;
                    object.slays[slay] = slay != 0;
                }
                // The neutral race has a base and no slay flags, and its base has no name.
                let first_score = score(first.0);
                let second_score = score(second.0);
                let expected = if second_score > first_score && second_score > 1 {
                    second.0
                } else if first_score > 1 {
                    first.0
                } else {
                    0
                };
                let (mut brand, mut slay) = (0, 0);
                let mut verb = [0; 20];
                improve_attack_modifier(
                    data,
                    Some(&player),
                    Some(&object),
                    Some(monster),
                    Some(&mut brand),
                    Some(&mut slay),
                    &mut verb,
                    false,
                );
                assert_eq!(
                    (brand, slay),
                    (expected as i32, 0),
                    "{first:?} and {second:?}, percentage damage {percent}"
                );
            }
        }
    }
}

#[test]
fn modifier_queries_agree_with_the_object_capture_and_loaded_tables() {
    let root = repository_root();
    let user = TempDir::new("slay-brand-queries");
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
    let (mut data, _) = GameData::load(
        &paths,
        GameSeeds {
            flavor: 1,
            randart: 0,
        },
    )
    .expect("pinned data");
    let vector =
        VectorFile::load(&root.join("parity/reference/objects/vec-flags.json.xz")).unwrap();
    let cases: Vec<_> = vector
        .value
        .get("cases")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case.get("available") != Some(&JsonValue::Bool(false)))
        .collect();
    assert_eq!(vector.case_count, 2605);
    assert_eq!(cases.len(), 2604);

    for (field, populated) in [("brands", 224), ("known_brands", 56)] {
        assert_eq!(
            check_modifier_ids(
                &data,
                &cases,
                field,
                data.brands.len(),
                brand_count,
                copy_brands,
                append_brand
            ),
            populated
        );
    }
    for (field, populated) in [("slays", 332), ("known_slays", 83)] {
        assert_eq!(
            check_modifier_ids(
                &data,
                &cases,
                field,
                data.slays.len(),
                slay_count,
                copy_slays,
                append_slay
            ),
            populated
        );
    }

    check_loaded_identity_and_timing(&data);
    let race = MonsterRaceId(data.monsters.records.len() as u32);
    let base = MonsterBaseId(data.monster_bases.len() as u32);
    data.monster_bases.push(MonsterBase::default());
    data.monsters.records.push(MonsterRace {
        base: Some(base),
        ..MonsterRace::default()
    });
    let monster = Monster {
        race: Some(race),
        ..Monster::default()
    };
    check_loaded_brand_multipliers(&mut data, &monster);
    check_loaded_pairs(&data, &monster);
}
