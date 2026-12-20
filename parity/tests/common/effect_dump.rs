use angband::base::dice::Dice;
use angband::base::expression::{
    expression_add_operations_cstr, expression_new, expression_set_named_base_value,
    expression_test_copy,
};
use angband::rules::effects::{effect_value_base_by_name, EffectStore};
use angband::types::misc::EffectId;
use angband_parity::json::JsonValue;
use std::ffi::CString;

use super::{integer, text};

fn json_number(value: &JsonValue) -> i32 {
    let JsonValue::Number(value) = value else {
        panic!("expected a number, got {value:?}")
    };
    value.parse().unwrap()
}

fn check_dice(actual: Option<&Dice>, expected: &JsonValue) {
    let Some(actual) = actual else {
        assert_eq!(expected, &JsonValue::Null);
        return;
    };
    for (field, value) in [
        ("b", integer(actual.b)),
        ("x", integer(actual.x)),
        ("y", integer(actual.y)),
        ("m", integer(actual.m)),
        ("ex_b", JsonValue::Bool(actual.ex_b)),
        ("ex_x", JsonValue::Bool(actual.ex_x)),
        ("ex_y", JsonValue::Bool(actual.ex_y)),
        ("ex_m", JsonValue::Bool(actual.ex_m)),
    ] {
        assert_eq!(expected.get(field), Some(&value), "dice {field}");
    }
    let expected_expressions = expected.get("expressions").unwrap();
    let Some(actual_expressions) = &actual.expressions else {
        assert_eq!(expected_expressions, &JsonValue::Null);
        return;
    };
    let expected_expressions = expected_expressions.as_array().unwrap();
    assert_eq!(actual_expressions.len(), expected_expressions.len());
    for (actual, expected) in actual_expressions.iter().zip(expected_expressions) {
        assert_eq!(expected.get("name"), Some(&text(actual.name.as_deref())));
        let expected = expected.get("expression").unwrap();
        let Some(actual) = &actual.expression else {
            assert_eq!(expected, &JsonValue::Null);
            continue;
        };
        let mut fixture = expression_new();
        if let Some(base) = expected.get("base_value").and_then(JsonValue::as_str) {
            let base = CString::new(base).unwrap();
            let name = effect_value_base_by_name(Some(&base));
            assert!(name.is_some(), "unknown expression base {base:?}");
            expression_set_named_base_value(&mut fixture, name);
        }
        if let Some(operations) = expected.get("operations").and_then(JsonValue::as_array) {
            assert_eq!(
                expected.get("operation_count"),
                Some(&integer(operations.len()))
            );
            assert_eq!(
                expected.get("operations_size"),
                Some(&integer(operations.len().div_ceil(5) * 5))
            );
            for op in operations {
                let operand = json_number(op.get("operand").unwrap());
                let tokens = match json_number(op.get("operator").unwrap()) {
                    1 => format!("+ {operand}"),
                    2 => format!("- {operand}"),
                    3 => format!("* {operand}"),
                    4 => format!("/ {operand}"),
                    5 => "n".to_owned(),
                    code => panic!("unknown expression operator {code}"),
                };
                let tokens = CString::new(tokens).unwrap();
                assert_eq!(
                    expression_add_operations_cstr(Some(&mut fixture), Some(&tokens)),
                    1
                );
            }
        }
        assert!(expression_test_copy(Some(actual), Some(&fixture)));
    }
}

// engine/frontend/dump_data.c:value_effect_list:630-668.
pub fn check_effects(store: &EffectStore, head: Option<EffectId>, expected: &JsonValue) {
    if head.is_none() {
        assert_eq!(expected, &JsonValue::Null);
        return;
    }
    let expected = expected.as_array().unwrap();
    let mut id = head;
    for (index, expected) in expected.iter().enumerate() {
        let effect = store.effect(id.expect("effect link")).unwrap();
        for (field, value) in [
            (
                "next",
                effect.next.map_or(JsonValue::Null, |_| integer(index + 1)),
            ),
            ("index", integer(effect.index)),
            ("y", integer(effect.y)),
            ("x", integer(effect.x)),
            ("subtype", integer(effect.subtype)),
            ("radius", integer(effect.radius)),
            ("other", integer(effect.other)),
            ("msg", text(effect.msg.as_deref())),
        ] {
            assert_eq!(expected.get(field), Some(&value), "effect {index} {field}");
        }
        check_dice(
            effect.dice.map(|id| store.dice(id).expect("dice link")),
            expected.get("dice").unwrap(),
        );
        id = effect.next;
    }
    assert!(id.is_none());
}
