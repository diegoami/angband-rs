//! Port of `src/tests/message/message.c` at the pin.
//!
//! The C test's `game_event_handler` records into a `struct test_message_event_state` it is
//! handed as `user`; a handler here is a plain function that cannot capture, so the record is
//! a `static` behind a mutex and the `user` is only the id the handlers are registered and
//! removed with. The C's global `player = &test_player` is the suite's own `Player`, passed
//! to `sound` and `msgt`.

#![allow(clippy::needless_range_loop)] // the C loops index by the message's age

#[path = "../common/mod.rs"]
mod common;

use angband::base::color::*;
use angband::base::form::strnfmt;
use angband::game::event::{event_add_handler, event_remove_handler};
use angband::game::message::*;
use angband::list::message::*;
use angband::list::options::OPT_USE_SOUND;
use angband::player::types::Player;
use angband::types::event::GameEventType::*;
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::HostDataId;
use angband::types::state::{EventBus, Messages, VariadicArg};
use common::fixtures::test_player;
use common::runner::{run_suite, RunOptions, TestCase, TestResult};
use std::ffi::{CStr, CString};
use std::io;
use std::process::ExitCode;
use std::sync::Mutex;

/// `struct test_message_event_state`.
struct EventRecord {
    lastmsg: Option<String>,
    lastbell: Option<String>,
    lastmsg_type: i32,
    lastsound_type: i32,
    n_msg: i32,
    n_sound: i32,
    n_bell: i32,
    n_other: i32,
    had_invalid_bell: bool,
}

impl EventRecord {
    const fn new() -> Self {
        Self {
            lastmsg: None,
            lastbell: None,
            lastmsg_type: -1,
            lastsound_type: -1,
            n_msg: 0,
            n_sound: 0,
            n_bell: 0,
            n_other: 0,
            had_invalid_bell: false,
        }
    }
}

static RECORD: Mutex<EventRecord> = Mutex::new(EventRecord::new());

/// The `user` the handlers are registered with (the C's `st`).
const USER: HostDataId = HostDataId(1);

/// Every `game_event_type` below `EVENT_END`, in order.
const EVENTS: [GameEventType; 65] = [
    EVENT_MAP,
    EVENT_STATS,
    EVENT_HP,
    EVENT_MANA,
    EVENT_AC,
    EVENT_EXPERIENCE,
    EVENT_PLAYERLEVEL,
    EVENT_PLAYERTITLE,
    EVENT_GOLD,
    EVENT_MONSTERHEALTH,
    EVENT_DUNGEONLEVEL,
    EVENT_PLAYERSPEED,
    EVENT_RACE_CLASS,
    EVENT_STUDYSTATUS,
    EVENT_STATUS,
    EVENT_DETECTIONSTATUS,
    EVENT_FEELING,
    EVENT_LIGHT,
    EVENT_STATE,
    EVENT_PLAYERMOVED,
    EVENT_SEEFLOOR,
    EVENT_EXPLOSION,
    EVENT_BOLT,
    EVENT_MISSILE,
    EVENT_INVENTORY,
    EVENT_EQUIPMENT,
    EVENT_ITEMLIST,
    EVENT_MONSTERLIST,
    EVENT_MONSTERTARGET,
    EVENT_OBJECTTARGET,
    EVENT_MESSAGE,
    EVENT_SOUND,
    EVENT_BELL,
    EVENT_USE_STORE,
    EVENT_STORECHANGED,
    EVENT_INPUT_FLUSH,
    EVENT_MESSAGE_FLUSH,
    EVENT_CHECK_INTERRUPT,
    EVENT_REFRESH,
    EVENT_NEW_LEVEL_DISPLAY,
    EVENT_COMMAND_REPEAT,
    EVENT_ANIMATE,
    EVENT_CHEAT_DEATH,
    EVENT_INITSTATUS,
    EVENT_BIRTHPOINTS,
    EVENT_ENTER_INIT,
    EVENT_LEAVE_INIT,
    EVENT_ENTER_BIRTH,
    EVENT_LEAVE_BIRTH,
    EVENT_ENTER_GAME,
    EVENT_LEAVE_GAME,
    EVENT_ENTER_WORLD,
    EVENT_LEAVE_WORLD,
    EVENT_ENTER_STORE,
    EVENT_LEAVE_STORE,
    EVENT_ENTER_DEATH,
    EVENT_LEAVE_DEATH,
    EVENT_GEN_LEVEL_START,
    EVENT_GEN_LEVEL_END,
    EVENT_GEN_ROOM_START,
    EVENT_GEN_ROOM_CHOOSE_SIZE,
    EVENT_GEN_ROOM_CHOOSE_SUBTYPE,
    EVENT_GEN_ROOM_END,
    EVENT_GEN_TUNNEL_FINISHED,
    EVENT_HACK_MAP,
];

