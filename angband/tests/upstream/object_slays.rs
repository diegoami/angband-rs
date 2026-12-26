//! Exercise the query cases in `src/tests/object/slays.c` with synthetic tables.

#[path = "../common/mod.rs"]
mod common;

use std::cmp::Reverse;
use std::ffi::CStr;
use std::process::ExitCode;

use angband::base::bitflag::flag_on;
use angband::list::mon_race_flags::{RF_HURT_FIRE, RF_IM_COLD, RF_IM_FIRE, RF_ORC, RF_TROLL};
use angband::list::options::OPT_BIRTH_PERCENT_DAMAGE;
use angband::mon::types::{Monster, MonsterBase, MonsterRace, RF_SIZE};
use angband::obj::slays::*;
use angband::obj::types::{Brand, Object, Slay};
use angband::player::types::{Player, TimedEffectData};
use angband::types::misc::{MonsterBaseId, MonsterRaceId};
use angband::types::state::GameData;
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};

fn fixture() -> GameData {
    let brand = |name: &CStr, verb: &CStr, resist, vuln, classic, percent| Brand {
        name: Some(name.to_owned()),
        verb: Some(verb.to_owned()),
        resist_flag: resist,
        vuln_flag: vuln,
        multiplier: classic,
        o_multiplier: percent,
        ..Brand::default()
    };
    let slay = |flag, base: Option<&CStr>, melee: &CStr, ranged: &CStr, classic, percent| Slay {
        name: Some(c"synthetic".to_owned()),
        base: base.map(CStr::to_owned),
        melee_verb: Some(melee.to_owned()),
        range_verb: Some(ranged.to_owned()),
        race_flag: flag,
        multiplier: classic,
        o_multiplier: percent,
        ..Slay::default()
    };
    let mut data = GameData {
        brands: vec![
            Brand::default(),
            brand(c"first", c"buff", RF_IM_FIRE, RF_HURT_FIRE, 2, 22),
            brand(c"first", c"scrub", RF_IM_FIRE, RF_HURT_FIRE, 3, 18),
            brand(c"second", c"brush", RF_IM_COLD, 0, 3, 24),
            brand(c"first", c"rinse", RF_IM_FIRE, RF_HURT_FIRE, 3, 27),
        ],
        slays: vec![
            Slay::default(),
            slay(RF_ORC, None, c"clip", c"clips", 2, 23),
            slay(RF_ORC, None, c"trim", c"trims", 4, 17),
            slay(0, Some(c"third"), c"mark", c"marks", 3, 24),
            slay(RF_TROLL, Some(c"third"), c"tag", c"tags", 5, 28),
            slay(RF_ORC, None, c"tap", c"taps", 4, 19),
        ],
        monster_bases: vec![
            MonsterBase {
                name: Some(c"other".to_owned()),
                ..MonsterBase::default()
            },
            MonsterBase {
                name: Some(c"third".to_owned()),
                ..MonsterBase::default()
            },
        ],
        ..GameData::default()
    };
    data.monsters.records.push(MonsterRace::default());
    for idx in 1..data.brands.len() {
        data.timed_effects.records.push(TimedEffectData {
            temp_brand: idx as i32,
            ..TimedEffectData::default()
        });
    }
    for idx in 1..data.slays.len() {
        data.timed_effects.records.push(TimedEffectData {
            temp_slay: idx as i32,
            ..TimedEffectData::default()
        });
    }
    data
}

fn target(data: &mut GameData, base: Option<u32>, flags: &[i32]) -> Monster {
    let race = &mut data.monsters.records[0];
    race.base = base.map(MonsterBaseId);
    race.flags = [0; RF_SIZE];
    for &flag in flags {
        flag_on(&mut race.flags, RF_SIZE, flag);
    }
    Monster {
        race: Some(MonsterRaceId(0)),
        ..Monster::default()
    }
}

fn selected(len: usize, indexes: &[usize]) -> Vec<bool> {
    (0..len).map(|index| indexes.contains(&index)).collect()
}

fn test_same_monsters_slain(_: &mut (), _: &RunOptions) -> TestResult {
    let data = fixture();
    for left in 0..data.slays.len() as i32 {
        for right in 0..data.slays.len() as i32 {
            let expected =
                left == right || ([1, 2, 5].contains(&left) && [1, 2, 5].contains(&right));
            eq!(same_monsters_slain(&data, left, right), expected);
        }
    }
    require!(!same_monsters_slain(&data, -1, 0));
    require!(!same_monsters_slain(&data, 0, data.slays.len() as i32));
    ok!()
}

