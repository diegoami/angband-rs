//! Synthetic item inscriptions shared with the pinned C fixture.

use angband::base::quark::{quark_add, quark_str, quarks_init};
use angband::cave::cave_new;
use angband::game::event::event_add_handler;
use angband::game::message::{message_str, messages_init, messages_num};
use angband::list::tvals::TV_POTION;
use angband::obj::ignore::{
    add_autoinscription, apply_autoinscription, autoinscribe_ground, autoinscribe_pack,
};
use angband::obj::knowledge::{rune_set_note, Rune, RuneVariety};
use angband::obj::types::{
    DetachedObject, Object, ObjectKind, ObjectLocation, Quark, OBJ_NOTICE_IGNORE,
};
use angband::player::types::Player;
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::{HostDataId, Loc, ObjectContainer, ObjectId, ObjectKindId, ObjectRef};
use angband::types::state::{EventBus, GameData, GameState, Messages};
use std::cell::Cell;
use std::ffi::{CStr, CString};

thread_local! {
    static MESSAGE_EVENTS: Cell<u16> = const { Cell::new(0) };
}

fn count_message(_: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
    MESSAGE_EVENTS.with(|count| count.set(count.get() + 1));
}

fn item(kind: u32, properties: u8, note: Quark) -> Object {
    Object {
        kind: Some(ObjectKindId(kind)),
        tval: TV_POTION as u8,
        number: 1,
        to_a: i16::from(properties & 1 != 0),
        to_h: i16::from(properties & 2 != 0),
        to_d: i16::from(properties & 4 != 0),
        note,
        ..Object::default()
    }
}

fn listed(container: ObjectContainer, slot: u16) -> ObjectLocation<'static> {
    ObjectLocation::Listed(ObjectRef {
        container,
        id: ObjectId(slot),
    })
}

struct Fixture {
    data: GameData,
    state: GameState,
    player: Player,
    messages: Messages,
    events: EventBus,
}

impl Fixture {
    fn new() -> Self {
        let mut fixture = Self {
            data: GameData::default(),
            state: GameState::default(),
            player: Player {
                obj_k: Some(Box::new(item(1, 3, 0))),
                grid: Loc { x: 1, y: 1 },
                ..Player::default()
            },
            messages: Messages::default(),
            events: EventBus::default(),
        };
        MESSAGE_EVENTS.with(|count| count.set(0));
        messages_init(&mut fixture.messages);
        event_add_handler(
            &mut fixture.events,
            GameEventType::EVENT_MESSAGE,
            count_message,
            None,
        );
        quarks_init(&mut fixture.state.quarks);
        fixture.state.runes = (0..3)
            .map(|index| Rune {
                variety: RuneVariety::Combat,
                index,
                note: 0,
                name: None,
            })
            .collect();
        for (index, note) in [c"{a}", c"{h}", c"{d}"].into_iter().enumerate() {
            rune_set_note(&mut fixture.state, index, Some(note));
        }
        fixture.data.object_kinds.records = vec![
            ObjectKind::default(),
            ObjectKind {
                name: Some(c"sample".to_owned()),
                tval: TV_POTION,
                aware: true,
                ..ObjectKind::default()
            },
            ObjectKind {
                name: Some(c"paper".to_owned()),
                tval: TV_POTION,
                aware: true,
                ..ObjectKind::default()
            },
        ];
        for (kind, note, aware) in [(1, c"mark", true), (1, c"old", false), (2, c"", true)] {
            assert_eq!(
                add_autoinscription(
                    &mut fixture.data,
                    &mut fixture.state,
                    kind,
                    Some(note),
                    aware
                ),
                1
            );
        }
        fixture
    }

    fn intern(&mut self, note: &CStr) -> Quark {
        quark_add(&mut self.state.quarks, note)
    }

    fn apply(&mut self, target: ObjectLocation<'_>) -> i32 {
        apply_autoinscription(
            &mut self.data,
            &mut self.messages,
            &mut self.events,
            &mut self.state,
            &mut self.player,
            target,
        )
    }

    fn report(&self, case: &str, result: i32, note: Quark, age: u16) {
        let text = quark_str(&self.state.quarks, note)
            .unwrap_or_default()
            .to_str()
            .unwrap();
        let message = message_str(&self.messages, age).to_str().unwrap();
        let count = MESSAGE_EVENTS.with(Cell::get);
        println!(
            "apply-inscription {case} {result} {note} {} {count} |{text}|{message}|",
            messages_num(&self.messages)
        );
    }

    fn gear(
        &mut self,
        case: &str,
        mut real: Object,
        ignored: bool,
        expected: (i32, Quark),
    ) -> Quark {
        let mut known = item(real.kind.unwrap().0, 0, 0);
        if ignored {
            known.notice |= OBJ_NOTICE_IGNORE as u8;
        }
        real.known = Some(ObjectId(0));
        self.player.gear = Some(ObjectId(0));
        self.player.gear_slots = vec![Some(real)];
        self.player.known_gear_slots = vec![Some(known)];
        let result = self.apply(listed(ObjectContainer::Gear, 0));
        let note = self.player.gear_object(ObjectId(0)).unwrap().note;
        self.report(case, result, note, 0);
        assert_eq!((result, note), expected, "{case}");
        note
    }
}

