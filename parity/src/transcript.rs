//! Complete reference-case loading and transcript comparison.

use crate::diff::{
    bytes_difference, json_difference_ordered_with, json_difference_with, text_difference,
    Difference,
};
use crate::error::{ParityError, Result};
use crate::json::JsonValue;
use crate::reference::{read_bytes, relative_files, KeyValues, RunSummary, REFERENCE_CASE_FORMAT};
use crate::trace::{draw_difference, observation_difference, parse_draws, parse_observations};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const PRINCIPAL_LOGS: [&str; 6] = [
    "keys.log",
    "messages.log",
    "state.log",
    "commands.log",
    "trace.log",
    "rng.log",
];

#[derive(Clone, Debug)]
pub struct TranscriptCase {
    pub root: PathBuf,
    pub summary: RunSummary,
    /// Relative names have a `.xz` suffix removed. Values are decompressed.
    pub files: BTreeMap<String, Vec<u8>>,
    pub reference: Option<KeyValues>,
    pub build: KeyValues,
}

impl TranscriptCase {
    pub fn load(root: &Path) -> Result<Self> {
        let summary = RunSummary::load(&root.join("summary.json"))?;
        let build = KeyValues::load(&root.join("BUILD_ID"))?;
        let reference_path = root.join("REFERENCE");
        let reference = if reference_path.is_file() {
            let values = KeyValues::load(&reference_path)?;
            if values.require("format")? != REFERENCE_CASE_FORMAT {
                return Err(ParityError::at(
                    &reference_path,
                    "not an angband-rs/reference-case@1 manifest",
                ));
            }
            Some(values)
        } else {
            None
        };
        let mut files = BTreeMap::new();
        for relative in relative_files(root)? {
            let path = root.join(&relative);
            let mut normalized = relative.to_string_lossy().replace('\\', "/");
            if normalized.ends_with(".xz") {
                normalized.truncate(normalized.len() - 3);
            }
            if normalized == "REFERENCE" || normalized == "BUILD_ID" {
                continue;
            }
            let bytes = read_bytes(&path)?;
            if files.insert(normalized.clone(), bytes).is_some() {
                return Err(ParityError::at(
                    root,
                    format!("both plain and compressed forms of {normalized} exist"),
                ));
            }
        }
        for required in PRINCIPAL_LOGS[..4].iter().chain(["summary.json"].iter()) {
            if !files.contains_key(*required) {
                return Err(ParityError::at(root, format!("missing {required}")));
            }
        }
        validate_streams(root, &summary, &files)?;
        Ok(Self {
            root: root.to_path_buf(),
            summary,
            files,
            reference,
            build,
        })
    }

    /// Compare all gameplay outputs. Only caller-selected provenance is exempt:
    /// REFERENCE is reference-only, BUILD_ID is checked by engine pin rather than
    /// binary hash, and config's binary hash likewise identifies the producer.
    /// The summary's wall time and output directory are not game state.
    pub fn compare(&self, actual: &Self, context: &str) -> Result<Option<Difference>> {
        if self.build.require("engine_upstream")? != actual.build.require("engine_upstream")? {
            return Ok(Some(Difference::new(
                context,
                "BUILD_ID.engine_upstream",
                self.build.require("engine_upstream")?,
                actual.build.require("engine_upstream")?,
            )));
        }
        for log in PRINCIPAL_LOGS {
            match (self.files.get(log), actual.files.get(log)) {
                (Some(reference), Some(found)) if reference == found => {}
                (Some(reference), Some(found)) => {
                    if let Some(difference) = compare_log(context, log, reference, found)? {
                        return Ok(Some(difference));
                    }
                }
                (reference, found) => {
                    let required = PRINCIPAL_LOGS[..4].contains(&log);
                    if required || reference.is_some() || found.is_some() {
                        return Ok(Some(Difference::new(
                            context,
                            log,
                            presence(reference),
                            presence(found),
                        )));
                    }
                }
            }
        }
        if let Some(mut difference) =
            json_difference_with(&self.summary.value, &actual.summary.value, "$", &|path| {
                matches!(path, "$.wall_seconds" | "$.trace_dir")
            })
        {
            difference.context = format!("{context}: summary.json");
            return Ok(Some(difference));
        }

        let covered: BTreeSet<&str> = PRINCIPAL_LOGS
            .into_iter()
            .chain(["summary.json", "config.txt"])
            .collect();
        let names: BTreeSet<&String> = self.files.keys().chain(actual.files.keys()).collect();
        for name in names {
            if covered.contains(name.as_str()) {
                continue;
            }
            match (self.files.get(name), actual.files.get(name)) {
                (Some(reference), Some(found)) => {
                    if let Some(difference) = compare_artifact(context, name, reference, found)? {
                        return Ok(Some(difference));
                    }
                }
                (reference, found) => {
                    return Ok(Some(Difference::new(
                        context,
                        format!("auxiliary output {name}"),
                        presence(reference),
                        presence(found),
                    )));
                }
            }
        }
        if let Some(difference) = self.compare_config(actual, context)? {
            return Ok(Some(difference));
        }
        Ok(None)
    }

