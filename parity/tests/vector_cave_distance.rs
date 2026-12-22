//! `parity check --vector cave` has no cave selector: this is the Rust producer
//! of `vec-distance` (`engine/frontend/vec_cave.c`, on the fixture of
//! `common/cave.rs`), compared with `parity/reference/cave/vec-distance.json` by
//! the comparison `parity check --vector` makes (T4.4).
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

mod common;

use angband_parity::json::JsonValue;
use common::cave::Fixture;
use common::cave_capture::{capture_distance, check_vector};

fn candidate() -> JsonValue {
    let mut fixture = Fixture::new();
    capture_distance(&mut fixture)
}

#[test]
fn the_rust_engine_reproduces_every_case_of_the_recorded_distance_vector() {
    check_vector("distance", &candidate()).unwrap();
}

#[test]
fn a_changed_value_is_caught_by_the_comparator() {
    let mut value = candidate();
    let JsonValue::Object(fields) = &mut value else {
        panic!("a vector is an object")
    };
    let cases = fields.iter_mut().find(|(key, _)| key == "cases").unwrap();
    let JsonValue::Array(cases) = &mut cases.1 else {
        panic!("cases is an array")
    };
    flip(&mut cases[0]);
    assert!(check_vector("distance", &value).is_err());
}

/// Change one value of the first case, wherever it is.
fn flip(value: &mut JsonValue) {
    match value {
        JsonValue::Number(number) => *number = "123456789".to_owned(),
        JsonValue::Array(items) => flip(&mut items[0]),
        JsonValue::Object(fields) => flip(&mut fields[0].1),
        JsonValue::String(text) => text.push('x'),
        JsonValue::Bool(flag) => *flag = !*flag,
        JsonValue::Null => {}
    }
}
