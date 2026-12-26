//! Synthetic rune learning and ordered refresh cases shared with pinned C.

use angband::base::bitflag::{flag_has, flag_on};
use angband::game::event::event_add_handler;
use angband::game::message::{message_type, messages_init, messages_num};
use angband::list::elements::ELEM_FIRE;
use angband::list::message::MSG_RUNE;
use angband::list::object_flags::OF_FREE_ACT;
use angband::list::options::OPT_USE_SOUND;
use angband::list::terrain::FEAT_STORE_GENERAL;
use angband::list::tvals::TV_FLASK;
use angband::obj::knowledge::{object_learn_unknown_rune, Rune, RuneVariety};
use angband::obj::types::{
    Brand, Curse, CurseData, DetachedObject, Object, ObjectKind, ObjectLocation, Slay,
    OBJ_NOTICE_ASSESSED, OF_SIZE,
};
use angband::player::types::Player;
use angband::types::event::{GameEventData, GameEventType};
use angband::types::event::{EVENT_EQUIPMENT, EVENT_INVENTORY, EVENT_MESSAGE, EVENT_SOUND};
use angband::types::misc::{HostDataId, ObjectContainer, ObjectId, ObjectKindId, ObjectRef};
use angband::types::state::{EventBus, GameData, GameState, Messages, Rng};
use angband::types::store::{Store, StoreId};
use std::cell::RefCell;

const SEED: u32 = 321;
const KIND: Option<ObjectKindId> = Some(ObjectKindId(0));
const GEAR: ObjectRef = ObjectRef {
    container: ObjectContainer::Gear,
    id: ObjectId(2),
};
const STOCK: StoreId = StoreId(0);
const STOCK_ITEM: ObjectId = ObjectId(1);
const ASSESSED: u8 = OBJ_NOTICE_ASSESSED as u8;
const LEARNED_EVENTS: [(GameEventType, i32); 4] = [
    (EVENT_SOUND, MSG_RUNE),
    (EVENT_MESSAGE, MSG_RUNE),
    (EVENT_INVENTORY, -1),
    (EVENT_EQUIPMENT, -1),
];

thread_local! {
    static OBSERVED_EVENTS: RefCell<Vec<(GameEventType, i32)>> = const { RefCell::new(Vec::new()) };
}

fn record_event(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let message_type = match (event, data) {
        (EVENT_SOUND | EVENT_MESSAGE, Some(GameEventData::Message(message))) => message.r#type,
        (EVENT_INVENTORY | EVENT_EQUIPMENT, None) => -1,
        _ => panic!("unexpected event payload for {event:?}"),
    };
    OBSERVED_EVENTS.with_borrow_mut(|events| events.push((event, message_type)));
}

fn plain_item() -> Object {
    Object {
        kind: KIND,
        tval: TV_FLASK as u8,
        number: 1,
        ..Object::default()
    }
}

fn actual_item() -> Object {
    let mut object = Object {
        to_a: -4,
        to_h: 2,
        to_d: 6,
        brands: vec![false, false, true, false],
        slays: vec![false, false, true, false],
        curses: vec![
            CurseData::default(),
            CurseData {
                power: 7,
                timeout: 19,
            },
        ],
        known: Some(ObjectId(0)),
        ..plain_item()
    };
    object.modifiers[0] = -3;
    object.el_info[ELEM_FIRE as usize].res_level = -1;
    flag_on(&mut object.flags, OF_SIZE, OF_FREE_ACT);
    object
}

fn remembered_item() -> Object {
    Object {
        notice: ASSESSED,
        ..plain_item()
    }
}

fn brand(name: &std::ffi::CStr) -> Brand {
    Brand {
        name: Some(name.to_owned()),
        ..Brand::default()
    }
}

fn slay(name: &std::ffi::CStr, base: &std::ffi::CStr) -> Slay {
    Slay {
        name: Some(name.to_owned()),
        base: Some(base.to_owned()),
        race_flag: 1,
        ..Slay::default()
    }
}

struct Fixture {
    data: GameData,
    state: GameState,
    player: Player,
    messages: Messages,
    events: EventBus,
    rng: Rng,
}

