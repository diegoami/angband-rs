//! Synthetic record cases mirrored in the pinned C knowledge fixture.

use angband::base::bitflag::{flag_has, flag_on};
use angband::list::elements::{ELEM_ACID, ELEM_FIRE};
use angband::list::kind_flags::KF_EASY_KNOW;
use angband::list::object_flags::{OF_FREE_ACT, OF_REGEN};
use angband::list::tvals::{TV_CHEST, TV_SOFT_ARMOR};
use angband::obj::knowledge::{
    easy_know, object_effect_is_known, object_element_is_known, object_flag_is_known,
    object_flavor_is_aware, object_flavor_was_tried, object_fully_known, object_has_rune,
    object_is_known_artifact, object_runes_known, player_knows_brand, player_knows_curse,
    player_knows_ego, player_knows_rune, player_knows_slay, project_object_knowledge, Rune,
    RuneVariety,
};
use angband::obj::types::{
    ArtifactId, Brand, Curse, CurseData, EgoItem, ElementInfo, Object, ObjectKind, Slay, ELEM_MAX,
    KF_SIZE, OBJ_NOTICE_ASSESSED, OF_SIZE,
};
use angband::player::types::Player;
use angband::types::misc::{EffectId, ObjectKindId, RandomValue};
use angband::types::state::{GameData, GameState, Rng};

fn check(name: &str, observed: bool, expected: bool) {
    println!("knowledge-case {name} {}", u8::from(observed));
    assert_eq!(observed, expected, "{name}");
}

#[test]
fn object_runes_match_aliases_but_learned_runes_use_the_representative() {
    let brand = Brand {
        name: Some(c"test".to_owned()),
        ..Brand::default()
    };
    let slay = Slay {
        name: Some(c"test".to_owned()),
        race_flag: 1,
        ..Slay::default()
    };
    let mut data = GameData {
        brands: vec![Brand::default(), brand.clone(), brand],
        slays: vec![
            Slay::default(),
            slay.clone(),
            Slay {
                name: Some(c"alias".to_owned()),
                ..slay
            },
        ],
        ..GameData::default()
    };
    data.curses.records.resize(2, Curse::default());
    data.object_kinds.records.push(ObjectKind {
        to_h: RandomValue {
            base: 3,
            ..RandomValue::default()
        },
        ..ObjectKind::default()
    });
    let state = GameState {
        runes: [
            (RuneVariety::Combat, None),
            (RuneVariety::Brand, Some(c"test")),
            (RuneVariety::Slay, Some(c"test")),
            (RuneVariety::Curse, Some(c"test")),
        ]
        .into_iter()
        .map(|(variety, name)| Rune {
            variety,
            index: 1,
            note: 0,
            name: name.map(ToOwned::to_owned),
        })
        .collect(),
        ..GameState::default()
    };
    let selected = vec![false, false, true];
    let mut actual = Object {
        kind: Some(ObjectKindId(0)),
        tval: TV_SOFT_ARMOR as u8,
        to_h: 3,
        ..Object::default()
    };
    let mut player = Player {
        obj_k: Some(Box::new(Object {
            to_h: 1,
            brands: selected.clone(),
            slays: selected.clone(),
            curses: vec![
                CurseData::default(),
                CurseData {
                    power: 2,
                    timeout: 0,
                },
            ],
            ..Object::default()
        })),
        ..Player::default()
    };
    check(
        "rune-standard-hit",
        object_has_rune(&data, &state, &actual, 0),
        false,
    );
    check(
        "rune-learned-hit",
        player_knows_rune(&data, &state, &player, 0),
        true,
    );
    actual.to_h = 4;
    check(
        "rune-extra-hit",
        object_has_rune(&data, &state, &actual, 0),
        true,
    );
    check(
        "rune-no-brand-table",
        object_has_rune(&data, &state, &actual, 1),
        false,
    );
    actual.brands = selected.clone();
    actual.slays = selected;
    check(
        "rune-brand-alias",
        object_has_rune(&data, &state, &actual, 1),
        true,
    );
    check(
        "rune-slay-alias",
        object_has_rune(&data, &state, &actual, 2),
        true,
    );
    check(
        "rune-brand-representative-unknown",
        player_knows_rune(&data, &state, &player, 1),
        false,
    );
    check(
        "rune-slay-representative-unknown",
        player_knows_rune(&data, &state, &player, 2),
        false,
    );
    check(
        "rune-brand-index-known",
        player_knows_brand(Some(&mut player), 2),
        true,
    );
    check(
        "rune-slay-index-known",
        player_knows_slay(Some(&mut player), 2),
        true,
    );
    check(
        "rune-curse-nonzero",
        player_knows_rune(&data, &state, &player, 3),
        true,
    );
    check(
        "rune-curse-not-learned",
        player_knows_curse(Some(&mut player), 1),
        false,
    );
    player.obj_k.as_mut().unwrap().curses[1].power = 1;
    check(
        "rune-curse-learned",
        player_knows_curse(Some(&mut player), 1),
        true,
    );
}