fn message_test_event_handler(
    r#type: GameEventType,
    data: Option<&mut GameEventData>,
    _user: Option<HostDataId>,
) {
    let mut st = RECORD.lock().unwrap();
    let message = |data: Option<&mut GameEventData>| match data {
        Some(GameEventData::Message(m)) => (m.msg.clone(), m.r#type),
        other => panic!("a message event without message data: {other:?}"),
    };

    match r#type {
        EVENT_MESSAGE => {
            st.n_msg += 1;
            let (msg, kind) = message(data);
            st.lastmsg = msg;
            st.lastmsg_type = kind;
        }
        EVENT_BELL => {
            st.n_bell += 1;
            let (msg, kind) = message(data);
            st.lastbell = msg;
            if kind != MSG_BELL {
                st.had_invalid_bell = true;
            }
        }
        EVENT_SOUND => {
            st.n_sound += 1;
            let (_, kind) = message(data);
            st.lastsound_type = kind;
        }
        _ => st.n_other += 1,
    }
}

fn reset_event_counters() {
    *RECORD.lock().unwrap() = EventRecord::new();
}

/// The suite's state: what the C keeps in globals (`player`, the buffer, the bus).
struct Suite {
    player: Player,
    messages: Messages,
    bus: EventBus,
}

fn setup(_options: &RunOptions) -> Result<Suite, String> {
    let mut suite = Suite {
        player: test_player(),
        messages: Messages::default(),
        bus: EventBus::default(),
    };
    reset_event_counters();
    for event in EVENTS {
        event_add_handler(
            &mut suite.bus,
            event,
            message_test_event_handler,
            Some(USER),
        );
    }
    messages_init(&mut suite.messages);
    Ok(suite)
}

fn teardown(suite: &mut Suite) -> Result<(), String> {
    messages_free(&mut suite.messages);
    for event in EVENTS {
        event_remove_handler(
            &mut suite.bus,
            event,
            message_test_event_handler,
            Some(USER),
        );
    }
    Ok(())
}

fn c(text: &str) -> CString {
    CString::new(text).unwrap()
}

fn streq(left: &CStr, right: &str) -> bool {
    left.to_bytes() == right.as_bytes()
}

fn restart(suite: &mut Suite) {
    messages_free(&mut suite.messages);
    messages_init(&mut suite.messages);
}

fn test_empty(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    restart(suite);
    let m = &suite.messages;

    let mut n = messages_num(m);
    eq!(n, 0);
    let mut txt = message_str(m, 0);
    require!(streq(txt, ""));
    txt = message_str(m, 1);
    require!(streq(txt, ""));
    n = message_count(m, 0);
    eq!(n, 0);
    n = message_count(m, 2);
    eq!(n, 0);
    let mut mtype = message_type(m, 0);
    eq!(mtype, 0);
    mtype = message_type(m, 3);
    eq!(mtype, 0);
    let mut color = message_color(m, 0);
    eq!(color, COLOUR_WHITE);
    color = message_color(m, 4);
    eq!(color, COLOUR_WHITE);

    ok!()
}

