//! Synthetic record cases mirrored in the pinned C knowledge fixture.

use angband::base::bitflag::{flag_has, flag_on};
use angband::cave::cave_new;
use angband::cave::square::{square_object, square_set_obj};
use angband::game::event::event_add_handler;
use angband::game::message::{message_str, messages_init, messages_num};
use angband::list::elements::{ELEM_ACID, ELEM_FIRE};
use angband::list::kind_flags::KF_EASY_KNOW;
use angband::list::object_flags::{OF_FREE_ACT, OF_REGEN};
use angband::list::tvals::{TV_CHEST, TV_FLASK, TV_POTION, TV_RING, TV_SOFT_ARMOR};
use angband::obj::ignore::{kind_is_ignored_aware, kind_is_ignored_unaware};
use angband::obj::knowledge::{
    easy_know, object_effect_is_known, object_element_is_known, object_flag_is_known,
    object_flavor_aware, object_flavor_is_aware, object_flavor_tried, object_flavor_was_tried,
    object_fully_known, object_has_rune, object_is_known_artifact, object_runes_known,
    player_know_object, player_knows_brand, player_knows_curse, player_knows_ego,
    player_knows_rune, player_knows_slay, project_object_knowledge, Rune, RuneVariety,
};
use angband::obj::types::{
    ArtifactId, Brand, Curse, CurseData, DetachedObject, EgoItem, EgoItemId, ElementInfo, Flavor,
    FlavorId, Object, ObjectKind, ObjectLocation, Slay, ELEM_MAX, KF_SIZE, OBJ_NOTICE_ASSESSED,
    OF_SIZE,
};
use angband::player::types::Player;
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::{
    EffectId, HostDataId, Loc, ObjectContainer, ObjectId, ObjectKindId, ObjectRef, RandomValue,
};
use angband::types::state::{EventBus, GameData, GameState, Messages, Rng};
use angband::types::store::{Store, StoreId};
use std::cell::RefCell;

fn check(name: &str, observed: bool, expected: bool) {
    println!("knowledge-case {name} {}", u8::from(observed));
    assert_eq!(observed, expected, "{name}");
}

