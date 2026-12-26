//! Synthetic inventory ordering cases shared with the pinned C fixture.

use angband::base::bitflag::flag_on;
use angband::base::quark::{quark_add, quarks_init};
use angband::game::event::event_add_handler;
use angband::game::message::{messages_init, messages_num};
use angband::list::equip_slots::{EQUIP_BOW, EQUIP_LIGHT};
use angband::list::object_flags::{OF_MAX, OF_THROWING};
use angband::list::object_modifiers::OBJ_MOD_MAX;
use angband::list::tvals::{
    TV_ARROW, TV_BOLT, TV_FLASK, TV_FOOD, TV_LIGHT, TV_MAGIC_BOOK, TV_OTHER_BOOK, TV_POTION,
    TV_WAND,
};
use angband::obj::types::{
    DetachedObject, ObjProperty, Object, ObjectKind, OBJ_PROPERTY_FLAG, OBJ_PROPERTY_MOD, OF_SIZE,
    TV_MAX,
};
use angband::player::calcs::{calc_inventory, earlier_object};
use angband::player::types::{
    ClassBook, EquipSlot, EquipSlotId, Player, PlayerBody, PlayerClass, PlayerClassId,
};
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::{HostDataId, ObjectId, ObjectKindId};
use angband::types::state::{EventBus, GameData, GameState, Messages};
use std::cell::RefCell;

const ARROW: usize = 0;
const BOLT: usize = 1;
const LIGHT: usize = 2;
const FLASK: usize = 3;
const CHEAP_FOOD: usize = 4;
const PRICEY_FOOD: usize = 5;
const AWARE_POTION: usize = 6;
const UNAWARE_POTION: usize = 7;
const READABLE_BOOK: usize = 8;
const OTHER_BOOK: usize = 9;
const WAND: usize = 10;

fn data(pack: u16, quiver: u16, slot: u16) -> GameData {
    let mut data = GameData::default();
    data.constants.pack_size = pack;
    data.constants.quiver_size = quiver;
    data.constants.quiver_slot_size = slot;
    data.constants.thrown_quiver_mult = 2;
    data.object_properties.records = [
        (OBJ_PROPERTY_FLAG, 1..OF_MAX),
        (OBJ_PROPERTY_MOD, 0..OBJ_MOD_MAX),
    ]
    .into_iter()
    .flat_map(|(r#type, indices)| {
        indices.map(move |index| ObjProperty {
            next: None,
            r#type: r#type as i32,
            subtype: 0,
            id_type: 0,
            index,
            power: 0,
            mult: 0,
            type_mult: [0; TV_MAX],
            name: None,
            adjective: None,
            neg_adj: None,
            msg: None,
            desc: None,
        })
    })
    .collect();
    data.object_kinds.records = [
        (TV_ARROW, 1, 0, true),
        (TV_BOLT, 1, 0, true),
        (TV_LIGHT, 1, 0, true),
        (TV_FLASK, 1, 5, true),
        (TV_FOOD, 1, 5, true),
        (TV_FOOD, 1, 30, true),
        (TV_POTION, 2, 5, true),
        (TV_POTION, 1, 5, false),
        (TV_MAGIC_BOOK, 1, 5, true),
        (TV_OTHER_BOOK, 1, 5, true),
        (TV_WAND, 1, 10, true),
    ]
    .into_iter()
    .map(|(tval, sval, cost, aware)| ObjectKind {
        tval,
        sval,
        cost,
        aware,
        ..ObjectKind::default()
    })
    .collect();
    let mut class = PlayerClass::default();
    class.magic.num_books = 1;
    class.magic.books.push(ClassBook {
        tval: TV_MAGIC_BOOK,
        sval: 1,
        ..ClassBook::default()
    });
    data.classes.records.push(class);
    data.bodies.slots = vec![
        EquipSlot {
            r#type: EQUIP_LIGHT as u16,
            name: Some(c"light".to_owned()),
            ..EquipSlot::default()
        },
        EquipSlot {
            r#type: EQUIP_BOW as u16,
            name: Some(c"shooting".to_owned()),
            ..EquipSlot::default()
        },
    ];
    data
}

fn item(data: &GameData, kind: usize, tag: u8, number: u8) -> DetachedObject {
    let kind_id = Some(ObjectKindId(kind as u32));
    let record = &data.object_kinds.records[kind];
    let make = || Object {
        kind: kind_id,
        tval: record.tval as u8,
        sval: record.sval as u8,
        number,
        origin_depth: tag,
        ..Object::default()
    };
    DetachedObject {
        real: make(),
        known: Some(make()),
    }
}

