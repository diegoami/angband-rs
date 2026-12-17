//! `parity check --vector bitflag` for the Rust flag sets (T2.5): the same calls the
//! oracle's `vec-bitflag` makes (`engine/frontend/vec_z.c:capture_bitflag_case`), run
//! on `angband::base::bitflag` at sizes 0 to 3, written as a candidate vector and
//! compared with `parity/reference/z/bitflag.json` by the parity crate's own
//! comparator.

mod common;

use angband::base::bitflag::*;
use angband::types::state::VariadicArg;
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

fn hex(bytes: &[u8]) -> String {
    let digits: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("\"{digits}\"")
}

fn va(flags: &[i32]) -> Vec<VariadicArg> {
    flags
        .iter()
        .map(|&f| VariadicArg::Signed(i64::from(f)))
        .collect()
}

fn case(size: usize) -> String {
    let mut initial = [0u8; 4];
    let mut a = [0u8; 4];
    let mut b = [0u8; 4];
    let mut other = [0u8; 4];
    for i in 0..size {
        initial[i] = 0xa5 + i as u8;
        b[i] = 0x5a + 2 * i as u8;
    }
    let mut fields: Vec<String> = vec![format!(r#""name": "size-{size}""#)];
    let mut field = |key: &str, value: String| fields.push(format!(r#""{key}": {value}"#));
    field("initial", hex(&initial[..size]));
    field("other", hex(&b[..size]));
    field("count", flag_count(&initial, size).to_string());
    field("empty", flag_is_empty(&initial, size).to_string());
    field("full", flag_is_full(&initial, size).to_string());
    field("intersects", flag_is_inter(&initial, &b, size).to_string());
    field("subset", flag_is_subset(&initial, &b, size).to_string());
    field("equal", flag_is_equal(&initial, &b, size).to_string());
    field(
        "has-first",
        flag_has(
            &initial,
            size,
            if size != 0 { FLAG_START } else { FLAG_END },
        )
        .to_string(),
    );
    field("next-from-zero", flag_next(&initial, size, 0).to_string());
    a.copy_from_slice(&initial);
    if size != 0 {
        field("on-changed", flag_on(&mut a, size, 2).to_string());
        field("off-changed", flag_off(&mut a, size, 1).to_string());
    }
    field("on-off", hex(&a[..size]));
    flag_negate(&mut a, size);
    field("negated", hex(&a[..size]));
    a.copy_from_slice(&initial);
    field("union-changed", flag_union(&mut a, &b, size).to_string());
    field("union", hex(&a[..size]));
    a.copy_from_slice(&initial);
    field("inter-changed", flag_inter(&mut a, &b, size).to_string());
    field("intersection", hex(&a[..size]));
    a.copy_from_slice(&initial);
    field("diff-changed", flag_diff(&mut a, &b, size).to_string());
    field("difference", hex(&a[..size]));
    flag_copy(&mut other, &b, size);
    field("copy", hex(&other[..size]));
    flag_wipe(&mut a, size);
    field("wiped", hex(&a[..size]));
    flag_setall(&mut a, size);
    field("setall", hex(&a[..size]));
    flags_init(&mut a, size, &va(&[FLAG_END]));
    if size != 0 {
        flags_set(&mut a, size, &va(&[1, 3, FLAG_END]));
        field(
            "test-any",
            flags_test(&a, size, &va(&[1, 2, FLAG_END])).to_string(),
        );
        field(
            "test-all",
            flags_test_all(&a, size, &va(&[1, 3, FLAG_END])).to_string(),
        );
        flags_clear(&mut a, size, &va(&[1, FLAG_END]));
        field(
            "mask-changed",
            flags_mask(&mut a, size, &va(&[3, FLAG_END])).to_string(),
        );
    } else {
        field(
            "test-any",
            flags_test(&a, size, &va(&[FLAG_END])).to_string(),
        );
        field(
            "test-all",
            flags_test_all(&a, size, &va(&[FLAG_END])).to_string(),
        );
        field(
            "mask-changed",
            flags_mask(&mut a, size, &va(&[FLAG_END])).to_string(),
        );
    }
    field("varargs-final", hex(&a[..size]));
    format!("{{{}}}", fields.join(", "))
}

/// The candidate vector: the oracle's cases, produced by the Rust flag sets.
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
    let cases: Vec<String> = (0..=3).map(case).collect();
    format!(
        r#"{{"format": "angband-rs/vector@1", "name": "vec-bitflag", "build": {{{build}}}, "cases": [{}]}}"#,
        cases.join(",\n")
    )
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-bitflag");
    let path = directory.path().join("bitflag.json");
    std::fs::write(&path, text).unwrap();
    Repository::new(repository_root())
        .check(&Check::Vector("bitflag".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_flag_sets_reproduce_every_case_of_the_recorded_bitflag_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("4 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_result_is_caught_by_the_comparator() {
    // the intersection of size 2 is 0004; claim 0005
    let text = candidate().replacen(r#""intersection": "0004""#, r#""intersection": "0005""#, 1);
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
