//! Synthetic detached-use cases shared with the pinned C fixture.

use angband::game::event::event_add_handler;
use angband::game::message::{messages_init, messages_num};
use angband::list::equip_slots::EQUIP_LIGHT;
use angband::list::tvals::{TV_ARROW, TV_FOOD, TV_LIGHT, TV_WAND};
use angband::obj::gear::gear_object_for_use;
use angband::obj::pile::pile_insert_end;
use angband::obj::types::{Artifact, ArtifactId, Object, ObjectKind};
use angband::player::calcs::{calc_inventory, track_object};
use angband::player::types::{EquipSlot, EquipSlotId, Player, PlayerBody};
use angband::types::event::{GameEventData, GameEventType, EVENT_MESSAGE};
use angband::types::misc::{HostDataId, ObjectContainer, ObjectId, ObjectKindId, ObjectRef};
use angband::types::state::{CommandQueue, EventBus, GameData, GameState, Messages};
use std::cell::RefCell;

const FOOD: u32 = 0;
const WAND: u32 = 1;
const ARROW: u32 = 2;
const OTHER_ARROW: u32 = 3;
const LIGHT: u32 = 4;
const TARGET: usize = 1;
const REAL_IDS: [ObjectId; 3] = [ObjectId(4), ObjectId(2), ObjectId(7)];
const KNOWN_IDS: [ObjectId; 3] = [ObjectId(5), ObjectId(9), ObjectId(1)];

thread_local! {
    static MESSAGE_EVENTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn record_message(_: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let Some(GameEventData::Message(message)) = data else {
        panic!("expected a message event");
    };
    MESSAGE_EVENTS.with_borrow_mut(|events| events.push(message.msg.clone().unwrap()));
}

fn fixture(
    kinds: [u32; 3],
    equipped: bool,
    real_ids: [ObjectId; 3],
    known_ids: [ObjectId; 3],
) -> (GameData, Player) {
    let mut data = GameData::default();
    data.constants.pack_size = 3;
    data.constants.quiver_size = 2;
    data.constants.quiver_slot_size = 8;
    data.constants.thrown_quiver_mult = 2;
    data.object_kinds.records = [
        (TV_FOOD, 1, c"& Test ration~"),
        (TV_WAND, 1, c"Test cell"),
        (TV_ARROW, 1, c"& Test shaft~"),
        (TV_ARROW, 2, c"& Test dart~"),
        (TV_LIGHT, 1, c"& Test lamp~"),
    ]
    .into_iter()
    .map(|(tval, sval, name)| ObjectKind {
        tval,
        sval,
        name: Some(name.to_owned()),
        aware: true,
        ..ObjectKind::default()
    })
    .collect();
    data.artifacts.records.push(Artifact {
        name: Some(c"Test sample".to_owned()),
        ..Artifact::default()
    });
    data.bodies.slots.push(EquipSlot {
        r#type: EQUIP_LIGHT as u16,
        name: Some(c"light".to_owned()),
        obj: equipped.then_some(real_ids[TARGET]),
        ..EquipSlot::default()
    });
    let mut p = Player {
        body: PlayerBody {
            slots: Some(EquipSlotId(0)),
            count: 1,
            ..PlayerBody::default()
        },
        unignoring: 1,
        ..Player::default()
    };
    p.state.ammo_tval = TV_ARROW;
    p.upkeep.equip_cnt = i32::from(equipped);
    p.gear_slots
        .resize_with(1 + usize::from(real_ids.iter().max().unwrap().0), || None);
    p.known_gear_slots
        .resize_with(1 + usize::from(known_ids.iter().max().unwrap().0), || None);
    for (index, ((kind, id), known_id)) in
        kinds.into_iter().zip(real_ids).zip(known_ids).enumerate()
    {
        let kind_record = &data.object_kinds.records[kind as usize];
        let artifact = (kind == LIGHT).then_some(ArtifactId(0));
        let tag = index as u16 + 1;
        let charged = kind == WAND && index == TARGET;
        let make = || Object {
            kind: Some(ObjectKindId(kind)),
            artifact,
            tval: kind_record.tval as u8,
            sval: kind_record.sval as u8,
            number: [2, if equipped { 1 } else { 5 }, 3][index],
            weight: [2, 3, 5][index],
            origin_depth: tag as u8,
            ..Object::default()
        };
        let real = Object {
            known: Some(known_id),
            oidx: tag,
            pval: if charged { 13 } else { 0 },
            ..make()
        };
        let known = Object {
            oidx: tag + 10,
            pval: if charged { 8 } else { 0 },
            number: if charged { 4 } else { real.number },
            ..make()
        };
        p.upkeep.total_weight += i32::from(real.number) * i32::from(real.weight);
        p.gear_slots[usize::from(id.0)] = Some(real);
        p.known_gear_slots[usize::from(known_id.0)] = Some(known);
        pile_insert_end(&mut p.gear_slots, &mut p.gear, id);
        pile_insert_end(&mut p.known_gear_slots, &mut p.gear_k, known_id);
    }
    (data, p)
}

struct Case {
    label: &'static str,
    kinds: [u32; 3],
    amount: i32,
    messages: &'static [&'static str],
    equipped: bool,
    track: usize,
    none_left: bool,
}

