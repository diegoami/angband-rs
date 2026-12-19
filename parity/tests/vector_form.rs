//! `parity check --vector form` for the Rust formatter (T2.7): the same cases the oracle's
//! `vec-form` records (`engine/frontend/vec_z.c:capture_form`), run on `angband::base::form`,
//! written as a candidate vector and compared with `parity/reference/z/form.json` by the
//! parity crate's own comparator.
//!
//! Every case passes the format exactly the arguments it consumes. (The first recording
//! read one argument too many in `mixed` and the wrong one in `percent`, which is undefined
//! and changed with the build: T2.40 corrected both cases in the capture and re-recorded.)
//! The real-conversion cases (`%e %f %g`, T2.40) hand the formatter the double the capture
//! recorded as `value_bits`.

// The values are the C literals of the oracle capture, written as the C writes them.
#![allow(clippy::approx_constant, clippy::excessive_precision)]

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

fn cases() -> Vec<Case> {
    vec![
        Case {
            name: "plain",
            format: "plain",
            max: 64,
            args: passed("x", 0, 0, b'c'),
        },
        Case {
            name: "mixed",
            format: "%s:%d:%u:%c",
            max: 64,
            args: passed("x", -12, 0xbeef, b'Z'),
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
            format: "100%% %s %d %u %c",
            max: 64,
            args: passed("x", 0, 0, b'%'),
        },
    ]
}

/// `capture_form_real` of the oracle: `(name, format, max, value)`.
fn real_cases() -> Vec<(&'static str, &'static str, usize, f64)> {
    vec![
        ("f-default", "%f", 64, 1.5),
        ("f-negative-zero", "%f", 64, -0.0),
        ("f-tie-0.5", "%.0f", 64, 0.5),
        ("f-tie-1.5", "%.0f", 64, 1.5),
        ("f-tie-2.5", "%.0f", 64, 2.5),
        ("f-tie-3.5", "%.0f", 64, 3.5),
        ("f-precision-3", "%.3f", 64, 123456789.125),
        ("f-width-right", "%10.2f|", 64, -3.14159),
        ("f-width-left", "%-10.1f|", 64, 2.75),
        ("f-plus", "%+f", 64, 0.1),
        ("f-space", "% f", 64, 0.1),
        ("f-zero-pad", "%08.3f", 64, -1.0005),
        ("f-alternate", "%#.0f", 64, 3.0),
        ("f-twenty-digits", "%.20f", 64, 0.1),
        ("f-large", "%f", 64, 1e15),
        ("f-huge", "%f", 128, 1e22),
        ("f-dbl-max", "%.0f", 400, 1.7976931348623157e308),
        ("f-denormal", "%.30f", 64, 4.9406564584124654e-324),
        ("F-upper", "%F", 64, 2.5),
        ("e-default", "%e", 64, 123456.789),
        ("e-zero", "%e", 64, 0.0),
        ("e-precision-0", "%.0e", 64, 5.5),
        ("e-upper-small", "%E", 64, 1e-5),
        ("e-carry", "%.3e", 64, 9.9995),
        ("e-width", "%12.4e|", 64, -0.000123456),
        ("e-huge", "%e", 64, 1e100),
        ("e-dbl-max", "%e", 64, 1.7976931348623157e308),
        ("e-denormal", "%e", 64, 4.9406564584124654e-324),
        ("e-alternate", "%#.0e", 64, 3.0),
        ("g-default", "%g", 64, 100000.0),
        ("g-exponent-style", "%g", 64, 1000000.0),
        ("g-small", "%g", 64, 0.0001),
        ("g-smaller", "%g", 64, 0.00001),
        ("G-upper", "%G", 64, 1e-10),
        ("g-precision-3", "%.3g", 64, 1234.5),
        ("g-precision-10", "%.10g", 64, 0.1),
        ("g-alternate", "%#g", 64, 1.5),
        ("g-alternate-carry-tie", "%#.3g", 64, 999.5),
        ("g-alternate-carry", "%#.3g", 64, 999.9),
        ("g-alternate-carry-near", "%#.3g", 64, 999.95),
        ("g-alternate-carry-precision-2", "%#.2g", 64, 99.95),
        ("g-alternate-below-carry", "%#.3g", 64, 999.49),
        ("g-alternate-exact-power", "%#.3g", 64, 1000.0),
        ("g-alternate-small-carry", "%#.3g", 64, 0.000099999),
        ("G-alternate-carry-width", "%#12.3G|", 64, -999.9),
        ("g-carry", "%.3g", 64, 999.9),
        ("g-alternate-carry-default", "%#g", 64, 999999.9),
        ("g-alternate-carry-precision-zero", "%#.0g", 64, 9.5),
        ("g-alternate-already-exponent", "%#.3g", 64, 9999.5),
        ("g-zero", "%g", 64, 0.0),
        ("g-precision-0", "%.0g", 64, 0.5),
        ("g-width", "%10.4g|", 64, 3.14159265),
        ("g-huge", "%g", 64, 1e100),
        ("f-infinity", "%f", 64, f64::INFINITY),
        ("e-negative-infinity", "%e", 64, f64::NEG_INFINITY),
        ("g-nan", "%g", 64, f64::NAN),
        ("f-infinity-width", "%10f|", 64, f64::INFINITY),
        ("G-infinity-upper", "%G", 64, f64::INFINITY),
        ("f-truncated", "%f", 4, 1.5),
        ("f-truncated-long", "%.30f", 16, 1.0),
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
    for (name, format_string, max, value) in real_cases() {
        let fmt = CString::new(format_string).unwrap();
        let args = [VariadicArg::Real(value)];
        let mut buffer = [0u8; 512];
        let mut appended = [0u8; 512];
        appended[..2].copy_from_slice(b"ab");
        let mut end = 2usize;
        let result = strnfmt(&mut buffer, max, Some(&fmt), &args);
        strnfcat(&mut appended, 32, &mut end, Some(&fmt), &args);
        out.push(format!(
            r#"{{"name": {}, "format": {}, "max": {max}, "value_bits": {}, "result": {result}, "text_hex": "{}", "append_end": {end}, "append_text_hex": "{}"}}"#,
            json_string(name),
            json_string(format_string),
            value.to_bits(),
            hex(until_nul(&buffer)),
            hex(until_nul(&appended)),
        ));
    }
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
        CheckOutcome::Match(message) => assert!(message.contains("67 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_byte_is_caught_by_the_comparator() {
    let text = candidate().replacen(
        "783a2d31323a34383837393a5a",
        "783a2d31323a34383837393a5b",
        1,
    );
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