fn test_add(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    let m1 = c("msg1");
    let t1 = MSG_GENERIC as u16;
    let m2 = c("msg2");
    let t2 = MSG_HIT as u16;

    restart(suite);

    message_add(&mut suite.messages, &m1, t1);
    let m = &suite.messages;
    let mut n = messages_num(m);
    eq!(n, 1);
    n = message_count(m, 0);
    eq!(n, 1);
    let mut txt = message_str(m, 0);
    require!(streq(txt, "msg1"));
    let mut mtype = message_type(m, 0);
    eq!(mtype, t1);
    n = message_count(m, 1);
    eq!(n, 0);

    message_add(&mut suite.messages, &m2, t2);
    let m = &suite.messages;
    n = messages_num(m);
    eq!(n, 2);
    n = message_count(m, 0);
    eq!(n, 1);
    txt = message_str(m, 0);
    require!(streq(txt, "msg2"));
    mtype = message_type(m, 0);
    eq!(mtype, t2);
    n = message_count(m, 1);
    eq!(n, 1);
    txt = message_str(m, 1);
    require!(streq(txt, "msg1"));
    mtype = message_type(m, 1);
    eq!(mtype, t1);
    n = message_count(m, 2);
    eq!(n, 0);

    // Adding a duplicate message should only increase the count of the
    // most recent one and have no other effect.
    message_add(&mut suite.messages, &m2, t2);
    let m = &suite.messages;
    n = messages_num(m);
    eq!(n, 2);
    n = message_count(m, 0);
    eq!(n, 2);
    txt = message_str(m, 0);
    require!(streq(txt, "msg2"));
    mtype = message_type(m, 0);
    eq!(mtype, t2);
    n = message_count(m, 1);
    eq!(n, 1);
    txt = message_str(m, 1);
    require!(streq(txt, "msg1"));
    mtype = message_type(m, 1);
    eq!(mtype, t1);
    n = message_count(m, 2);
    eq!(n, 0);

    // If the string is a duplicate but the type is different, it should
    // not stack.
    message_add(&mut suite.messages, &m2, t1);
    let m = &suite.messages;
    n = messages_num(m);
    eq!(n, 3);
    n = message_count(m, 0);
    eq!(n, 1);
    txt = message_str(m, 0);
    require!(streq(txt, "msg2"));
    mtype = message_type(m, 0);
    eq!(mtype, t1);
    n = message_count(m, 1);
    eq!(n, 2);
    txt = message_str(m, 1);
    require!(streq(txt, "msg2"));
    mtype = message_type(m, 1);
    eq!(mtype, t2);
    n = message_count(m, 2);
    eq!(n, 1);
    txt = message_str(m, 2);
    require!(streq(txt, "msg1"));
    mtype = message_type(m, 2);
    eq!(mtype, t1);
    n = message_count(m, 3);
    eq!(n, 0);

    // If the type is the same but the string is different, it also should
    // not stack.
    message_add(&mut suite.messages, &m1, t1);
    let m = &suite.messages;
    n = messages_num(m);
    eq!(n, 4);
    n = message_count(m, 0);
    eq!(n, 1);
    txt = message_str(m, 0);
    require!(streq(txt, "msg1"));
    mtype = message_type(m, 0);
    eq!(mtype, t1);
    n = message_count(m, 1);
    eq!(n, 1);
    txt = message_str(m, 1);
    require!(streq(txt, "msg2"));
    mtype = message_type(m, 1);
    eq!(mtype, t1);
    n = message_count(m, 2);
    eq!(n, 2);
    txt = message_str(m, 2);
    require!(streq(txt, "msg2"));
    mtype = message_type(m, 2);
    eq!(mtype, t2);
    n = message_count(m, 3);
    eq!(n, 1);
    txt = message_str(m, 3);
    require!(streq(txt, "msg1"));
    mtype = message_type(m, 3);
    eq!(mtype, t1);
    n = message_count(m, 4);
    eq!(n, 0);

    ok!()
}

fn test_fill(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    let mut i: i32 = 0;
    let mut buf = [0u8; 16];

    restart(suite);

    // Keep adding messages till it fills up.  Verify that the oldest
    // message is lost.
    loop {
        require!(i < 1 << 16);
        let mut np = strnfmt(
            &mut buf,
            16,
            Some(&c("%d")),
            &[VariadicArg::Signed(i64::from(i))],
        );
        require!(np < buf.len() - 1);
        message_add(
            &mut suite.messages,
            CStr::from_bytes_until_nul(&buf).unwrap(),
            MSG_GENERIC as u16,
        );
        i += 1;
        let m = &suite.messages;
        let n = messages_num(m);
        if i != i32::from(n) {
            eq!(i, i32::from(n) + 1);
            for j in 0..n {
                let n2 = message_count(m, j);
                eq!(n2, 1);
                let txt = message_str(m, j);
                np = strnfmt(
                    &mut buf,
                    16,
                    Some(&c("%d")),
                    &[VariadicArg::Signed(i64::from(i - 1 - i32::from(j)))],
                );
                require!(np < buf.len() - 1);
                require!(txt.to_bytes() == &buf[..np]);
            }

            // Test adding one more.
            message_add(&mut suite.messages, &c("msg"), MSG_GENERIC as u16);
            let m = &suite.messages;
            let mut n2 = messages_num(m);
            eq!(n, n2);
            n2 = message_count(m, 0);
            eq!(n2, 1);
            let mut txt = message_str(m, 0);
            require!(streq(txt, "msg"));
            n2 = message_count(m, n - 1);
            eq!(n2, 1);
            txt = message_str(m, n - 1);
            require!(streq(txt, "2"));
            break;
        }
    }

    ok!()
}

