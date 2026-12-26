//! Ignore settings and category cases shared with the pinned C fixture.

use angband::data::gamedata::{GameData, GameSeeds};
use angband::data::init::cleanup_angband;
use angband::list::ignore_types::{
    ITYPE_BASIC_DRAGON_ARMOR, ITYPE_BODY_ARMOR, ITYPE_BOW, ITYPE_COUNT, ITYPE_MAX, ITYPE_NONE,
    ITYPE_ROBE, ITYPE_SHARP,
};
use angband::list::tvals::{TV_BOW, TV_DRAG_ARMOR, TV_FLASK, TV_SOFT_ARMOR, TV_SWORD};
use angband::obj::ignore::{
    ego_has_ignore_type, ego_ignore_toggle, ego_is_ignored, ignore_birth_init,
    ignore_name_for_type, ignore_type_of, IgnoreType,
};
use angband::obj::types::{EgoItem, EgoItemId, Object, ObjectKind, PossItem, PossItemId};
use angband::player::types::Player;
use angband::types::misc::ObjectKindId;
use angband::types::state::{GameState, Paths};
use std::ffi::CString;
use std::path::Path;

fn check(case: &str, observed: i32, expected: i32) {
    println!("ignore-policy {case} {observed}");
    assert_eq!(observed, expected, "{case}");
}

#[test]
fn categories_match_case_sensitive_bytes_in_rule_order() {
    let rows = [
        ("robe", TV_SOFT_ARMOR, c"Test \xFFRobe", ITYPE_ROBE),
        (
            "lowercase-robe",
            TV_SOFT_ARMOR,
            c"Test robe",
            ITYPE_BODY_ARMOR,
        ),
        ("bow-order", TV_BOW, c"Test Crossbow Bow", ITYPE_BOW),
        (
            "dragon-order",
            TV_DRAG_ARMOR,
            c"Test Power Red",
            ITYPE_BASIC_DRAGON_ARMOR,
        ),
        ("ordinary-sword", TV_SWORD, c"Test Sword", ITYPE_SHARP),
        ("uncategorized", TV_FLASK, c"Test Flask", ITYPE_MAX),
    ];
    let mut data = GameData::default();
    for (index, (case, tval, name, category)) in rows.into_iter().enumerate() {
        data.object_kinds.records.push(ObjectKind {
            tval,
            name: Some(name.to_owned()),
            ..ObjectKind::default()
        });
        let obj = Object {
            tval: tval as u8,
            kind: Some(ObjectKindId(index as u32)),
            ..Object::default()
        };
        check(case, ignore_type_of(&data, Some(&obj)).0, category);
    }

    data.egos.possible_items = vec![
        PossItem {
            kidx: 5,
            next: Some(PossItemId(1)),
        },
        PossItem {
            kidx: 0,
            next: None,
        },
    ];
    let ego = EgoItem {
        poss_items: Some(PossItemId(0)),
        ..EgoItem::default()
    };
    for (case, category, expected) in [
        ("ego-robe", ITYPE_ROBE, true),
        ("ego-body-armor", ITYPE_BODY_ARMOR, true),
        ("ego-unrelated-category", ITYPE_BOW, false),
    ] {
        check(
            case,
            i32::from(ego_has_ignore_type(&data, Some(&ego), IgnoreType(category))),
            i32::from(expected),
        );
    }
    assert!(!ego_has_ignore_type(&data, None, IgnoreType(ITYPE_ROBE)));
    assert_eq!(ignore_type_of(&data, None), IgnoreType(ITYPE_MAX));

    let mut state = GameState::default();
    for (case, category, named) in [
        ("robe-name", ITYPE_ROBE, true),
        ("none-name", ITYPE_NONE, false),
        ("sentinel-name", ITYPE_MAX, false),
    ] {
        let label = ignore_name_for_type(&mut state, IgnoreType(category)).unwrap();
        println!("ignore-policy {case} {}", label.to_str().unwrap());
        assert_eq!(label != c"unknown", named, "{case}");
    }
}

