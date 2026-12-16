//! First-difference reports shared by every parity level.

use crate::json::JsonValue;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// Suite/case, vector, table, save or frame being compared.
    pub context: String,
    /// Observation, digest, JSON field, draw, file or byte offset.
    pub field: String,
    pub reference: String,
    pub actual: String,
}

impl Difference {
    pub fn new(
        context: impl Into<String>,
        field: impl Into<String>,
        reference: impl Into<String>,
        actual: impl Into<String>,
    ) -> Self {
        Self {
            context: context.into(),
            field: field.into(),
            reference: reference.into(),
            actual: actual.into(),
        }
    }
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: first difference at {}\n  reference: {}\n  actual:   {}",
            self.context, self.field, self.reference, self.actual
        )
    }
}

/// Compare JSON values recursively. Object field order is not semantic, but a
/// missing or additional field is. Numbers retain their source representation,
/// so this comparison cannot hide a 64-bit precision loss.
pub fn json_difference(reference: &JsonValue, actual: &JsonValue) -> Option<Difference> {
    json_difference_with(reference, actual, "$", &|_| false)
}

pub fn json_difference_ordered_with(
    reference: &JsonValue,
    actual: &JsonValue,
    path: &str,
    ignore: &dyn Fn(&str) -> bool,
) -> Option<Difference> {
    json_difference_impl(reference, actual, path, ignore, true)
}

/// Variant with an explicit provenance-field exclusion. The callback receives
/// the complete JSON path; gameplay fields should never be excluded by name
/// alone because equally named fields may occur in another record.
pub fn json_difference_with(
    reference: &JsonValue,
    actual: &JsonValue,
    path: &str,
    ignore: &dyn Fn(&str) -> bool,
) -> Option<Difference> {
    json_difference_impl(reference, actual, path, ignore, false)
}

fn json_difference_impl(
    reference: &JsonValue,
    actual: &JsonValue,
    path: &str,
    ignore: &dyn Fn(&str) -> bool,
    enforce_object_order: bool,
) -> Option<Difference> {
    if ignore(path) {
        return None;
    }
    match (reference, actual) {
        (JsonValue::Object(expected), JsonValue::Object(found)) => {
            if enforce_object_order {
                for (index, (expected_field, found_field)) in
                    expected.iter().zip(found.iter()).enumerate()
                {
                    let child = object_path(path, &expected_field.0);
                    if ignore(&child) {
                        continue;
                    }
                    if expected_field.0 != found_field.0 {
                        return Some(Difference::new(
                            "JSON",
                            format!("{path}: field {index} order"),
                            &expected_field.0,
                            &found_field.0,
                        ));
                    }
                    if let Some(difference) = json_difference_impl(
                        &expected_field.1,
                        &found_field.1,
                        &child,
                        ignore,
                        enforce_object_order,
                    ) {
                        return Some(difference);
                    }
                }
                if expected.len() != found.len() {
                    let index = expected.len().min(found.len());
                    return Some(Difference::new(
                        "JSON",
                        format!(
                            "{path}: field {index} (field counts {} and {})",
                            expected.len(),
                            found.len()
                        ),
                        expected
                            .get(index)
                            .map_or("<missing field>", |field| &field.0),
                        found.get(index).map_or("<missing field>", |field| &field.0),
                    ));
                }
                return None;
            }
            for (name, expected_value) in expected {
                let child = object_path(path, name);
                if ignore(&child) {
                    continue;
                }
                let Some(found_value) = actual.get(name) else {
                    return Some(Difference::new(
                        "JSON",
                        child,
                        display_json(expected_value),
                        "<missing field>",
                    ));
                };
                if let Some(mut difference) = json_difference_impl(
                    expected_value,
                    found_value,
                    &child,
                    ignore,
                    enforce_object_order,
                ) {
                    difference.context = "JSON".to_owned();
                    return Some(difference);
                }
            }
            for (name, found_value) in found {
                if reference.get(name).is_none() {
                    let child = object_path(path, name);
                    if !ignore(&child) {
                        return Some(Difference::new(
                            "JSON",
                            child,
                            "<missing field>",
                            display_json(found_value),
                        ));
                    }
                }
            }
            None
        }
        (JsonValue::Array(expected), JsonValue::Array(found)) => {
            for (index, (expected_value, found_value)) in
                expected.iter().zip(found.iter()).enumerate()
            {
                let child = format!("{path}[{index}]");
                if let Some(difference) = json_difference_impl(
                    expected_value,
                    found_value,
                    &child,
                    ignore,
                    enforce_object_order,
                ) {
                    return Some(difference);
                }
            }
            if expected.len() != found.len() {
                let index = expected.len().min(found.len());
                let expected_value = expected
                    .get(index)
                    .map(display_json)
                    .unwrap_or_else(|| "<missing element>".to_owned());
                let found_value = found
                    .get(index)
                    .map(display_json)
                    .unwrap_or_else(|| "<missing element>".to_owned());
                return Some(Difference::new(
                    "JSON",
                    format!(
                        "{path}[{index}] (lengths {} and {})",
                        expected.len(),
                        found.len()
                    ),
                    expected_value,
                    found_value,
                ));
            }
            None
        }
        _ if reference == actual => None,
        _ => Some(Difference::new(
            "JSON",
            path,
            display_json(reference),
            display_json(actual),
        )),
    }
}