#[test]
fn flavor_awareness_refreshes_gear_and_stores_once() {
    let mut data = GameData::default();
    data.constants.ordinary_kind_max = 2;
    data.constants.store_max = 2;
    data.object_kinds.records = vec![
        ObjectKind {
            kidx: 1,
            flavor: Some(FlavorId(0)),
            dd: 2,
            ds: 3,
            ac: 4,
            ignore: 0x02,
            ..ObjectKind::default()
        },
        ObjectKind {
            kidx: 2,
            ..ObjectKind::default()
        },
    ];
    let flavor = Some(ObjectKindId(0));
    let other = Some(ObjectKindId(1));
    let effect = Some(EffectId(1));
    let mut detached = Some(DetachedObject {
        real: Object {
            kind: flavor,
            effect,
            weight: 7,
            ..Object::default()
        },
        known: Some(Object {
            weight: 31,
            ..Object::default()
        }),
    });
    let mut player = Player {
        obj_k: Some(Box::new(Object {
            dd: 1,
            ds: 1,
            ac: 1,
            ..Object::default()
        })),
        gear: Some(ObjectId(2)),
        gear_k: Some(ObjectId(0)),
        gear_slots: vec![
            Some(Object {
                kind: other,
                known: Some(ObjectId(2)),
                prev: Some(ObjectId(2)),
                tval: TV_POTION as u8,
                number: 4,
                ..Object::default()
            }),
            Some(Object::default()),
            Some(Object {
                kind: flavor,
                known: Some(ObjectId(0)),
                next: Some(ObjectId(0)),
                tval: TV_POTION as u8,
                number: 3,
                pval: 11,
                effect,
                ..Object::default()
            }),
        ],
        known_gear_slots: vec![Some(Object::default()), None, Some(Object::default())],
        ..Player::default()
    };
    player.upkeep.notice = 1;
    let mut state = GameState {
        stores: vec![
            Store {
                stock: Some(ObjectId(1)),
                stock_k: Some(ObjectId(0)),
                stock_slots: vec![
                    None,
                    Some(Object {
                        kind: flavor,
                        known: Some(ObjectId(0)),
                        tval: TV_POTION as u8,
                        number: 5,
                        pval: 13,
                        effect,
                        ..Object::default()
                    }),
                ],
                known_stock_slots: vec![Some(Object::default())],
                ..Store::default()
            },
            Store {
                stock: Some(ObjectId(0)),
                stock_k: Some(ObjectId(1)),
                stock_slots: vec![Some(Object {
                    kind: other,
                    known: Some(ObjectId(1)),
                    tval: TV_POTION as u8,
                    number: 6,
                    ..Object::default()
                })],
                known_stock_slots: vec![None, Some(Object::default())],
                ..Store::default()
            },
        ],
        ..GameState::default()
    };
    let mut events = EventBus::default();
    object_flavor_aware(
        &mut data,
        &mut state,
        &mut events,
        &mut player,
        ObjectLocation::Detached(&mut detached),
    );

    let kind = &data.object_kinds.records[0];
    let known = detached.as_ref().unwrap().known.as_ref().unwrap();
    check(
        "awareness-target-effect",
        kind.aware && known.effect == effect && known.weight == 31,
        true,
    );
    check(
        "awareness-ignores",
        kind_is_ignored_aware(Some(kind))
            && kind_is_ignored_unaware(Some(kind))
            && player.upkeep.notice == 3,
        true,
    );
    let carried = player.known_gear_slots[0].as_ref().unwrap();
    check(
        "awareness-carried",
        carried.kind == flavor
            && carried.number == 3
            && carried.pval == 11
            && carried.effect == effect
            && (carried.dd, carried.ds, carried.ac) == (2, 3, 4),
        true,
    );
    let other_carried = player.known_gear_slots[2].as_ref().unwrap();
    check(
        "awareness-other-carried",
        other_carried.kind == other
            && other_carried.number == 4
            && !data.object_kinds.records[1].aware,
        true,
    );
    let stock = state.stores[0].known_stock_slots[0].as_ref().unwrap();
    let other_stock = state.stores[1].known_stock_slots[1].as_ref().unwrap();
    check(
        "awareness-stores",
        stock.kind == flavor
            && (stock.number, stock.pval, stock.effect) == (5, 13, effect)
            && (other_stock.kind, other_stock.number) == (other, 6),
        true,
    );

    detached.as_mut().unwrap().known.as_mut().unwrap().effect = None;
    player.known_gear_slots[0].as_mut().unwrap().number = 1;
    state.stores[0].known_stock_slots[0]
        .as_mut()
        .unwrap()
        .number = 1;
    player.upkeep.notice = 1;
    object_flavor_aware(
        &mut data,
        &mut state,
        &mut events,
        &mut player,
        ObjectLocation::Detached(&mut detached),
    );
    check(
        "awareness-idempotent",
        detached
            .as_ref()
            .unwrap()
            .known
            .as_ref()
            .unwrap()
            .effect
            .is_none()
            && player.known_gear_slots[0].as_ref().unwrap().number == 1
            && state.stores[0].known_stock_slots[0]
                .as_ref()
                .unwrap()
                .number
                == 1
            && player.upkeep.notice == 1,
        true,
    );

    let actual = &detached.as_ref().unwrap().real;
    let other = player.gear_object(ObjectId(0)).unwrap();
    object_flavor_tried(&mut data, actual);
    object_flavor_tried(&mut data, other);
    check(
        "awareness-ordinary-tried",
        object_flavor_was_tried(&data, actual),
        true,
    );
    check(
        "awareness-special-tried",
        object_flavor_was_tried(&data, other),
        false,
    );
}