fn player() -> Player {
    let mut p = Player {
        r#class: Some(PlayerClassId(0)),
        body: PlayerBody {
            slots: Some(EquipSlotId(0)),
            count: 2,
            ..PlayerBody::default()
        },
        ..Player::default()
    };
    p.state.ammo_tval = TV_ARROW;
    p
}

fn candidate(item: &DetachedObject) -> (&Object, Option<&Object>) {
    (&item.real, item.known.as_ref())
}

#[test]
fn ordering_uses_browsing_ammo_awareness_fuel_and_known_value() {
    let data = data(1, 1, 4);
    let p = player();
    let make = |kind| item(&data, kind, 0, 1);
    let arrow = make(ARROW);
    let bolt = make(BOLT);
    let stored = make(OTHER_BOOK);
    let readable = make(READABLE_BOOK);
    let aware = make(AWARE_POTION);
    let unaware = make(UNAWARE_POTION);
    let cheap = make(CHEAP_FOOD);
    let pricey = make(PRICEY_FOOD);
    let mut torch = make(LIGHT);
    let mut full_torch = make(LIGHT);
    torch.real.pval = 2;
    full_torch.real.pval = 3;
    let mut known_pricey = make(ARROW);
    known_pricey.known.as_mut().unwrap().to_d = 20;
    let mut known_cheap = make(ARROW);
    known_cheap.real.to_d = 20;

    for (label, orig, new, store, expected) in [
        ("empty", None, None, false, false),
        ("first", None, Some(&arrow), false, true),
        ("missing-new", Some(&arrow), None, false, false),
        ("readable", Some(&stored), Some(&readable), false, true),
        ("store-type", Some(&stored), Some(&readable), true, false),
        ("usable", Some(&bolt), Some(&arrow), false, true),
        ("store-usable", Some(&bolt), Some(&arrow), true, true),
        ("aware", Some(&unaware), Some(&aware), false, true),
        ("unaware", Some(&aware), Some(&unaware), false, false),
        ("store-sval", Some(&aware), Some(&unaware), true, true),
        ("fuel", Some(&torch), Some(&full_torch), false, true),
        (
            "store-fuel-tie",
            Some(&torch),
            Some(&full_torch),
            true,
            false,
        ),
        ("price", Some(&cheap), Some(&pricey), false, true),
        (
            "ammo-known-price",
            Some(&known_pricey),
            Some(&known_cheap),
            false,
            true,
        ),
        (
            "ammo-known-price-reverse",
            Some(&known_cheap),
            Some(&known_pricey),
            false,
            false,
        ),
        ("stable-tie", Some(&arrow), Some(&arrow), false, false),
    ] {
        let earlier = earlier_object(&data, &p, orig.map(candidate), new.map(candidate), store);
        println!("inventory-case {label} {}", u8::from(earlier));
        assert_eq!(earlier, expected, "{label}");
    }
}

// Gear order is the reverse of the real slot IDs, with a different known ID
// for every real record and vacancies that splits may reuse.
fn gear(stacks: Vec<DetachedObject>) -> (Player, Vec<ObjectId>) {
    let mut p = player();
    let count = stacks.len();
    let real: Vec<_> = (0..count)
        .rev()
        .map(|index| ObjectId((2 * index + 1) as u16))
        .collect();
    let known: Vec<_> = (0..count)
        .map(|index| ObjectId((2 * index) as u16))
        .collect();
    p.gear = real.first().copied();
    p.gear_k = known.first().copied();
    p.gear_slots.resize_with(2 * count, || None);
    p.known_gear_slots.resize_with(2 * count, || None);
    for (index, pair) in stacks.into_iter().enumerate() {
        let mut actual = pair.real;
        let mut remembered = pair.known.unwrap();
        actual.known = Some(known[index]);
        for (arena, ids, record) in [
            (&mut p.gear_slots, &real, &mut actual),
            (&mut p.known_gear_slots, &known, &mut remembered),
        ] {
            record.prev = index.checked_sub(1).map(|prev| ids[prev]);
            record.next = ids.get(index + 1).copied();
            arena[usize::from(ids[index].0)] = Some(std::mem::take(record));
        }
    }
    (p, real)
}

