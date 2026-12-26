use angband::base::bitflag::flag_on;
use angband::data::object::ObjectKindTable;
use angband::list::object_flags::{OF_EXPLODE, OF_THROWING};
use angband::list::tvals::{TV_ARROW, TV_SWORD};
use angband::obj::types::{ArtifactId, Object, ObjectBase, ObjectBaseId, ObjectKind, OF_SIZE};
use angband::player::attack::breakage_chance;
use angband::player::calcs::calc_digging_chances;
use angband::player::types::{PlayerState, SKILL_DIGGING};
use angband::player::util::modify_stat_value;
use angband::types::misc::ObjectKindId;
use angband::types::state::GameData;

fn check_breakage(game_data: &GameData, obj: &Object, case: &str, hit: i32, miss: i32) {
    let actual_hit = breakage_chance(game_data, obj, true);
    let actual_miss = breakage_chance(game_data, obj, false);
    println!("player-query breakage-{case} {actual_hit} {actual_miss}");
    assert_eq!((actual_hit, actual_miss), (hit, miss), "{case}");
}

#[test]
fn breakage_depends_on_the_base_and_actual_hit() {
    // The ordinary and artifact cases mirror upstream src/tests/object/attack.c.
    let mut game_data = GameData {
        object_bases: vec![ObjectBase {
            break_perc: 50,
            ..ObjectBase::default()
        }],
        object_kinds: ObjectKindTable {
            records: vec![ObjectKind {
                base: Some(ObjectBaseId(0)),
                ..ObjectKind::default()
            }],
            ..ObjectKindTable::default()
        },
        ..GameData::default()
    };
    let mut obj = Object {
        kind: Some(ObjectKindId(0)),
        tval: TV_SWORD as u8,
        ..Object::default()
    };

    check_breakage(&game_data, &obj, "ordinary", 50, 25);
    obj.artifact = Some(ArtifactId(1));
    check_breakage(&game_data, &obj, "artifact", 0, 0);
    obj.artifact = None;

    flag_on(&mut obj.flags, OF_SIZE, OF_THROWING);
    check_breakage(&game_data, &obj, "throwing", 1, 0);
    obj.tval = TV_ARROW as u8;
    check_breakage(&game_data, &obj, "throwing-ammo", 50, 25);

    obj.tval = TV_SWORD as u8;
    flag_on(&mut obj.flags, OF_SIZE, OF_EXPLODE);
    game_data.object_bases[0].break_perc = 17;
    check_breakage(&game_data, &obj, "exploding-throwing", 17, 2);
}

#[test]
fn digging_chances_follow_the_terrain_thresholds() {
    let mut state = PlayerState::default();
    for (skill, expected) in [
        (-1, [0, 0, 0, 0, 0]),
        (11, [88, 4, 0, 0, 0]),
        (21, [168, 44, 2, 0, 0]),
        (30, [240, 80, 20, 0, 0]),
        (31, [248, 84, 22, 0, 1]),
        (41, [328, 124, 42, 1, 15]),
        (260, [2080, 1000, 480, 220, 307]),
    ] {
        state.skills[SKILL_DIGGING] = skill;
        let mut chances = [-1; 6];
        calc_digging_chances(&state, &mut chances);
        let [rubble, magma, quartz, granite, door, spare] = chances;
        println!("player-query digging-{skill} {rubble} {magma} {quartz} {granite} {door}");
        assert_eq!([rubble, magma, quartz, granite, door], expected, "{skill}");
        assert_eq!(spare, -1);
    }
}

#[test]
fn stat_steps_follow_the_eighteen_threshold_and_floor() {
    for (value, amount, expected) in [
        (17, 2, 28),
        (21, 2, 41),
        (31, -1, 21),
        (31, -2, 18),
        (28, -2, 17),
        (4, -5, 3),
        (22, 0, 22),
    ] {
        let result = modify_stat_value(value, amount);
        println!("player-query stat-{value}-{amount} {result}");
        assert_eq!(result, expected, "{value} {amount}");
    }
}