fn test_many_repeat(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    let mut i: i32 = 0;

    restart(suite);

    // Keep repeating the same message until it can't stack them any more.
    loop {
        require!(i < 1 << 16);
        message_add(&mut suite.messages, &c("msg"), MSG_GENERIC as u16);
        i += 1;
        let m = &suite.messages;
        let mut n = messages_num(m);
        if n != 1 {
            eq!(n, 2);
            n = message_count(m, 0);
            eq!(n, 1);
            let mut txt = message_str(m, 0);
            require!(streq(txt, "msg"));
            let mut mtype = message_type(m, 0);
            eq!(i32::from(mtype), MSG_GENERIC);
            n = message_count(m, 1);
            eq!(i32::from(n), i - 1);
            txt = message_str(m, 1);
            require!(streq(txt, "msg"));
            mtype = message_type(m, 1);
            eq!(i32::from(mtype), MSG_GENERIC);
            break;
        }
        n = message_count(m, 0);
        eq!(i, i32::from(n));
        let txt = message_str(m, 0);
        require!(streq(txt, "msg"));
        let mtype = message_type(m, 0);
        eq!(i32::from(mtype), MSG_GENERIC);
    }

    ok!()
}

fn test_color(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    restart(suite);
    let hit = MSG_HIT as u16;
    let miss = MSG_MISS as u16;

    let mut color = message_type_color(&suite.messages, hit);
    eq!(color, COLOUR_WHITE);

    message_color_define(&mut suite.messages, hit, COLOUR_RED);
    color = message_type_color(&suite.messages, hit);
    eq!(color, COLOUR_RED);

    message_color_define(&mut suite.messages, miss, COLOUR_GREEN);
    color = message_type_color(&suite.messages, miss);
    eq!(color, COLOUR_GREEN);

    message_add(&mut suite.messages, &c("msg0"), miss);
    color = message_color(&suite.messages, 0);
    eq!(color, COLOUR_GREEN);

    message_add(&mut suite.messages, &c("msg1"), hit);
    color = message_color(&suite.messages, 0);
    eq!(color, COLOUR_RED);
    color = message_color(&suite.messages, 1);
    eq!(color, COLOUR_GREEN);

    message_add(&mut suite.messages, &c("msg2"), MSG_GENERIC as u16);
    color = message_color(&suite.messages, 0);
    eq!(color, COLOUR_WHITE);
    color = message_color(&suite.messages, 1);
    eq!(color, COLOUR_RED);
    color = message_color(&suite.messages, 2);
    eq!(color, COLOUR_GREEN);

    message_color_define(&mut suite.messages, hit, COLOUR_L_BLUE);
    color = message_color(&suite.messages, 0);
    eq!(color, COLOUR_WHITE);
    color = message_color(&suite.messages, 1);
    eq!(color, COLOUR_L_BLUE);
    color = message_color(&suite.messages, 2);
    eq!(color, COLOUR_GREEN);

    message_color_define(&mut suite.messages, miss, COLOUR_VIOLET);
    color = message_color(&suite.messages, 0);
    eq!(color, COLOUR_WHITE);
    color = message_color(&suite.messages, 1);
    eq!(color, COLOUR_L_BLUE);
    color = message_color(&suite.messages, 2);
    eq!(color, COLOUR_VIOLET);

    ok!()
}

