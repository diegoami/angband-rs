//! Synthetic item decisions shared with the pinned C fixture.

use angband::base::quark::{quark_add, quarks_init};
use angband::cave::cave_new;
use angband::list::ignore_types::{ITYPE_COUNT, ITYPE_MAX, ITYPE_SHARP};
use angband::list::tvals::{TV_FLASK, TV_RING, TV_SWORD};
use angband::obj::ignore::{
    ego_is_ignored, ignore_item_ok, ignore_known_item_ok, ignore_level_of, object_is_ignored,
    IgnoreType,
};
use angband::obj::types::{
    ArtifactId, EgoItemId, Object, ObjectKind, OBJ_NOTICE_ASSESSED, OBJ_NOTICE_IGNORE,
};
use angband::player::types::Player;
use angband::types::misc::{ObjectKindId, RandomValue};
use angband::types::state::{GameData, GameState};

fn report(case: &str, observed: u8, expected: u8) {
    println!("ignore-decision {case} {observed}");
    assert_eq!(observed, expected, "{case}");
}

fn data() -> GameData {
    let mut data = GameData::default();
    data.object_kinds.records = (0..=TV_SWORD.max(TV_RING).max(TV_FLASK))
        .map(|tval| ObjectKind {
            tval,
            kidx: tval as u32,
            name: Some(c"Test item".to_owned()),
            ..ObjectKind::default()
        })
        .collect();
    data
}

fn object(tval: i32) -> Object {
    Object {
        tval: tval as u8,
        kind: Some(ObjectKindId(tval as u32)),
        ..Object::default()
    }
}

fn level(case: &str, data: &GameData, obj: &Object, known: Option<&Object>, expected: u8) {
    report(case, ignore_level_of(data, Some(obj), known), expected);
}

#[test]
fn quality_uses_minimum_base_traits_and_remembered_evidence() {
    let mut data = data();
    let kind = &mut data.object_kinds.records[TV_SWORD as usize];
    kind.to_d = RandomValue {
        base: -5,
        dice: 2,
        sides: 4,
        m_bonus: 9,
    };
    kind.to_h.base = 5;
    let mut obj = object(TV_SWORD);
    let mut known = object(TV_SWORD);
    obj.to_d = -3;
    known.to_d = -3;
    level("no-knowledge", &data, &obj, None, 5);
    level("average-at-base", &data, &obj, Some(&known), 2);
    obj.to_h = 1;
    known.to_h = 1;
    level("positive-below-base", &data, &obj, Some(&known), 3);
    obj.to_d = -4;
    known.to_d = -4;
    obj.to_a = 1;
    known.to_a = 1;
    level("damage-outweighs-hit-and-ac", &data, &obj, Some(&known), 1);
    obj.ego = Some(EgoItemId(1));
    level("fully-known-ego", &data, &obj, Some(&known), 4);
    obj.ego = None;
    obj.artifact = Some(ArtifactId(1));
    level("fully-known-artifact", &data, &obj, Some(&known), 5);
    known.to_a = 0;
    known.notice = OBJ_NOTICE_ASSESSED as u8;
    level("assessed-artifact", &data, &obj, Some(&known), 5);
    obj.artifact = None;
    level("assessed-partial", &data, &obj, Some(&known), 4);
    known.notice = 0;
    level("unassessed-partial", &data, &obj, Some(&known), 5);
}

#[test]
fn jewelry_uses_remembered_positive_modifiers_and_combat_values() {
    let data = data();
    let mut obj = object(TV_RING);
    let mut known = object(TV_RING);
    obj.to_a = 8;
    known.modifiers[0] = -1;
    level("jewelry-negative-modifier", &data, &obj, Some(&known), 2);
    known.to_h = -1;
    level("jewelry-negative-combat", &data, &obj, Some(&known), 1);
    known.modifiers[1] = 1;
    level("jewelry-positive-modifier", &data, &obj, Some(&known), 2);
    known.modifiers[1] = 0;
    known.to_d = 1;
    level("jewelry-positive-combat", &data, &obj, Some(&known), 2);
}

fn decision(
    case: &str,
    data: &GameData,
    state: &GameState,
    obj: &Object,
    known: Option<&Object>,
    expected: bool,
) {
    report(
        case,
        u8::from(object_is_ignored(data, state, Some(obj), known)),
        u8::from(expected),
    );
}

