//! Port of `src/tests/z-dice/dice.c` at the pin.

#[path = "../common/mod.rs"]
mod common;

use angband::base::dice::*;
use angband::base::expression::*;
use angband::base::rand::Rng;
use angband::types::misc::{Aspect, RandomValue};
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};
use std::process::ExitCode;

fn test_alloc(_state: &mut (), _options: &RunOptions) -> TestResult {
    let new = dice_new();
    dice_free(Some(new));
    ok!()
}

fn test_parse_success(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut new = dice_new();

    // Basic formatting.
    require!(dice_parse_string(Some(&mut new), Some(c"1+2d3M4")));
    require!(dice_test_values(&new, 1, 2, 3, 4));

    require!(dice_parse_string(Some(&mut new), Some(c"1+d3M4")));
    require!(dice_test_values(&new, 1, 1, 3, 4));

    require!(dice_parse_string(Some(&mut new), Some(c"1+M4")));
    require!(dice_test_values(&new, 1, 0, 0, 4));

    require!(dice_parse_string(Some(&mut new), Some(c"1+2d3")));
    require!(dice_test_values(&new, 1, 2, 3, 0));

    require!(dice_parse_string(Some(&mut new), Some(c"1+d3")));
    require!(dice_test_values(&new, 1, 1, 3, 0));

    require!(dice_parse_string(Some(&mut new), Some(c"2d3M4")));
    require!(dice_test_values(&new, 0, 2, 3, 4));

    require!(dice_parse_string(Some(&mut new), Some(c"d3M4")));
    require!(dice_test_values(&new, 0, 1, 3, 4));

    require!(dice_parse_string(Some(&mut new), Some(c"M4")));
    require!(dice_test_values(&new, 0, 0, 0, 4));

    require!(dice_parse_string(Some(&mut new), Some(c"2d3")));
    require!(dice_test_values(&new, 0, 2, 3, 0));

    require!(dice_parse_string(Some(&mut new), Some(c"d3")));
    require!(dice_test_values(&new, 0, 1, 3, 0));

    require!(dice_parse_string(Some(&mut new), Some(c"1")));
    require!(dice_test_values(&new, 1, 0, 0, 0));

    // Multiple digits.
    require!(dice_parse_string(Some(&mut new), Some(c"11+22d33M44")));
    require!(dice_test_values(&new, 11, 22, 33, 44));

    // Negative bases.
    require!(dice_parse_string(Some(&mut new), Some(c"-1+d3")));
    require!(dice_test_values(&new, -1, 1, 3, 0));

    // Basic formats with variables.
    require!(dice_parse_string(Some(&mut new), Some(c"$A+$Bd$Cm$D")));
    require!(dice_test_variables(
        &new,
        Some(c"A"),
        Some(c"B"),
        Some(c"C"),
        Some(c"D")
    ));

    require!(dice_parse_string(Some(&mut new), Some(c"$A+d$Cm$D")));
    require!(dice_test_variables(
        &new,
        Some(c"A"),
        None,
        Some(c"C"),
        Some(c"D")
    ));

    require!(dice_parse_string(Some(&mut new), Some(c"$A+m$D")));
    require!(dice_test_variables(
        &new,
        Some(c"A"),
        None,
        None,
        Some(c"D")
    ));

    require!(dice_parse_string(Some(&mut new), Some(c"$A+$Bd$C")));
    require!(dice_test_variables(
        &new,
        Some(c"A"),
        Some(c"B"),
        Some(c"C"),
        None
    ));

    require!(dice_parse_string(Some(&mut new), Some(c"$A+d$C")));
    require!(dice_test_variables(
        &new,
        Some(c"A"),
        None,
        Some(c"C"),
        None
    ));

    require!(dice_parse_string(Some(&mut new), Some(c"$Bd$Cm$D")));
    require!(dice_test_variables(
        &new,
        None,
        Some(c"B"),
        Some(c"C"),
        Some(c"D")
    ));

    require!(dice_parse_string(Some(&mut new), Some(c"d$Cm$D")));
    require!(dice_test_variables(
        &new,
        None,
        None,
        Some(c"C"),
        Some(c"D")
    ));

    require!(dice_parse_string(Some(&mut new), Some(c"m$D")));
    require!(dice_test_variables(&new, None, None, None, Some(c"D")));

    require!(dice_parse_string(Some(&mut new), Some(c"$Bd$C")));
    require!(dice_test_variables(
        &new,
        None,
        Some(c"B"),
        Some(c"C"),
        None
    ));

    require!(dice_parse_string(Some(&mut new), Some(c"d$C")));
    require!(dice_test_variables(&new, None, None, Some(c"C"), None));

    require!(dice_parse_string(Some(&mut new), Some(c"$A")));
    require!(dice_test_variables(&new, Some(c"A"), None, None, None));

    // Variable names.
    require!(dice_parse_string(Some(&mut new), Some(c"$BASEd$SIDES")));
    require!(dice_test_variables(
        &new,
        None,
        Some(c"BASE"),
        Some(c"SIDES"),
        None
    ));

    require!(dice_parse_string(Some(&mut new), Some(c"d$AMm4")));
    require!(dice_test_variables(&new, None, None, Some(c"AM"), None));

    require!(dice_parse_string(Some(&mut new), Some(c"$MAGE+M1")));
    require!(dice_test_variables(&new, Some(c"MAGE"), None, None, None));

    // Ignore spaces.
    require!(dice_parse_string(Some(&mut new), Some(c" 1 + 2 d 3 M 4 ")));
    require!(dice_parse_string(Some(&mut new), Some(c"1 1 +2d3M4")));
    require!(dice_parse_string(
        Some(&mut new),
        Some(c"$ BIG BASE +2d3M4")
    ));

    // Token truncation.
    require!(dice_parse_string(
        Some(&mut new),
        Some(c"$ THIS IS A REALLY BIG TOKEN AND WILL BE CLIPPED")
    ));

    // While this probably should be an error, it keeps things simpler to just allow this.
    // It might be useful for providing a placeholder, since it has a value of zero.
    require!(dice_parse_string(Some(&mut new), Some(c"-")));

    dice_free(Some(new));
    ok!()
}