fn tag(p: &Player, id: Option<ObjectId>) -> u8 {
    id.map_or(0, |id| p.gear_object(id).unwrap().origin_depth)
}

fn check(case: Case) {
    let (mut data, mut p) = fixture(case.kinds, case.equipped, REAL_IDS, KNOWN_IDS);
    let mut state = GameState::default();
    let mut queue = CommandQueue::default();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let target = REAL_IDS[TARGET];
    let count = p.gear_object(target).unwrap().number;
    let remaining_weight = p.upkeep.total_weight - 3 * case.amount.min(i32::from(count));
    let whole = case.amount >= i32::from(count);
    let message = !case.messages.is_empty();
    let mut none_left = case.none_left;
    calc_inventory(&data, &state, &mut messages, &mut events, &mut p);
    p.upkeep.notice = 0x80;
    p.upkeep.update = 0x80;
    let tracked = ObjectRef {
        container: ObjectContainer::Gear,
        id: REAL_IDS[case.track],
    };
    track_object(&mut p.upkeep, Some(tracked));
    p.upkeep.redraw = 0x80;
    state.character_dungeon = true;
    messages_init(&mut messages);
    event_add_handler(&mut events, EVENT_MESSAGE, record_message, None);

    let used = gear_object_for_use(
        &mut data,
        &mut state,
        &mut queue,
        &mut messages,
        &mut events,
        &mut p,
        target,
        case.amount,
        message,
        &mut none_left,
    );
    let used_known = used.known.as_ref().unwrap();
    for record in [&used.real, used_known] {
        assert_eq!((record.prev, record.next, record.known), (None, None, None));
        assert_eq!(record.origin_depth, 2);
    }
    assert_eq!(used.real.oidx, if whole { 2 } else { 0 });
    assert_eq!(used_known.oidx, if whole { 12 } else { 0 });
    assert_eq!(none_left, whole || case.none_left);
    assert_eq!(
        i32::from(used.real.number),
        case.amount.min(i32::from(count))
    );
    assert_eq!(p.upkeep.total_weight, remaining_weight);
    assert_eq!(
        p.upkeep.object,
        (!(whole && case.track == TARGET)).then_some(tracked)
    );
    assert_eq!(
        data.object_kinds.records[case.kinds[TARGET] as usize].everseen,
        message
    );
    let retained = [0, 1, 2]
        .into_iter()
        .filter(|index| !whole || *index != TARGET)
        .collect::<Vec<_>>();
    assert_eq!(p.gear, Some(REAL_IDS[0]));
    assert_eq!(p.gear_k, Some(KNOWN_IDS[0]));
    for (position, &index) in retained.iter().enumerate() {
        let real = p.gear_object(REAL_IDS[index]).unwrap();
        let known = p.known_gear_slots[usize::from(KNOWN_IDS[index].0)]
            .as_ref()
            .unwrap();
        assert_eq!(real.known, Some(KNOWN_IDS[index]));
        assert_eq!(real.oidx, index as u16 + 1);
        assert_eq!(known.oidx, index as u16 + 11);
        for (record, ids) in [(real, REAL_IDS), (known, KNOWN_IDS)] {
            assert_eq!(
                record.prev,
                position.checked_sub(1).map(|pos| ids[retained[pos]])
            );
            assert_eq!(
                record.next,
                retained.get(position + 1).map(|&index| ids[index])
            );
        }
    }
    let remaining = p.gear_object(target);
    let remaining_known = p.known_gear_slots[usize::from(KNOWN_IDS[TARGET].0)].as_ref();
    assert_eq!(remaining.is_none(), whole);
    assert_eq!(remaining_known.is_none(), whole);
    let stack =
        |obj: Option<&Object>| obj.map_or((-1, -1), |obj| (i16::from(obj.number), obj.pval));
    let slots = |items: &[Option<ObjectId>]| {
        items
            .iter()
            .map(|&id| tag(&p, id).to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    let notices = MESSAGE_EVENTS.with_borrow_mut(std::mem::take);
    assert_eq!(usize::from(messages_num(&messages)), notices.len());
    assert_eq!(notices, case.messages);
    println!(
        "gear-stack-use {} {} {} {} {} {} {} {} {} {} {:?} {:?} {:?} {:?} |{}|{}|{}|{}|",
        case.label,
        u8::from(none_left),
        tag(&p, p.upkeep.object.map(|obj| obj.id)),
        p.upkeep.total_weight,
        p.upkeep.equip_cnt,
        p.upkeep.notice,
        p.upkeep.update,
        p.upkeep.redraw,
        p.upkeep.inven_cnt,
        p.upkeep.quiver_cnt,
        stack(Some(&used.real)),
        stack(Some(used_known)),
        stack(remaining),
        stack(remaining_known),
        tag(&p, data.bodies.slots[0].obj),
        slots(&p.upkeep.inven),
        slots(&p.upkeep.quiver),
        notices.join("|")
    );
}

#[test]
fn gear_stack_use_matches_the_pinned_cases() {
    for case in [
        Case {
            label: "pack-split",
            kinds: [FOOD, FOOD, FOOD],
            amount: 2,
            messages: &["You have 8 Test rations (1st a)."],
            equipped: false,
            track: 1,
            none_left: false,
        },
        Case {
            label: "pack-clamp",
            kinds: [FOOD, FOOD, FOOD],
            amount: 9,
            messages: &["You have 5 Test rations (1st a)."],
            equipped: false,
            track: 1,
            none_left: false,
        },
        Case {
            label: "quiver-split",
            kinds: [FOOD, ARROW, OTHER_ARROW],
            amount: 2,
            messages: &["You have 3 Test shafts (0)."],
            equipped: false,
            track: 1,
            none_left: false,
        },
        Case {
            label: "quiver-whole",
            kinds: [FOOD, ARROW, OTHER_ARROW],
            amount: 5,
            messages: &[
                "You re-arrange your quiver.",
                "You have no more Test shafts (0).",
            ],
            equipped: false,
            track: 2,
            none_left: false,
        },
        Case {
            label: "equipped-whole",
            kinds: [FOOD, LIGHT, FOOD],
            amount: 1,
            messages: &["You no longer have the Test lamp Test sample (0 turns) (a)."],
            equipped: true,
            track: 0,
            none_left: false,
        },
        Case {
            label: "charge-split",
            kinds: [FOOD, WAND, WAND],
            amount: 2,
            messages: &["You have 3 Wands (8 charges) (b)."],
            equipped: false,
            track: 1,
            none_left: true,
        },
        Case {
            label: "charge-whole",
            kinds: [FOOD, WAND, WAND],
            amount: 5,
            messages: &["You have no more Wands (13 charges) (b)."],
            equipped: false,
            track: 1,
            none_left: false,
        },
        Case {
            label: "silent-split",
            kinds: [FOOD, WAND, FOOD],
            amount: 1,
            messages: &[],
            equipped: false,
            track: 0,
            none_left: false,
        },
    ] {
        check(case);
    }
}

#[test]
fn rebuilding_the_quiver_keeps_removed_ids_reserved_until_the_pair_is_detached() {
    let real_ids = [ObjectId(1), ObjectId(0), ObjectId(2)];
    let known_ids = [ObjectId(2), ObjectId(0), ObjectId(1)];
    let (mut data, mut p) = fixture([ARROW, FOOD, OTHER_ARROW], false, real_ids, known_ids);
    data.constants.pack_size = 6;
    let mut state = GameState::default();
    let mut queue = CommandQueue::default();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    calc_inventory(&data, &state, &mut messages, &mut events, &mut p);
    data.constants.quiver_slot_size = 1;
    let mut none_left = false;
    let used = gear_object_for_use(
        &mut data,
        &mut state,
        &mut queue,
        &mut messages,
        &mut events,
        &mut p,
        real_ids[TARGET],
        5,
        false,
        &mut none_left,
    );
    assert!(none_left);
    assert_eq!(used.real.origin_depth, 2);
    assert!(p.gear_slots[0].is_none());
    assert!(p.known_gear_slots[0].is_none());
    assert_eq!(p.upkeep.quiver_cnt, 2);
    assert!(p.gear_slots[3].is_some());
    assert!(p.known_gear_slots[3].is_some());
}
