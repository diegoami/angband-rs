//! Synthetic pack combinations shared with the pinned C fixture.

use angband::base::bitflag::flag_on;
use angband::base::quark::{quark_add, quarks_init};
use angband::game::event::event_add_handler;
use angband::game::message::messages_init;
use angband::list::equip_slots::EQUIP_LIGHT;
use angband::list::object_flags::OF_THROWING;
use angband::list::origins::ORIGIN_FLOOR;
use angband::list::tvals::{TV_ARROW, TV_LIGHT, TV_WAND};
use angband::obj::gear::combine_pack;
use angband::obj::pile::pile_insert_end;
use angband::obj::types::{
    Object, ObjectBase, ObjectBaseId, ObjectKind, OBJ_NOTICE_ASSESSED, OF_SIZE,
};
use angband::player::types::{
    EquipSlot, EquipSlotId, Player, PlayerBody, PlayerClass, PlayerClassId,
};
use angband::types::event::{
    GameEventData, GameEventType, EVENT_EQUIPMENT, EVENT_INVENTORY, EVENT_MESSAGE,
};
use angband::types::misc::{
    EffectId, HostDataId, ObjectContainer, ObjectId, ObjectKindId, ObjectRef,
};
use angband::types::state::{CommandQueue, EventBus, GameData, GameState, Messages};
use std::cell::RefCell;

const WAND: usize = 0;
const BLOCKER: usize = 1;
const LIGHT: usize = 2;
const ARROW: usize = 3;
const IDS: [ObjectId; 3] = [ObjectId(4), ObjectId(1), ObjectId(7)];
const KNOWN_IDS: [ObjectId; 3] = [ObjectId(2), ObjectId(8), ObjectId(5)];

#[derive(Clone, Copy)]
enum Placement {
    Pack,
    Quiver(usize),
    Worn,
}
use Placement::{Pack, Quiver, Worn};

struct Stack {
    kind: usize,
    count: u8,
    known_count: u8,
    pval: i16,
    note: usize,
    where_: Placement,
}

const fn wand(count: u8, known_count: u8, pval: i16, note: usize, where_: Placement) -> Stack {
    Stack {
        kind: WAND,
        count,
        known_count,
        pval,
        note,
        where_,
    }
}

struct Case<'a> {
    name: &'static str,
    pack: u16,
    gear: &'a [Stack],
    counts: &'static [u8],
    events: &'static str,
}

thread_local! {
    static EVENTS: RefCell<String> = const { RefCell::new(String::new()) };
}

fn record_event(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let symbol = match (event, data) {
        (EVENT_INVENTORY, None) => 'I',
        (EVENT_EQUIPMENT, None) => 'E',
        (EVENT_MESSAGE, Some(GameEventData::Message(message))) => match message.msg.as_deref() {
            Some("You re-arrange your quiver.") => 'q',
            Some("You re-arrange your pack.") => 'p',
            Some("You combine some items in your pack.") => 'C',
            other => panic!("unexpected message: {other:?}"),
        },
        _ => panic!("unexpected event: {event:?}"),
    };
    EVENTS.with_borrow_mut(|events| events.push(symbol));
}