thread_local! {
    static REORDER_EVENTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn record_reorder(_: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let Some(GameEventData::Message(message)) = data else {
        panic!("inventory reorder must be a message event");
    };
    REORDER_EVENTS.with(|events| events.borrow_mut().push(message.msg.clone().unwrap()));
}

fn rebuild(
    label: &str,
    data: &GameData,
    state: &GameState,
    p: &mut Player,
    expected_rows: [Vec<u8>; 2],
    expected_units: i32,
    expected_events: &[&str],
) {
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut bus = EventBus::default();
    event_add_handler(&mut bus, GameEventType::EVENT_MESSAGE, record_reorder, None);
    calc_inventory(data, state, &mut messages, &mut bus, p);

    let mut order = Vec::new();
    let mut gear = Vec::new();
    let mut next = p.gear;
    let mut known_next = p.gear_k;
    let mut prev = None;
    let mut known_prev = None;
    while let Some(id) = next {
        let real = p.gear_object(id).unwrap();
        let known_id = real.known.unwrap();
        let known = p.known_gear_slots[usize::from(known_id.0)]
            .as_ref()
            .unwrap();
        assert_eq!(known_next, Some(known_id), "{label}");
        assert_eq!((real.prev, known.prev), (prev, known_prev), "{label}");
        assert_eq!(
            (real.number, real.origin_depth),
            (known.number, known.origin_depth),
            "{label}"
        );
        order.push(id);
        gear.push(format!(
            "{}:{}:{}",
            real.origin_depth, real.number, known.number
        ));
        (next, known_next) = (real.next, known.next);
        (prev, known_prev) = (Some(id), Some(known_id));
    }
    assert!(known_next.is_none());
    let layout = |slots: &[Option<ObjectId>]| {
        slots
            .iter()
            .map(|item| {
                item.map_or(0, |id| {
                    (order.iter().position(|&position| id == position).unwrap() + 1) as u8
                })
            })
            .collect::<Vec<_>>()
    };
    let rows = [layout(&p.upkeep.quiver), layout(&p.upkeep.inven)];
    let events = REORDER_EVENTS.with(|events| events.take());
    let column = |row: &[u8]| row.iter().map(u8::to_string).collect::<Vec<_>>().join(",");
    println!(
        "inventory-case {label} {} {} |{}|{}|{}|{}|",
        p.upkeep.quiver_cnt,
        p.upkeep.inven_cnt,
        column(&rows[0]),
        column(&rows[1]),
        gear.join(","),
        events.join("|"),
    );
    assert_eq!(rows, expected_rows, "{label}");
    assert_eq!(p.upkeep.quiver_cnt, expected_units, "{label}");
    assert_eq!(
        p.upkeep.inven_cnt as usize,
        expected_rows[1].iter().filter(|&&slot| slot != 0).count(),
        "{label}",
    );
    assert_eq!(events, expected_events, "{label}");
    assert_eq!(usize::from(messages_num(&messages)), events.len());
}

#[test]
fn preferred_and_natural_splits_keep_stacks_and_ties_in_gear_order() {
    let mut data = data(7, 3, 5);
    let mut state = GameState::default();
    quarks_init(&mut state.quarks);
    let mut thrown = item(&data, FLASK, 2, 4);
    thrown.real.note = quark_add(&mut state.quarks, c"@v1");
    flag_on(&mut thrown.real.flags, OF_SIZE, OF_THROWING);
    let mut expensive_arrow = item(&data, ARROW, 4, 2);
    expensive_arrow.real.note = quark_add(&mut state.quarks, c"@f1");
    expensive_arrow.known.as_mut().unwrap().to_d = 20;
    let mut equally_expensive = item(&data, ARROW, 5, 2);
    equally_expensive.known.as_mut().unwrap().to_d = 20;
    let (mut p, ids) = gear(vec![
        item(&data, LIGHT, 1, 1),
        thrown,
        item(&data, ARROW, 3, 8),
        expensive_arrow,
        equally_expensive,
        item(&data, CHEAP_FOOD, 6, 1),
        item(&data, PRICEY_FOOD, 7, 1),
    ]);
    data.bodies.slots[0].obj = Some(ids[0]);
    rebuild(
        "mixed",
        &data,
        &state,
        &mut p,
        [vec![3, 2, 9], vec![7, 6, 8, 4, 5, 0, 0, 0]],
        12,
        &[],
    );
}

#[test]
fn natural_splits_do_not_spend_the_preferred_split_budget() {
    let data = data(2, 3, 4);
    let (mut p, _) = gear(vec![item(&data, ARROW, 1, 9), item(&data, ARROW, 2, 9)]);
    rebuild(
        "natural-budget",
        &data,
        &GameState::default(),
        &mut p,
        [vec![1, 2, 3], vec![4, 5, 0]],
        12,
        &[],
    );
}

#[test]
fn a_negative_split_budget_leaves_stacks_whole_and_populates_overflow() {
    let data = data(1, 2, 4);
    let mut state = GameState::default();
    quarks_init(&mut state.quarks);
    let mut wanted = item(&data, ARROW, 1, 8);
    wanted.real.note = quark_add(&mut state.quarks, c"@f1");
    let (mut p, _) = gear(vec![
        wanted,
        item(&data, ARROW, 2, 7),
        item(&data, AWARE_POTION, 3, 1),
    ]);
    rebuild(
        "overflow",
        &data,
        &state,
        &mut p,
        [vec![0, 0], vec![3, 1]],
        0,
        &[],
    );
}

#[test]
fn reorder_notifications_require_matching_old_pack_count_and_actual_changes() {
    let data = data(2, 2, 6);
    let mut state = GameState {
        character_dungeon: true,
        ..GameState::default()
    };
    let (mut p, ids) = gear(vec![
        item(&data, ARROW, 1, 2),
        item(&data, ARROW, 2, 2),
        item(&data, CHEAP_FOOD, 3, 1),
        item(&data, PRICEY_FOOD, 4, 1),
    ]);
    p.upkeep.quiver = vec![Some(ids[1]), Some(ids[0])];
    p.upkeep.inven = vec![Some(ids[2]), Some(ids[3]), None];
    p.upkeep.inven_cnt = 2;
    rebuild(
        "reorder",
        &data,
        &state,
        &mut p,
        [vec![1, 2], vec![4, 3, 0]],
        4,
        &["You re-arrange your quiver.", "You re-arrange your pack."],
    );
    rebuild(
        "stable",
        &data,
        &state,
        &mut p,
        [vec![1, 2], vec![4, 3, 0]],
        4,
        &[],
    );

    p.upkeep.inven.swap(0, 1);
    p.upkeep.inven_cnt = 1;
    rebuild(
        "count-change",
        &data,
        &state,
        &mut p,
        [vec![1, 2], vec![4, 3, 0]],
        4,
        &[],
    );

    state.character_dungeon = false;
    p.upkeep.inven.swap(0, 1);
    p.upkeep.quiver.swap(0, 1);
    rebuild(
        "off-dungeon",
        &data,
        &state,
        &mut p,
        [vec![1, 2], vec![4, 3, 0]],
        4,
        &[],
    );
}

#[test]
fn equipping_the_previous_pack_item_suppresses_the_pack_message() {
    let mut data = data(1, 0, 6);
    let state = GameState {
        character_dungeon: true,
        ..GameState::default()
    };
    let (mut p, ids) = gear(vec![
        item(&data, LIGHT, 1, 1),
        item(&data, PRICEY_FOOD, 2, 1),
    ]);
    data.bodies.slots[0].obj = Some(ids[0]);
    p.upkeep.inven = vec![Some(ids[0]), None];
    p.upkeep.inven_cnt = 1;
    rebuild(
        "now-equipped",
        &data,
        &state,
        &mut p,
        [vec![], vec![2, 0]],
        0,
        &[],
    );
}

#[test]
fn failed_split_insertion_restores_the_original_pair() {
    let data = data(3, 1, 2);
    let mut state = GameState::default();
    quarks_init(&mut state.quarks);
    let mut thrown = item(&data, WAND, 1, 4);
    thrown.real.note = quark_add(&mut state.quarks, c"@v0");
    thrown.real.pval = 19;
    thrown.known.as_mut().unwrap().pval = 7;
    flag_on(&mut thrown.real.flags, OF_SIZE, OF_THROWING);
    let (mut p, ids) = gear(vec![thrown, item(&data, ARROW, 2, 1)]);
    p.known_gear_slots
        .resize_with(usize::from(u16::MAX) + 1, || Some(Object::default()));
    for slot in &mut p.known_gear_slots {
        slot.get_or_insert_with(Object::default);
    }
    calc_inventory(
        &data,
        &state,
        &mut Messages::default(),
        &mut EventBus::default(),
        &mut p,
    );
    let (real, known) = p.gear_object_and_known_mut(ids[0]).unwrap();
    let known = known.unwrap();
    assert_eq!(
        (real.number, real.pval, known.number, known.pval),
        (4, 19, 4, 7)
    );
    assert_eq!(p.upkeep.quiver, [Some(ids[1])]);
    assert_eq!(p.upkeep.inven, [Some(ids[0]), None, None, None]);
    assert!(p.gear_object(ids[1]).unwrap().next.is_none());
}
