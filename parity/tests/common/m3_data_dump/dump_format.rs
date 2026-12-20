use angband::base::dice::Dice;
use angband::base::expression::{expression_named_base_value, Expression};
use angband::rules::effects::EffectStore;
use angband::types::misc::{EffectId, RandomValue};
use angband_parity::json::JsonValue;
use std::ffi::CStr;

pub(super) fn integer(value: impl ToString) -> JsonValue {
    JsonValue::Number(value.to_string())
}

pub(super) fn string(value: &str) -> JsonValue {
    JsonValue::String(value.to_owned())
}

pub(super) fn text(value: Option<&CStr>) -> JsonValue {
    value.map_or(JsonValue::Null, |text| {
        string(text.to_str().expect("UTF-8 in the pinned data"))
    })
}

pub(super) fn object(fields: impl IntoIterator<Item = (&'static str, JsonValue)>) -> JsonValue {
    JsonValue::Object(
        fields
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

pub(super) fn link(table: &str, kind: &'static str, key: Option<impl ToString>) -> JsonValue {
    key.map_or(JsonValue::Null, |value| {
        object([("table", string(table)), (kind, integer(value))])
    })
}

pub(super) fn optional_array(values: Vec<JsonValue>) -> JsonValue {
    if values.is_empty() {
        JsonValue::Null
    } else {
        JsonValue::Array(values)
    }
}

pub(super) fn integer_array<T: Copy + ToString>(values: &[T]) -> JsonValue {
    JsonValue::Array(values.iter().copied().map(integer).collect())
}

pub(super) fn random(value: RandomValue) -> JsonValue {
    object([
        ("base", integer(value.base)),
        ("dice", integer(value.dice)),
        ("sides", integer(value.sides)),
        ("m_bonus", integer(value.m_bonus)),
    ])
}

// engine/frontend/dump_data.c:value_expression:547-588.
fn expression(value: &Expression) -> JsonValue {
    object([
        ("base_value", text(expression_named_base_value(value))),
        ("operation_count", integer(value.operations().len())),
        ("operations_size", integer(value.operations_size())),
        (
            "operations",
            if value.operations_size() == 0 {
                JsonValue::Null
            } else {
                JsonValue::Array(
                    value
                        .operations()
                        .map(|(operator, operand)| {
                            object([
                                ("operator", integer(operator)),
                                ("operand", integer(operand)),
                            ])
                        })
                        .collect(),
                )
            },
        ),
    ])
}

// engine/frontend/dump_data.c:value_dice:591-628.
fn dice(value: &Dice) -> JsonValue {
    object([
        ("b", integer(value.b)),
        ("x", integer(value.x)),
        ("y", integer(value.y)),
        ("m", integer(value.m)),
        ("ex_b", JsonValue::Bool(value.ex_b)),
        ("ex_x", JsonValue::Bool(value.ex_x)),
        ("ex_y", JsonValue::Bool(value.ex_y)),
        ("ex_m", JsonValue::Bool(value.ex_m)),
        (
            "expressions",
            value
                .expressions
                .as_ref()
                .map_or(JsonValue::Null, |entries| {
                    JsonValue::Array(
                        entries
                            .iter()
                            .map(|entry| {
                                object([
                                    ("name", text(entry.name.as_deref())),
                                    (
                                        "expression",
                                        entry
                                            .expression
                                            .as_ref()
                                            .map_or(JsonValue::Null, expression),
                                    ),
                                ])
                            })
                            .collect(),
                    )
                }),
        ),
    ])
}

// engine/frontend/dump_data.c:value_effect_list:630-668.
pub(super) fn effects(store: &EffectStore, mut next: Option<EffectId>) -> JsonValue {
    let mut values = Vec::new();
    while let Some(id) = next {
        let value = store.effect(id).expect("effect link");
        values.push(object([
            (
                "next",
                value
                    .next
                    .map_or(JsonValue::Null, |_| integer(values.len() + 1)),
            ),
            ("index", integer(value.index)),
            (
                "dice",
                value.dice.map_or(JsonValue::Null, |id| {
                    dice(store.dice(id).expect("dice link"))
                }),
            ),
            ("y", integer(value.y)),
            ("x", integer(value.x)),
            ("subtype", integer(value.subtype)),
            ("radius", integer(value.radius)),
            ("other", integer(value.other)),
            ("msg", text(value.msg.as_deref())),
        ]));
        next = value.next;
    }
    optional_array(values)
}