fn fixture(case: &Case<'_>) -> (GameData, GameState, Player) {
    let mut data = GameData::default();
    data.constants.pack_size = case.pack;
    data.constants.quiver_size = 2;
    data.constants.quiver_slot_size = 8;
    data.constants.thrown_quiver_mult = 2;
    data.constants.ordinary_kind_max = 4;
    data.classes.records.push(PlayerClass::default());
    data.bodies.slots.push(EquipSlot {
        r#type: EQUIP_LIGHT as u16,
        name: Some(c"light".to_owned()),
        ..EquipSlot::default()
    });
    data.object_bases.push(ObjectBase {
        max_stack: 6,
        ..ObjectBase::default()
    });
    data.object_kinds.records = [(TV_WAND, 1), (TV_WAND, 2), (TV_LIGHT, 1), (TV_ARROW, 1)]
        .into_iter()
        .enumerate()
        .map(|(index, (tval, sval))| ObjectKind {
            kidx: index as u32,
            tval,
            sval,
            base: Some(ObjectBaseId(0)),
            aware: true,
            ..ObjectKind::default()
        })
        .collect();
    let mut state = GameState {
        character_dungeon: true,
        ..GameState::default()
    };
    quarks_init(&mut state.quarks);
    for (index, note) in [c"@v0", c"@v1", c"test mark"].into_iter().enumerate() {
        assert_eq!(quark_add(&mut state.quarks, note), index + 1);
    }
    let mut p = Player {
        r#class: Some(PlayerClassId(0)),
        body: PlayerBody {
            slots: Some(EquipSlotId(0)),
            count: 1,
            ..PlayerBody::default()
        },
        obj_k: Some(Box::new(Object {
            to_d: 1,
            ..Object::default()
        })),
        ..Player::default()
    };
    p.state.ammo_tval = TV_ARROW;
    p.gear_slots.resize_with(8, || None);
    p.known_gear_slots.resize_with(9, || None);
    p.upkeep.quiver.resize(2, None);
    p.upkeep.total_weight = 139;
    p.upkeep.redraw = 0x80;
    for (index, stack) in case.gear.iter().enumerate() {
        let kind = &data.object_kinds.records[stack.kind];
        let id = IDS[index];
        let known_id = KNOWN_IDS[index];
        let make_object = || {
            let mut obj = Object {
                kind: Some(ObjectKindId(stack.kind as u32)),
                tval: kind.tval as u8,
                sval: kind.sval as u8,
                note: stack.note,
                origin: ORIGIN_FLOOR as u8,
                origin_depth: index as u8 + 1,
                ..Object::default()
            };
            if kind.tval == TV_WAND {
                flag_on(&mut obj.flags, OF_SIZE, OF_THROWING);
            }
            obj
        };
        let wand = kind.tval == TV_WAND;
        p.gear_slots[usize::from(id.0)] = Some(Object {
            known: Some(known_id),
            number: stack.count,
            pval: stack.pval,
            to_d: if wand { 7 } else { 0 },
            effect: wand.then_some(EffectId(1)),
            ..make_object()
        });
        p.known_gear_slots[usize::from(known_id.0)] = Some(Object {
            number: stack.known_count,
            pval: stack.pval / 2,
            notice: OBJ_NOTICE_ASSESSED as u8,
            effect: (wand && index == case.gear.len() - 1).then_some(EffectId(2)),
            ..make_object()
        });
        pile_insert_end(&mut p.gear_slots, &mut p.gear, id);
        pile_insert_end(&mut p.known_gear_slots, &mut p.gear_k, known_id);
        match stack.where_ {
            Pack => p.upkeep.inven.push(Some(id)),
            Quiver(i) => p.upkeep.quiver[i] = Some(id),
            Worn => {
                data.bodies.slots[0].obj = Some(id);
                p.upkeep.equip_cnt += 1;
            }
        }
    }
    p.upkeep.inven_cnt = p.upkeep.inven.len() as i32;
    p.upkeep.inven.resize(usize::from(case.pack) + 1, None);
    p.upkeep.object = Some(ObjectRef {
        container: ObjectContainer::Gear,
        id: IDS[case.gear.len() - 1],
    });
    (data, state, p)
}

