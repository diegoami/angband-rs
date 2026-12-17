//! `parity check --vector quark` for the Rust quark table (T2.8): the same cases the oracle's
//! `vec-quark` records (`engine/frontend/vec_z.c:capture_quark`), run on `angband::base::quark`,
//! written as a candidate vector and compared with `parity/reference/z/quark.json` by the
//! parity crate's own comparator.

mod common;

use angband::base::quark::*;
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};
use std::ffi::CString;

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

fn numbers<T: ToString>(values: &[T]) -> String {
    let items: Vec<String> = values.iter().map(T::to_string).collect();
    format!("[{}]", items.join(", "))
}

fn json_string(value: &str) -> String {
    format!("{value:?}")
}

fn candidate() -> String {
    let strings = ["alpha", "beta", "alpha", "", "beta", "γamma"];
    let mut quarks = Quarks::default();
    // quarks_free(); quarks_init();
    quarks_free(&mut quarks);
    quarks_init(&mut quarks);
    let indices: Vec<usize> = strings
        .iter()
        .map(|s| quark_add(&mut quarks, &CString::new(*s).unwrap()))
        .collect();
    let names: Vec<String> = strings.iter().map(|s| json_string(s)).collect();
    let mut case = format!(
        r#"{{"name": "deduplicate-empty-utf8-and-growth", "inputs": [{}], "indices": {}, "alpha_reused": {}, "beta_reused": {}"#,
        names.join(", "),
        numbers(&indices),
        indices[0] == indices[2],
        indices[1] == indices[4],
    );
    for (i, &q) in indices.iter().enumerate() {
        let text = quark_str(&quarks, q).unwrap().to_str().unwrap();
        case.push_str(&format!(r#", "text-{i}": {}"#, json_string(text)));
    }
    case.push('}');
    let cases = [case];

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
        r#"{{"format": "angband-rs/vector@1", "name": "vec-quark", "build": {{{build}}}, "cases": [{}]}}"#,
        cases.join(",\n")
    )
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-quark");
    let path = directory.path().join("quark.json");
    std::fs::write(&path, text).unwrap();
    Repository::new(repository_root())
        .check(&Check::Vector("quark".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_table_reproduces_every_case_of_the_recorded_quark_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("1 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_index_is_caught_by_the_comparator() {
    let text = candidate().replacen("[1, 2, 1, 3, 2, 4]", "[1, 2, 1, 3, 2, 5]", 1);
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
