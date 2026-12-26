//! Synthetic floor stack transfers shared with the pinned C fixture.

use std::sync::Mutex;

use angband::cave::cave_new;
use angband::cave::square::square_object;
use angband::game::event::event_add_handler;
use angband::game::message::{message_str, messages_init, messages_num};
use angband::list::message::MSG_GENERIC;
use angband::list::tvals::TV_WAND;
use angband::mon::types::Monster;
use angband::obj::pile::{floor_object_for_use, pile_insert_end};
use angband::obj::types::{Object, ObjectKind};
use angband::player::calcs::{track_object, tracked_object_is};
use angband::player::types::Player;
use angband::types::cave::Chunk;
use angband::types::event::{GameEventData, GameEventType, EVENT_MESSAGE};
use angband::types::misc::{HostDataId, Loc, ObjectContainer, ObjectId, ObjectKindId, ObjectRef};
use angband::types::state::{CommandQueue, EventBus, GameData, GameState, Messages};

const GRID: Loc = Loc { x: 2, y: 1 };
const TARGET: ObjectId = ObjectId(2);
const KIND: ObjectKindId = ObjectKindId(0);
const PR_OBJECT: u32 = 0x0040_0000;
const OTHER_REDRAW: u32 = 0x80;

static MESSAGE_EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn record_message(_: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let Some(GameEventData::Message(message)) = data else {
        panic!("expected a message event");
    };
    assert_eq!(message.r#type, MSG_GENERIC);
    MESSAGE_EVENTS
        .lock()
        .unwrap()
        .push(message.msg.clone().unwrap());
}

fn populate(chunk: &mut Chunk<Object, Monster>, remembered: bool, order: &[u16]) {
    for &slot in order {
        let id = ObjectId(slot);
        let (number, pval) = if id != TARGET {
            (1, 2)
        } else if remembered {
            (4, 8)
        } else {
            (5, 13)
        };
        chunk.objects[usize::from(slot)] = Some(Object {
            kind: Some(KIND),
            known: (!remembered).then_some(id),
            oidx: slot,
            grid: GRID,
            tval: TV_WAND as u8,
            number,
            pval,
            ..Object::default()
        });
        let head = &mut chunk.squares[GRID.y as usize][GRID.x as usize].obj;
        pile_insert_end(&mut chunk.objects, head, id);
    }
}

fn check_links(chunk: &Chunk<Object, Monster>, remembered: bool, order: &[u16]) -> u16 {
    let head = square_object(chunk, GRID);
    assert_eq!(head, order.first().copied().map(ObjectId));
    for (index, &slot) in order.iter().enumerate() {
        let id = ObjectId(slot);
        let record = chunk.object(id).unwrap();
        assert_eq!(record.oidx, slot);
        assert_eq!(record.grid, GRID);
        assert_eq!(record.known, (!remembered).then_some(id));
        assert_eq!(
            record.prev,
            index
                .checked_sub(1)
                .map(|previous| ObjectId(order[previous]))
        );
        assert_eq!(record.next, order.get(index + 1).copied().map(ObjectId));
    }
    head.map_or(0, |id| id.0)
}

struct Case {
    label: &'static str,
    amount: i32,
    description: Option<&'static str>,
    none_left: bool,
    track_slot: Option<u16>,
    neighbors: bool,
}

fn check(case: Case) {
    let whole = case.amount >= 5;
    let mut data = GameData::default();
    data.object_kinds.records.push(ObjectKind {
        name: Some(c"Test cell".to_owned()),
        tval: TV_WAND,
        aware: true,
        ..ObjectKind::default()
    });
    let mut state = GameState::default();
    let live = cave_new(&data, &mut state, 4, 4).unwrap();
    let remembered = cave_new(&data, &mut state, 4, 4).unwrap();
    state.cave = Some(live);
    populate(
        state.chunk_mut(live).unwrap(),
        false,
        if case.neighbors { &[1, 2, 3] } else { &[2] },
    );
    populate(
        state.chunk_mut(remembered).unwrap(),
        true,
        if case.neighbors { &[3, 2, 1] } else { &[2] },
    );
    let mut player = Player {
        cave: Some(remembered),
        grid: GRID,
        unignoring: 1,
        obj_k: Some(Box::default()),
        ..Player::default()
    };
    player.upkeep.object_kind = Some(KIND);
    player.upkeep.redraw = OTHER_REDRAW;
    if let Some(slot) = case.track_slot {
        let tracked = ObjectRef {
            container: ObjectContainer::Chunk,
            id: ObjectId(slot),
        };
        track_object(&mut player.upkeep, Some(tracked));
        assert!(tracked_object_is(&player.upkeep, tracked));
        assert!(!tracked_object_is(
            &player.upkeep,
            ObjectRef {
                container: ObjectContainer::KnownChunk,
                ..tracked
            }
        ));
        assert_eq!(player.upkeep.object_kind, None);
        assert_eq!(player.upkeep.redraw, OTHER_REDRAW | PR_OBJECT);
        player.upkeep.redraw = OTHER_REDRAW;
    }

    let mut queue = CommandQueue::default();
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();
    event_add_handler(&mut events, EVENT_MESSAGE, record_message, None);
    let mut none_left = case.none_left;
    let used = floor_object_for_use(
        &mut data,
        &mut state,
        &mut queue,
        &mut messages,
        &mut events,
        &mut player,
        TARGET,
        case.amount,
        case.description.is_some(),
        &mut none_left,
    );
    let used_known = used.known.as_ref().unwrap();
    for object in [&used.real, used_known] {
        assert_eq!(object.grid, Loc::default());
        assert_eq!(
            (object.oidx, object.prev, object.next, object.known),
            (0, None, None, None)
        );
    }

    let live = state.chunk(live).unwrap();
    let remembered = state.chunk(remembered).unwrap();
    let (live_order, remembered_order): (&[u16], &[u16]) = match (case.neighbors, whole) {
        (true, false) => (&[1, 2, 3], &[3, 2, 1]),
        (true, true) => (&[1, 3], &[3, 1]),
        (false, true) => (&[], &[]),
        (false, false) => (&[2], &[2]),
    };
    let head = check_links(live, false, live_order);
    let known_head = check_links(remembered, true, remembered_order);
    let qty = |obj: &Object| (i32::from(obj.number), i32::from(obj.pval));
    let remaining = |chunk: &Chunk<Object, Monster>| chunk.object(TARGET).map_or((-1, -1), qty);
    let taken = [qty(&used.real), qty(used_known)];
    let remaining = [remaining(live), remaining(remembered)];
    let (expected_taken, expected_remaining) = match case.amount {
        1 => ([(1, 2), (1, 1)], [(4, 11), (4, 7)]),
        2 => ([(2, 5), (2, 3)], [(3, 8), (3, 5)]),
        _ => ([(5, 13), (4, 8)], [(-1, -1), (-1, -1)]),
    };
    assert_eq!(taken, expected_taken, "{}", case.label);
    assert_eq!(remaining, expected_remaining, "{}", case.label);

    let tracked = player.upkeep.object.map_or(0, |track| track.id.0);
    let tracked_kind = player.upkeep.object_kind.is_some();
    let stopped_tracking = whole && case.track_slot == Some(TARGET.0);
    let (expected_tracking, expected_redraw) = if stopped_tracking {
        (0, OTHER_REDRAW | PR_OBJECT)
    } else {
        (case.track_slot.unwrap_or(0), OTHER_REDRAW)
    };
    assert_eq!(
        (tracked, player.upkeep.redraw),
        (expected_tracking, expected_redraw)
    );
    assert_eq!(tracked_kind, case.track_slot.is_none());
    assert_eq!(none_left, whole || case.none_left);
    let event_log = std::mem::take(&mut *MESSAGE_EVENTS.lock().unwrap());
    let message = message_str(&messages, 0).to_str().unwrap();
    let msg_count = messages_num(&messages);
    assert_eq!(msg_count, u16::from(case.description.is_some()));
    assert_eq!(
        data.object_kinds.records[0].everseen,
        case.description.is_some()
    );
    if let Some(expected) = case.description {
        assert_eq!(message, expected);
        assert_eq!(event_log, [message]);
    } else {
        assert!(event_log.is_empty());
    }
    println!(
        "floor-stack-use {} {} {tracked} {} {} {}:{} {}:{} {}:{} {}:{} {head} {known_head} {msg_count} {} |{message}|",
        case.label, u8::from(none_left), u8::from(tracked_kind), player.upkeep.redraw,
        taken[0].0, taken[0].1, taken[1].0, taken[1].1,
        remaining[0].0, remaining[0].1, remaining[1].0, remaining[1].1, event_log.len(),
    );
}

#[test]
fn floor_stack_use_keeps_real_and_remembered_piles_in_sync() {
    for case in [
        Case {
            label: "partial-charged",
            amount: 2,
            description: Some("You see 3 Wands (8 charges)."),
            none_left: false,
            track_slot: Some(2),
            neighbors: true,
        },
        Case {
            label: "whole-clamped",
            amount: 9,
            description: Some("You see no more Wands (13 charges)."),
            none_left: false,
            track_slot: Some(2),
            neighbors: true,
        },
        Case {
            label: "whole-neighbor",
            amount: 5,
            description: None,
            none_left: false,
            track_slot: Some(1),
            neighbors: true,
        },
        Case {
            label: "partial-silent",
            amount: 1,
            description: None,
            none_left: true,
            track_slot: Some(1),
            neighbors: true,
        },
        Case {
            label: "whole-solo-kind",
            amount: 5,
            description: None,
            none_left: false,
            track_slot: None,
            neighbors: false,
        },
    ] {
        check(case);
    }
}
