//! `parity check --vector dice` for the Rust dice (T2.4): the same cases the oracle's
//! `vec-dice` runs (`engine/frontend/vec_z.c:capture_dice`), run on
//! `angband::base::dice`, written as a candidate vector and compared with
//! `parity/reference/z/dice.json` by the parity crate's own comparator.

mod common;

use angband::base::dice::*;
use angband::base::expression::*;
use angband::base::rand::Rng;
use angband::types::misc::{Aspect, RandomValue};
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};
use std::ffi::CString;

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

const INPUTS: [&str; 53] = [
    "1+2d3M4",
    "1+d3M4",
    "1+M4",
    "1+2d3",
    "1+d3",
    "2d3M4",
    "d3M4",
    "M4",
    "2d3",
    "d3",
    "1",
    "11+22d33M44",
    "-1+d3",
    "$A+$Bd$Cm$D",
    "$A+d$Cm$D",
    "$A+m$D",
    "$A+$Bd$C",
    "$A+d$C",
    "$Bd$Cm$D",
    "d$Cm$D",
    "m$D",
    "$Bd$C",
    "d$C",
    "$A",
    "$BASEd$SIDES",
    "d$AMm4",
    "$MAGE+M1",
    " 1 + 2 d 3 M 4 ",
    "1 1 +2d3M4",
    "$ BIG BASE +2d3M4",
    "-",
    "",
    "1+-2d3M4",
    "1+2d-3M4",
    "1+2d3M-4",
    "-$A+d3",
    "$base+2d3",
    "$BASE$B+2d3",
    "$$BASE+2d3",
    "$1+2d3M4",
    "1$+2d3M4",
    "1+$2d3M4",
    "1+2$d3M4",
    "1+2d$3M4",
    "1+2d3$M4",
    "1+2d3M$4",
    "1+2d3M4$",
    "1+",
    "1+2",
    "1+d",
    "1+2d",
    "1+2d3M",
    "+2d3",
];
const ASPECT_NAMES: [&str; 5] = ["MINIMISE", "AVERAGE", "MAXIMISE", "EXTREMIFY", "RANDOMISE"];
const ASPECTS: [Aspect; 5] = [
    Aspect::MINIMISE,
    Aspect::AVERAGE,
    Aspect::MAXIMISE,
    Aspect::EXTREMIFY,
    Aspect::RANDOMISE,
];

fn json_string(value: &str) -> String {
    format!("{value:?}")
}

fn base() -> i32 {
    // `expression_base = 3` of the capture
    3
}

fn value_fields(value: &RandomValue) -> String {
    format!(
        r#""base": {}, "dice": {}, "sides": {}, "m_bonus": {}"#,
        value.base, value.dice, value.sides, value.m_bonus
    )
}

fn parse_case(input: &str) -> String {
    let mut dice = dice_new();
    let mut value = RandomValue::default();
    let text = CString::new(input).unwrap();
    let accepted = dice_parse_string(Some(&mut dice), Some(&text));
    if accepted {
        dice_random_value(&dice, Some(&mut value));
    }
    let name = if input.is_empty() { "<empty>" } else { input };
    let mut fields = format!(
        r#""name": {}, "input": {}, "accepted": {accepted}, {}"#,
        json_string(name),
        json_string(input),
        value_fields(&value)
    );
    if accepted && input.contains('$') {
        fields.push_str(&format!(
            r#", "variables_A_B_C_D": {}"#,
            dice_test_variables(&dice, Some(c"A"), Some(c"B"), Some(c"C"), Some(c"D"))
        ));
    }
    dice_free(Some(dice));
    format!("{{{fields}}}")
}

fn aspect_case(index: usize) -> String {
    let mut expression = expression_new();
    let mut dice = dice_new();
    let mut value = RandomValue::default();
    expression_set_base_value(&mut expression, Some(base));
    expression_add_operations_string(Some(&mut expression), Some("* 3 - 1"));
    dice_parse_string(Some(&mut dice), Some(c"$A + 2d3M4"));
    dice_bind_expression(&mut dice, c"A", &expression);
    let mut rng = Rng::default();
    rng.rand_quick = true;
    rng.rand_value = 12345;
    let result = dice_evaluate(&mut rng, &dice, 20, ASPECTS[index], Some(&mut value));
    format!(
        r#"{{"name": {name}, "input": "$A + 2d3M4; A=(0*3-1)", "level": 20, "aspect": {name}, "result": {result}, {}}}"#,
        value_fields(&value),
        name = json_string(ASPECT_NAMES[index])
    )
}

fn roll_case() -> String {
    let mut dice = dice_new();
    let mut value = RandomValue::default();
    dice_parse_string(Some(&mut dice), Some(c"1+2d3M4"));
    let mut rng = Rng::default();
    rng.rand_quick = true;
    rng.rand_value = 999;
    let result = dice_roll(&mut rng, &dice, Some(&mut value));
    format!(
        r#"{{"name": "roll-fixed-quick-state", "result": {result}, {}}}"#,
        value_fields(&value)
    )
}

/// The candidate vector: the oracle's cases, produced by the Rust dice.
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
    let mut cases: Vec<String> = INPUTS.iter().map(|input| parse_case(input)).collect();
    cases.extend((0..ASPECTS.len()).map(aspect_case));
    cases.push(roll_case());
    format!(
        r#"{{"format": "angband-rs/vector@1", "name": "vec-dice", "build": {{{build}}}, "cases": [{}]}}"#,
        cases.join(",\n")
    )
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-dice");
    let path = directory.path().join("dice.json");
    std::fs::write(&path, text).unwrap();
    Repository::new(repository_root())
        .check(&Check::Vector("dice".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_dice_reproduce_every_case_of_the_recorded_dice_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("59 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_result_is_caught_by_the_comparator() {
    // the EXTREMIFY case is 18; claim 19
    let text = candidate().replacen(
        r#""aspect": "EXTREMIFY", "result": 18"#,
        r#""aspect": "EXTREMIFY", "result": 19"#,
        1,
    );
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
