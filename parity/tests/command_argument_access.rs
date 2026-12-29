use std::ffi::{CStr, CString};
use std::fmt::Write;

use angband::game::cmd::core::{
    cmd_copy, cmd_get_arg_choice, cmd_get_arg_direction, cmd_get_arg_number, cmd_get_arg_string,
    cmd_set_arg_choice, cmd_set_arg_direction, cmd_set_arg_number, cmd_set_arg_string, cmdq_peek,
    cmdq_push, CommandQueue, QueuedCommand,
};
use angband::types::cmd::CmdCode;

fn query(rows: &mut String, scenario: &str, command: &QueuedCommand, name: &CStr) {
    let mut choice = 91;
    let mut direction = 92;
    let mut number = 93;
    let mut string = Some(c"unchanged");
    let choice_status = cmd_get_arg_choice(command, name, &mut choice);
    let direction_status = cmd_get_arg_direction(command, name, &mut direction);
    let number_status = cmd_get_arg_number(command, name, &mut number);
    let string_status = cmd_get_arg_string(command, name, &mut string);
    let string = string.map_or_else(
        || "null".to_owned(),
        |value| format!("[{}]", value.to_str().unwrap()),
    );
    writeln!(
        rows,
        "{scenario}\t[{}]\t{choice_status}:{choice}\t{direction_status}:{direction}\t{number_status}:{number}\t{string_status}:{string}",
        name.to_str().unwrap()
    )
    .unwrap();
}

#[test]
fn typed_argument_access_matches_pinned_c() {
    let mut rows = String::from("scenario\tname\tchoice\tdirection\tnumber\tstring\n");
    let empty = QueuedCommand::default();
    query(&mut rows, "empty", &empty, c"missing");
    query(&mut rows, "empty", &empty, c"");

    let mut queue = CommandQueue::default();
    assert_eq!(cmdq_push(&mut queue, CmdCode::CMD_DROP), 0);
    let stored = cmdq_peek(&mut queue);
    cmd_set_arg_choice(stored, c"pick", -2);
    cmd_set_arg_direction(stored, c"dir", i32::MAX);
    cmd_set_arg_number(stored, c"count", i32::MIN);
    let text = CString::new("copied").unwrap();
    cmd_set_arg_string(stored, c"text", Some(&text));
    drop(text);
    for name in [c"pick", c"dir", c"count", c"text", c"Pick", c""] {
        query(&mut rows, "stored", stored, name);
    }

    let mut copy = QueuedCommand::default();
    cmd_copy(&mut copy, stored);
    cmd_set_arg_choice(stored, c"text", 26);
    query(&mut rows, "replaced", stored, c"text");
    query(&mut rows, "copied", &copy, c"text");
    query(&mut rows, "copied", &copy, c"pick");
    cmd_set_arg_string(stored, c"text", None);
    query(&mut rows, "null", stored, c"text");
    cmd_set_arg_string(stored, c"text", Some(c""));
    query(&mut rows, "empty_string", stored, c"text");

    let mut truncated = QueuedCommand::default();
    let long = c"abcdefghijklmnopqrs-tail";
    cmd_set_arg_choice(&mut truncated, long, 24);
    cmd_set_arg_choice(&mut truncated, long, 45);
    query(&mut rows, "truncated", &truncated, long);
    query(&mut rows, "truncated", &truncated, c"abcdefghijklmnopqrs");

    let expected = include_str!("fixtures/command-argument-access.tsv");
    assert_eq!(expected.lines().count(), 16);
    assert_eq!(rows, expected);
}