pub fn bytes_difference(context: &str, reference: &[u8], actual: &[u8]) -> Option<Difference> {
    let common = reference.len().min(actual.len());
    let offset = reference
        .iter()
        .zip(actual.iter())
        .position(|(left, right)| left != right)
        .unwrap_or(common);
    if offset == common && reference.len() == actual.len() {
        return None;
    }
    let line = reference
        .get(..offset)
        .unwrap_or_default()
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1;
    let expected = reference
        .get(offset)
        .map(|byte| format!("0x{byte:02x}"))
        .unwrap_or_else(|| "<end of file>".to_owned());
    let found = actual
        .get(offset)
        .map(|byte| format!("0x{byte:02x}"))
        .unwrap_or_else(|| "<end of file>".to_owned());
    Some(Difference::new(
        context,
        format!("byte {offset}, line {line}"),
        expected,
        found,
    ))
}

pub fn text_difference(context: &str, reference: &str, actual: &str) -> Option<Difference> {
    let mut expected = reference.lines();
    let mut found = actual.lines();
    let mut index = 0usize;
    loop {
        match (expected.next(), found.next()) {
            (Some(left), Some(right)) if left == right => index += 1,
            (Some(left), Some(right)) => {
                return Some(Difference::new(
                    context,
                    format!("line {}", index + 1),
                    left,
                    right,
                ));
            }
            (None, None) => break,
            (left, right) => {
                return Some(Difference::new(
                    context,
                    format!("line {}", index + 1),
                    left.unwrap_or("<missing line>"),
                    right.unwrap_or("<missing line>"),
                ));
            }
        }
    }
    bytes_difference(context, reference.as_bytes(), actual.as_bytes())
}

fn object_path(parent: &str, name: &str) -> String {
    if !name.is_empty()
        && name.bytes().enumerate().all(|(index, byte)| {
            byte == b'_' || byte.is_ascii_alphanumeric() && (index != 0 || !byte.is_ascii_digit())
        })
    {
        format!("{parent}.{name}")
    } else {
        format!(
            "{parent}[{}]",
            JsonValue::String(name.to_owned()).to_compact_string()
        )
    }
}

fn display_json(value: &JsonValue) -> String {
    const LIMIT: usize = 240;
    let rendered = value.to_compact_string();
    if rendered.chars().count() <= LIMIT {
        rendered
    } else {
        let prefix: String = rendered.chars().take(LIMIT).collect();
        format!("{prefix}…")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_digest_names_its_case_and_field() {
        let reference =
            JsonValue::parse(r#"{"cases":[{"name":"seed-0","digest":"0123456789abcdef"}]}"#)
                .unwrap();
        let actual =
            JsonValue::parse(r#"{"cases":[{"name":"seed-0","digest":"1123456789abcdef"}]}"#)
                .unwrap();
        let difference = json_difference(&reference, &actual).unwrap();
        assert_eq!(difference.field, "$.cases[0].digest");
        assert!(difference.to_string().contains("0123456789abcdef"));
        assert!(difference.to_string().contains("1123456789abcdef"));
    }

    #[test]
    fn reports_missing_and_extra_fields_and_array_lengths() {
        let object = JsonValue::parse(r#"{"a":1}"#).unwrap();
        let missing = JsonValue::parse(r#"{}"#).unwrap();
        assert_eq!(json_difference(&object, &missing).unwrap().field, "$.a");
        assert_eq!(json_difference(&missing, &object).unwrap().field, "$.a");
        let one = JsonValue::parse("[1]").unwrap();
        let two = JsonValue::parse("[1,2]").unwrap();
        assert!(json_difference(&one, &two)
            .unwrap()
            .field
            .contains("lengths 1 and 2"));
    }

    #[test]
    fn object_order_is_not_a_difference() {
        let left = JsonValue::parse(r#"{"a":1,"b":2}"#).unwrap();
        let right = JsonValue::parse(r#"{"b":2,"a":1}"#).unwrap();
        assert_eq!(json_difference(&left, &right), None);
    }

    #[test]
    fn ordered_documents_report_field_reordering() {
        let left = JsonValue::parse(r#"{"a":1,"b":2}"#).unwrap();
        let right = JsonValue::parse(r#"{"b":2,"a":1}"#).unwrap();
        let difference = json_difference_ordered_with(&left, &right, "$", &|_| false).unwrap();
        assert!(difference.field.contains("field 0 order"));
        assert_eq!(difference.reference, "a");
        assert_eq!(difference.actual, "b");
    }

    #[test]
    fn text_reports_the_first_line_and_then_newline_only_changes() {
        assert_eq!(text_difference("log", "a\n", "a\n"), None);
        assert_eq!(
            text_difference("log", "a\nb\n", "a\nc\n").unwrap().field,
            "line 2"
        );
        assert!(text_difference("log", "a", "a\n").is_some());
    }
}
