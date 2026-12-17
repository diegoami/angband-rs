//! `parity check --vector expr` for the Rust expression evaluator (T2.3): the same
//! cases the oracle's `vec-expr` runs (`engine/frontend/vec_z.c:capture_expr`), run on
//! `angband::base::expression`, written as a candidate vector and compared with
//! `parity/reference/z/expr.json` by the parity crate's own comparator.

mod common;

use angband::base::expression::*;
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

/// `static int expression_base` and `vector_expression_base` of the capture.
static EXPRESSION_BASE: AtomicI32 = AtomicI32::new(0);
/// The base is a global of the capture, as in the C; the tests of this file share it, so a
/// candidate is built under this lock.
static CAPTURE: Mutex<()> = Mutex::new(());

fn vector_expression_base() -> i32 {
    EXPRESSION_BASE.load(Ordering::SeqCst)
}

fn json_string(value: &str) -> String {
    format!("{value:?}")
}

fn case(name: &str, base: i32, operations: &[Option<&str>]) -> String {
    let mut expression = expression_new();
    EXPRESSION_BASE.store(base, Ordering::SeqCst);
    expression_set_base_value(&mut expression, Some(vector_expression_base));
    let mut results = Vec::new();
    let mut valid = true;
    for operation in operations {
        let result = expression_add_operations_string(Some(&mut expression), *operation);
        results.push(result.to_string());
        if result < 0 {
            valid = false;
        }
    }
    let names: Vec<String> = operations
        .iter()
        .map(|operation| operation.map_or("null".to_owned(), json_string))
        .collect();
    let value = if valid {
        format!(r#", "value": {}"#, expression_evaluate(&expression))
    } else {
        String::new()
    };
    let copy = expression_copy(&expression);
    let copy_equal = expression_test_copy(Some(&expression), Some(&copy));
    format!(
        r#"{{"name": {}, "base": {base}, "operations": [{}], "operation_results": [{}], "valid": {valid}{value}, "copy_equal": {copy_equal}}}"#,
        json_string(name),
        names.join(", "),
        results.join(", "),
    )
}

fn candidate() -> String {
    let _capture = CAPTURE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let many: Vec<Option<&str>> = vec![Some("+ 1 2 3 4 5 6 7 8 9 0"); 5];
    let cases = vec![
        case("add", 0, &[Some("+ 1 2 3")]),
        case(
            "arithmetic-and-reset-base",
            9,
            &[
                Some("+ 1 2 3"),
                Some("* 2"),
                Some("n"),
                Some("- -3"),
                Some("n / 3"),
            ],
        ),
        case("divide-truncates", 0, &[Some("* 4 / 3")]),
        case("mixed", 0, &[Some("- 1 / 5 + 3")]),
        case("double-negation", 7, &[Some("n n")]),
        case("multiple-operands", 0, &[Some("+ 1 -1"), Some("+ -1 1")]),
        case("identity", 4, &[Some("")]),
        case("expected-operator", 0, &[Some("44 / 3")]),
        case("expected-operand", 0, &[Some("* + 4")]),
        case("invalid-operator", 0, &[Some("+ 4 % 4")]),
        case("negation-needs-operator", 0, &[Some("n 4 + 1")]),
        case("divide-zero", 0, &[Some("/ 0")]),
        case("divide-zero-later", 0, &[Some("/ 10 0")]),
        case("fifty-operations", 0, &many),
        case("null-input", 0, &[None]),
        format!(
            r#"{{"name": "null-expression", "result": {}}}"#,
            expression_add_operations_string(None, Some("+ 1"))
        ),
    ];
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
        r#"{{"format": "angband-rs/vector@1", "name": "vec-expr", "build": {{{build}}}, "cases": [{}]}}"#,
        cases.join(",\n")
    )
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-expr");
    let path = directory.path().join("expr.json");
    std::fs::write(&path, text).unwrap();
    Repository::new(repository_root())
        .check(&Check::Vector("expr".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_evaluator_reproduces_every_case_of_the_recorded_expr_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("16 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_result_is_caught_by_the_comparator() {
    let text = candidate().replacen(r#""value": 6"#, r#""value": 7"#, 1);
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
