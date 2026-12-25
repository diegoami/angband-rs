//! Synthetic record cases mirrored in the pinned C knowledge fixture.

use angband::base::bitflag::flag_on;
use angband::list::elements::ELEM_FIRE;
use angband::list::kind_flags::KF_EASY_KNOW;
use angband::list::object_flags::{OF_FREE_ACT, OF_REGEN};
use angband::obj::knowledge::{
    easy_know, object_effect_is_known, object_element_is_known, object_flag_is_known,
    object_flavor_is_aware, object_flavor_was_tried, object_fully_known, object_is_known_artifact,
    object_runes_known,
};
use angband::obj::types::{
    ArtifactId, Brand, Curse, CurseData, Object, ObjectKind, Slay, ELEM_MAX, KF_SIZE, OF_SIZE,
};
use angband::player::types::Player;
use angband::types::misc::{EffectId, ObjectKindId};
use angband::types::state::GameData;

fn check(name: &str, observed: bool, expected: bool) {
    println!("knowledge-case {name} {}", u8::from(observed));
    assert_eq!(observed, expected, "{name}");
}

#[test]
fn remembered_properties_distinguish_partial_and_complete_records() {
    let mut data = GameData {
        brands: vec![Brand::default(); 2],
        slays: vec![Slay::default(); 2],
        ..GameData::default()
    };
    data.curses.records = vec![Curse::default(); 2];
    let mut actual = Object {
        to_h: 2,
        artifact: Some(ArtifactId(1)),
        effect: Some(EffectId(1)),
        ..Object::default()
    };
    let mut known = Object::default();
    check("no-record", object_runes_known(&data, &actual, None), false);
    check(
        "artifact-hidden",
        object_is_known_artifact(&actual, Some(&known)),
        false,
    );
    check(
        "effect-hidden",
        object_effect_is_known(&actual, Some(&known)),
        false,
    );
    check(
        "combat-hidden",
        object_runes_known(&data, &actual, Some(&known)),
        false,
    );
    known.to_h = actual.to_h;
    actual.modifiers[0] = 4;
    check(
        "modifier-hidden",
        object_runes_known(&data, &actual, Some(&known)),
        false,
    );
    known.modifiers[0] = actual.modifiers[0];

    let fire = ELEM_FIRE as usize;
    actual.el_info[fire].res_level = -1;
    check(
        "resistance-hidden",
        object_runes_known(&data, &actual, Some(&known)),
        false,
    );
    known.el_info[fire].res_level = 1;

    actual.brands = vec![false, true];
    check(
        "brand-table-absent",
        object_runes_known(&data, &actual, Some(&known)),
        false,
    );
    known.brands = vec![false, false];
    check(
        "brand-hidden",
        object_runes_known(&data, &actual, Some(&known)),
        false,
    );
    known.brands[1] = true;
    actual.slays = vec![false, true];
    known.slays = vec![false, false];
    check(
        "slay-hidden",
        object_runes_known(&data, &actual, Some(&known)),
        false,
    );
    known.slays[1] = true;

    flag_on(&mut actual.flags, OF_SIZE, OF_FREE_ACT);
    flag_on(&mut known.flags, OF_SIZE, OF_REGEN);
    check(
        "flag-hidden",
        object_runes_known(&data, &actual, Some(&known)),
        false,
    );
    flag_on(&mut known.flags, OF_SIZE, OF_FREE_ACT);
    check(
        "extra-observed-flag",
        object_runes_known(&data, &actual, Some(&known)),
        true,
    );

    actual.curses = vec![
        CurseData::default(),
        CurseData {
            power: 5,
            timeout: 1,
        },
    ];
    known.curses = vec![
        CurseData::default(),
        CurseData {
            power: 4,
            timeout: 8,
        },
    ];
    check(
        "curse-power-hidden",
        object_runes_known(&data, &actual, Some(&known)),
        false,
    );
    known.curses[1].power = 5;
    check(
        "curse-timeout-differs",
        object_runes_known(&data, &actual, Some(&known)),
        true,
    );
    check(
        "runes-known-effect-hidden",
        object_fully_known(&data, &actual, Some(&known)),
        false,
    );
    known.effect = actual.effect;
    known.artifact = actual.artifact;
    check(
        "fully-known",
        object_fully_known(&data, &actual, Some(&known)),
        true,
    );
    check(
        "artifact-known",
        object_is_known_artifact(&actual, Some(&known)),
        true,
    );
}

#[test]
fn learned_and_observed_properties_are_independent() {
    let data = GameData::default();
    let actual = Object {
        to_h: 2,
        ..Object::default()
    };
    let mut known = Object::default();
    let mut player = Player {
        obj_k: Some(Box::default()),
        ..Player::default()
    };
    let fire = ELEM_FIRE as usize;

    check(
        "flag-unobserved",
        object_flag_is_known(&data, &player, &actual, Some(&known), OF_FREE_ACT),
        false,
    );
    flag_on(
        &mut player.obj_k.as_mut().unwrap().flags,
        OF_SIZE,
        OF_FREE_ACT,
    );
    check(
        "flag-learned",
        object_flag_is_known(&data, &player, &actual, Some(&known), OF_FREE_ACT),
        true,
    );
    flag_on(&mut known.flags, OF_SIZE, OF_REGEN);
    check(
        "flag-observed",
        object_flag_is_known(&data, &player, &actual, Some(&known), OF_REGEN),
        true,
    );

    check(
        "element-unobserved",
        object_element_is_known(&data, &player, &actual, Some(&known), ELEM_FIRE),
        false,
    );
    player.obj_k.as_mut().unwrap().el_info[fire].res_level = 1;
    check(
        "element-learned",
        object_element_is_known(&data, &player, &actual, Some(&known), ELEM_FIRE),
        true,
    );
    player.obj_k.as_mut().unwrap().el_info[fire].res_level = 0;
    known.el_info[fire].res_level = -1;
    check(
        "element-observed",
        object_element_is_known(&data, &player, &actual, Some(&known), ELEM_FIRE),
        true,
    );
    known.to_h = actual.to_h;
    known.el_info[fire].res_level = 0;
    check(
        "element-fully-known",
        object_element_is_known(&data, &player, &actual, Some(&known), ELEM_FIRE),
        true,
    );
    check(
        "element-out-of-range",
        object_element_is_known(&data, &player, &actual, Some(&known), ELEM_MAX as i32),
        false,
    );
    check(
        "element-negative",
        object_element_is_known(&data, &player, &actual, Some(&known), -1),
        false,
    );
}

#[test]
fn flavor_knowledge_uses_the_loaded_kind() {
    let mut data = GameData::default();
    let mut kind = ObjectKind::default();
    flag_on(&mut kind.kind_flags, KF_SIZE, KF_EASY_KNOW);
    data.object_kinds.records.push(kind);
    let actual = Object {
        kind: Some(ObjectKindId(0)),
        ..Object::default()
    };
    check(
        "flavor-before-try",
        object_flavor_was_tried(&data, &actual),
        false,
    );
    check("easy-kind-unaware", easy_know(&data, &actual), false);
    data.object_kinds.records[0].tried = true;
    check(
        "flavor-tried",
        object_flavor_was_tried(&data, &actual),
        true,
    );
    check(
        "flavor-unaware",
        object_flavor_is_aware(&data, &actual),
        false,
    );
    data.object_kinds.records[0].aware = true;
    check("flavor-aware", object_flavor_is_aware(&data, &actual), true);
    check("easy-kind-aware", easy_know(&data, &actual), true);
}
