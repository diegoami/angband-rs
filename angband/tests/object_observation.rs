//! Basic observation cases for the pinned C fixture and Rust object arenas.

use angband::cave::square::{
    square_excise_object, square_object, square_sense_pile, square_set_obj,
};
use angband::cave::{cave_new, list_object};
use angband::list::tvals::{TV_BOW, TV_GOLD, TV_NULL, TV_POTION, TV_SOFT_ARMOR};
use angband::obj::knowledge::{object_has_standard_to_h, object_see, object_set_base_known};
use angband::obj::pile::pile_insert_end;
use angband::obj::types::{FlavorId, Object, ObjectKind};
use angband::player::types::{ChunkId, Player};
use angband::types::misc::{EffectId, Loc, ObjectKindId, RandomValue};
use angband::types::state::{GameData, GameState};

#[test]
fn standard_to_hit_uses_the_loaded_armor_modifier() {
    let mut data = GameData::default();
    let mut actual = Object {
        to_h: 3,
        ..Object::default()
    };
    let mut check = |name, expected, actual: &Object, kind_to_h| {
        data.object_kinds.records = vec![ObjectKind {
            to_h: kind_to_h,
            ..ObjectKind::default()
        }];
        let observed = object_has_standard_to_h(&data, actual);
        println!("observation-case {name} {}", u8::from(observed));
        assert_eq!(observed, expected, "{name}");
    };
    let fixed = RandomValue {
        base: 3,
        ..RandomValue::default()
    };
    check("kindless", true, &actual, fixed);
    actual.kind = Some(ObjectKindId(0));
    actual.tval = TV_POTION as u8;
    check("other-kind-bonus", false, &actual, fixed);
    actual.to_h = 0;
    check("other-kind-zero", true, &actual, fixed);
    actual.tval = TV_SOFT_ARMOR as u8;
    check("fixed-armor-zero", false, &actual, fixed);
    actual.to_h = 3;
    check("fixed-armor-bonus", true, &actual, fixed);
    let variable = RandomValue {
        dice: 1,
        sides: 2,
        ..fixed
    };
    check("variable-armor-bonus", false, &actual, variable);
    actual.to_h = 0;
    check("variable-armor-zero", true, &actual, variable);
}

#[test]
fn base_knowledge_preserves_learned_values_and_reveals_visible_details() {
    let mut data = GameData::default();
    let learned = Object {
        dd: 1,
        ds: 2,
        ac: 1,
        ..Object::default()
    };
    let mut actual = Object {
        kind: Some(ObjectKindId(0)),
        tval: TV_SOFT_ARMOR as u8,
        sval: 6,
        number: 2,
        weight: 13,
        to_h: -2,
        ..Object::default()
    };
    data.object_kinds.records.push(ObjectKind {
        dd: 2,
        ds: 4,
        ac: 8,
        to_h: RandomValue {
            base: -2,
            ..RandomValue::default()
        },
        ..ObjectKind::default()
    });
    let mut known = Object {
        dd: 9,
        ..Object::default()
    };
    object_set_base_known(&data, &learned, &actual, &mut known);
    assert_eq!(known.kind, actual.kind);
    assert_eq!(
        (known.tval, known.sval, known.number, known.weight),
        (actual.tval, 6, 2, 13)
    );
    assert_eq!((known.dd, known.ds, known.ac, known.to_h), (9, 8, 8, -2));
    println!(
        "observation-case base-armor {} {} {} {} {} {} {} {}",
        u8::from(known.kind == actual.kind && known.tval == actual.tval),
        known.sval,
        known.number,
        known.weight,
        known.dd,
        known.ds,
        known.ac,
        known.to_h
    );

    actual.effect = Some(EffectId(1));
    actual.pval = 5;
    for (name, tval, aware, flavored, kind_effect, expected) in [
        (
            "visible-nonwearable",
            TV_POTION,
            false,
            false,
            false,
            (5, true),
        ),
        ("unaware-flavor", TV_POTION, false, true, false, (13, false)),
        ("aware-flavor", TV_POTION, true, true, false, (5, true)),
        (
            "aware-wearable-effect",
            TV_SOFT_ARMOR,
            true,
            false,
            true,
            (13, true),
        ),
        (
            "launcher-multiplier",
            TV_BOW,
            false,
            false,
            false,
            (5, false),
        ),
    ] {
        actual.tval = tval as u8;
        actual.to_h = 0;
        data.object_kinds.records[0] = ObjectKind {
            aware,
            flavor: flavored.then_some(FlavorId(1)),
            effect: kind_effect.then_some(EffectId(1)),
            ..ObjectKind::default()
        };
        let mut known = Object {
            pval: 13,
            ..Object::default()
        };
        object_set_base_known(&data, &learned, &actual, &mut known);
        let seen_effect = known.effect == actual.effect;
        println!(
            "observation-case {name} {} {}",
            known.pval,
            u8::from(seen_effect)
        );
        assert_eq!((known.pval, seen_effect), expected, "{name}");
    }
}

fn observation_level() -> (GameData, GameState, Player, ChunkId, ChunkId) {
    let mut data = GameData::default();
    data.object_kinds.records = vec![
        ObjectKind {
            name: Some(c"<unknown item>".to_owned()),
            tval: TV_NULL,
            sval: 7,
            ..ObjectKind::default()
        },
        ObjectKind {
            name: Some(c"<unknown treasure>".to_owned()),
            tval: TV_NULL,
            sval: 8,
            ..ObjectKind::default()
        },
        ObjectKind::default(),
        ObjectKind::default(),
    ];
    data.artifacts.unknown_item_kind = Some(ObjectKindId(0));
    data.artifacts.unknown_gold_kind = Some(ObjectKindId(1));
    let mut state = GameState::default();
    let live = cave_new(&data, &mut state, 4, 4).unwrap();
    let remembered = cave_new(&data, &mut state, 4, 4).unwrap();
    state.cave = Some(live);
    let player = Player {
        cave: Some(remembered),
        obj_k: Some(Box::default()),
        ..Player::default()
    };
    (data, state, player, live, remembered)
}