fn test_modifier_sets(_: &mut (), _: &RunOptions) -> TestResult {
    let data = fixture();
    for (count, copy, append, len, unique, tied) in [
        (
            brand_count as fn(&GameData, &[bool]) -> i32,
            copy_brands as fn(&GameData, &mut Vec<bool>, Option<&[bool]>),
            append_brand as fn(&GameData, &mut Vec<bool>, i32) -> bool,
            5,
            3,
            4,
        ),
        (slay_count, copy_slays, append_slay, 6, 3, 5),
    ] {
        let mut current = vec![];
        copy(&data, &mut current, None);
        require!(current.is_empty());
        eq!(count(&data, &current), 0);
        require!(!append(&data, &mut current, -1));
        require!(!append(&data, &mut current, len as i32));
        require!(append(&data, &mut current, 1));
        require!(append(&data, &mut current, 2));
        require!(!append(&data, &mut current, 1));
        require!(!append(&data, &mut current, tied as i32));
        require!(append(&data, &mut current, unique as i32));
        require!(current == selected(len, &[2, unique]));
        eq!(count(&data, &current), 2);

        let source = selected(len, &[1, tied]);
        copy(&data, &mut current, Some(&source));
        require!(current == selected(len, &[tied, unique]));
        require!(source == selected(len, &[1, tied]));
        copy(&data, &mut current, Some(&[true]));
        require!(current == selected(len, &[0, tied, unique]));
        eq!(count(&data, &current), 3);
        current.push(true);
        eq!(count(&data, &current), 3);
    }
    ok!()
}

fn check_temporary(brand: bool) -> TestResult {
    let data = fixture();
    type TemporaryQuery = fn(&GameData, Option<&Player>, i32) -> bool;
    let (len, offset, check): (usize, usize, TemporaryQuery) = if brand {
        (data.brands.len(), 0, player_has_temporary_brand)
    } else {
        (
            data.slays.len(),
            data.brands.len() - 1,
            player_has_temporary_slay,
        )
    };
    let mut player = Player {
        timed: vec![0; data.timed_effects.records.len()],
        ..Player::default()
    };
    for idx in 1..len {
        require!(!check(&data, None, idx as i32));
        require!(!check(&data, Some(&player), idx as i32));
    }
    for active in 1..len {
        player.timed[offset + active - 1] = 4;
        for idx in 1..len {
            eq!(check(&data, Some(&player), idx as i32), idx == active);
        }
        player.timed[offset + active - 1] = 0;
        require!(!check(&data, Some(&player), active as i32));
    }
    player.timed.clear();
    require!(!check(&data, Some(&player), 1));
    ok!()
}

fn test_player_has_temporary_brand(_: &mut (), _: &RunOptions) -> TestResult {
    check_temporary(true)
}

fn test_player_has_temporary_slay(_: &mut (), _: &RunOptions) -> TestResult {
    check_temporary(false)
}