#[test]
fn flavor_awareness_targets_the_linked_gear_or_specific_store_record() {
    let mut data = GameData::default();
    data.object_kinds
        .records
        .resize_with(3, ObjectKind::default);
    let item = |kind, known, effect| Object {
        kind: Some(ObjectKindId(kind)),
        known: Some(ObjectId(known)),
        tval: TV_SOFT_ARMOR as u8,
        effect: Some(EffectId(effect)),
        ..Object::default()
    };
    let mut state = GameState {
        stores: vec![
            Store {
                stock: Some(ObjectId(0)),
                stock_k: Some(ObjectId(0)),
                stock_slots: vec![Some(item(1, 0, 7))],
                known_stock_slots: vec![Some(Object::default())],
                ..Store::default()
            },
            Store {
                stock: Some(ObjectId(0)),
                stock_k: Some(ObjectId(1)),
                stock_slots: vec![Some(item(2, 1, 8))],
                known_stock_slots: vec![None, Some(Object::default())],
                ..Store::default()
            },
        ],
        ..GameState::default()
    };
    let mut player = Player {
        obj_k: Some(Box::default()),
        gear: Some(ObjectId(0)),
        gear_k: Some(ObjectId(1)),
        gear_slots: vec![Some(item(0, 1, 5))],
        known_gear_slots: vec![None, Some(Object::default())],
        ..Player::default()
    };
    let mut events = EventBus::default();

    object_flavor_aware(
        &mut data,
        &mut state,
        &mut events,
        &mut player,
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id: ObjectId(0),
        }),
    );
    object_flavor_aware(
        &mut data,
        &mut state,
        &mut events,
        &mut player,
        ObjectLocation::Stock {
            store: StoreId(1),
            id: ObjectId(0),
        },
    );

    assert!(data.object_kinds.records[0].aware);
    assert!(!data.object_kinds.records[1].aware);
    assert!(data.object_kinds.records[2].aware);
    assert_eq!(player.upkeep.notice, 0x02);
    assert_eq!(
        player.known_gear_slots[1].as_ref().unwrap().effect,
        Some(EffectId(5))
    );
    assert_eq!(
        state.stores[0].known_stock_slots[0]
            .as_ref()
            .unwrap()
            .effect,
        None
    );
    assert_eq!(
        state.stores[1].known_stock_slots[1]
            .as_ref()
            .unwrap()
            .effect,
        Some(EffectId(8))
    );
}

thread_local! {
    static FLAVOR_REDRAWS: RefCell<Vec<Loc>> = const { RefCell::new(Vec::new()) };
}

fn record_flavor_redraw(_: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let Some(GameEventData::Point(grid)) = data else {
        panic!("flavor redraw must carry a grid");
    };
    FLAVOR_REDRAWS.with(|redraws| redraws.borrow_mut().push(*grid));
}