fn test_parse_failure(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut new = dice_new();

    // Empty string.
    require!(!dice_parse_string(Some(&mut new), Some(c"")));

    // Disallowed minus tokens.
    require!(!dice_parse_string(Some(&mut new), Some(c"1+-2d3M4")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+2d-3M4")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+2d3M-4")));
    require!(!dice_parse_string(Some(&mut new), Some(c"-$A+d3")));

    // Bad variable names.
    require!(!dice_parse_string(Some(&mut new), Some(c"$base+2d3")));
    require!(!dice_parse_string(Some(&mut new), Some(c"$BASE$B+2d3")));
    require!(!dice_parse_string(Some(&mut new), Some(c"$$BASE+2d3")));
    require!(!dice_parse_string(Some(&mut new), Some(c"$1+2d3M4")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1$+2d3M4")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+$2d3M4")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+2$d3M4")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+2d$3M4")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+2d3$M4")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+2d3M$4")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+2d3M4$")));

    // Early termination.
    require!(!dice_parse_string(Some(&mut new), Some(c"1+")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+2")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+d")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+2d")));
    require!(!dice_parse_string(Some(&mut new), Some(c"1+2d3M")));
    require!(!dice_parse_string(Some(&mut new), Some(c"+2d3")));

    dice_free(Some(new));
    ok!()
}

fn test_evaluate_base() -> i32 {
    3
}

fn test_evaluate(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut expression = expression_new();
    let mut new = dice_new();
    let mut v = RandomValue::default();
    let mut rng = Rng::default();

    expression_set_base_value(&mut expression, Some(test_evaluate_base));
    require!(expression_add_operations_string(Some(&mut expression), Some("* 3 - 1")) > 0);
    require!(dice_parse_string(Some(&mut new), Some(c"$A + 2d3")));
    require!(dice_bind_expression(&mut new, c"A", &expression) >= 0);

    let value = dice_evaluate(&mut rng, &new, 1, Aspect::MAXIMISE, Some(&mut v));
    require!(value == 14);
    require!(v.base == 8);
    require!(v.dice == 2);
    require!(v.sides == 3);
    require!(v.m_bonus == 0);

    let _value = dice_roll(&mut rng, &new, Some(&mut v));
    require!(v.base == 8);
    require!(v.dice == 2);
    require!(v.sides == 3);
    require!(v.m_bonus == 0);

    dice_free(Some(new));
    expression_free(Some(expression));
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
    suite_main("z-dice/dice", no_setup, no_teardown, &tests)
}