fn test_get_monster_brand_multiplier(_: &mut (), _: &RunOptions) -> TestResult {
    let mut data = fixture();
    for (flags, classic, percent) in [
        (&[][..], [2, 3, 3, 3], [22, 18, 24, 27]),
        (
            &[RF_IM_FIRE, RF_IM_COLD][..],
            [2, 3, 3, 3],
            [22, 18, 24, 27],
        ),
        (&[RF_HURT_FIRE][..], [4, 6, 3, 6], [34, 26, 24, 44]),
        (
            &[RF_HURT_FIRE, RF_IM_FIRE][..],
            [4, 6, 3, 6],
            [34, 26, 24, 44],
        ),
    ] {
        let monster = target(&mut data, Some(0), flags);
        for (index, brand) in data.brands.iter().skip(1).enumerate() {
            eq!(
                get_monster_brand_multiplier(&data, Some(&monster), Some(brand), false),
                classic[index]
            );
            eq!(
                get_monster_brand_multiplier(&data, Some(&monster), Some(brand), true),
                percent[index]
            );
        }
    }
    eq!(get_monster_brand_multiplier(&data, None, None, false), 1);
    eq!(get_monster_brand_multiplier(&data, None, None, true), 10);
    ok!()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Modifier {
    Brand(i32),
    Slay(i32),
}

type Case = (Option<u32>, &'static [i32], [i32; 4], [i32; 4], [bool; 5]);

fn test_improve_attack_modifier(_: &mut (), _: &RunOptions) -> TestResult {
    use Modifier::{Brand, Slay};

    let mut data = fixture();
    let modifiers = [
        Brand(1),
        Brand(2),
        Brand(3),
        Brand(4),
        Slay(1),
        Slay(2),
        Slay(3),
        Slay(4),
        Slay(5),
    ];
    let cases: &[Case] = &[
        (Some(0), &[], [2, 3, 3, 3], [22, 18, 24, 27], [false; 5]),
        (
            Some(0),
            &[RF_ORC],
            [2, 3, 3, 3],
            [22, 18, 24, 27],
            [true, true, false, false, true],
        ),
        (
            Some(0),
            &[RF_TROLL, RF_IM_FIRE],
            [0, 0, 3, 0],
            [0, 0, 24, 0],
            [false, false, false, true, false],
        ),
        (
            Some(1),
            &[RF_IM_COLD],
            [2, 3, 0, 3],
            [22, 18, 0, 27],
            [false, false, true, true, false],
        ),
        (
            Some(1),
            &[RF_ORC, RF_HURT_FIRE],
            [4, 6, 3, 6],
            [34, 26, 24, 44],
            [true; 5],
        ),
        (
            Some(1),
            &[RF_ORC, RF_IM_FIRE, RF_HURT_FIRE],
            [0, 0, 3, 0],
            [0, 0, 24, 0],
            [true; 5],
        ),
        (
            None,
            &[RF_ORC, RF_TROLL, RF_IM_COLD, RF_IM_FIRE],
            [0; 4],
            [0; 4],
            [false; 5],
        ),
    ];
    let mut selections = vec![vec![]];
    for (index, &modifier) in modifiers.iter().enumerate() {
        selections.push(vec![modifier]);
        for &other in &modifiers[index + 1..] {
            selections.push(vec![modifier, other]);
        }
    }
    selections.push(modifiers.to_vec());

    for &(base, flags, classic_brands, percent_brands, slay_matches) in cases {
        let monster = target(&mut data, base, flags);
        for percent in [false, true] {
            let brand_values = if percent {
                percent_brands
            } else {
                classic_brands
            };
            let slay_values = if percent {
                [23, 17, 24, 28, 19]
            } else {
                [2, 4, 3, 5, 4]
            };
            for range in [false, true] {
                for selection in &selections {
                    let mut player = Player {
                        timed: vec![0; modifiers.len()],
                        ..Player::default()
                    };
                    player.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize] = percent;
                    let mut object = Object::default();
                    for (position, candidate) in modifiers.iter().enumerate() {
                        let present = selection.contains(candidate);
                        player.timed[position] = i16::from(present);
                        match candidate {
                            Brand(_) => object.brands.push(present),
                            Slay(_) => object.slays.push(present),
                        }
                    }
                    object.brands.insert(0, false);
                    object.slays.insert(0, false);
                    let best_candidate = modifiers
                        .iter()
                        .enumerate()
                        .filter(|(_, candidate)| selection.contains(candidate))
                        .map(|(order, &candidate)| {
                            let score = match candidate {
                                Brand(id) => brand_values[id as usize - 1],
                                Slay(id) if slay_matches[id as usize - 1] => {
                                    slay_values[id as usize - 1]
                                }
                                Slay(_) => 0,
                            };
                            (score, Reverse(order), candidate)
                        })
                        .max_by_key(|&(score, order, _)| (score, order));
                    for (initial_brand, initial_slay) in [(0, 0), (3, 0), (0, 3), (3, 2)] {
                        // Compare with the seeded selection at its full value.
                        let initial_score = if initial_brand != 0 {
                            if percent {
                                24
                            } else {
                                3
                            }
                        } else if initial_slay != 0 {
                            slay_values[initial_slay as usize - 1]
                        } else {
                            1
                        };
                        let (expected_brand, expected_slay, expected_text) = match best_candidate {
                            Some((score, _, Brand(id))) if score > initial_score => {
                                let mut text = data.brands[id as usize]
                                    .verb
                                    .as_deref()
                                    .unwrap()
                                    .to_bytes()
                                    .to_vec();
                                if range {
                                    text.push(b's');
                                }
                                (id, initial_slay, text)
                            }
                            Some((score, _, Slay(id))) if score > initial_score => {
                                let slay = &data.slays[id as usize];
                                let text = if range {
                                    &slay.range_verb
                                } else {
                                    &slay.melee_verb
                                };
                                (0, id, text.as_deref().unwrap().to_bytes().to_vec())
                            }
                            _ => (initial_brand, initial_slay, b"unchanged".to_vec()),
                        };
                        for source in [None, Some(&object)] {
                            let mut brand = initial_brand;
                            let mut slay = initial_slay;
                            let mut verb = *b"unchanged\0..........";
                            improve_attack_modifier(
                                &data,
                                Some(&player),
                                source,
                                Some(&monster),
                                Some(&mut brand),
                                Some(&mut slay),
                                &mut verb,
                                range,
                            );
                            eq!(brand, expected_brand);
                            eq!(slay, expected_slay);
                            require!(
                                CStr::from_bytes_until_nul(&verb).unwrap().to_bytes()
                                    == expected_text
                            );
                        }
                    }
                }
            }
        }
    }
    let monster = target(&mut data, Some(1), &[]);
    let player = Player {
        timed: vec![1; modifiers.len()],
        ..Player::default()
    };
    let mut verb = *b"stay\0";
    improve_attack_modifier(
        &data,
        Some(&player),
        Some(&Object::default()),
        Some(&monster),
        None,
        None,
        &mut verb,
        true,
    );
    require!(&verb == b"stay\0");
    let mut brand = 0;
    let mut verb = [0; 3];
    improve_attack_modifier(
        &data,
        None,
        Some(&Object {
            brands: vec![false, true],
            ..Object::default()
        }),
        Some(&monster),
        Some(&mut brand),
        None,
        &mut verb,
        true,
    );
    eq!(brand, 1);
    require!(&verb == b"bu\0");
    ok!()
}

fn test_react_to_slay(_: &mut (), _: &RunOptions) -> TestResult {
    let mut data = fixture();
    for (base, flags, expected) in [
        (Some(0), &[][..], &[][..]),
        (Some(0), &[RF_ORC][..], &[1, 2, 5][..]),
        (Some(0), &[RF_TROLL][..], &[4][..]),
        (Some(1), &[][..], &[3, 4][..]),
        (Some(1), &[RF_ORC, RF_TROLL][..], &[1, 2, 3, 4, 5][..]),
        (None, &[RF_ORC, RF_TROLL][..], &[][..]),
        (Some(99), &[RF_TROLL][..], &[][..]),
    ] {
        let monster = target(&mut data, base, flags);
        let mut object = Object::default();
        require!(!react_to_slay(&data, Some(&object), Some(&monster)));
        for index in 0..data.slays.len() {
            object.slays = selected(data.slays.len(), &[index]);
            eq!(
                react_to_slay(&data, Some(&object), Some(&monster)),
                expected.contains(&index)
            );
        }
        object.slays = selected(data.slays.len(), &[1, 3, 4]);
        eq!(
            react_to_slay(&data, Some(&object), Some(&monster)),
            !expected.is_empty()
        );
        require!(!react_to_slay(&data, Some(&object), None));
        require!(!react_to_slay(&data, None, Some(&monster)));
    }
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "object/slays",
        no_setup,
        no_teardown,
        &[
            TestCase {
                name: "same_monsters_slain",
                function: test_same_monsters_slain,
            },
            TestCase {
                name: "modifier_sets",
                function: test_modifier_sets,
            },
            TestCase {
                name: "player_has_temporary_brand",
                function: test_player_has_temporary_brand,
            },
            TestCase {
                name: "player_has_temporary_slay",
                function: test_player_has_temporary_slay,
            },
            TestCase {
                name: "get_monster_brand_multiplier",
                function: test_get_monster_brand_multiplier,
            },
            TestCase {
                name: "improve_attack_modifier",
                function: test_improve_attack_modifier,
            },
            TestCase {
                name: "react_to_slay",
                function: test_react_to_slay,
            },
        ],
    )
}