#[test]
fn flavor_awareness_lights_matching_floor_piles_in_grid_order() {
    let mut data = GameData::default();
    data.object_kinds
        .records
        .resize_with(2, ObjectKind::default);
    let mut state = GameState::default();
    let active = cave_new(&data, &mut state, 4, 4).unwrap();
    let remembered = cave_new(&data, &mut state, 4, 4).unwrap();
    state.cave = Some(active);
    let mut player = Player {
        cave: Some(remembered),
        ..Player::default()
    };
    let target = ObjectId(1);
    let upper = Loc { x: 3, y: 1 };
    let lower = Loc { x: 2, y: 3 };
    let chunk = state.chunk_mut(active).unwrap();
    for (id, grid, kind, next, head) in [
        (1, upper, 0, None, true),
        (2, lower, 1, Some(ObjectId(3)), true),
        (3, lower, 0, Some(ObjectId(4)), false),
        (4, lower, 0, None, false),
        (5, Loc { x: 1, y: 0 }, 0, None, true),
        (6, Loc { x: 0, y: 1 }, 0, None, true),
        (7, Loc { x: 1, y: 1 }, 1, None, true),
    ] {
        let object_id = ObjectId(id);
        chunk.objects[usize::from(id)] = Some(Object {
            oidx: id,
            grid,
            kind: Some(ObjectKindId(kind)),
            prev: match id {
                3 | 4 => Some(ObjectId(id - 1)),
                _ => None,
            },
            next,
            known: (object_id == target).then_some(target),
            effect: Some(EffectId(1)),
            ..Object::default()
        });
        if head {
            square_set_obj(chunk, grid, Some(object_id));
        }
    }
    state.chunk_mut(remembered).unwrap().objects[usize::from(target.0)] = Some(Object {
        oidx: target.0,
        weight: 15,
        ..Object::default()
    });
    let mut events = EventBus::default();
    event_add_handler(
        &mut events,
        GameEventType::EVENT_MAP,
        record_flavor_redraw,
        None,
    );
    let reference = ObjectRef {
        container: ObjectContainer::Chunk,
        id: target,
    };
    object_flavor_aware(
        &mut data,
        &mut state,
        &mut events,
        &mut player,
        ObjectLocation::Listed(reference),
    );

    FLAVOR_REDRAWS.with(|redraws| assert_eq!(redraws.take(), vec![upper, lower]));
    assert_ne!(player.upkeep.redraw, 0);
    let known = state.chunk(remembered).unwrap().object(target).unwrap();
    assert_eq!((known.effect, known.weight), (Some(EffectId(1)), 15));
    assert!(state
        .chunk(remembered)
        .unwrap()
        .object(ObjectId(3))
        .is_none());
    let chunk = state.chunk(active).unwrap();
    assert_eq!(square_object(chunk, lower), Some(ObjectId(2)));
    assert_eq!(chunk.object(ObjectId(2)).unwrap().next, Some(ObjectId(3)));

    player.upkeep.redraw = 0;
    object_flavor_aware(
        &mut data,
        &mut state,
        &mut events,
        &mut player,
        ObjectLocation::Listed(reference),
    );
    FLAVOR_REDRAWS.with(|redraws| assert!(redraws.borrow().is_empty()));
    assert_eq!(player.upkeep.redraw, 0);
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
    ego.modifiers[0] = RandomValue {
        m_bonus: 65_535,
        ..RandomValue::default()
    };
    check(
        "ego-narrowed-bonus",
        query(&mut player, &mut ego, None),
        true,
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

fn knowledge_fixture() -> GameData {
    let mut data = GameData::default();
    data.constants.ordinary_kind_max = 3;
    data.constants.pack_size = 1;
    data.curses.records.resize(2, Curse::default());
    data.flavors.records.push(Flavor {
        text: Some(c"ash gray".to_owned()),
        ..Flavor::default()
    });
    data.object_kinds.records = vec![
        ObjectKind::default(),
        ObjectKind {
            kidx: 1,
            tval: TV_FLASK,
            name: Some(c"& Gizmo~".to_owned()),
            ..ObjectKind::default()
        },
        ObjectKind {
            kidx: 2,
            tval: TV_RING,
            name: Some(c"Tracing".to_owned()),
            flavor: Some(FlavorId(0)),
            ..ObjectKind::default()
        },
        ObjectKind {
            kidx: 3,
            tval: TV_SOFT_ARMOR,
            name: Some(c"& Tabard~".to_owned()),
            effect: Some(EffectId(1)),
            ..ObjectKind::default()
        },
    ];
    let mut ego = EgoItem {
        eidx: 1,
        name: Some(c"of Calibration".to_owned()),
        ..EgoItem::default()
    };
    ego.modifiers[0] = RandomValue {
        base: -1,
        dice: 1,
        sides: 2,
        ..RandomValue::default()
    };
    data.egos.records = vec![EgoItem::default(), ego];
    data
}

fn assessed_record(kind: u32, tval: i32, ego: bool) -> Object {
    let mut actual = Object {
        kind: Some(ObjectKindId(kind)),
        tval: tval as u8,
        number: 1,
        effect: Some(EffectId(1)),
        ego: ego.then_some(EgoItemId(1)),
        ..Object::default()
    };
    actual.el_info[ELEM_ACID as usize].flags = 4;
    actual
}

fn remembered_assessed(actual: &Object) -> Object {
    Object {
        kind: actual.kind,
        tval: actual.tval,
        number: actual.number,
        notice: OBJ_NOTICE_ASSESSED as u8,
        ..Object::default()
    }
}

fn check_applied(
    label: &str,
    data: &GameData,
    messages: &Messages,
    actual: &Object,
    known: &Object,
    expected: &str,
) {
    let kind = &data.object_kinds.records[actual.kind.unwrap().0 as usize];
    let ego_seen = actual
        .ego
        .is_some_and(|id| data.egos.records[id.0 as usize].everseen);
    let status = format!(
        "{} {} {} {} {} {} {} {} |{}|",
        u8::from(known.ego.is_some()),
        u8::from(ego_seen),
        u8::from(kind.aware),
        u8::from(kind.everseen),
        u8::from(known.effect.is_some()),
        known.el_info[ELEM_ACID as usize].flags,
        u8::from(object_fully_known(data, actual, Some(known))),
        messages_num(messages),
        message_str(messages, 0).to_string_lossy(),
    );
    println!("knowledge-case {label} {status}");
    assert_eq!(status, expected, "{label}");
}

#[test]
fn applied_knowledge_reports_carried_and_ground_discoveries_once() {
    let mut data = knowledge_fixture();
    let mut state = GameState::default();
    let mut events = EventBus::default();
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut player = Player {
        obj_k: Some(Box::new(Object {
            curses: vec![CurseData::default(); 2],
            ..Object::default()
        })),
        gear: Some(ObjectId(0)),
        ..Player::default()
    };
    player.upkeep.inven = vec![Some(ObjectId(0))];

    let gear = ObjectRef {
        container: ObjectContainer::Gear,
        id: ObjectId(0),
    };
    let mut actual = assessed_record(1, TV_FLASK, true);
    actual.known = Some(ObjectId(2));
    let known = remembered_assessed(&actual);
    player.gear_slots = vec![Some(actual)];
    player.known_gear_slots = vec![None, None, Some(known)];

    for label in ["apply-ego-carried", "apply-ego-repeat"] {
        player_know_object(
            &mut data,
            &mut state,
            &mut messages,
            &mut events,
            &mut player,
            ObjectLocation::Listed(gear),
        );
        check_applied(
            label,
            &data,
            &messages,
            player.gear_object(gear.id).unwrap(),
            player.known_gear_slots[2].as_ref().unwrap(),
            "1 1 0 0 1 4 1 1 |You have a Gizmo of Calibration (a).|",
        );
        assert_eq!(angband::game::message::message_count(&messages, 0), 1);
    }

    messages_init(&mut messages);
    data.egos.records[1].everseen = false;
    let mut special = assessed_record(3, TV_SOFT_ARMOR, true);
    special.known = Some(ObjectId(2));
    player.known_gear_slots[2] = Some(remembered_assessed(&special));
    player.gear_slots[0] = Some(special);
    player_know_object(
        &mut data,
        &mut state,
        &mut messages,
        &mut events,
        &mut player,
        ObjectLocation::Listed(gear),
    );
    check_applied(
        "apply-special",
        &data,
        &messages,
        player.gear_object(gear.id).unwrap(),
        player.known_gear_slots[2].as_ref().unwrap(),
        "1 0 1 0 1 4 1 0 ||",
    );

    let live = cave_new(&data, &mut state, 3, 3).unwrap();
    let remembered = cave_new(&data, &mut state, 3, 3).unwrap();
    state.cave = Some(live);
    player.cave = Some(remembered);
    player.gear = None;
    player.grid = Loc { x: 1, y: 1 };

    let id = ObjectId(1);
    let floor = ObjectRef {
        container: ObjectContainer::Chunk,
        id,
    };
    let mut ring = assessed_record(2, TV_RING, false);
    ring.oidx = id.0;
    ring.known = Some(id);
    ring.grid = player.grid;
    ring.curses = vec![
        CurseData::default(),
        CurseData {
            power: 5,
            timeout: 0,
        },
    ];
    let mut known = remembered_assessed(&ring);
    known.oidx = id.0;
    state.chunk_mut(remembered).unwrap().objects[1] = Some(known);
    let chunk = state.chunk_mut(live).unwrap();
    chunk.objects[1] = Some(ring);
    square_set_obj(chunk, player.grid, Some(id));
    for (label, expected) in [
        (
            "apply-jewelry-ground",
            "0 0 1 1 1 0 0 1 |On the ground: a Ring of Tracing {??}.|",
        ),
        ("apply-jewelry-away", "0 0 1 0 1 0 0 0 ||"),
        ("apply-jewelry-artifact", "0 0 1 0 1 0 0 0 ||"),
    ] {
        if label == "apply-jewelry-away" {
            messages_init(&mut messages);
            player.grid.x = 2;
            data.object_kinds.records[2].everseen = false;
        }
        if label == "apply-jewelry-artifact" {
            player.grid.x = 1;
            state.chunk_mut(live).unwrap().objects[1]
                .as_mut()
                .unwrap()
                .artifact = Some(ArtifactId(1));
        }
        player_know_object(
            &mut data,
            &mut state,
            &mut messages,
            &mut events,
            &mut player,
            ObjectLocation::Listed(floor),
        );
        check_applied(
            label,
            &data,
            &messages,
            state.chunk(live).unwrap().object(id).unwrap(),
            state.chunk(remembered).unwrap().object(id).unwrap(),
            expected,
        );
    }
}

#[test]
fn applied_knowledge_resolves_detached_and_store_records_and_checks_missing_pairs() {
    let mut data = knowledge_fixture();
    let mut state = GameState::default();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let mut player = Player {
        obj_k: Some(Box::default()),
        gear_slots: vec![Some(Object {
            known: Some(ObjectId(2)),
            ..Object::default()
        })],
        ..Player::default()
    };
    messages_init(&mut messages);

    let mut unassessed = assessed_record(1, TV_FLASK, true);
    unassessed.pval = 14;
    let mut known = remembered_assessed(&unassessed);
    known.notice = 0;
    known.modifiers[0] = 6;
    let mut detached = Some(DetachedObject {
        real: unassessed,
        known: Some(known),
    });
    player_know_object(
        &mut data,
        &mut state,
        &mut messages,
        &mut events,
        &mut player,
        ObjectLocation::Detached(&mut detached),
    );
    let known = detached.as_ref().unwrap().known.as_ref().unwrap();
    assert_eq!(
        (known.pval, known.modifiers[0], known.effect, known.ego),
        (14, 6, Some(EffectId(1)), None)
    );
    assert_eq!(known.el_info[ELEM_ACID as usize].flags, 0);

    let mut stock = assessed_record(3, TV_SOFT_ARMOR, true);
    stock.known = Some(ObjectId(2));
    let known = remembered_assessed(&stock);
    state.stores = vec![
        Store::default(),
        Store {
            stock: Some(ObjectId(0)),
            stock_slots: vec![Some(stock)],
            known_stock_slots: vec![Some(Object::default()), None, Some(known)],
            ..Store::default()
        },
    ];
    let mut empty = None;
    for target in [
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id: ObjectId(0),
        }),
        ObjectLocation::Stock {
            store: StoreId(0),
            id: ObjectId(0),
        },
        ObjectLocation::Stock {
            store: StoreId(1),
            id: ObjectId(0),
        },
        ObjectLocation::Detached(&mut empty),
    ] {
        player_know_object(
            &mut data,
            &mut state,
            &mut messages,
            &mut events,
            &mut player,
            target,
        );
    }
    let right = state.stores[1].known_stock_slots[2].as_ref().unwrap();
    assert_eq!(
        (
            right.effect,
            right.ego,
            right.el_info[ELEM_ACID as usize].flags
        ),
        (Some(EffectId(1)), Some(EgoItemId(1)), 4)
    );
    assert_eq!(
        state.stores[1].known_stock_slots[0]
            .as_ref()
            .unwrap()
            .effect,
        None
    );
    assert_eq!(messages_num(&messages), 0);
}