impl Fixture {
    fn new() -> Self {
        use RuneVariety::{
            Brand as BrandRune, Combat, Curse as CurseRune, Flag, Modifier, Resistance,
            Slay as SlayRune,
        };

        let mut data = GameData {
            brands: vec![
                Brand::default(),
                brand(c"stripe"),
                brand(c"stripe"),
                brand(c"spot"),
            ],
            slays: vec![
                Slay::default(),
                slay(c"first", c"group-a"),
                slay(c"second", c"group-a"),
                slay(c"third", c"group-b"),
            ],
            ..GameData::default()
        };
        data.constants.ordinary_kind_max = 2;
        data.constants.brand_max = 4;
        data.constants.slay_max = 4;
        data.constants.curse_max = 2;
        data.constants.store_max = 1;
        data.object_kinds.records = vec![ObjectKind {
            kidx: 1,
            tval: TV_FLASK,
            aware: true,
            ..ObjectKind::default()
        }];
        data.curses.records = vec![
            Curse::default(),
            Curse {
                name: Some(c"mark".to_owned()),
                ..Curse::default()
            },
        ];
        let rune = |variety, index, name: &std::ffi::CStr| Rune {
            variety,
            index,
            name: Some(name.to_owned()),
            note: 0,
        };
        // Only these entries can be present in the fixture, in the C table's order.
        let state = GameState {
            runes: vec![
                rune(Combat, 0, c"armor"),
                rune(Combat, 1, c"aim"),
                rune(Combat, 2, c"force"),
                rune(Modifier, 0, c"modifier"),
                rune(Resistance, ELEM_FIRE, c"element"),
                rune(BrandRune, 1, c"stripe"),
                rune(BrandRune, 3, c"spot"),
                rune(SlayRune, 1, c"first"),
                rune(SlayRune, 3, c"third"),
                rune(CurseRune, 1, c"mark"),
                rune(Flag, OF_FREE_ACT, c"flag"),
            ],
            stores: vec![Store {
                feat: FEAT_STORE_GENERAL,
                stock: Some(STOCK_ITEM),
                stock_k: Some(ObjectId(2)),
                stock_slots: vec![
                    None,
                    Some(Object {
                        brands: vec![false, true, false, false],
                        slays: vec![false, true, false, false],
                        known: Some(ObjectId(2)),
                        ..plain_item()
                    }),
                ],
                known_stock_slots: vec![None, None, Some(remembered_item())],
                ..Store::default()
            }],
            ..GameState::default()
        };
        let mut player = Player {
            obj_k: Some(Box::new(Object::default())),
            gear: Some(GEAR.id),
            gear_k: Some(ObjectId(0)),
            gear_slots: vec![None, None, Some(actual_item())],
            known_gear_slots: vec![Some(remembered_item())],
            ..Player::default()
        };
        player.opts.opt[OPT_USE_SOUND as usize] = true;
        let mut events = EventBus::default();
        for (event, _) in LEARNED_EVENTS {
            event_add_handler(&mut events, event, record_event, None);
        }
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut rng = Rng::default();
        rng.rand_value = SEED;
        Self {
            data,
            state,
            player,
            messages,
            events,
            rng,
        }
    }

    fn learn(&mut self, target: ObjectLocation<'_>) {
        OBSERVED_EVENTS.with_borrow_mut(Vec::clear);
        object_learn_unknown_rune(
            &mut self.data,
            &mut self.state,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            &mut self.player,
            target,
        );
    }

    fn gear_known(&self) -> &Object {
        self.player.known_gear_slots[0].as_ref().unwrap()
    }

    fn stock_known(&self) -> &Object {
        self.state.stores[STOCK.0].known_stock_slots[2]
            .as_ref()
            .unwrap()
    }

    fn report(&self, label: &str, target: &Object) {
        let learned = self.player.obj_k.as_deref().unwrap();
        print!(
            "property-learn {label} {} {} {} {} ",
            self.rng.rand_value,
            messages_num(&self.messages),
            message_type(&self.messages, 0),
            u8::from(target.notice & ASSESSED != 0),
        );
        for record in [learned, target, self.gear_known(), self.stock_known()] {
            for value in values(record) {
                print!("{value}:");
            }
            print!(" ");
        }
        OBSERVED_EVENTS.with_borrow(|events| {
            print!("{}", events.len());
            for (event, payload) in events {
                print!(" {}:{payload}", *event as i32);
            }
        });
        println!();
    }
}

fn property_mask(selected: &[bool]) -> i32 {
    selected
        .iter()
        .enumerate()
        .fold(0, |mask, (index, present)| {
            mask | (i32::from(*present) << index)
        })
}

fn values(object: &Object) -> [i32; 9] {
    [
        i32::from(object.to_a),
        i32::from(object.to_h),
        i32::from(object.to_d),
        i32::from(object.modifiers[0]),
        i32::from(object.el_info[ELEM_FIRE as usize].res_level),
        property_mask(&object.brands),
        property_mask(&object.slays),
        object.curses.get(1).map_or(0, |curse| curse.power),
        i32::from(flag_has(&object.flags, OF_SIZE, OF_FREE_ACT)),
    ]
}