#[test]
fn square_sensing_and_seeing_keep_remembered_piles_aligned() {
    let (data, mut state, mut player, live, remembered) = observation_level();
    let old = Loc { x: 1, y: 1 };
    let new = Loc { x: 2, y: 1 };
    let item = list_object(
        &mut state,
        &player,
        live,
        &mut Some(Object {
            kind: Some(ObjectKindId(2)),
            tval: TV_POTION as u8,
            number: 3,
            weight: 12,
            grid: old,
            ..Object::default()
        }),
    )
    .unwrap();
    let gold = list_object(
        &mut state,
        &player,
        live,
        &mut Some(Object {
            kind: Some(ObjectKindId(3)),
            tval: TV_GOLD as u8,
            grid: old,
            ..Object::default()
        }),
    )
    .unwrap();
    let actual = state.chunk_mut(live).unwrap();
    square_set_obj(actual, old, Some(item));
    pile_insert_end(&mut actual.objects, &mut actual.squares[1][1].obj, gold);

    let gold_only = |obj: &Object| i32::from(obj.tval) == TV_GOLD;
    square_sense_pile(&data, &mut state, &mut player, live, old, Some(&gold_only));
    let known = state.chunk(remembered).unwrap();
    assert!(known.object(item).is_none());
    assert_eq!(square_object(known, old), Some(gold));
    assert_eq!(known.object(gold).unwrap().kind, Some(ObjectKindId(1)));
    assert_eq!(known.object(gold).unwrap().sval, 8);

    square_sense_pile(&data, &mut state, &mut player, live, old, None);
    let known = state.chunk(remembered).unwrap();
    assert_eq!(square_object(known, old), Some(gold));
    assert_eq!(known.object(gold).unwrap().next, Some(item));
    assert_eq!(known.object(item).unwrap().prev, Some(gold));
    assert_eq!(known.object(item).unwrap().kind, Some(ObjectKindId(0)));
    assert_eq!(known.object(item).unwrap().sval, 7);
    assert_eq!(known.object(item).unwrap().number, 1);

    let actual = state.chunk_mut(live).unwrap();
    square_excise_object(actual, old, item);
    actual.objects[usize::from(item.0)].as_mut().unwrap().grid = new;
    square_set_obj(actual, new, Some(item));
    object_see(&data, &mut state, live, &player, item);

    let known = state.chunk(remembered).unwrap();
    assert_eq!(square_object(known, old), Some(gold));
    assert_eq!(known.object(gold).unwrap().next, None);
    assert_eq!(square_object(known, new), Some(item));
    let observed = known.object(item).unwrap();
    assert_eq!(observed.kind, Some(ObjectKindId(2)));
    assert_eq!(
        (observed.oidx, observed.number, observed.weight),
        (item.0, 3, 12)
    );
    assert_eq!(observed.prev, None);
    assert_eq!(
        state.chunk(live).unwrap().object(item).unwrap().known,
        Some(item)
    );

    let actual = state.chunk_mut(live).unwrap();
    square_excise_object(actual, old, gold);
    actual.objects[usize::from(gold.0)].as_mut().unwrap().grid = new;
    pile_insert_end(&mut actual.objects, &mut actual.squares[1][2].obj, gold);
    square_sense_pile(&data, &mut state, &mut player, live, old, None);
    let known = state.chunk(remembered).unwrap();
    assert_eq!(square_object(known, old), None);
    assert_eq!(known.object(gold).unwrap().grid, Loc::default());
    assert_eq!(
        state.chunk(live).unwrap().object(gold).unwrap().known,
        Some(gold)
    );

    square_sense_pile(&data, &mut state, &mut player, live, new, Some(&gold_only));
    let known = state.chunk(remembered).unwrap();
    assert_eq!(square_object(known, new), Some(item));
    assert_eq!(known.object(item).unwrap().next, Some(gold));
    assert_eq!(known.object(gold).unwrap().prev, Some(item));
}

#[test]
fn seeing_a_held_item_updates_its_record_without_joining_a_floor_pile() {
    let (data, mut state, player, live, remembered) = observation_level();
    let item = list_object(
        &mut state,
        &player,
        live,
        &mut Some(Object {
            kind: Some(ObjectKindId(2)),
            tval: TV_POTION as u8,
            number: 2,
            held_m_idx: 1,
            ..Object::default()
        }),
    )
    .unwrap();
    object_see(&data, &mut state, live, &player, item);
    let known = state.chunk_mut(remembered).unwrap();
    assert_eq!(square_object(known, Loc::default()), None);
    assert_eq!(known.object(item).unwrap().number, 2);
    known.objects[usize::from(item.0)].as_mut().unwrap().to_h = 11;

    state.chunk_mut(live).unwrap().objects[usize::from(item.0)]
        .as_mut()
        .unwrap()
        .number = 4;
    object_see(&data, &mut state, live, &player, item);
    let known = state.chunk(remembered).unwrap().object(item).unwrap();
    assert_eq!((known.number, known.to_h), (4, 11));
}
