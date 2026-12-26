//! Synthetic attack rates and movement energy shared with the pinned C fixture.

use angband::base::util::TextHooks;
use angband::data::constants::{finish_parse_constants, init_parse_constants};
use angband::data::curse::CurseTable;
use angband::data::parser::{parser_parse, ParserError};
use angband::game::world::turn_energy;
use angband::list::options::OPT_BIRTH_PERCENT_DAMAGE;
use angband::list::stats::{STAT_DEX, STAT_STR};
use angband::list::tvals::TV_SWORD;
use angband::obj::types::{Curse, CurseData, Object};
use angband::player::calcs::calc_blows;
use angband::player::types::{Player, PlayerClass, PlayerClassId, PlayerState};
use angband::types::misc::ObjectId;
use angband::types::state::{GameData, Log};

fn report_blows(case: &str, observed: i32, expected: i32) {
    println!("attack-rate {case} {observed}");
    assert_eq!(observed, expected, "{case}");
}

#[test]
fn attack_rate_uses_effective_weight_and_class_limits() {
    let mut data = GameData::default();
    data.constants.curse_max = 2;
    data.curses = CurseTable {
        records: vec![
            Curse::default(),
            Curse {
                obj: Some(ObjectId(0)),
                ..Curse::default()
            },
        ],
        objects: vec![Object {
            weight: 40,
            ..Object::default()
        }],
        ..CurseTable::default()
    };
    data.classes.records = [(6, 40, 4), (2, 30, 5), (8, 70, 3)]
        .into_iter()
        .map(|(max_attacks, min_weight, att_multiply)| PlayerClass {
            max_attacks,
            min_weight,
            att_multiply,
            ..PlayerClass::default()
        })
        .collect();
    let mut player = Player {
        r#class: Some(PlayerClassId(0)),
        ..Player::default()
    };
    let light = Object {
        weight: 20,
        ..Object::default()
    };
    let stacked = Object {
        weight: 80,
        number: 9,
        ..Object::default()
    };
    let cursed_stack = Object {
        tval: TV_SWORD as u8,
        sval: 1,
        weight: 80,
        number: 9,
        curses: vec![
            CurseData::default(),
            CurseData {
                power: 1,
                timeout: 0,
            },
        ],
        ..Object::default()
    };
    let heavy = Object {
        weight: i16::MAX,
        ..Object::default()
    };

    let mut state = PlayerState::default();
    state.stat_ind[STAT_STR as usize] = 19;
    state.stat_ind[STAT_DEX as usize] = 23;
    for (name, weapon, expected) in [
        ("unarmed", None, 400),
        ("below-minimum-weight", Some(&light), 400),
        ("one-from-stack", Some(&stacked), 312),
        ("cursed-weight", Some(&cursed_stack), 285),
        ("maximum-weight", Some(&heavy), 200),
    ] {
        report_blows(
            name,
            calc_blows(&data, &player, weapon, &state, 0),
            expected,
        );
    }
    player.r#class = Some(PlayerClassId(2));
    report_blows(
        "alternate-class",
        calc_blows(&data, &player, None, &state, 0),
        285,
    );

    player.r#class = Some(PlayerClassId(0));
    state.stat_ind[STAT_STR as usize] = 0;
    state.stat_ind[STAT_DEX as usize] = 0;
    report_blows(
        "low-stats",
        calc_blows(&data, &player, None, &state, 0),
        100,
    );
    player.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize] = true;
    report_blows(
        "percent-damage-minimum",
        calc_blows(&data, &player, None, &state, 0),
        200,
    );
    player.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize] = false;
    state.stat_ind[STAT_DEX as usize] = 37;
    report_blows(
        "high-dexterity",
        calc_blows(&data, &player, None, &state, 0),
        434,
    );
    state.stat_ind[STAT_STR as usize] = 37;
    state.stat_ind[STAT_DEX as usize] = 0;
    report_blows(
        "high-strength",
        calc_blows(&data, &player, None, &state, 0),
        303,
    );
    state.stat_ind[STAT_DEX as usize] = 37;
    report_blows(
        "high-stats-class-cap",
        calc_blows(&data, &player, None, &state, 0),
        600,
    );
    report_blows(
        "bonus-after-cap",
        calc_blows(&data, &player, None, &state, 2),
        800,
    );

    player.r#class = Some(PlayerClassId(1));
    report_blows(
        "lower-class-cap",
        calc_blows(&data, &player, None, &state, 0),
        200,
    );
    report_blows(
        "penalty-before-minimum",
        calc_blows(&data, &player, None, &state, -3),
        100,
    );
    player.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize] = true;
    report_blows(
        "percent-damage-penalty",
        calc_blows(&data, &player, None, &state, -3),
        200,
    );
}

#[test]
fn turn_energy_scales_the_speed_lookup_by_the_loaded_movement_cost() {
    struct TestLog;
    impl Log for TestLog {}

    for (move_energy, directive) in [
        (100, c"world:move-energy:100"),
        (137, c"world:move-energy:137"),
    ] {
        let mut parser = init_parse_constants().unwrap();
        let mut log = TestLog;
        assert_eq!(
            parser_parse(&mut parser, directive, &TextHooks::default(), &mut log).unwrap(),
            ParserError::None
        );
        let data = GameData {
            constants: finish_parse_constants(parser, &mut log).unwrap(),
            ..GameData::default()
        };
        assert_eq!(data.constants.move_energy, move_energy);
        for speed in 0..200 {
            let observed = turn_energy(&data, speed);
            println!("attack-rate energy {move_energy} {speed} {observed}");
        }
        for (speed, base) in [
            (0, 1),
            (69, 1),
            (70, 2),
            (86, 2),
            (87, 3),
            (109, 9),
            (110, 10),
            (136, 36),
            (137, 36),
            (145, 40),
            (179, 48),
            (180, 49),
            (199, 49),
        ] {
            assert_eq!(
                turn_energy(&data, speed),
                base * i32::from(move_energy) / 100
            );
        }
    }
}