fn test_msg(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    let expected1 = "%   abcde   1  +2  3 4  ";
    let expected2 = "ab      -7";

    reset_event_counters();
    restart(suite);

    msg(
        &mut suite.messages,
        &mut suite.bus,
        Some(&c("%%%c%3s%.4s %3d %+3d % d %-3d")),
        &[
            VariadicArg::Signed(i64::from(b' ')),
            VariadicArg::Text(c("a")),
            VariadicArg::Text(c("bcdef")),
            VariadicArg::Signed(1),
            VariadicArg::Signed(2),
            VariadicArg::Signed(3),
            VariadicArg::Signed(4),
        ],
    );
    let m = &suite.messages;
    let mut n = messages_num(m);
    eq!(n, 1);
    n = message_count(m, 0);
    eq!(n, 1);
    let mut txt = message_str(m, 0);
    require!(streq(txt, expected1));
    let mut mtype = message_type(m, 0);
    eq!(i32::from(mtype), MSG_GENERIC);
    {
        let st = RECORD.lock().unwrap();
        require!(st.lastmsg.as_deref() == Some(expected1));
        eq!(st.lastmsg_type, MSG_GENERIC);
        eq!(st.n_msg, 1);
        eq!(st.n_sound, 0);
        eq!(st.n_bell, 0);
        eq!(st.n_other, 0);
    }

    msg(
        &mut suite.messages,
        &mut suite.bus,
        Some(&c("%-4s %*d")),
        &[
            VariadicArg::Text(c("ab")),
            VariadicArg::Signed(5),
            VariadicArg::Signed(-7),
        ],
    );
    let m = &suite.messages;
    n = messages_num(m);
    eq!(n, 2);
    n = message_count(m, 0);
    eq!(n, 1);
    txt = message_str(m, 0);
    require!(streq(txt, expected2));
    mtype = message_type(m, 0);
    eq!(i32::from(mtype), MSG_GENERIC);
    {
        let st = RECORD.lock().unwrap();
        require!(st.lastmsg.as_deref() == Some(expected2));
        eq!(st.lastmsg_type, MSG_GENERIC);
        eq!(st.n_msg, 2);
        eq!(st.n_sound, 0);
        eq!(st.n_bell, 0);
        eq!(st.n_other, 0);
    }

    ok!()
}

fn test_sound(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    reset_event_counters();
    restart(suite);

    suite.player.opts.opt[OPT_USE_SOUND as usize] = false;
    sound(&suite.player, &mut suite.bus, MSG_HIT);
    {
        let st = RECORD.lock().unwrap();
        eq!(st.n_msg, 0);
        eq!(st.n_sound, 0);
        eq!(st.n_bell, 0);
        eq!(st.n_other, 0);
    }

    suite.player.opts.opt[OPT_USE_SOUND as usize] = true;
    sound(&suite.player, &mut suite.bus, MSG_MISS);
    {
        let st = RECORD.lock().unwrap();
        eq!(st.n_msg, 0);
        eq!(st.n_sound, 1);
        eq!(st.n_bell, 0);
        eq!(st.n_other, 0);
    }

    ok!()
}

fn test_bell(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    reset_event_counters();
    restart(suite);

    suite.player.opts.opt[OPT_USE_SOUND as usize] = false;
    bell(&mut suite.bus);
    let m = &suite.messages;
    let mut n = messages_num(m);
    eq!(n, 0);
    n = message_count(m, 0);
    eq!(n, 0);
    let txt = message_str(m, 0);
    require!(streq(txt, ""));
    let st = RECORD.lock().unwrap();
    require!(st.lastbell.is_none());
    eq!(st.n_msg, 0);
    eq!(st.n_sound, 0);
    eq!(st.n_bell, 1);
    eq!(st.n_other, 0);
    require!(!st.had_invalid_bell);

    ok!()
}

fn test_msgt(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    let expected1 = "msg1";
    let expected2 = "msg2";
    let percent_s = c("%s");

    reset_event_counters();
    restart(suite);

    suite.player.opts.opt[OPT_USE_SOUND as usize] = false;
    msgt(
        &suite.player,
        &mut suite.messages,
        &mut suite.bus,
        MSG_HIT as u32,
        Some(&percent_s),
        &[VariadicArg::Text(c(expected1))],
    );
    let m = &suite.messages;
    let mut n = messages_num(m);
    eq!(n, 1);
    n = message_count(m, 0);
    eq!(n, 1);
    let mut txt = message_str(m, 0);
    require!(streq(txt, expected1));
    let mut mtype = message_type(m, 0);
    eq!(i32::from(mtype), MSG_HIT);
    {
        let st = RECORD.lock().unwrap();
        require!(st.lastmsg.as_deref() == Some(expected1));
        eq!(st.lastmsg_type, MSG_HIT);
        eq!(st.n_msg, 1);
        eq!(st.n_sound, 0);
        eq!(st.n_bell, 0);
        eq!(st.n_other, 0);
    }

    suite.player.opts.opt[OPT_USE_SOUND as usize] = true;
    msgt(
        &suite.player,
        &mut suite.messages,
        &mut suite.bus,
        MSG_WALK as u32,
        Some(&percent_s),
        &[VariadicArg::Text(c(expected2))],
    );
    let m = &suite.messages;
    n = messages_num(m);
    eq!(n, 2);
    n = message_count(m, 0);
    eq!(n, 1);
    txt = message_str(m, 0);
    require!(streq(txt, expected2));
    mtype = message_type(m, 0);
    eq!(i32::from(mtype), MSG_WALK);
    {
        let st = RECORD.lock().unwrap();
        require!(st.lastmsg.as_deref() == Some(expected2));
        eq!(st.lastmsg_type, MSG_WALK);
        eq!(st.lastsound_type, MSG_WALK);
        eq!(st.n_msg, 2);
        eq!(st.n_sound, 1);
        eq!(st.n_bell, 0);
        eq!(st.n_other, 0);
    }

    ok!()
}