#[test]
fn learns_each_property_in_rng_order_and_refreshes_linked_aliases() {
    let mut fixture = Fixture::new();
    let mut expected_rng = fixture.rng.clone();
    for step in 1..=10 {
        if step <= 9 {
            expected_rng.randint0(10 - step);
        }
        fixture.learn(ObjectLocation::Listed(GEAR));
        fixture.report(&format!("mixed-{step}"), fixture.gear_known());
        assert_eq!(fixture.rng, expected_rng);
        assert_eq!(messages_num(&fixture.messages), step.min(9) as u16);
        OBSERVED_EVENTS.with_borrow(|events| {
            assert_eq!(
                events.as_slice(),
                if step <= 9 { &LEARNED_EVENTS[..] } else { &[] }
            );
        });
    }
    assert_eq!(
        values(fixture.player.obj_k.as_deref().unwrap()),
        [1, 1, 1, 1, 1, 6, 6, 1, 1],
    );
    assert_eq!(values(fixture.gear_known()), [-4, 2, 6, -3, -1, 4, 4, 7, 1]);
    assert_eq!(values(fixture.stock_known()), [0, 0, 0, 0, 0, 2, 2, 0, 0]);
}

#[test]
fn detached_target_is_assessed_when_no_candidate_remains() {
    let mut fixture = Fixture::new();
    let mut detached = Some(DetachedObject {
        real: Object {
            brands: vec![false, false, true, false],
            ..plain_item()
        },
        known: Some(plain_item()),
    });
    let initial_rng = fixture.rng.clone();
    for label in ["detached-first", "detached-assess", "detached-idempotent"] {
        fixture.learn(ObjectLocation::Detached(&mut detached));
        let known = detached.as_ref().unwrap().known.as_ref().unwrap();
        fixture.report(label, known);
        assert_eq!(fixture.rng, initial_rng);
        assert_eq!(messages_num(&fixture.messages), 1);
        assert_eq!(property_mask(&fixture.stock_known().brands), 2);
        if label == "detached-first" {
            assert_eq!(known.notice & ASSESSED, 0);
            assert!(known.brands.is_empty());
            OBSERVED_EVENTS.with_borrow(|events| assert_eq!(*events, LEARNED_EVENTS));
        } else {
            assert_ne!(known.notice & ASSESSED, 0);
            assert_eq!(property_mask(&known.brands), 4);
            OBSERVED_EVENTS.with_borrow(|events| assert!(events.is_empty()));
        }
    }
}

#[test]
fn already_remembered_runes_skip_the_random_selection() {
    let mut fixture = Fixture::new();
    let mut detached = Some(DetachedObject {
        real: Object {
            to_a: -4,
            ..plain_item()
        },
        known: Some(Object {
            to_a: -4,
            ..plain_item()
        }),
    });
    let initial_rng = fixture.rng.clone();
    fixture.learn(ObjectLocation::Detached(&mut detached));
    let known = detached.as_ref().unwrap().known.as_ref().unwrap();
    fixture.report("already-remembered", known);
    assert_eq!(fixture.rng, initial_rng);
    assert_eq!(fixture.player.obj_k.as_deref().unwrap().to_a, 0);
    assert_ne!(known.notice & ASSESSED, 0);
    assert_eq!(messages_num(&fixture.messages), 0);
    OBSERVED_EVENTS.with_borrow(|events| assert!(events.is_empty()));
}

#[test]
fn selects_in_the_requested_store_and_skips_missing_pairs() {
    let mut fixture = Fixture::new();
    let mut expected_rng = fixture.rng.clone();
    expected_rng.randint0(2);
    fixture.learn(ObjectLocation::Stock {
        store: STOCK,
        id: STOCK_ITEM,
    });
    fixture.report("stock", fixture.stock_known());
    assert_eq!(fixture.rng, expected_rng);
    assert_eq!(messages_num(&fixture.messages), 1);
    OBSERVED_EVENTS.with_borrow(|events| assert_eq!(*events, LEARNED_EVENTS));
    fixture.learn(ObjectLocation::Stock {
        store: STOCK,
        id: ObjectId(0),
    });
    assert_eq!(fixture.rng, expected_rng);
    assert_eq!(messages_num(&fixture.messages), 1);
    OBSERVED_EVENTS.with_borrow(|events| assert!(events.is_empty()));
}
