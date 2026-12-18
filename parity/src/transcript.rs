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
    /// Set when the reference keeps only the first draws of `rng.log` (T2.16).
    pub rng_prefix: Option<RngPrefix>,
}

/// A reference whose `rng.log` is a prefix of the oracle's draw log, which for a
/// 20,000-turn game is 2.5 million draws and 138 MB. The manifest says how many
/// draws the prefix holds (`rng_prefix_draws`), how many the whole log has
/// (`rng_draws`) and the SHA-256 of its complete text (`rng_sha256`). A candidate
/// supplies the whole log and must equal the prefix draw for draw, then equal the
/// count and the hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RngPrefix {
    pub prefix_draws: usize,
    pub total_draws: usize,
    pub sha256: String,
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
        let rng_prefix = match &reference {
            Some(manifest) if manifest.get("rng_prefix_draws").is_some() => {
                Some(load_rng_prefix(root, manifest, &files)?)
            }
            _ => None,
        };
        Ok(Self {
            root: root.to_path_buf(),
            summary,
            files,
            reference,
            build,
            rng_prefix,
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
            if log == "rng.log" && self.rng_prefix.is_some() {
                if let Some(difference) = self.compare_rng_prefix(actual, context)? {
                    return Ok(Some(difference));
                }
                continue;
            }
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

    fn compare_rng_prefix(&self, actual: &Self, context: &str) -> Result<Option<Difference>> {
        let prefix = self.rng_prefix.as_ref().expect("a prefix reference");
        let Some(found_bytes) = actual.files.get("rng.log") else {
            return Ok(Some(Difference::new(
                context, "rng.log", "present", "missing",
            )));
        };
        let expected = parse_draws(&utf8(&self.files["rng.log"], "reference rng.log", context)?)
            .map_err(|error| ParityError::new(format!("{context}: reference {error}")))?;
        let text = utf8(found_bytes, "actual rng.log", context)?;
        let found = parse_draws(&text)
            .map_err(|error| ParityError::new(format!("{context}: actual {error}")))?;
        let head = &found[..found.len().min(prefix.prefix_draws)];
        if let Some(difference) = draw_difference(context, &expected, head) {
            return Ok(Some(difference));
        }
        if found.len() != prefix.total_draws {
            return Ok(Some(Difference::new(
                format!("{context}: rng.log"),
                "draw count",
                prefix.total_draws.to_string(),
                found.len().to_string(),
            )));
        }
        let digest = sha256_hex(found_bytes);
        if digest != prefix.sha256 {
            return Ok(Some(Difference::new(
                format!("{context}: rng.log"),
                "sha256 of the whole log",
                prefix.sha256.clone(),
                digest,
            )));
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
            // Two cases that both lack config.txt have nothing to differ in.
            (None, None) => Ok(None),
            (reference, found) => Ok(Some(Difference::new(
                format!("{context}: config.txt"),
                "presence",
                presence(reference),
                presence(found),
            ))),
        }
    }
}

fn utf8(bytes: &[u8], name: &str, context: &str) -> Result<String> {
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|error| ParityError::new(format!("{context}: {name} is not UTF-8: {error}")))
}

fn load_rng_prefix(
    root: &Path,
    manifest: &KeyValues,
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<RngPrefix> {
    let number = |key: &str| -> Result<usize> {
        manifest
            .require(key)?
            .parse::<usize>()
            .map_err(|error| ParityError::at(root, format!("REFERENCE {key}: {error}")))
    };
    let prefix_draws = number("rng_prefix_draws")?;
    let total_draws = number("rng_draws")?;
    let sha256 = manifest.require("rng_sha256")?.to_owned();
    let bytes = files.get("rng.log").ok_or_else(|| {
        ParityError::at(root, "REFERENCE names an rng.log prefix, but there is none")
    })?;
    let draws = parse_draws(&utf8(bytes, "rng.log", &root.display().to_string())?)
        .map_err(|error| ParityError::at(root, error))?;
    if draws.len() != prefix_draws || prefix_draws == 0 || prefix_draws > total_draws {
        return Err(ParityError::at(
            root,
            format!(
                "rng.log holds {} draws, REFERENCE says a prefix of {prefix_draws} of {total_draws}",
                draws.len()
            ),
        ));
    }
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ParityError::at(
            root,
            "REFERENCE rng_sha256 is not a SHA-256",
        ));
    }
    Ok(RngPrefix {
        prefix_draws,
        total_draws,
        sha256,
    })
}