#[test]
fn ignore_precedence_applies_protection_kind_ego_and_quality() {
    let mut data = data();
    let mut state = GameState::default();
    quarks_init(&mut state.quarks);
    let mut obj = object(TV_SWORD);
    let mut known = object(TV_SWORD);
    let sharp = ITYPE_SHARP as usize;
    state.ignore_policy.quality_levels[sharp] = 4;
    decision("decision-no-knowledge", &data, &state, &obj, None, false);
    obj.artifact = Some(ArtifactId(1));
    decision(
        "protected-artifact",
        &data,
        &state,
        &obj,
        Some(&known),
        false,
    );
    known.notice = OBJ_NOTICE_IGNORE as u8;
    decision("marked-artifact", &data, &state, &obj, Some(&known), true);
    known.notice = 0;
    obj.artifact = None;
    obj.note = quark_add(&mut state.quarks, c"test !k");
    decision(
        "protected-destroy-inscription",
        &data,
        &state,
        &obj,
        Some(&known),
        false,
    );
    obj.note = quark_add(&mut state.quarks, c"test !*");
    decision(
        "protected-all-inscription",
        &data,
        &state,
        &obj,
        Some(&known),
        false,
    );
    known.notice = OBJ_NOTICE_IGNORE as u8;
    decision(
        "marked-protected-inscription",
        &data,
        &state,
        &obj,
        Some(&known),
        true,
    );
    known.notice = 0;
    obj.note = 0;
    state.ignore_policy.quality_levels[sharp] = 0;
    data.object_kinds.records[TV_SWORD as usize].ignore = 2;
    decision("kind-unaware", &data, &state, &obj, Some(&known), true);
    data.object_kinds.records[TV_SWORD as usize].aware = true;
    decision(
        "kind-aware-excludes-unaware",
        &data,
        &state,
        &obj,
        Some(&known),
        false,
    );
    data.object_kinds.records[TV_SWORD as usize].ignore = 1;
    decision("kind-aware", &data, &state, &obj, Some(&known), true);
    data.object_kinds.records[TV_SWORD as usize].ignore = 0;
    state.ignore_policy.ego_ignores = vec![[false; ITYPE_COUNT]; 2];
    state.ignore_policy.ego_ignores[1][sharp] = true;
    obj.ego = Some(EgoItemId(1));
    report(
        "ego-preference",
        u8::from(ego_is_ignored(
            &state,
            EgoItemId(1),
            IgnoreType(ITYPE_SHARP),
        )),
        1,
    );
    decision("unknown-ego", &data, &state, &obj, Some(&known), false);
    known.ego = obj.ego;
    decision("known-ego", &data, &state, &obj, Some(&known), true);
    obj.ego = None;
    known.ego = None;
    obj.to_d = 1;
    state.ignore_policy.quality_levels[sharp] = 4;
    decision(
        "quality-unassessed",
        &data,
        &state,
        &obj,
        Some(&known),
        false,
    );
    known.notice = OBJ_NOTICE_ASSESSED as u8;
    decision(
        "quality-all-assessed",
        &data,
        &state,
        &obj,
        Some(&known),
        true,
    );
    state.ignore_policy.quality_levels[sharp] = 3;
    decision(
        "quality-good-partial",
        &data,
        &state,
        &obj,
        Some(&known),
        false,
    );
    known.to_d = obj.to_d;
    decision(
        "quality-good-fully-known",
        &data,
        &state,
        &obj,
        Some(&known),
        true,
    );
    decision(
        "uncategorized",
        &data,
        &state,
        &object(TV_FLASK),
        Some(&object(TV_FLASK)),
        false,
    );
    assert!(!ego_is_ignored(&state, EgoItemId(1), IgnoreType(ITYPE_MAX)));
    assert!(!ego_is_ignored(
        &state,
        EgoItemId(99),
        IgnoreType(ITYPE_SHARP)
    ));
}

#[test]
fn remembered_floor_decisions_resolve_the_live_slot_and_player_mode() {
    let data = data();
    let mut state = GameState::default();
    let chunk_id = cave_new(&data, &mut state, 1, 1).unwrap();
    let mut real = object(TV_SWORD);
    real.oidx = 2;
    state.chunk_mut(chunk_id).unwrap().objects[2] = Some(real);
    let chunk = state.chunk(chunk_id).unwrap();
    let mut known = object(TV_SWORD);
    known.oidx = 2;
    known.notice = OBJ_NOTICE_IGNORE as u8;
    let mut player = Player::default();
    let real = chunk.objects[2].as_ref();
    report(
        "real-eligible",
        u8::from(ignore_item_ok(
            &data,
            &state,
            Some(&player),
            real,
            Some(&known),
        )),
        1,
    );
    report(
        "remembered-eligible",
        u8::from(ignore_known_item_ok(
            &data,
            chunk,
            &state,
            Some(&player),
            Some(&known),
        )),
        1,
    );
    player.unignoring = 2;
    report(
        "real-unignore-mode",
        u8::from(ignore_item_ok(
            &data,
            &state,
            Some(&player),
            real,
            Some(&known),
        )),
        0,
    );
    report(
        "remembered-unignore-mode",
        u8::from(ignore_known_item_ok(
            &data,
            chunk,
            &state,
            Some(&player),
            Some(&known),
        )),
        0,
    );
    player.unignoring = 0;
    known.oidx = 3;
    assert!(!ignore_known_item_ok(
        &data,
        chunk,
        &state,
        Some(&player),
        Some(&known)
    ));
    assert!(!ignore_item_ok(&data, &state, None, real, Some(&known)));
}