#[test]
fn apply_and_scan_preserve_notes_quarks_and_messages() {
    let mut fixture = Fixture::new();
    fixture.gear("rune-first", item(1, 7, 5), false, (0, 7));
    assert_eq!(quark_str(&fixture.state.quarks, 7), Some(c"{a}{h}"));
    let original = fixture.intern(c"x{a}y");
    let appended = fixture.gear("substring", item(1, 7, original), false, (0, 9));
    assert_eq!(
        quark_str(&fixture.state.quarks, appended),
        Some(c"x{a}y{h}")
    );
    fixture.gear("duplicate", item(1, 7, appended), false, (0, appended));
    let long = CString::new(vec![b'x'; 78]).unwrap();
    let original = fixture.intern(&long);
    let bounded = fixture.gear("bounded", item(1, 3, original), false, (0, 11));
    let bounded = quark_str(&fixture.state.quarks, bounded)
        .unwrap()
        .to_bytes();
    assert_eq!(bounded.len(), 79);
    assert_eq!(bounded[78], b'{');

    fixture.gear("aware-kind", item(1, 0, 5), false, (1, 4));
    assert!(fixture.data.object_kinds.records[1].everseen);
    assert!(!message_str(&fixture.messages, 0)
        .to_str()
        .unwrap()
        .contains("mark"));
    fixture.data.object_kinds.records[1].aware = false;
    fixture.gear("unaware-kind", item(1, 0, 0), false, (1, 5));
    fixture.data.object_kinds.records[1].aware = true;
    fixture.data.object_kinds.records[1].note_aware = 5;
    fixture.gear("aware-same", item(1, 0, 5), false, (0, 5));
    fixture.data.object_kinds.records[1].note_aware = 0;
    fixture.gear("aware-remove", item(1, 0, 5), false, (0, 0));
    fixture.data.object_kinds.records[1].note_aware = 4;
    fixture.gear("empty-kind", item(2, 0, 0), false, (1, 0));
    fixture.gear("ignored", item(1, 0, 0), true, (0, 0));
    fixture.gear("ignored-rune", item(1, 1, 0), true, (0, 1));

    let mut detached = Some(DetachedObject {
        real: item(1, 2, 0),
        known: Some(item(1, 0, 0)),
    });
    let result = fixture.apply(ObjectLocation::Detached(&mut detached));
    let note = detached.unwrap().real.note;
    fixture.report("detached", result, note, 0);
    assert_eq!((result, note), (0, 2));

    let cave = cave_new(&fixture.data, &mut fixture.state, 2, 2).unwrap();
    fixture.state.cave = Some(cave);
    let chunk = fixture.state.chunk_mut(cave).unwrap();
    chunk.squares[1][1].obj = Some(ObjectId(1));
    chunk.objects[1] = Some(item(1, 0, 0));
    let result = fixture.apply(listed(ObjectContainer::Chunk, 1));
    let note = fixture
        .state
        .chunk(cave)
        .unwrap()
        .object(ObjectId(1))
        .unwrap()
        .note;
    fixture.report("floor-kind", result, note, 0);
    assert_eq!((result, note), (0, 0));

    let left = fixture.intern(c"floor-left");
    let right = fixture.intern(c"floor-right");
    let chunk = fixture.state.chunk_mut(cave).unwrap();
    chunk.squares[1][1].obj = Some(ObjectId(2));
    chunk.objects[1] = Some(Object {
        prev: Some(ObjectId(2)),
        ..item(1, 1, left)
    });
    chunk.objects[2] = Some(Object {
        next: Some(ObjectId(1)),
        ..item(1, 2, right)
    });
    autoinscribe_ground(
        &mut fixture.data,
        &mut fixture.messages,
        &mut fixture.events,
        &mut fixture.state,
        &mut fixture.player,
    );
    let chunk = fixture.state.chunk(cave).unwrap();
    let right = chunk.object(ObjectId(2)).unwrap().note;
    let left = chunk.object(ObjectId(1)).unwrap().note;
    fixture.report("floor-first", 0, right, 0);
    fixture.report("floor-second", 0, left, 0);
    assert_eq!((right, left), (14, 15));

    fixture.player.gear = Some(ObjectId(2));
    fixture.player.gear_slots = vec![
        Some(Object {
            prev: Some(ObjectId(2)),
            known: Some(ObjectId(0)),
            number: 2,
            ..item(2, 0, 0)
        }),
        None,
        Some(Object {
            next: Some(ObjectId(0)),
            known: Some(ObjectId(2)),
            ..item(1, 0, 0)
        }),
    ];
    fixture.player.known_gear_slots = vec![
        Some(Object {
            number: 2,
            ..item(2, 0, 0)
        }),
        None,
        Some(item(1, 0, 0)),
    ];
    autoinscribe_pack(
        &mut fixture.data,
        &mut fixture.messages,
        &mut fixture.events,
        &mut fixture.state,
        &mut fixture.player,
    );
    let first = fixture.player.gear_object(ObjectId(2)).unwrap().note;
    let second = fixture.player.gear_object(ObjectId(0)).unwrap().note;
    fixture.report("pack-first", 1, first, 1);
    fixture.report("pack-second", 1, second, 0);
    assert_eq!((first, second), (4, 0));
    assert_eq!(
        message_str(&fixture.messages, 1),
        c"You autoinscribe a Potion."
    );
    assert_eq!(
        message_str(&fixture.messages, 0),
        c"You autoinscribe 2 Potions."
    );
    assert_eq!(MESSAGE_EVENTS.with(Cell::get), 5);
}
