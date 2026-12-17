//! `parity check --vector color` for the Rust colour tables (T2.6): the same cases the
//! oracle's `vec-color` records (`engine/frontend/vec_z.c:capture_color`), run on
//! `angband::base::color`, written as a candidate vector and compared with
//! `parity/reference/z/color.json` by the parity crate's own comparator.

mod common;

use angband::base::color::*;
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};
use std::ffi::CString;

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";
const GAMMAS: [i32; 4] = [128, 192, 256, 300];
const GAMMA_SAMPLES: [usize; 9] = [0, 1, 2, 16, 64, 128, 192, 254, 255];

fn numbers<T: ToString>(values: &[T]) -> String {
    let items: Vec<String> = values.iter().map(T::to_string).collect();
    format!("[{}]", items.join(", "))
}

/// FNV-1a over the little-endian bytes of each `u32` (`vec_z.c:hash_u32`).
fn hash_u32(hash: &mut u64, value: u32) {
    for byte in value.to_le_bytes() {
        *hash ^= u64::from(byte);
        *hash = hash.wrapping_mul(1099511628211);
    }
}

fn candidate() -> String {
    let mut colors = Colors::default();
    let mut cases = Vec::new();
    let names: Vec<String> = colors
        .color_table
        .iter()
        .map(|c| format!("{:?}", c.name))
        .collect();
    let chars: Vec<u32> = colors
        .color_table
        .iter()
        .map(|c| u32::from(c.index_char as u8))
        .collect();
    let indices: Vec<i32> = colors
        .color_table
        .iter()
        .map(|c| color_char_to_attr(&colors, c.index_char))
        .collect();
    let translations: Vec<u8> = colors
        .color_table
        .iter()
        .flat_map(|c| c.color_translate)
        .collect();
    let rgba: Vec<u32> = colors
        .angband_color_table
        .iter()
        .flatten()
        .map(|&byte| u32::from(byte))
        .collect();
    cases.push(format!(
        r#"{{"name": "names-chars-rgb-and-translations", "names": [{}], "index_chars": {}, "char_to_attr": {}, "translations_row_major": {}, "rgba_row_major": {}}}"#,
        names.join(", "),
        numbers(&chars),
        numbers(&indices),
        numbers(&translations),
        numbers(&rgba),
    ));
    for i in 0..MAX_COLORS {
        let name = colors.color_table[i].name.clone();
        let c_name = CString::new(name.as_str()).unwrap();
        let values: Vec<u32> = (0..MAX_ATTR)
            .map(|attr| u32::from(get_color(&colors, i as u8, attr as i32, 16)))
            .collect();
        cases.push(format!(
            r#"{{"name": {name:?}, "index": {i}, "text_to_attr": {}, "attr_to_text": {:?}, "get_color_by_attr": {}}}"#,
            color_text_to_attr(&colors, &c_name),
            attr_to_text(&colors, i as u8),
            numbers(&values),
        ));
    }
    for gamma in GAMMAS {
        build_gamma_table(&mut colors, gamma);
        let mut hash = 14695981039346656037u64;
        for byte in colors.gamma_table {
            hash_u32(&mut hash, u32::from(byte));
        }
        let samples: Vec<u32> = GAMMA_SAMPLES
            .iter()
            .map(|&i| u32::from(colors.gamma_table[i]))
            .collect();
        cases.push(format!(
            r#"{{"name": "gamma-{gamma}", "gamma": {gamma}, "sample_indices": {}, "samples": {}, "table_fnv1a64_le_u32": "{hash:016x}"}}"#,
            numbers(&GAMMA_SAMPLES),
            numbers(&samples),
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
        r#"{{"format": "angband-rs/vector@1", "name": "vec-color", "build": {{{build}}}, "cases": [{}]}}"#,
        cases.join(",\n")
    )
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-color");
    let path = directory.path().join("color.json");
    std::fs::write(&path, text).unwrap();
    Repository::new(repository_root())
        .check(&Check::Vector("color".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_tables_reproduce_every_case_of_the_recorded_color_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("37 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_table_entry_is_caught_by_the_comparator() {
    let text = candidate().replacen("2995a16a15e4873b", "2995a16a15e4873c", 1);
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
