//! `parity check --vector textblock` for the Rust text blocks (T2.9): the same calls the
//! oracle's `vec-textblock` makes (`engine/frontend/vec_z.c:capture_textblock`), run on
//! `angband::base::textblock`, written as a candidate vector and compared with
//! `parity/reference/z/textblock.json` by the parity crate's own comparator.

mod common;

use angband::base::color::{COLOUR_L_BLUE, COLOUR_L_GREEN};
use angband::base::textblock::*;
use angband::base::util::{text_wcslen, TextHooks};
use angband::types::state::VariadicArg;
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

fn array<T: ToString>(values: &[T]) -> String {
    let items: Vec<String> = values.iter().map(T::to_string).collect();
    format!("[{}]", items.join(", "))
}

fn case() -> String {
    let hooks = TextHooks::default();
    let mut left = textblock_new();
    let mut right = textblock_new();
    textblock_append(&mut left, &hooks, c"Hello", &[]);
    textblock_append(&mut left, &hooks, c"%d", &[VariadicArg::Signed(20)]);
    textblock_append_c(&mut left, &hooks, COLOUR_L_GREEN, c" you", &[]);
    textblock_append_pict(&mut left, COLOUR_L_BLUE, i32::from(b'<'));
    textblock_append_c(&mut right, &hooks, COLOUR_L_BLUE, c" L\u{f3}min", &[]);
    textblock_append_textblock(&mut left, &right);
    let text = textblock_text(&left);
    let attrs = textblock_attrs(&left);
    let length = text_wcslen(&hooks, text).min(256);
    let mut fields = vec![
        r#""name": "append-colour-pict-copy-and-wrap""#.to_owned(),
        format!(r#""codepoints": {}"#, array(&text[..length])),
        format!(r#""attributes": {}"#, array(&attrs[..length])),
    ];
    for width in [5usize, 10, 80] {
        let (mut starts, mut lengths) = (Vec::new(), Vec::new());
        let lines =
            textblock_calculate_lines(Some(&left), Some(&mut starts), Some(&mut lengths), width);
        fields.push(format!(r#""width-{width}-lines": {lines}"#));
        fields.push(format!(
            r#""width-{width}-starts": {}"#,
            array(&starts[..lines])
        ));
        fields.push(format!(
            r#""width-{width}-lengths": {}"#,
            array(&lengths[..lines])
        ));
    }
    textblock_free(right);
    textblock_free(left);
    format!("{{{}}}", fields.join(", "))
}

/// The candidate vector: the oracle's case, produced by the Rust text blocks.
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
    format!(
        r#"{{"format": "angband-rs/vector@1", "name": "vec-textblock", "build": {{{build}}}, "cases": [{}]}}"#,
        case()
    )
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-textblock");
    let path = directory.path().join("textblock.json");
    std::fs::write(&path, text).unwrap();
    Repository::new(repository_root())
        .check(&Check::Vector("textblock".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_text_blocks_reproduce_the_recorded_textblock_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("1 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_wrap_is_caught_by_the_comparator() {
    let text = candidate().replacen(
        r#""width-5-lengths": [5, 2, 4, 5]"#,
        r#""width-5-lengths": [5, 2, 4, 6]"#,
        1,
    );
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
