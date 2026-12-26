//! Synthetic carry capacity cases shared with the pinned C fixture.

use std::ffi::CStr;
use std::sync::Mutex;

use angband::base::bitflag::flag_on;
use angband::base::quark::{quark_add, quarks_init, Quarks};
use angband::game::event::event_add_handler;
use angband::game::message::{message_count, message_str, messages_init, messages_num};
use angband::list::object_flags::OF_THROWING;
use angband::list::tvals::{TV_ARROW, TV_BOLT, TV_GOLD, TV_HAFTED, TV_MAX, TV_POTION, TV_SCROLL};
use angband::obj::gear::{inven_carry_num, inven_carry_okay};
use angband::obj::pile::pile_insert_end;
use angband::obj::types::{Object, ObjectBase, ObjectBaseId, ObjectKind, OF_SIZE};
use angband::player::types::Player;
use angband::types::event::{GameEventData, GameEventType, EVENT_MESSAGE};
use angband::types::misc::{HostDataId, ObjectId, ObjectKindId};
use angband::types::state::{EventBus, GameData, Messages};

static MESSAGE_EVENTS: Mutex<(u16, Option<String>)> = Mutex::new((0, None));

fn record_message(_: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let Some(GameEventData::Message(message)) = data else {
        panic!("expected a message event");
    };
    let mut recorded = MESSAGE_EVENTS.lock().unwrap();
    recorded.0 += 1;
    recorded.1.clone_from(&message.msg);
}

#[derive(Clone, Copy)]
struct Stack {
    tval: i32,
    number: u8,
    throwing: bool,
    note: Option<&'static CStr>,
    missing: bool,
}

impl Stack {
    fn noted(mut self, note: &'static CStr) -> Self {
        self.note = Some(note);
        self
    }

    fn object(self, quarks: &mut Quarks) -> Object {
        let mut obj = Object {
            kind: (!self.missing).then_some(ObjectKindId(self.tval as u32)),
            tval: self.tval as u8,
            sval: if self.missing { 2 } else { 1 },
            number: self.number,
            note: self.note.map_or(0, |note| quark_add(quarks, note)),
            ..Object::default()
        };
        if self.throwing {
            flag_on(&mut obj.flags, OF_SIZE, OF_THROWING);
        }
        obj
    }
}

fn item(tval: i32, number: u8) -> Stack {
    Stack {
        tval,
        number,
        throwing: false,
        note: None,
        missing: false,
    }
}

fn thrown(number: u8) -> Stack {
    Stack {
        throwing: true,
        ..item(TV_HAFTED, number)
    }
}

fn check(
    case: &str,
    pack_size: u16,
    pack: &[Stack],
    quiver: &[Option<Stack>],
    incoming: Stack,
    expected: i32,
) {
    let mut data = GameData::default();
    data.constants.pack_size = pack_size;
    data.constants.quiver_size = 2;
    data.constants.quiver_slot_size = 12;
    data.constants.thrown_quiver_mult = 3;
    data.object_bases.push(ObjectBase {
        max_stack: 20,
        ..ObjectBase::default()
    });
    data.object_kinds.records = (0..TV_MAX)
        .map(|tval| ObjectKind {
            tval,
            sval: 1,
            base: Some(ObjectBaseId(0)),
            ..ObjectKind::default()
        })
        .collect();

    let mut quarks = Quarks::default();
    quarks_init(&mut quarks);
    let mut player = Player::default();
    let mut add_to_gear = |stack: Stack| {
        let id = ObjectId(player.gear_slots.len() as u16);
        player.gear_slots.push(Some(stack.object(&mut quarks)));
        pile_insert_end(&mut player.gear_slots, &mut player.gear, id);
        id
    };
    player.upkeep.inven = pack
        .iter()
        .copied()
        .map(|stack| Some(add_to_gear(stack)))
        .collect();
    player.upkeep.quiver = quiver
        .iter()
        .map(|stack| stack.map(&mut add_to_gear))
        .collect();
    let obj = incoming.object(&mut quarks);

    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut event_bus = EventBus::default();
    event_add_handler(&mut event_bus, EVENT_MESSAGE, record_message, None);

    let count = inven_carry_num(
        &data,
        &quarks,
        &mut messages,
        &mut event_bus,
        &player,
        &obj,
        None,
    );
    let okay = inven_carry_okay(
        &data,
        &quarks,
        &mut messages,
        &mut event_bus,
        &player,
        &obj,
        None,
    );
    let repeats = message_count(&messages, 0);
    let (events, last_msg) = std::mem::take(&mut *MESSAGE_EVENTS.lock().unwrap());
    println!(
        "carry-capacity {case} {count} {} {repeats} {events}",
        u8::from(okay)
    );
    assert_eq!(count, expected, "{case}");
    assert_eq!(okay, expected > 0, "{case}");
    assert_eq!(
        messages_num(&messages),
        u16::from(incoming.missing),
        "{case}"
    );
    assert_eq!(
        (repeats, events),
        if incoming.missing { (2, 2) } else { (0, 0) },
        "{case}"
    );
    if incoming.missing {
        assert_eq!(
            last_msg.as_deref(),
            message_str(&messages, 0).to_str().ok(),
            "{case}"
        );
    }
}

