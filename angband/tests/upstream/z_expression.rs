//! Port of `src/tests/z-expression/expression.c:1-160` at the pin.

#[path = "../common/mod.rs"]
mod common;

use angband::base::expression::*;
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};
use std::process::ExitCode;

fn test_alloc(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut new = expression_new();
    // require(new != NULL) holds by construction: an owned value
    expression_add_operations_string(Some(&mut new), Some("+ 1"));
    let copy = expression_copy(&new);
    require!(expression_test_copy(Some(&new), Some(&copy)));

    expression_free(Some(new));
    expression_free(Some(copy));
    ok!()
}

fn test_parse_success(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut new = expression_new();
    let mut add = |string: &str| expression_add_operations_string(Some(&mut new), Some(string));

    // Test basic operators.
    require!(add("+ 1") == 1);
    require!(add("- 1") == 1);
    require!(add("* 1") == 1);
    require!(add("/ 1") == 1);

    // Test various negation situations.
    require!(add("n") == 1);
    require!(add("n n") == 2);
    require!(add("n + 1") == 2);
    require!(add("+ 1 n") == 2);

    // Multiple operands.
    require!(add("+ 1 2 3") == 3);

    // Identity expression.
    require!(add("") == 0);

    // Negative operands.
    require!(add("+ -1") == 1);
    require!(add("- -1") == 1);
    require!(add("+ 1 -1") == 2);
    require!(add("+ -1 1") == 2);

    // More complex examples.
    require!(add("* 4 / 3 ") == 2);
    require!(add("- 1 / 5 + 3") == 3);

    expression_free(Some(new));
    ok!()
}

fn test_parse_failure(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut new = expression_new();

    // Basic problems.
    require!(expression_add_operations_string(Some(&mut new), None) == EXPRESSION_ERR_GENERIC);
    require!(expression_add_operations_string(None, Some("+ 1")) == EXPRESSION_ERR_GENERIC);

    let mut add = |string: &str| expression_add_operations_string(Some(&mut new), Some(string));

    // Expressions must start with an operator.
    require!(add("44 / 3") == EXPRESSION_ERR_EXPECTED_OPERATOR);

    // Can't have operators without operands.
    require!(add("* + 4") == EXPRESSION_ERR_EXPECTED_OPERAND);

    // Invalid operator.
    require!(add("+ 4 % 4") == EXPRESSION_ERR_INVALID_OPERATOR);

    // No operands after negation.
    require!(add("n 4 + 1") == EXPRESSION_ERR_EXPECTED_OPERATOR);

    // Catch divide by zero.
    require!(add("/ 0") == EXPRESSION_ERR_DIVIDE_BY_ZERO);
    require!(add("/ 10 0") == EXPRESSION_ERR_DIVIDE_BY_ZERO);

    // Too many operations (see EXPRESSION_MAX_OPERATIONS).
    require!(
        add(concat!(
            "+ 1 2 3 4 5 6 7 8 9 0",
            "+ 1 2 3 4 5 6 7 8 9 0",
            "+ 1 2 3 4 5 6 7 8 9 0",
            "+ 1 2 3 4 5 6 7 8 9 0",
            "+ 1 2 3 4 5 6 7 8 9 0",
            "+ 1 2 3 4 5 6 7 8 9 0"
        )) == 50
    );

    expression_free(Some(new));
    ok!()
}

fn base_value_2() -> i32 {
    9
}

fn test_evaluate(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut new = expression_new();

    // Basic evaluation with base of zero.
    expression_add_operations_string(Some(&mut new), Some("+ 1 2 3"));
    require!(expression_evaluate(&new) == 6);
    expression_add_operations_string(Some(&mut new), Some("* 2"));
    require!(expression_evaluate(&new) == 12);
    expression_add_operations_string(Some(&mut new), Some("n"));
    require!(expression_evaluate(&new) == -12);
    expression_add_operations_string(Some(&mut new), Some("- -3"));
    require!(expression_evaluate(&new) == -9);
    expression_add_operations_string(Some(&mut new), Some("n / 3"));
    require!(expression_evaluate(&new) == 3);

    // Evaluate with base value function.
    expression_set_base_value(&mut new, Some(base_value_2));
    require!(expression_evaluate(&new) == 9);

    expression_free(Some(new));
    ok!()
}

fn main() -> ExitCode {
    let tests = [
        TestCase {
            name: "alloc",
            function: test_alloc,
        },
        TestCase {
            name: "parse-success",
            function: test_parse_success,
        },
        TestCase {
            name: "parse-failure",
            function: test_parse_failure,
        },
        TestCase {
            name: "evaluate",
            function: test_evaluate,
        },
    ];
    suite_main("z-expression/expression", no_setup, no_teardown, &tests)
}