    fn compare_config(&self, actual: &Self, context: &str) -> Result<Option<Difference>> {
        match (self.files.get("config.txt"), actual.files.get("config.txt")) {
            (Some(reference), Some(found)) => {
                let reference = parse_config(reference)?;
                let found = parse_config(found)?;
                let names: BTreeSet<&String> = reference
                    .fields
                    .iter()
                    .map(|(name, _)| name)
                    .chain(found.fields.iter().map(|(name, _)| name))
                    .collect();
                for name in names {
                    if name == "binary_sha256" {
                        continue;
                    }
                    let expected = reference.get(name);
                    let observed = found.get(name);
                    if expected != observed {
                        return Ok(Some(Difference::new(
                            format!("{context}: config.txt"),
                            name,
                            expected.unwrap_or("<missing field>"),
                            observed.unwrap_or("<missing field>"),
                        )));
                    }
                }
                Ok(None)
            }
            (reference, found) => Ok(Some(Difference::new(
                format!("{context}: config.txt"),
                "presence",
                presence(reference),
                presence(found),
            ))),
        }
    }
}

fn validate_streams(
    root: &Path,
    summary: &RunSummary,
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    let expected_keys = summary
        .value
        .get("keys")
        .and_then(|value| match value {
            JsonValue::Number(number) => number.parse::<usize>().ok(),
            _ => None,
        })
        .ok_or_else(|| ParityError::at(root, "summary keys is not a nonnegative integer"))?;
    let key_text = std::str::from_utf8(&files["keys.log"])
        .map_err(|error| ParityError::at(root, format!("keys.log is not UTF-8: {error}")))?;
    let state_text = std::str::from_utf8(&files["state.log"])
        .map_err(|error| ParityError::at(root, format!("state.log is not UTF-8: {error}")))?;
    let keys: Vec<&str> = key_text.lines().collect();
    let states: Vec<&str> = state_text.lines().collect();
    if keys.len() != expected_keys || states.len() != expected_keys {
        return Err(ParityError::at(
            root,
            format!(
                "summary keys={expected_keys}, but keys.log has {} and state.log has {} lines",
                keys.len(),
                states.len()
            ),
        ));
    }
    for (index, (key, state)) in keys.iter().zip(states.iter()).enumerate() {
        let key_turn = key.split_ascii_whitespace().next().unwrap_or_default();
        let state_turn = state.split_ascii_whitespace().next().unwrap_or_default();
        if key_turn != state_turn {
            return Err(ParityError::at(
                root,
                format!(
                    "observation {} has key turn {key_turn:?} but state turn {state_turn:?}",
                    index + 1
                ),
            ));
        }
    }
    for (name, parse) in [("trace.log", true), ("rng.log", false)] {
        if let Some(bytes) = files.get(name) {
            let text = std::str::from_utf8(bytes)
                .map_err(|error| ParityError::at(root, format!("{name} is not UTF-8: {error}")))?;
            if parse {
                parse_observations(text).map_err(|error| ParityError::at(root, error))?;
            } else {
                parse_draws(text).map_err(|error| ParityError::at(root, error))?;
            }
        }
    }
    Ok(())
}

