//! `parity check --vector util` for the Rust utilities (T2.2): the same calls the
//! oracle's `vec-util` makes (`engine/frontend/vec_z.c:capture_util`), run on
//! `angband::base::util`, written as a candidate vector and compared with
//! `parity/reference/z/util.json` by the parity crate's own comparator.

mod common;

use angband::base::util::*;
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};
use std::ffi::CString;

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

/// `json_string` of the capture: ASCII escapes, `\uXXXX` for the rest, a surrogate
/// pair above the basic plane.
fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 || (c as u32) >= 0x7f => {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn text(buffer: &[u8]) -> String {
    let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    String::from_utf8(buffer[..end].to_vec()).unwrap()
}

fn array<T: ToString>(values: &[T]) -> String {
    let items: Vec<String> = values.iter().map(T::to_string).collect();
    format!("[{}]", items.join(", "))
}

fn strings(values: &[&str]) -> String {
    let items: Vec<String> = values.iter().map(|value| json_string(value)).collect();
    format!("[{}]", items.join(", "))
}

fn c(value: &str) -> CString {
    CString::new(value).unwrap()
}

fn clip_case(input: &str) -> String {
    let mut fields = vec![
        format!(r#""name": {}"#, json_string(input)),
        format!(r#""input": {}"#, json_string(input)),
        format!(r#""codepoints": {}"#, utf8_strlen(&c(input))),
    ];
    for clip in [0usize, 1, 2, 3, 5, 10] {
        let mut buffer = [0u8; 128];
        my_strcpy(&mut buffer, &c(input), 128);
        utf8_clipto(&mut buffer, clip);
        fields.push(format!(r#""clip-{clip}": {}"#, json_string(&text(&buffer))));
    }
    format!("{{{}}}", fields.join(", "))
}

fn offsets_case() -> String {
    let mut buffer = "$¢€𐍈𐑙".as_bytes().to_vec();
    buffer.push(0);
    let end = 14;
    // `p - buffer` of the C result, or the 99 / -1 the capture records for NULL
    let at = |p: Option<usize>| p.map_or(-1, |p| p as i32);
    let null_is = |p: Option<usize>| if p.is_some() { 99 } else { -1 };
    let forward = [
        at(utf8_fskip(&buffer, 0, 0, None)),
        at(utf8_fskip(&buffer, 0, 1, None)),
        at(utf8_fskip(&buffer, 0, 3, None)),
        at(utf8_fskip(&buffer, 0, 5, None)),
        null_is(utf8_fskip(&buffer, 0, 6, None)),
        at(utf8_fskip(&buffer, 3, 0, None)),
        at(utf8_fskip(&buffer, 4, 0, None)),
    ];
    let backward = [
        at(utf8_rskip(&buffer, end - 4, 1, 0)),
        at(utf8_rskip(&buffer, end - 4, 3, 0)),
        at(utf8_rskip(&buffer, end - 4, 4, 0)),
        null_is(utf8_rskip(&buffer, end - 4, 5, 0)),
        at(utf8_rskip(&buffer, end, 0, 0)),
        at(utf8_rskip(&buffer, end - 2, 0, 0)),
        null_is(utf8_rskip(&buffer, end - 4, 99, 0)),
    ];
    format!(
        r#"{{"name": "utf8-forward-and-backward-offsets", "forward": {}, "backward": {}}}"#,
        array(&forward),
        array(&backward)
    )
}

fn utf32_case() -> String {
    let valid: [u32; 5] = [0x24, 0xa2, 0x20ac, 0x10348, 0x10459];
    let invalid: [u32; 4] = [0xd800, 0xda12, 0xdfff, 0x110000];
    let mut fields = vec![
        r#""name": "utf32-to-utf8-limits-and-invalid""#.to_owned(),
        format!(r#""valid_input": {}"#, array(&valid)),
        format!(r#""invalid_input": {}"#, array(&invalid)),
    ];
    for limit in [0usize, 1, 4, 32] {
        // The last byte stays NUL: a limit of 0 writes nothing (not even a terminator).
        let mut out = [b'a'; 32];
        out[31] = 0;
        let before = out;
        let mut converted = 99usize;
        let written = utf32_to_utf8(&mut out, limit, &valid, 5, Some(&mut converted));
        fields.push(format!(
            r#""valid-limit-{limit}-text": {}"#,
            json_string(&text(&out))
        ));
        if limit == 0 {
            fields.push(format!(r#""valid-limit-0-untouched": {}"#, out == before));
        }
        fields.push(format!(r#""valid-limit-{limit}-written": {written}"#));
        fields.push(format!(r#""valid-limit-{limit}-converted": {converted}"#));
    }
    for value in invalid {
        let mut out = [b'a'; 32];
        let mut converted = 99usize;
        let written = utf32_to_utf8(&mut out, 32, &[value], 1, Some(&mut converted));
        fields.push(format!(r#""invalid-{value}-written": {written}"#));
        fields.push(format!(r#""invalid-{value}-converted": {converted}"#));
    }
    format!("{{{}}}", fields.join(", "))
}

fn hashes_case() -> String {
    let inputs = ["", "a", "Angband", "angband", "Lómin", "$¢€𐍈𐑙"];
    let hashes: Vec<u32> = inputs.iter().map(|s| djb2_hash(&c(s))).collect();
    let haystack = c("The Angband Game");
    let found =
        my_stristr(&haystack, &c("angband")).map(|at| text(&haystack.to_bytes_with_nul()[at..]));
    format!(
        r#"{{"name": "string-hashes-and-comparisons", "inputs": {}, "djb2": {}, "icmp": {}, "nicmp": {}, "stristr": {}, "prefix": {}, "prefix_i": {}, "suffix": {}, "suffix_i": {}, "spaces": {}, "vowel-a": {}, "vowel-z": {}}}"#,
        strings(&inputs),
        array(&hashes),
        my_stricmp(&c("AnGbAnD"), &c("angband")),
        my_strnicmp(&c("AnGbAnDx"), &c("angbandY"), 7),
        json_string(&found.unwrap()),
        prefix(&c("Angband"), &c("Ang")),
        prefix_i(&c("Angband"), &c("ang")),
        suffix(&c("Angband"), &c("band")),
        suffix_i(&c("Angband"), &c("BAND")),
        contains_only_spaces(&c(" \t\n")),
        is_a_vowel(i32::from(b'a')),
        is_a_vowel(i32::from(b'z')),
    )
}

fn nul_terminated(bytes: &[u8], size: usize) -> Vec<u8> {
    let mut buffer = bytes.to_vec();
    buffer.resize(size, 0);
    buffer
}

fn copy_case() -> String {
    let mut copy = [0u8; 8];
    let mut append = nul_terminated(b"ab", 8);
    let mut cap = nul_terminated(b"aNG bAND", 9);
    let mut skip = nul_terminated(b"xxabc;def", 10);
    let mut escaped = nul_terminated(b"a\\nb", 5);
    // one spare byte, as `strunescape` documents
    let mut unescaped = nul_terminated(b"\\\\test\\z\\xa0\\n4\\xFd", 20);
    let copy_result = my_strcpy(&mut copy, &c("overflow"), 8);
    let append_result = my_strcat(&mut append, &c("123456"), 8);
    my_strcap(Some(&mut cap));
    strskip(&mut skip, b'x' as i8, b';' as i8);
    strescape(&mut escaped, b'n' as i8);
    strunescape(&mut unescaped);
    let unescaped_end = unescaped.iter().position(|&b| b == 0).unwrap();
    let hex: String = unescaped[..unescaped_end]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!(
        r#"{{"name": "copy-append-case-and-escapes", "copy_result": {copy_result}, "copy": {}, "append_result": {append_result}, "append": {}, "capitalized": {}, "skip": {}, "escaped": {}, "unescaped_bytes": "{hex}", "hex_valid": {}, "hex_invalid": {}}}"#,
        json_string(&text(&copy)),
        json_string(&text(&append)),
        json_string(&text(&cap)),
        json_string(&text(&skip)),
        json_string(&text(&escaped)),
        hex_str_to_int(&c("1Ba0")),
        hex_str_to_int(&c("5z2")),
    )
}

fn arithmetic_case() -> String {
    let values = [
        add_guardi(i32::MAX, 1),
        add_guardi(i32::MIN, -1),
        add_guardi(20, 30),
        sub_guardi(i32::MIN, 1),
        sub_guardi(i32::MAX, -1),
        sub_guardi(20, 30),
        add_guardi16(32767, 1),
        add_guardi16(-32768, -1),
        sub_guardi16(-32768, 1),
        sub_guardi16(32767, -1),
        gcd(48, 18) as i32,
        gcd(17, 5) as i32,
    ];
    let a = my_rational_construct(6, 12);
    let b = my_rational_construct(4, 9);
    let product = my_rational_product(&a, &b);
    let sum = my_rational_sum(&a, &b);
    let mut remainder = 99u32;
    let scaled = my_rational_to_uint(&sum, 100, Some(&mut remainder));
    let nums = [1, 2, 4, 8];
    let mut fraction = Default::default();
    let average = mean(&nums, 4, Some(&mut fraction));
    let mean_fraction = [fraction.n, fraction.d];
    let var = variance(&nums, 4, true, false, Some(&mut fraction));
    format!(
        r#"{{"name": "guarded-arithmetic-and-rational", "values": {}, "construct": {}, "product": {}, "sum": {}, "scaled": {scaled}, "remainder": {remainder}, "mean": {average}, "mean_fraction": {}, "variance": {var}, "variance_fraction": {}}}"#,
        array(&values),
        array(&[a.n, a.d]),
        array(&[product.n, product.d]),
        array(&[sum.n, sum.d]),
        array(&mean_fraction),
        array(&[fraction.n, fraction.d]),
    )
}

fn wide_printability_case() -> String {
    const LIMIT: u32 = 0x11_0000;
    let hooks = TextHooks::default();
    let mut ranges = Vec::new();
    let mut start = 0;
    let mut classification = 0;
    for value in 0..=LIMIT {
        let current = if value < LIMIT {
            text_iswprint(&hooks, value)
        } else {
            0
        };
        if current == classification {
            continue;
        }
        if classification != 0 {
            ranges.push(format!("[{start}, {}, {classification}]", value - 1));
        }
        start = value;
        classification = current;
    }
    let outside = [LIMIT, 0x1f_ffff, 0x7fff_ffff, u32::MAX];
    let results = outside.map(|value| text_iswprint(&hooks, value));
    format!(
        r#"{{"name": "text-iswprint-c-utf8", "locale": "C.UTF-8", "unicode_limit": {LIMIT}, "printable_ranges": {}, "outside_unicode": {}, "outside_result": {}}}"#,
        array(&ranges),
        array(&outside),
        array(&results),
    )
}

/// The candidate vector: the oracle's cases, produced by the Rust utilities.
fn candidate() -> String {
    let build_keys = [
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
    for key in build_keys {
        build.push_str(&format!(r#", "{key}": "n/a: the Rust producer""#));
    }
    build.push_str(&format!(r#", "engine_upstream": "{PIN}""#));
    let mut cases = Vec::new();
    for input in ["Test", "Lómin", "åéïø", "$¢€𐍈𐑙"] {
        cases.push(clip_case(input));
    }
    cases.push(offsets_case());
    cases.push(utf32_case());
    cases.push(hashes_case());
    cases.push(copy_case());
    cases.push(arithmetic_case());
    cases.push(wide_printability_case());
    format!(
        r#"{{"format": "angband-rs/vector@1", "name": "vec-util", "build": {{{build}}}, "cases": [{}]}}"#,
        cases.join(",\n")
    )
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-util");
    let path = directory.path().join("util.json");
    std::fs::write(&path, text).unwrap();
    Repository::new(repository_root())
        .check(&Check::Vector("util".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_utilities_reproduce_every_case_of_the_recorded_util_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("10 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_utility_is_caught_by_the_comparator() {
    // one wrong hash in the candidate's djb2 array
    let text = candidate().replacen("177670", "177671", 1);
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
