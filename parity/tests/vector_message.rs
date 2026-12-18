//! `parity check --vector message` for the Rust message buffer (T2.11): the same cases the
//! oracle's `vec-message` records (`engine/frontend/vec_z.c:capture_message`), run on
//! `angband::game::message`, written as a candidate vector and compared with
//! `parity/reference/z/message.json` by the parity crate's own comparator.

mod common;

use angband::base::color::{COLOUR_ORANGE, COLOUR_RED};
use angband::game::event::EventBus;
use angband::game::message::*;
use angband::list::message::{MSG_GENERIC, MSG_HIT, MSG_STORE1};
use angband::player::types::Player;
use angband::types::state::VariadicArg;
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};
use std::ffi::CString;

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

fn c(text: &str) -> CString {
    CString::new(text).unwrap()
}

fn json_string(value: &str) -> String {
    format!("{value:?}")
}

fn numbers<T: ToString>(values: &[T]) -> String {
    let items: Vec<String> = values.iter().map(T::to_string).collect();
    format!("[{}]", items.join(", "))
}

fn text(messages: &Messages, age: u16) -> String {
    message_str(messages, age).to_str().unwrap().to_owned()
}

fn candidate() -> String {
    let player = Player::default();
    let mut bus = EventBus::default();
    let mut messages = Messages::default();
    let mut cases = Vec::new();

    // capture_message_case
    messages_free(&mut messages);
    messages_init(&mut messages);
    message_color_define(&mut messages, MSG_HIT as u16, COLOUR_RED);
    message_color_define(&mut messages, MSG_STORE1 as u16, COLOUR_ORANGE);
    msg(
        &mut messages,
        &mut bus,
        Some(&c("Hello %s")),
        &[VariadicArg::Text(c("world"))],
    );
    for (kind, fmt, args) in [
        (MSG_HIT, "Hit %d", vec![VariadicArg::Signed(3)]),
        (MSG_HIT, "Hit %d", vec![VariadicArg::Signed(3)]),
    ] {
        msgt(
            &player,
            &mut messages,
            &mut bus,
            kind as u32,
            Some(&c(fmt)),
            &args,
        );
    }
    msg(&mut messages, &mut bus, Some(&c("Next")), &[]);
    msgt(
        &player,
        &mut messages,
        &mut bus,
        MSG_HIT as u32,
        Some(&c("Hit %d")),
        &[VariadicArg::Signed(3)],
    );
    msgt(
        &player,
        &mut messages,
        &mut bus,
        MSG_STORE1 as u32,
        Some(&c("Bought")),
        &[],
    );
    let count = messages_num(&messages);
    let ages = 0..count;
    let texts: Vec<String> = ages
        .clone()
        .map(|a| json_string(&text(&messages, a)))
        .collect();
    let types: Vec<u16> = ages.clone().map(|a| message_type(&messages, a)).collect();
    let counts: Vec<u16> = ages.clone().map(|a| message_count(&messages, a)).collect();
    let colors: Vec<u8> = ages.map(|a| message_color(&messages, a)).collect();
    cases.push(format!(
        r#"{{"name": "formatted-repeat-type-and-colour", "lookup_hit": {}, "lookup_hit_sound": {}, "hit_sound": {}, "hit_type_color": {}, "count": {count}, "texts_newest_first": [{}], "types": {}, "repeat_counts": {}, "colors": {}}}"#,
        message_lookup_by_name(&c("hit")),
        message_lookup_by_sound_name(&c("hit")),
        json_string(message_sound_name(MSG_HIT).unwrap().to_str().unwrap()),
        message_type_color(&messages, MSG_HIT as u16),
        texts.join(", "),
        numbers(&types),
        numbers(&counts),
        numbers(&colors),
    ));

    messages_free(&mut messages);
    messages_init(&mut messages);
    for i in 0..2050 {
        msgt(
            &player,
            &mut messages,
            &mut bus,
            MSG_GENERIC as u32,
            Some(&c("message-%d")),
            &[VariadicArg::Signed(i)],
        );
    }
    let count = messages_num(&messages);
    cases.push(format!(
        r#"{{"name": "2048-entry-eviction", "count": {count}, "newest": {}, "oldest": {}, "newest_repeat": {}}}"#,
        json_string(&text(&messages, 0)),
        json_string(&text(&messages, count - 1)),
        message_count(&messages, 0),
    ));
    let keys = [
        "build_name",
        "git_rev",
        "inputs_dirty",
        "source_sha256",
        "binary",
        "binary_sha256",
        "platform",
        "libc",
        "cc",
        "arg_order",
        "allow_other_games",
        "build_type",
        "angband_trace",
        "cmake",
    ];
    let mut build = String::from(r#""impl": "rust""#);
    for key in keys {
        build.push_str(&format!(r#", "{key}": "n/a: the Rust producer""#));
    }
    build.push_str(&format!(r#", "engine_upstream": "{PIN}""#));
    format!(
        r#"{{"format": "angband-rs/vector@1", "name": "vec-message", "build": {{{build}}}, "cases": [{}]}}"#,
        cases.join(",\n")
    )
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-message");
    let path = directory.path().join("message.json");
    std::fs::write(&path, text).unwrap();
    Repository::new(repository_root())
        .check(&Check::Vector("message".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_message_buffer_reproduces_every_case_of_the_recorded_message_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("2 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_colour_is_caught_by_the_comparator() {
    let text = candidate().replacen(
        r#""colors": [3, 4, 1, 4, 1]"#,
        r#""colors": [3, 4, 1, 4, 2]"#,
        1,
    );
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