fn compare_log(
    context: &str,
    name: &str,
    reference: &[u8],
    actual: &[u8],
) -> Result<Option<Difference>> {
    let expected = std::str::from_utf8(reference).map_err(|error| {
        ParityError::new(format!("{context}: reference {name} is not UTF-8: {error}"))
    })?;
    let found = std::str::from_utf8(actual).map_err(|error| {
        ParityError::new(format!("{context}: actual {name} is not UTF-8: {error}"))
    })?;
    match name {
        "trace.log" => {
            let expected = parse_observations(expected)
                .map_err(|error| ParityError::new(format!("{context}: reference {error}")))?;
            let found = parse_observations(found)
                .map_err(|error| ParityError::new(format!("{context}: actual {error}")))?;
            if let Some(difference) = observation_difference(context, &expected, &found) {
                return Ok(Some(difference));
            }
        }
        "rng.log" => {
            let expected = parse_draws(expected)
                .map_err(|error| ParityError::new(format!("{context}: reference {error}")))?;
            let found = parse_draws(found)
                .map_err(|error| ParityError::new(format!("{context}: actual {error}")))?;
            if let Some(difference) = draw_difference(context, &expected, &found) {
                return Ok(Some(difference));
            }
        }
        _ => {}
    }
    Ok(text_difference(
        &format!("{context}: {name}"),
        expected,
        found,
    ))
}

fn compare_artifact(
    context: &str,
    name: &str,
    reference: &[u8],
    actual: &[u8],
) -> Result<Option<Difference>> {
    let artifact_context = format!("{context}: {name}");
    if name.ends_with(".json") {
        let expected = parse_bytes_json(reference, &artifact_context)?;
        let found = parse_bytes_json(actual, &artifact_context)?;
        return Ok(
            json_difference_ordered_with(&expected, &found, "$", &|_| false).map(
                |mut difference| {
                    difference.context = artifact_context;
                    difference
                },
            ),
        );
    }
    if name.ends_with(".jsonl") {
        let expected = parse_bytes_json_lines(reference, &artifact_context)?;
        let found = parse_bytes_json_lines(actual, &artifact_context)?;
        let expected = JsonValue::Array(expected);
        let found = JsonValue::Array(found);
        return Ok(
            json_difference_ordered_with(&expected, &found, "$", &|_| false).map(
                |mut difference| {
                    difference.context = artifact_context;
                    difference
                },
            ),
        );
    }
    let is_text = Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| matches!(extension, "log" | "txt" | "prf" | "case" | "keys"));
    if is_text {
        if let (Ok(expected), Ok(found)) =
            (std::str::from_utf8(reference), std::str::from_utf8(actual))
        {
            return Ok(text_difference(&artifact_context, expected, found));
        }
    }
    Ok(bytes_difference(&artifact_context, reference, actual))
}

fn parse_config(bytes: &[u8]) -> Result<KeyValues> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| ParityError::new(format!("config.txt is not UTF-8: {error}")))?;
    KeyValues::parse(text)
}

fn parse_bytes_json(bytes: &[u8], context: &str) -> Result<JsonValue> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| ParityError::new(format!("{context}: not UTF-8: {error}")))?;
    JsonValue::parse(text).map_err(|error| ParityError::new(format!("{context}: {error}")))
}

fn parse_bytes_json_lines(bytes: &[u8], context: &str) -> Result<Vec<JsonValue>> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| ParityError::new(format!("{context}: not UTF-8: {error}")))?;
    crate::reference::parse_json_lines(text)
        .map_err(|error| ParityError::new(format!("{context}: {error}")))
}

fn presence<T>(value: Option<&T>) -> &'static str {
    if value.is_some() {
        "present"
    } else {
        "missing"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_auxiliary_json_field_is_reported() {
        let reference = b"{\"record\":\"entry\",\"fields\":{\"hp\":20}}\n";
        let actual = b"{\"record\":\"entry\",\"fields\":{\"hp\":19}}\n";
        let difference = compare_artifact("walk", "player-001.jsonl", reference, actual)
            .unwrap()
            .unwrap();
        assert_eq!(difference.field, "$[0].fields.hp");
        assert!(difference.to_string().contains("player-001.jsonl"));
    }

    #[test]
    fn a_binary_save_difference_names_the_file_and_offset() {
        let difference = compare_artifact("save-quit", "save/T1_8", b"abc", b"abd")
            .unwrap()
            .unwrap();
        assert_eq!(difference.field, "byte 2, line 1");
        assert!(difference.context.contains("save/T1_8"));
    }
}