fn test_lookup(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    let mut buffer = [0u8; 16];

    restart(suite);

    // Test by name.
    let mut i = message_lookup_by_name(&c("GENERIC"));
    eq!(i, MSG_GENERIC);
    i = message_lookup_by_name(&c("DEATH"));
    eq!(i, MSG_DEATH);
    i = message_lookup_by_name(&c("MAX"));
    eq!(i, MSG_MAX);

    // Test by printed number.
    for i in MSG_GENERIC..MSG_MAX {
        let np = strnfmt(
            &mut buffer,
            16,
            Some(&c("%d")),
            &[VariadicArg::Signed(i64::from(i))],
        );
        require!(np < buffer.len() - 1);
        let j = message_lookup_by_name(CStr::from_bytes_until_nul(&buffer).unwrap());
        eq!(i, j);
    }

    // Test failed lookups.
    i = message_lookup_by_name(&c(""));
    eq!(i, -1);
    i = message_lookup_by_name(&c("kskl8bktk2b"));
    eq!(i, -1);
    i = message_lookup_by_name(&c("-3"));
    eq!(i, -1);
    for number in [MSG_MAX, MSG_MAX + 1] {
        let np = strnfmt(
            &mut buffer,
            16,
            Some(&c("%d")),
            &[VariadicArg::Signed(i64::from(number))],
        );
        require!(np < buffer.len() - 1);
        i = message_lookup_by_name(CStr::from_bytes_until_nul(&buffer).unwrap());
        eq!(i, -1);
    }

    ok!()
}

fn test_sound_lookup(suite: &mut Suite, _options: &RunOptions) -> TestResult {
    restart(suite);

    for i in MSG_GENERIC..MSG_MAX {
        let name = message_sound_name(i);

        notnull!(name);
        let name = name.unwrap();
        let j = message_lookup_by_sound_name(name);
        if j != i {
            // It's not guaranteed to be a one-to-one
            // relationship, but the following should be
            // guaranteed.
            let name2 = message_sound_name(j);

            require!(Some(name) == name2);
        }
    }

    // Check for lookups that should fail.
    let i = message_lookup_by_sound_name(&c("ahvkaugowhbnsk"));
    eq!(i, MSG_GENERIC);
    null!(message_sound_name(MSG_GENERIC - 1));
    null!(message_sound_name(MSG_MAX + 1));

    ok!()
}

fn main() -> ExitCode {
    let tests = [
        TestCase {
            name: "empty",
            function: test_empty,
        },
        TestCase {
            name: "add",
            function: test_add,
        },
        TestCase {
            name: "fill",
            function: test_fill,
        },
        TestCase {
            name: "many_repeat",
            function: test_many_repeat,
        },
        TestCase {
            name: "color",
            function: test_color,
        },
        TestCase {
            name: "format",
            function: test_msg,
        },
        TestCase {
            name: "sound",
            function: test_sound,
        },
        TestCase {
            name: "bell",
            function: test_bell,
        },
        TestCase {
            name: "msgt",
            function: test_msgt,
        },
        TestCase {
            name: "lookup",
            function: test_lookup,
        },
        TestCase {
            name: "sound_lookup",
            function: test_sound_lookup,
        },
    ];
    let options = RunOptions::from_environment_and(std::env::args().skip(1));
    let stdout = io::stdout();
    match run_suite(
        "message/message",
        setup,
        teardown,
        &tests,
        options,
        &mut stdout.lock(),
    ) {
        Ok(report) => ExitCode::from(report.exit_code),
        Err(error) => {
            eprintln!("ERROR: message/message output failed: {error}");
            ExitCode::from(1)
        }
    }
}