#[test]
fn carry_capacity_accounts_for_pack_stacks_and_quiver_room() {
    let potion = |n| item(TV_POTION, n);
    let arrow = |n| item(TV_ARROW, n);
    let bolt = |n| item(TV_BOLT, n);
    check("free-pack", 1, &[], &[], potion(5), 5);
    check("full-pack-partial", 1, &[potion(16)], &[], potion(9), 4);
    check(
        "full-pack-other-kind",
        1,
        &[potion(16)],
        &[],
        item(TV_SCROLL, 9),
        0,
    );
    check(
        "full-pack-inscription",
        1,
        &[potion(16).noted(c"first")],
        &[],
        potion(9).noted(c"second"),
        0,
    );
    check(
        "full-pack-two-partials",
        2,
        &[potion(18), potion(17)],
        &[],
        potion(9),
        5,
    );
    check("full-pack-fit", 1, &[potion(18)], &[], potion(1), 1);
    check(
        "pack-ignores-overflow",
        1,
        &[potion(20), potion(3)],
        &[],
        potion(8),
        0,
    );

    check("full-pack-empty-quiver", 1, &[potion(16)], &[], arrow(8), 0);
    check("partial-quiver", 1, &[], &[Some(arrow(7))], arrow(8), 5);
    check(
        "full-quiver",
        2,
        &[],
        &[Some(arrow(12)), Some(bolt(12))],
        arrow(7),
        0,
    );
    check(
        "quiver-and-pack-partials",
        2,
        &[arrow(18)],
        &[Some(arrow(9))],
        arrow(8),
        5,
    );
    check(
        "quiver-expansion",
        2,
        &[],
        &[Some(arrow(12))],
        arrow(18),
        12,
    );
    check(
        "quiver-expansion-spare-pack",
        3,
        &[],
        &[Some(arrow(12))],
        arrow(18),
        18,
    );

    let preferred_arrow = arrow(19).noted(c"@f0");
    check(
        "ammo-displacement",
        2,
        &[],
        &[Some(bolt(9))],
        preferred_arrow,
        15,
    );
    check(
        "ammo-cannot-displace-full",
        2,
        &[],
        &[Some(bolt(9)), Some(bolt(9))],
        preferred_arrow,
        0,
    );
    check(
        "ammo-cannot-displace-preferred",
        2,
        &[],
        &[Some(bolt(9).noted(c"@f0"))],
        preferred_arrow,
        12,
    );

    check(
        "throw-no-preference",
        1,
        &[],
        &[Some(bolt(3))],
        thrown(6),
        0,
    );
    check(
        "throw-preferred-empty",
        1,
        &[],
        &[Some(bolt(3))],
        thrown(6).noted(c"@v1"),
        3,
    );
    check(
        "throw-displacement",
        2,
        &[],
        &[Some(bolt(9))],
        thrown(6).noted(c"@v0"),
        4,
    );
    check(
        "throw-partial",
        1,
        &[],
        &[Some(thrown(2).noted(c"@v0"))],
        thrown(4).noted(c"@v0"),
        2,
    );
    check(
        "ammo-counts-throwing-units",
        1,
        &[],
        &[Some(thrown(3).noted(c"@v0"))],
        arrow(7),
        3,
    );

    let currency = item(TV_GOLD, 7);
    let missing = Stack {
        missing: true,
        ..currency
    };
    check("currency-full-pack", 1, &[potion(20)], &[], currency, 7);
    check(
        "missing-currency-full-pack",
        1,
        &[potion(20)],
        &[],
        missing,
        0,
    );
    check("missing-currency-free-pack", 1, &[], &[], missing, 7);
}
