//! Synthetic provenance conflicts shared with the pinned C fixture.

use angband::base::bitflag::flag_on;
use angband::list::mon_race_flags::RF_UNIQUE;
use angband::list::origins::{
    ORIGIN_CHEST, ORIGIN_DROP, ORIGIN_DROP_SPECIAL, ORIGIN_FLOOR, ORIGIN_MIXED,
};
use angband::mon::types::{MonsterRace, RF_SIZE};
use angband::obj::pile::object_origin_combine;
use angband::obj::types::Object;
use angband::types::misc::MonsterRaceId;
use angband::types::state::GameData;

fn object(origin: i32, depth: u8, race: u32) -> Object {
    Object {
        origin: origin as u8,
        origin_depth: depth,
        origin_race: (race != 0).then_some(MonsterRaceId(race)),
        ..Object::default()
    }
}

fn data() -> GameData {
    let mut data = GameData::default();
    data.monsters.records = (0..5)
        .map(|ridx| MonsterRace {
            ridx,
            ..MonsterRace::default()
        })
        .collect();
    for race in &mut data.monsters.records[3..5] {
        flag_on(&mut race.flags, RF_SIZE, RF_UNIQUE);
    }
    data
}

#[test]
fn merges_stack_provenance_by_origin_race_and_depth() {
    let data = data();
    let floor = (ORIGIN_FLOOR, 2, 0);
    let common = (ORIGIN_DROP, 7, 1);
    let unique = (ORIGIN_DROP_SPECIAL, 16, 3);
    let cases = [
        ("same-floor", floor, floor, floor),
        (
            "different-floor-depth",
            floor,
            (ORIGIN_FLOOR, 6, 0),
            (ORIGIN_MIXED, 2, 0),
        ),
        (
            "chest-and-floor",
            floor,
            (ORIGIN_CHEST, 2, 0),
            (ORIGIN_MIXED, 2, 0),
        ),
        ("same-common-source", common, common, common),
        (
            "same-race-different-depth",
            common,
            (ORIGIN_DROP, 8, 1),
            (ORIGIN_MIXED, 7, 1),
        ),
        (
            "two-common-sources",
            common,
            (ORIGIN_DROP, 9, 2),
            (ORIGIN_MIXED, 7, 1),
        ),
        ("common-and-floor", common, floor, (ORIGIN_MIXED, 7, 1)),
        ("unique-over-common", common, unique, unique),
        ("unique-over-floor", floor, unique, unique),
        ("keep-unique-destination", unique, common, unique),
        (
            "two-unique-sources",
            unique,
            (ORIGIN_DROP, 12, 4),
            (ORIGIN_MIXED, 16, 3),
        ),
        (
            "same-unique-different-drop",
            unique,
            (ORIGIN_DROP, 16, 3),
            (ORIGIN_MIXED, 16, 3),
        ),
        ("unique-over-mixed", (ORIGIN_MIXED, 7, 1), unique, unique),
    ];
    for (
        name,
        (first_origin, first_depth, first_race),
        (second_origin, second_depth, second_race),
        expected,
    ) in cases
    {
        let mut first = object(first_origin, first_depth, first_race);
        let second = object(second_origin, second_depth, second_race);
        object_origin_combine(&data, &mut first, &second);
        let observed = (
            i32::from(first.origin),
            first.origin_depth,
            first.origin_race.map_or(0, |race| race.0),
        );
        println!(
            "stack-origin {name} {} {} {}",
            observed.0, observed.1, observed.2
        );
        assert_eq!(observed, expected, "{name}");
    }
}

#[test]
fn unavailable_race_has_no_unique_preference() {
    let data = data();
    let mut first = object(ORIGIN_DROP, 7, 99);
    let second = object(ORIGIN_DROP_SPECIAL, 16, 3);
    object_origin_combine(&data, &mut first, &second);
    assert_eq!(first, second);
}
