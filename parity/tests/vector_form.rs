//! `parity check --vector form` for the Rust formatter (T2.7): the same cases the oracle's
//! `vec-form` records (`engine/frontend/vec_z.c:capture_form`), run on `angband::base::form`,
//! written as a candidate vector and compared with `parity/reference/z/form.json` by the
//! parity crate's own comparator.
//!
//! Two of the recorded cases read arguments the capture does not pass to the format:
//!
//! * `mixed` has five conversions and the capture passes four arguments, so `%c` takes a
//!   fifth `va_arg`: whatever the C left on the stack, recorded as `]` (0x5d);
//! * `percent` is `100%% %c` and the capture passes `"x", 0, 0, '%'`, so `%c` takes the first
//!   argument, the string pointer, whose low byte (recorded as `a`, 0x61) is an address.
//!
//! Rust has no stack to read, so these cases hand the formatter the word the oracle read
//! (`stack_word` below). They check the rest of the engine, not that word; the capture's
//! undefined reads are an issue of the oracle task (the capture should pass what it formats).

mod common;

use angband::base::form::{format, strnfcat, strnfmt, FormatBuffer};
use angband::types::state::VariadicArg;
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};
use std::ffi::CString;

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

struct Case {
    name: &'static str,
    format: &'static str,
    max: usize,
    /// What the C's `va_arg` yields, in order, for this format (see the module comment).
    args: Vec<VariadicArg>,
}

fn text(value: &str) -> VariadicArg {
    VariadicArg::Text(CString::new(value).unwrap())
}

/// The arguments the capture passes: `s, number, unsigned_number, c`.
fn passed(s: &str, number: i64, unsigned: u64, c: u8) -> Vec<VariadicArg> {
    vec![
        text(s),
        VariadicArg::Signed(number),
        VariadicArg::Unsigned(unsigned),
        VariadicArg::Signed(i64::from(c)),
    ]
}

/// A word the C read where the capture passed nothing (or a pointer for `%c`).
fn stack_word(value: i64) -> VariadicArg {
    VariadicArg::Signed(value)
}

fn cases() -> Vec<Case> {
    let mut mixed = passed("x", -12, 0xbeef, b'Z');
    mixed.push(stack_word(0x5d));
    vec![
        Case {
            name: "plain",
            format: "plain",
            max: 64,
            args: passed("x", 0, 0, b'c'),
        },
        Case {
            name: "mixed",
            format: "%s:%d:%u:%x:%c",
            max: 64,
            args: mixed,
        },
        Case {
            name: "padding-precision",
            format: "[%.3s][%+06d][%08x]",
            max: 64,
            args: passed("truncate", 42, 0x2a, b'x'),
        },
        Case {
            name: "truncation",
            format: "%s:%d",
            max: 5,
            args: passed("abcdef", 1234, 0, b'x'),
        },
        Case {
            name: "one-byte",
            format: "%s",
            max: 1,
            args: passed("abc", 0, 0, b'x'),
        },
        Case {
            name: "percent",
            format: "100%% %c",
            max: 64,
            args: vec![stack_word(0x61)],
        },
    ]
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn json_string(value: &str) -> String {
    format!("{value:?}")
}

fn until_nul(buffer: &[u8]) -> &[u8] {
    let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    &buffer[..end]
}

fn candidate() -> String {
    let mut out = Vec::new();
    for case in cases() {
        let fmt = CString::new(case.format).unwrap();
        // `char buffer[128] = "", appended[128] = "ab"`
        let mut buffer = [0u8; 128];
        let mut appended = [0u8; 128];
        appended[..2].copy_from_slice(b"ab");
        let mut end = 2usize;
        let result = strnfmt(&mut buffer, case.max, Some(&fmt), &case.args);
        strnfcat(&mut appended, 16, &mut end, Some(&fmt), &case.args);
        out.push(format!(
            r#"{{"name": {}, "format": {}, "max": {}, "result": {result}, "text_hex": "{}", "append_end": {end}, "append_text_hex": "{}"}}"#,
            json_string(case.name),
            json_string(case.format),
            case.max,
            hex(until_nul(&buffer)),
            hex(until_nul(&appended)),
        ));
    }
    let mut format_buffer = FormatBuffer::default();
    let fmt = CString::new("%s-%08x-%d").unwrap();
    let resized = format(
        &mut format_buffer,
        Some(&fmt),
        &[
            text("resize"),
            VariadicArg::Signed(0x1234),
            VariadicArg::Signed(-99),
        ],
    )
    .to_str()
    .unwrap()
    .to_owned();
    out.push(format!(
        r#"{{"name": "format-resizing", "text": {}}}"#,
        json_string(&resized)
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
        r#"{{"format": "angband-rs/vector@1", "name": "vec-form", "build": {{{build}}}, "cases": [{}]}}"#,
        out.join(",\n")
    )
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-form");
    let path = directory.path().join("form.json");
    std::fs::write(&path, text).unwrap();
    Repository::new(repository_root())
        .check(&Check::Vector("form".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_formatter_reproduces_every_case_of_the_recorded_form_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("7 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_byte_is_caught_by_the_comparator() {
    let text = candidate().replacen(
        "783a2d31323a34383837393a35613a5d",
        "783a2d31323a34383837393a35613a5e",
        1,
    );
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