#[test]
fn ego_toggle_targets_one_preference_and_requests_an_ignore_pass() {
    let mut state = GameState::default();
    state.ignore_policy.ego_ignores = vec![[false; ITYPE_COUNT]; 2];
    let mut actor = Player::default();
    for (case, expected) in [("ego-toggle-on", 1), ("ego-toggle-off", 0)] {
        actor.upkeep.notice = 1;
        ego_ignore_toggle(&mut actor, &mut state, 1, ITYPE_ROBE);
        check(
            case,
            i32::from(ego_is_ignored(&state, EgoItemId(1), IgnoreType(ITYPE_ROBE))),
            expected,
        );
        assert!(!ego_is_ignored(
            &state,
            EgoItemId(0),
            IgnoreType(ITYPE_ROBE)
        ));
        assert!(!ego_is_ignored(&state, EgoItemId(1), IgnoreType(ITYPE_BOW)));
        assert_eq!(actor.upkeep.notice, 3);
    }
    check("ego-toggle-notice", actor.upkeep.notice as i32, 3);
    assert_eq!(
        state.ignore_policy.ego_ignores,
        vec![[false; ITYPE_COUNT]; 2]
    );

    actor.upkeep.notice = 1;
    ego_ignore_toggle(&mut actor, &mut state, -1, ITYPE_ROBE);
    ego_ignore_toggle(&mut actor, &mut state, 1, ITYPE_MAX);
    assert_eq!(actor.upkeep.notice, 1);
    assert_eq!(
        state.ignore_policy.ego_ignores,
        vec![[false; ITYPE_COUNT]; 2]
    );
}

#[test]
fn startup_and_birth_keep_ignore_policies_per_game() {
    let gamedata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let mut paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let ego_count = data.egos.records.len();
    assert!(ego_count > 0);
    assert_eq!(state.ignore_policy.ego_ignores.len(), ego_count);
    check(
        "startup-quality-clear",
        i32::from(state.ignore_policy.quality_levels == [0; ITYPE_COUNT]),
        1,
    );
    check(
        "startup-egos-clear",
        i32::from(
            state
                .ignore_policy
                .ego_ignores
                .iter()
                .all(|row| *row == [false; ITYPE_COUNT]),
        ),
        1,
    );

    state.ignore_policy.quality_levels.fill(4);
    state.ignore_policy.ego_ignores.fill([true; ITYPE_COUNT]);
    for kind in &mut data.object_kinds.records {
        kind.ignore = 0xff;
    }
    data.object_kinds.records[0].aware = true;
    data.object_kinds.records[0].note_aware = 19;
    let (other_data, other) = GameData::load(&paths, GameSeeds::default()).unwrap();
    assert_eq!(
        other.ignore_policy.ego_ignores,
        vec![[false; ITYPE_COUNT]; other_data.egos.records.len()]
    );
    assert_eq!(other.ignore_policy.quality_levels, [0; ITYPE_COUNT]);
    assert!(other_data
        .object_kinds
        .records
        .iter()
        .all(|kind| kind.ignore == 0));
    assert_eq!(state.ignore_policy.quality_levels, [4; ITYPE_COUNT]);
    assert_eq!(
        state.ignore_policy.ego_ignores,
        vec![[true; ITYPE_COUNT]; ego_count]
    );

    ignore_birth_init(&mut data, &mut state);
    check(
        "birth-quality-reset",
        i32::from(state.ignore_policy.quality_levels == [0; ITYPE_COUNT]),
        1,
    );
    check(
        "birth-egos-reset",
        i32::from(state.ignore_policy.ego_ignores == vec![[false; ITYPE_COUNT]; ego_count]),
        1,
    );
    check(
        "birth-kinds-reset",
        i32::from(
            data.object_kinds
                .records
                .iter()
                .all(|kind| kind.ignore == 0),
        ),
        1,
    );
    check(
        "birth-keeps-awareness-and-note",
        i32::from(
            data.object_kinds.records[0].aware && data.object_kinds.records[0].note_aware == 19,
        ),
        1,
    );

    cleanup_angband(&mut paths, &mut data, &mut Default::default(), &mut state);
    assert!(state.ignore_policy.ego_ignores.is_empty());
    assert_eq!(
        other.ignore_policy.ego_ignores.len(),
        other_data.egos.records.len()
    );
}
