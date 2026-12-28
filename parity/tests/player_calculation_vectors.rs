//! Derived player states from the pinned numeric character capture.

use std::ffi::CString;

use angband::data::gamedata::GameSeeds;
use angband::list::object_modifiers::{OBJ_MOD_STR, OBJ_MOD_TUNNEL};
use angband::list::player_timed::{TMD_COUNT, TMD_FOOD};
use angband::list::tvals::TV_SWORD;
use angband::obj::types::Object;
use angband::player::calcs::{calc_bonuses, calc_digging_chances};
use angband::player::types::{Player, PlayerClassId, PlayerRaceId, PlayerState};
use angband::types::misc::ObjectKindId;
use angband::types::state::{GameData, Paths};
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};

mod common;
use common::cave_capture::number;
use common::{repository_root, TempDir};

fn read_number(value: &JsonValue) -> i32 {
    let JsonValue::Number(text) = value else {
        panic!("expected an integer, got {value:?}");
    };
    text.parse().unwrap()
}

fn numeric_array<const N: usize>(value: &JsonValue) -> [i32; N] {
    let data: &[JsonValue; N] = value.as_array().unwrap().try_into().unwrap();
    data.each_ref().map(read_number)
}

#[test]
fn derived_character_calculations_match_the_pinned_profiles() {
    let root = repository_root();
    let user = TempDir::new("m6-player-calcs");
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
    let (data, game) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let reference =
        VectorFile::load(&root.join("parity/reference/character/vec-state.json.xz")).unwrap();
    assert_eq!(
        (reference.name.as_str(), reference.case_count),
        ("vec-state", 495)
    );
    assert_eq!(
        build_engine_pin(&reference.value).unwrap(),
        angband::ENGINE_PIN
    );

    let (kind_index, kind) = data
        .object_kinds
        .records
        .iter()
        .enumerate()
        .find(|(_, kind)| kind.name.is_some() && kind.tval == TV_SWORD)
        .unwrap();
    let mut weapon = Object {
        kind: Some(ObjectKindId(kind_index as u32)),
        tval: u8::try_from(kind.tval).unwrap(),
        sval: u8::try_from(kind.sval).unwrap(),
        number: 1,
        weight: 120,
        dd: 1,
        ds: 6,
        to_h: 4,
        to_d: 6,
        ..Object::default()
    };
    weapon.modifiers[OBJ_MOD_STR as usize] = 1;
    weapon.modifiers[OBJ_MOD_TUNNEL as usize] = 1;

    let cases = reference.value.get("cases").unwrap().as_array().unwrap();
    for case in cases {
        let race = read_number(case.get("race_id").unwrap()) as u32;
        let class = read_number(case.get("class_id").unwrap()) as u32;
        let race_index = data
            .player_races
            .iter()
            .position(|record| record.ridx == race)
            .unwrap();
        let class_index = data
            .classes
            .records
            .iter()
            .position(|record| record.cidx == class)
            .unwrap();
        let stats = numeric_array(case.get("base_stats").unwrap()).map(|value| value as i16);
        let mut player = Player {
            race: Some(PlayerRaceId(race_index as u32)),
            r#class: Some(PlayerClassId(class_index as u32)),
            body: data.bodies.bodies[data.player_races[race_index].body as usize].clone(),
            stat_cur: stats,
            stat_max: stats,
            timed: vec![0; TMD_COUNT],
            obj_k: Some(Box::new(Object::default())),
            ..Player::default()
        };
        let generation = case.get("generation").unwrap();
        player.timed[TMD_FOOD as usize] = read_number(generation.get("food").unwrap()) as i16;
        let seed = read_number(case.get("seed").unwrap());
        for (stage, expected) in case
            .get("states")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let level = read_number(expected.get("level").unwrap());
            player.lev = level as i16;
            player.max_lev = player.lev;
            player.upkeep.total_weight = read_number(expected.get("weight").unwrap());
            let replacement = (stage == 1).then_some((&weapon, Some(&weapon)));
            let mut state = PlayerState::default();
            calc_bonuses(
                &data,
                &game,
                replacement,
                &mut player,
                &mut state,
                false,
                false,
            );
            let mut digging = [0; 5];
            calc_digging_chances(&state, &mut digging);
            for (field, actual) in [
                ("speed", state.speed),
                ("blows", state.num_blows),
                ("shots", state.num_shots),
                ("moves", state.num_moves),
                ("light", state.cur_light),
                ("infravision", state.see_infra),
            ] {
                assert_eq!(
                    &number(i64::from(actual)),
                    expected.get(field).unwrap(),
                    "seed {seed}, race {race}, class {class}, level {level}, {field}"
                );
            }
            assert_eq!(
                Some(&JsonValue::Bool(state.heavy_wield)),
                expected.get("heavy_wield"),
                "seed {seed}, race {race}, class {class}, level {level}"
            );
            for (field, actual) in [
                (
                    "combat",
                    [state.ac, state.to_a, state.to_h, state.to_d].as_slice(),
                ),
                ("stat_add", state.stat_add.as_slice()),
                ("stat_use", state.stat_use.as_slice()),
                ("stat_index", state.stat_ind.as_slice()),
                ("skills", state.skills.as_slice()),
                ("digging_chances", digging.as_slice()),
            ] {
                let actual = JsonValue::Array(
                    actual
                        .iter()
                        .map(|&value| number(i64::from(value)))
                        .collect(),
                );
                assert_eq!(
                    &actual,
                    expected.get(field).unwrap(),
                    "seed {seed}, race {race}, class {class}, level {level}, {field}"
                );
            }
        }
    }
}