fn report(case: &Case<'_>, data: &GameData, p: &Player, events: &str) {
    let mut real_id = p.gear;
    let mut known_id = p.gear_k;
    let (mut real_prev, mut known_prev) = (None, None);
    let mut counts = Vec::new();
    while let (Some(id), Some(k_id)) = (real_id, known_id) {
        let real = p.gear_object(id).unwrap();
        let known = p.known_gear_slots[usize::from(k_id.0)].as_ref().unwrap();
        let origin = usize::from(real.origin_depth - 1);
        assert_eq!((id, k_id), (IDS[origin], KNOWN_IDS[origin]));
        assert_eq!((real.prev, known.prev), (real_prev, known_prev));
        assert_eq!(real.known, known_id);
        assert_eq!(real.number, known.number);
        counts.push(real.number);
        println!(
            "pack-combination {} gear {} {} {} {} {} {} {} {} {} {} {}",
            case.name,
            real.origin_depth,
            real.number,
            real.pval,
            known.number,
            known.pval,
            real.note,
            known.note,
            known.to_d,
            known.effect.map_or(0, |id| id.0),
            real.origin,
            known.origin
        );
        (real_prev, known_prev) = (real_id, known_id);
        (real_id, known_id) = (real.next, known.next);
    }
    assert_eq!((real_id, known_id), (None, None));
    assert_eq!(counts, case.counts);
    assert_eq!(p.gear_slots.iter().flatten().count(), counts.len());
    assert_eq!(p.known_gear_slots.iter().flatten().count(), counts.len());
    assert_eq!(p.upkeep.total_weight, 139);
    assert_eq!(p.upkeep.redraw, 0x80);
    let tag = |id: Option<ObjectId>| id.map_or(0, |id| p.gear_object(id).unwrap().origin_depth);
    let tags = |items: &[Option<ObjectId>]| {
        items
            .iter()
            .map(|&id| tag(id).to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    println!(
        "pack-combination {} view {} {} {} {} {} {} |{}|",
        case.name,
        p.upkeep.inven_cnt,
        p.upkeep.quiver_cnt,
        tag(data.bodies.slots[0].obj),
        tag(p.upkeep.object.map(|obj| obj.id)),
        tags(&p.upkeep.inven),
        tags(&p.upkeep.quiver),
        events
    );
}

#[test]
fn pack_combination_matches_the_pinned_cases() {
    for case in [
        Case {
            name: "first-full",
            pack: 3,
            gear: &[
                wand(5, 3, 10, 0, Pack),
                wand(5, 5, 15, 0, Pack),
                wand(1, 1, 9, 3, Pack),
            ],
            counts: &[6, 5],
            events: "IEC",
        },
        Case {
            name: "partial-before-full",
            pack: 3,
            gear: &[
                wand(5, 4, 10, 0, Pack),
                wand(2, 2, 14, 0, Pack),
                wand(3, 3, 9, 3, Pack),
            ],
            counts: &[6, 2, 2],
            events: "IE",
        },
        Case {
            name: "pack-to-quiver",
            pack: 3,
            gear: &[wand(2, 2, 8, 1, Quiver(0)), wand(4, 4, 12, 1, Pack)],
            counts: &[4, 2],
            events: "IE",
        },
        Case {
            name: "no-quiver-budget",
            pack: 2,
            gear: &[
                wand(2, 2, 8, 1, Quiver(0)),
                Stack {
                    kind: BLOCKER,
                    ..wand(2, 2, 6, 2, Quiver(1))
                },
                wand(4, 4, 12, 1, Pack),
            ],
            counts: &[2, 2, 4],
            events: "IE",
        },
        Case {
            name: "quiver-to-pack",
            pack: 3,
            gear: &[wand(5, 5, 10, 0, Pack), wand(3, 3, 9, 1, Quiver(0))],
            counts: &[4, 4],
            events: "qpIE",
        },
        Case {
            name: "equipped",
            pack: 3,
            gear: &[
                Stack {
                    kind: LIGHT,
                    ..wand(1, 1, 0, 0, Worn)
                },
                Stack {
                    kind: LIGHT,
                    ..wand(1, 1, 0, 0, Pack)
                },
            ],
            counts: &[1, 1],
            events: "IE",
        },
        Case {
            name: "full-quiver",
            pack: 3,
            gear: &[
                Stack {
                    kind: ARROW,
                    ..wand(2, 2, 0, 0, Quiver(0))
                },
                Stack {
                    kind: ARROW,
                    ..wand(2, 2, 0, 0, Quiver(1))
                },
            ],
            counts: &[4],
            events: "qIEC",
        },
    ] {
        let (mut data, mut state, mut p) = fixture(&case);
        let mut messages = Messages::default();
        let mut bus = EventBus::default();
        let mut queue = CommandQueue::default();
        messages_init(&mut messages);
        for event in [EVENT_INVENTORY, EVENT_EQUIPMENT, EVENT_MESSAGE] {
            event_add_handler(&mut bus, event, record_event, None);
        }
        combine_pack(
            &mut data,
            &mut state,
            &mut messages,
            &mut queue,
            &mut bus,
            &mut p,
        );
        let events = EVENTS.with_borrow_mut(std::mem::take);
        assert_eq!(events, case.events, "{}", case.name);
        report(&case, &data, &p, &events);
    }
}