/// SHA-256 of `bytes` as lowercase hex (FIPS 180-4). The crate has no
/// dependencies, and the references' hashes are SHA-256.
pub fn sha256_hex(bytes: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((bytes.len() as u64) * 8).to_be_bytes());
    for block in message.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (index, word) in block.as_chunks::<4>().0.iter().enumerate() {
            w[index] = u32::from_be_bytes(*word);
        }
        for index in 16..64 {
            let s0 = w[index - 15].rotate_right(7)
                ^ w[index - 15].rotate_right(18)
                ^ (w[index - 15] >> 3);
            let s1 = w[index - 2].rotate_right(17)
                ^ w[index - 2].rotate_right(19)
                ^ (w[index - 2] >> 10);
            w[index] = w[index - 16]
                .wrapping_add(s0)
                .wrapping_add(w[index - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choice = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(choice)
                .wrapping_add(K[index])
                .wrapping_add(w[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(majority);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(value);
        }
    }
    state.iter().map(|word| format!("{word:08x}")).collect()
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

    #[test]
    fn sha256_matches_the_fips_vectors_across_block_boundaries() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(
            sha256_hex(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    const DRAWS: usize = 6;

    fn draw_log(results: &[u32]) -> String {
        results
            .iter()
            .enumerate()
            .map(|(index, result)| {
                format!("ANGBAND_RNG 1 {index} 10 {result} src/z-rand.c:Rand_div:259\n")
            })
            .collect()
    }

    fn synthetic(rng: &str, prefix: Option<(usize, usize, String)>) -> TranscriptCase {
        let summary = JsonValue::parse(r#"{"format":"angband-oracle-run@1","keys":0}"#).unwrap();
        let mut files = BTreeMap::new();
        for name in ["keys.log", "messages.log", "state.log", "commands.log"] {
            files.insert(name.to_owned(), Vec::new());
        }
        files.insert("config.txt".to_owned(), b"case_file=x.case\n".to_vec());
        files.insert("rng.log".to_owned(), rng.as_bytes().to_vec());
        TranscriptCase {
            root: PathBuf::from("synthetic"),
            summary: RunSummary { value: summary },
            files,
            reference: None,
            build: KeyValues::parse("engine_upstream=pin\n").unwrap(),
            rng_prefix: prefix.map(|(prefix_draws, total_draws, sha256)| RngPrefix {
                prefix_draws,
                total_draws,
                sha256,
            }),
        }
    }

    #[test]
    fn two_cases_without_config_txt_compare_equal_and_one_without_differs() {
        let mut reference = synthetic("", None);
        let mut actual = synthetic("", None);
        reference.files.remove("config.txt");
        actual.files.remove("config.txt");
        assert_eq!(reference.compare_config(&actual, "x").unwrap(), None);
        assert_eq!(reference.compare(&actual, "x").unwrap(), None);
        let difference = reference
            .compare_config(&synthetic("", None), "x")
            .unwrap()
            .unwrap();
        assert_eq!(
            (difference.field.as_str(), difference.reference.as_str()),
            ("presence", "missing")
        );
        let difference = synthetic("", None)
            .compare_config(&actual, "x")
            .unwrap()
            .unwrap();
        assert_eq!(difference.actual, "missing");
    }

    #[test]
    fn a_prefix_reference_checks_the_prefix_the_count_and_the_whole_log() {
        let whole = draw_log(&[1, 2, 3, 4, 5, 6]);
        let prefix = draw_log(&[1, 2, 3]);
        let reference = synthetic(&prefix, Some((3, DRAWS, sha256_hex(whole.as_bytes()))));
        assert_eq!(
            reference.compare(&synthetic(&whole, None), "x").unwrap(),
            None
        );

        // a draw inside the prefix differs: named by its sequence
        let early = draw_log(&[1, 9, 3, 4, 5, 6]);
        let difference = reference
            .compare(&synthetic(&early, None), "x")
            .unwrap()
            .unwrap();
        assert!(
            difference.context.contains("draw 2 (sequence 1)"),
            "{difference}"
        );
        assert_eq!(difference.field, "result");

        // the prefix is fine, the count is not
        let short = draw_log(&[1, 2, 3, 4]);
        let difference = reference
            .compare(&synthetic(&short, None), "x")
            .unwrap()
            .unwrap();
        assert_eq!(difference.field, "draw count");

        // prefix and count are fine, a later draw is not: only the hash sees it
        let late = draw_log(&[1, 2, 3, 4, 5, 7]);
        let difference = reference
            .compare(&synthetic(&late, None), "x")
            .unwrap()
            .unwrap();
        assert_eq!(difference.field, "sha256 of the whole log");

        // a candidate shorter than the prefix is a draw difference, not a panic
        let tiny = draw_log(&[1, 2]);
        let difference = reference
            .compare(&synthetic(&tiny, None), "x")
            .unwrap()
            .unwrap();
        assert!(difference.field.contains("lengths 3 and 2"), "{difference}");

        // no rng.log at all
        let mut missing = synthetic(&whole, None);
        missing.files.remove("rng.log");
        let difference = reference.compare(&missing, "x").unwrap().unwrap();
        assert_eq!(
            (difference.field.as_str(), difference.actual.as_str()),
            ("rng.log", "missing")
        );
    }
}
