use angband::base::bitflag::flag_on;
use angband::data::curse::CurseTable;
use angband::list::object_flags::OF_THROWING;
use angband::obj::types::{Curse, CurseData, Object, OF_SIZE};
use angband::player::attack::{chance_of_melee_hit_base, chance_of_missile_hit_base};
use angband::player::types::{Player, SKILL_TO_HIT_BOW, SKILL_TO_HIT_MELEE, SKILL_TO_HIT_THROW};
use angband::types::misc::{AngbandConstants, ObjectId};
use angband::types::state::GameData;

fn game_data() -> GameData {
    GameData {
        constants: AngbandConstants {
            curse_max: 3,
            ..AngbandConstants::default()
        },
        curses: CurseTable {
            records: vec![
                Curse::default(),
                Curse {
                    obj: Some(ObjectId(0)),
                    ..Curse::default()
                },
                Curse {
                    obj: Some(ObjectId(1)),
                    ..Curse::default()
                },
            ],
            objects: vec![
                Object {
                    to_h: -4,
                    ..Object::default()
                },
                Object {
                    to_h: 6,
                    ..Object::default()
                },
            ],
            ..CurseTable::default()
        },
        ..GameData::default()
    }
}

fn player() -> Player {
    let mut player = Player::default();
    player.state.to_h = 4;
    player.state.skills[SKILL_TO_HIT_MELEE] = 31;
    player.state.skills[SKILL_TO_HIT_BOW] = 27;
    player.state.skills[SKILL_TO_HIT_THROW] = 9;
    player
}

fn object(to_h: i16, powers: [i32; 3]) -> Object {
    Object {
        to_h,
        curses: powers
            .into_iter()
            .map(|power| CurseData { power, timeout: 0 })
            .collect(),
        ..Object::default()
    }
}

fn check(case: &str, observed: i32, expected: i32) {
    println!("base-hit-query {case} {observed}");
    assert_eq!(observed, expected, "{case}");
}

#[test]
fn melee_bonus_accounts_for_weapon_curses_and_blessing() {
    let data = game_data();
    let mut player = player();
    let weapon = object(5, [0, 1, 0]);

    check(
        "melee-without-weapon",
        chance_of_melee_hit_base(&data, Some(&player), None),
        43,
    );
    check(
        "melee-cursed-weapon",
        chance_of_melee_hit_base(&data, Some(&player), Some(&weapon)),
        46,
    );
    player.state.bless_wield = true;
    check(
        "melee-blessed-weapon",
        chance_of_melee_hit_base(&data, Some(&player), Some(&weapon)),
        52,
    );
    check(
        "melee-blessed-without-weapon",
        chance_of_melee_hit_base(&data, Some(&player), None),
        49,
    );
}

#[test]
fn ranged_score_selects_the_skill_and_bonus_for_each_launch_mode() {
    let data = game_data();
    let mut player = player();
    player.state.bless_wield = true;
    let mut missile = object(1, [0, 1, 1]);
    let launcher = object(2, [0, 1, 0]);

    check(
        "improvised-odd-skill",
        chance_of_missile_hit_base(&data, Some(&player), Some(&missile), None),
        22,
    );
    check(
        "fired-with-curses",
        chance_of_missile_hit_base(&data, Some(&player), Some(&missile), Some(&launcher)),
        42,
    );
    flag_on(&mut missile.flags, OF_SIZE, OF_THROWING);
    check(
        "designed-for-throwing",
        chance_of_missile_hit_base(&data, Some(&player), Some(&missile), None),
        30,
    );
    check(
        "launcher-takes-precedence",
        chance_of_missile_hit_base(&data, Some(&player), Some(&missile), Some(&launcher)),
        42,
    );
    player.state.skills[SKILL_TO_HIT_THROW] = -3;
    let penalty = Object {
        to_h: -3,
        ..Object::default()
    };
    check(
        "improvised-negative-skill",
        chance_of_missile_hit_base(&data, Some(&player), Some(&penalty), None),
        -13,
    );
}