#[test]
fn ego_knowledge_distinguishes_unseen_rolls_and_realized_zeroes() {
    let mut data = GameData::default();
    data.curses.records.resize(2, Curse::default());
    let mut player = Player {
        obj_k: Some(Box::default()),
        ..Player::default()
    };
    let mut ego = EgoItem::default();
    let mut actual = Object::default();
    let mut rng = Rng::default();
    let before = rng.clone();
    ego.modifiers[0] = RandomValue {
        base: -1,
        dice: 1,
        sides: 2,
        m_bonus: 0,
    };
    let mut query = |player: &mut Player, ego: &mut EgoItem, actual: Option<&Object>| {
        player_knows_ego(&data, &mut rng, Some(player), Some(ego), actual)
    };
    check(
        "ego-unknown-roll",
        query(&mut player, &mut ego, None),
        false,
    );
    check(
        "ego-possible-zero",
        query(&mut player, &mut ego, Some(&actual)),
        true,
    );
    actual.modifiers[0] = 1;
    check(
        "ego-nonzero-roll",
        query(&mut player, &mut ego, Some(&actual)),
        false,
    );
    actual.modifiers[0] = 0;
    ego.modifiers[0].base = -3;
    check(
        "ego-impossible-zero",
        query(&mut player, &mut ego, Some(&actual)),
        false,
    );
    let known = player.obj_k.as_mut().unwrap();
    known.modifiers[0] = 1;
    known.curses = vec![
        CurseData::default(),
        CurseData {
            power: 5,
            timeout: 0,
        },
    ];
    ego.curses = vec![0, 5];
    check(
        "ego-curse-not-learned",
        query(&mut player, &mut ego, None),
        false,
    );
    player.obj_k.as_mut().unwrap().curses[1].power = 1;
    check(
        "ego-curse-learned",
        query(&mut player, &mut ego, None),
        true,
    );
    assert_eq!(rng, before);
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

#[test]
fn projected_fields_follow_current_knowledge_and_preserve_unlearned_chest_values() {
    let mut data = GameData {
        brands: vec![Brand::default(); 3],
        slays: vec![Slay::default(); 3],
        ..GameData::default()
    };
    data.curses.records.resize(2, Curse::default());
    data.object_kinds
        .records
        .resize_with(2, ObjectKind::default);
    data.object_kinds.records[1].tval = TV_CHEST;
    let mut learned = Object {
        dd: 1,
        ac: 1,
        to_h: 1,
        to_d: 1,
        brands: vec![false, false, true],
        slays: vec![false; 3],
        curses: vec![
            CurseData::default(),
            CurseData {
                power: 2,
                timeout: 0,
            },
        ],
        ..Object::default()
    };
    let mut actual = Object {
        kind: Some(ObjectKindId(1)),
        tval: TV_CHEST as u8,
        number: 2,
        pval: 9,
        dd: 4,
        ds: 7,
        ac: 6,
        to_a: 5,
        to_h: 2,
        to_d: 3,
        brands: vec![false, true, true],
        slays: vec![false, true, false],
        curses: vec![
            CurseData::default(),
            CurseData {
                power: 5,
                timeout: 0,
            },
        ],
        ..Object::default()
    };
    let mut known = Object {
        pval: 17,
        notice: OBJ_NOTICE_ASSESSED as u8,
        ..Object::default()
    };
    actual.modifiers[0] = 4;
    actual.modifiers[1] = 7;
    known.modifiers[1] = 3;
    assert!(!project_object_knowledge(
        &data, &learned, &actual, &mut known
    ));
    check("projection-mismatched-kind", known.modifiers[1] == 3, true);

    known.kind = actual.kind;
    known.brands = vec![false, true, false];
    known.slays = vec![false, true, false];
    known.curses = vec![
        CurseData::default(),
        CurseData {
            power: 0,
            timeout: 11,
        },
    ];
    learned.modifiers[0] = 1;
    let acid = ELEM_ACID as usize;
    let fire = ELEM_FIRE as usize;
    learned.el_info[acid].res_level = 1;
    learned.el_info[fire].res_level = -1;
    actual.el_info[acid] = ElementInfo {
        res_level: -1,
        flags: 4,
    };
    actual.el_info[fire].res_level = 2;
    known.el_info[fire].res_level = 5;
    flag_on(&mut learned.flags, OF_SIZE, OF_FREE_ACT);
    flag_on(&mut actual.flags, OF_SIZE, OF_FREE_ACT);
    flag_on(&mut actual.flags, OF_SIZE, OF_REGEN);
    flag_on(&mut known.flags, OF_SIZE, OF_REGEN);
    assert!(project_object_knowledge(
        &data, &learned, &actual, &mut known
    ));
    check(
        "projection-dice-armor",
        (known.dd, known.ds, known.ac) == (4, 0, 6),
        true,
    );
    check("projection-chest-value", known.pval == 17, true);
    check(
        "projection-combat",
        (known.to_a, known.to_h, known.to_d) == (0, 2, 3),
        true,
    );
    check("projection-modifiers", known.modifiers[..2] == [4, 0], true);
    check(
        "projection-resistance",
        known.el_info[acid] == actual.el_info[acid]
            && known.el_info[fire] == ElementInfo::default(),
        true,
    );
    check(
        "projection-flags",
        flag_has(&known.flags, OF_SIZE, OF_FREE_ACT) && !flag_has(&known.flags, OF_SIZE, OF_REGEN),
        true,
    );
    check(
        "projection-brand",
        known.brands == [false, false, true],
        true,
    );
    check("projection-no-known-slay", known.slays.is_empty(), true);
    check(
        "projection-known-curse",
        known.curses.get(1)
            == Some(&CurseData {
                power: 5,
                timeout: 11,
            }),
        true,
    );

    actual.curses.clear();
    assert!(project_object_knowledge(
        &data, &learned, &actual, &mut known
    ));
    check("projection-absent-curse", known.curses.is_empty(), true);

    known.notice = 0;
    known.modifiers[1] = 3;
    assert!(!project_object_knowledge(
        &data, &learned, &actual, &mut known
    ));
    check(
        "projection-distant-base",
        known.number == 2 && known.modifiers[1] == 3,
        true,
    );

    actual.kind = None;
    known.kind = None;
    actual.brands.clear();
    actual.to_d = 7;
    assert!(!project_object_knowledge(
        &data, &learned, &actual, &mut known
    ));
    check(
        "projection-curse-template",
        known.to_d == 7 && known.brands[2],
        true,
    );
}
