//! Loaders for the committed oracle vectors, initialized data and manifests.

use crate::error::{ParityError, Result};
use crate::json::JsonValue;
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

pub const VECTOR_FORMAT: &str = "angband-rs/vector@1";
pub const DATA_FORMAT: &str = "angband-rs/data-dump@1";
pub const RUN_FORMAT: &str = "angband-oracle-run@1";
pub const REFERENCE_CASE_FORMAT: &str = "angband-rs/reference-case@1";
pub const BUILD_KEYS: [&str; 16] = [
    "impl",
    "build_name",
    "git_rev",
    "inputs_dirty",
    "source_sha256",
    "engine_upstream",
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

/// Read a plain file, or transparently decompress a `.xz` reference. XZ is an
/// explicit harness dependency in the pinned CI image; a failed spawn, decode
/// or non-zero exit is never treated as an empty log.
pub fn read_bytes(path: &Path) -> Result<Vec<u8>> {
    if path.extension().is_some_and(|extension| extension == "xz") {
        let output = Command::new("xz")
            .arg("-dc")
            .arg("--")
            .arg(path)
            .output()
            .map_err(|error| ParityError::at(path, format!("cannot run xz: {error}")))?;
        if !output.status.success() {
            return Err(ParityError::at(
                path,
                format!(
                    "xz exited with {}: {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            ));
        }
        return Ok(output.stdout);
    }
    fs::read(path).map_err(|error| ParityError::at(path, error))
}

pub fn read_text(path: &Path) -> Result<String> {
    let bytes = read_bytes(path)?;
    String::from_utf8(bytes).map_err(|error| ParityError::at(path, format!("not UTF-8: {error}")))
}

pub fn load_json(path: &Path) -> Result<JsonValue> {
    let text = read_text(path)?;
    JsonValue::parse(&text).map_err(|error| ParityError::at(path, error))
}

pub fn parse_json_lines(input: &str) -> Result<Vec<JsonValue>> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    input
        .lines()
        .enumerate()
        .map(|(index, line)| {
            if line.trim().is_empty() {
                return Err(ParityError::new(format!(
                    "JSONL line {} is blank",
                    index + 1
                )));
            }
            JsonValue::parse(line)
                .map_err(|error| ParityError::new(format!("JSONL line {}: {error}", index + 1)))
        })
        .collect()
}

/// Streaming JSONL reader. Large initialized-data comparisons use this rather
/// than retaining both 100,000-record documents in memory.
pub struct JsonLinesReader {
    path: PathBuf,
    reader: Box<dyn BufRead>,
    child: Option<Child>,
    line: usize,
}

impl JsonLinesReader {
    pub fn open(path: &Path) -> Result<Self> {
        if path.extension().is_some_and(|extension| extension == "xz") {
            let mut child = Command::new("xz")
                .arg("-dc")
                .arg("--")
                .arg(path)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|error| ParityError::at(path, format!("cannot run xz: {error}")))?;
            let stdout = child.stdout.take().expect("piped xz stdout");
            Ok(Self {
                path: path.to_path_buf(),
                reader: Box::new(BufReader::new(stdout)),
                child: Some(child),
                line: 0,
            })
        } else {
            let file = File::open(path).map_err(|error| ParityError::at(path, error))?;
            Ok(Self {
                path: path.to_path_buf(),
                reader: Box::new(BufReader::new(file)),
                child: None,
                line: 0,
            })
        }
    }

    pub fn next_value(&mut self) -> Result<Option<JsonValue>> {
        let mut input = String::new();
        let bytes = self
            .reader
            .read_line(&mut input)
            .map_err(|error| ParityError::at(&self.path, error))?;
        if bytes == 0 {
            self.finish_decoder()?;
            return Ok(None);
        }
        self.line += 1;
        while input.ends_with(['\n', '\r']) {
            input.pop();
        }
        if input.trim().is_empty() {
            return Err(ParityError::at(
                &self.path,
                format!("JSONL line {} is blank", self.line),
            ));
        }
        JsonValue::parse(&input)
            .map(Some)
            .map_err(|error| ParityError::at(&self.path, format!("line {}: {error}", self.line)))
    }

    fn finish_decoder(&mut self) -> Result<()> {
        let Some(child) = self.child.take() else {
            return Ok(());
        };
        let output = child
            .wait_with_output()
            .map_err(|error| ParityError::at(&self.path, format!("cannot wait for xz: {error}")))?;
        if output.status.success() {
            Ok(())
        } else {
            Err(ParityError::at(
                &self.path,
                format!(
                    "xz exited with {}: {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            ))
        }
    }
}

impl Drop for JsonLinesReader {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub fn load_json_lines(path: &Path) -> Result<Vec<JsonValue>> {
    let mut reader = JsonLinesReader::open(path)?;
    let mut records = Vec::new();
    while let Some(record) = reader.next_value()? {
        records.push(record);
    }
    Ok(records)
}

pub fn json_lines_bytes(records: &[JsonValue]) -> Vec<u8> {
    let mut output = String::new();
    for record in records {
        output.push_str(&record.to_compact_string());
        output.push('\n');
    }
    output.into_bytes()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyValues {
    pub fields: Vec<(String, String)>,
}

impl KeyValues {
    pub fn parse(input: &str) -> Result<Self> {
        let mut fields: Vec<(String, String)> = Vec::new();
        for (index, line) in input.lines().enumerate() {
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(ParityError::new(format!(
                    "key/value line {} has no `=`",
                    index + 1
                )));
            };
            if key.is_empty() {
                return Err(ParityError::new(format!(
                    "key/value line {} has an empty key",
                    index + 1
                )));
            }
            if fields.iter().any(|(existing, _)| existing == key) {
                return Err(ParityError::new(format!("duplicate key {key:?}")));
            }
            fields.push((key.to_owned(), value.to_owned()));
        }
        Ok(Self { fields })
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text = read_text(path)?;
        Self::parse(&text).map_err(|error| ParityError::at(path, error))
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    pub fn require(&self, key: &str) -> Result<&str> {
        self.get(key)
            .ok_or_else(|| ParityError::new(format!("missing key {key:?}")))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut output = String::new();
        for (key, value) in &self.fields {
            output.push_str(key);
            output.push('=');
            output.push_str(value);
            output.push('\n');
        }
        output.into_bytes()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorFile {
    pub name: String,
    pub value: JsonValue,
    pub case_count: usize,
}

impl VectorFile {
    pub fn from_value(value: JsonValue) -> Result<Self> {
        require_string_field(&value, "format", VECTOR_FORMAT)?;
        let name = required_string(&value, "name")?.to_owned();
        validate_build(&value)?;
        let cases = value
            .get("cases")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| ParityError::new("vector cases is not an array"))?;
        if cases.is_empty() {
            return Err(ParityError::new("vector has no cases"));
        }
        for (index, case) in cases.iter().enumerate() {
            required_string(case, "name")
                .map_err(|error| ParityError::new(format!("vector case {index}: {error}")))?;
        }
        let case_count = cases.len();
        Ok(Self {
            name,
            value,
            case_count,
        })
    }

    pub fn load(path: &Path) -> Result<Self> {
        let value = load_json(path)?;
        Self::from_value(value).map_err(|error| ParityError::at(path, error))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = self.value.to_compact_string().into_bytes();
        bytes.push(b'\n');
        bytes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataKind {
    /// Right after `store_init`, the last reader of a data file, inside `init_angband`.
    AfterStoreInit,
    /// The end of `init_angband`: what `main.c` has when it calls `textui_init`.
    AfterInit,
    /// A script position after `textui_init`: the pref files, the knowledge menus and
    /// the keymap are loaded, and nothing has been played unless the script plays it
    /// (T2.35). Loadable and typed, but not in `ALL` and not selectable by `parity
    /// check --data` until a producer that can emit it exists.
    AfterTextuiInit,
    Options,
    Graphics,
}

impl DataKind {
    /// The dumps `parity check --data` compares.
    pub const ALL: [Self; 4] = [
        Self::AfterStoreInit,
        Self::AfterInit,
        Self::Options,
        Self::Graphics,
    ];

    pub fn selector(input: &str) -> Option<Self> {
        match input {
            "after-store-init" | "data-after-store-init" => Some(Self::AfterStoreInit),
            "after-init" | "data-after-init" => Some(Self::AfterInit),
            "options" => Some(Self::Options),
            "graphics" => Some(Self::Graphics),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::AfterStoreInit => "data-after-store-init",
            Self::AfterInit => "data-after-init",
            Self::AfterTextuiInit => "data-after-textui-init",
            Self::Options => "options",
            Self::Graphics => "graphics",
        }
    }

    pub fn boundary(self) -> Option<&'static str> {
        match self {
            Self::AfterStoreInit => Some("after-store-init"),
            Self::AfterInit => Some("after-init"),
            Self::AfterTextuiInit => Some("after-textui-init"),
            Self::Options | Self::Graphics => None,
        }
    }

    pub fn filename(self) -> &'static str {
        match self {
            Self::AfterStoreInit => "data-after-store-init.jsonl",
            Self::AfterInit => "data-after-init.jsonl",
            Self::AfterTextuiInit => "data-after-textui-init.jsonl",
            Self::Options => "options.jsonl",
            Self::Graphics => "graphics.jsonl",
        }
    }
}

#[derive(Clone, Debug)]
struct TableProgress {
    name: String,
    count: usize,
    next_index: usize,
}

/// Stateful schema validation shared by whole-file and streaming loaders.
pub(crate) struct DataValidator {
    kind: DataKind,
    current: Option<TableProgress>,
    identities: BTreeSet<String>,
    records: usize,
}

impl DataValidator {
    pub(crate) fn new(kind: DataKind) -> Self {
        Self {
            kind,
            current: None,
            identities: BTreeSet::new(),
            records: 0,
        }
    }

    pub(crate) fn push(&mut self, record: &JsonValue) -> Result<()> {
        match self.kind {
            DataKind::AfterStoreInit | DataKind::AfterInit | DataKind::AfterTextuiInit => {
                self.push_data(record)?
            }
            DataKind::Options => self.push_option(record)?,
            DataKind::Graphics => self.push_graphics(record)?,
        }
        self.records += 1;
        Ok(())
    }

    pub(crate) fn finish(self) -> Result<usize> {
        self.finish_table()?;
        if self.records == 0 || self.identities.is_empty() {
            return Err(ParityError::new(format!(
                "{} dump is empty",
                self.kind.name()
            )));
        }
        Ok(self.records)
    }

    fn push_data(&mut self, record: &JsonValue) -> Result<()> {
        if self.records == 0 {
            require_string_field(record, "record", "header")?;
            require_string_field(record, "format", DATA_FORMAT)?;
            require_string_field(
                record,
                "boundary",
                self.kind.boundary().expect("data boundary"),
            )?;
            validate_build(record)?;
            return Ok(());
        }
        match required_string(record, "record")? {
            "table" => {
                self.finish_table()?;
                let name = required_string(record, "table")?.to_owned();
                let count = required_usize(record, "count")?;
                if count == 0 {
                    return Err(ParityError::new(format!("table {name:?} is empty")));
                }
                if !self.identities.insert(name.clone()) {
                    return Err(ParityError::new(format!("duplicate table {name:?}")));
                }
                self.current = Some(TableProgress {
                    name,
                    count,
                    next_index: 0,
                });
            }
            "entry" => {
                let current = self.current.as_mut().ok_or_else(|| {
                    ParityError::new("data entry appears before its table summary")
                })?;
                let table = required_string(record, "table")?;
                if table != current.name {
                    return Err(ParityError::new(format!(
                        "entry table {table:?} does not follow summary {:?}",
                        current.name
                    )));
                }
                let index = required_usize(record, "index")?;
                if index != current.next_index || index >= current.count {
                    return Err(ParityError::new(format!(
                        "table {:?} entry index {index}, expected {} within {}",
                        current.name, current.next_index, current.count
                    )));
                }
                record
                    .get("fields")
                    .and_then(JsonValue::as_object)
                    .ok_or_else(|| {
                        ParityError::new(format!(
                            "table {:?} entry {index} fields is not an object",
                            current.name
                        ))
                    })?;
                current.next_index += 1;
            }
            other => {
                return Err(ParityError::new(format!(
                    "unknown data record kind {other:?}"
                )));
            }
        }
        Ok(())
    }

    fn push_option(&mut self, record: &JsonValue) -> Result<()> {
        require_string_field(record, "record", "option")?;
        let index = required_usize(record, "index")?;
        if index != self.records {
            return Err(ParityError::new(format!(
                "option index {index}, expected {}",
                self.records
            )));
        }
        let name = required_string(record, "name")?;
        if !self.identities.insert(name.to_owned()) {
            return Err(ParityError::new(format!("duplicate option name {name:?}")));
        }
        required_string(record, "description")?;
        required_string(record, "kind")?;
        required_bool(record, "default")?;
        required_usize(record, "page")?;
        Ok(())
    }

    fn push_graphics(&mut self, record: &JsonValue) -> Result<()> {
        require_string_field(record, "record", "graphics")?;
        let id = required_usize(record, "id")?.to_string();
        if !self.identities.insert(id.clone()) {
            return Err(ParityError::new(format!("duplicate graphics id {id}")));
        }
        for field in [
            "alphablend",
            "overdrawRow",
            "overdrawMax",
            "cell_width",
            "cell_height",
        ] {
            required_usize(record, field)?;
        }
        for field in ["path", "pref", "file", "menuname"] {
            required_string(record, field)?;
        }
        Ok(())
    }

    fn finish_table(&self) -> Result<()> {
        if let Some(current) = &self.current {
            if current.next_index != current.count {
                return Err(ParityError::new(format!(
                    "table {:?} has {} entries, summary declares {}",
                    current.name, current.next_index, current.count
                )));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataFile {
    pub kind: DataKind,
    pub records: Vec<JsonValue>,
}

impl DataFile {
    pub fn from_records(kind: DataKind, records: Vec<JsonValue>) -> Result<Self> {
        let mut validator = DataValidator::new(kind);
        for (index, record) in records.iter().enumerate() {
            validator
                .push(record)
                .map_err(|error| ParityError::new(format!("record {index}: {error}")))?;
        }
        validator.finish()?;
        Ok(Self { kind, records })
    }

    pub fn load(kind: DataKind, path: &Path) -> Result<Self> {
        let records = load_json_lines(path)?;
        Self::from_records(kind, records).map_err(|error| ParityError::at(path, error))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        json_lines_bytes(&self.records)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSummary {
    pub value: JsonValue,
}

impl RunSummary {
    pub fn from_value(value: JsonValue) -> Result<Self> {
        require_string_field(&value, "format", RUN_FORMAT)?;
        value
            .as_object()
            .ok_or_else(|| ParityError::new("run summary is not an object"))?;
        for key in ["status", "seed", "game_turns", "keys", "game_options"] {
            if value.get(key).is_none() {
                return Err(ParityError::new(format!("run summary lacks {key:?}")));
            }
        }
        Ok(Self { value })
    }

    pub fn load(path: &Path) -> Result<Self> {
        let value = load_json(path)?;
        Self::from_value(value).map_err(|error| ParityError::at(path, error))
    }
}

/// Classify and parse any reference artifact. Binary save payloads are retained
/// byte-for-byte; structured and textual formats are validated, not merely read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferenceArtifact {
    Json(JsonValue),
    JsonLines(Vec<JsonValue>),
    KeyValues(KeyValues),
    Text(String),
    Binary(Vec<u8>),
}

pub fn load_artifact(path: &Path) -> Result<ReferenceArtifact> {
    let bytes = read_bytes(path)?;
    let effective = effective_name(path);
    let extension = Path::new(&effective)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    let filename = Path::new(&effective)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    match extension {
        "json" => JsonValue::parse(decode_utf8(path, &bytes)?)
            .map(ReferenceArtifact::Json)
            .map_err(|error| ParityError::at(path, error)),
        "jsonl" => parse_json_lines(decode_utf8(path, &bytes)?)
            .map(ReferenceArtifact::JsonLines)
            .map_err(|error| ParityError::at(path, error)),
        _ if filename == "BUILD_ID" || filename == "REFERENCE" => {
            KeyValues::parse(decode_utf8(path, &bytes)?)
                .map(ReferenceArtifact::KeyValues)
                .map_err(|error| ParityError::at(path, error))
        }
        "log" | "txt" | "case" | "keys" | "prf" | "manifest" => Ok(ReferenceArtifact::Text(
            decode_utf8(path, &bytes)?.to_owned(),
        )),
        _ if filename == "run_exit" || filename == "DONE" || filename == "FAILED" => Ok(
            ReferenceArtifact::Text(decode_utf8(path, &bytes)?.to_owned()),
        ),
        _ => Ok(ReferenceArtifact::Binary(bytes)),
    }
}

fn decode_utf8<'a>(path: &Path, bytes: &'a [u8]) -> Result<&'a str> {
    std::str::from_utf8(bytes).map_err(|error| ParityError::at(path, format!("not UTF-8: {error}")))
}

fn effective_name(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    name.strip_suffix(".xz").unwrap_or(name).to_owned()
}

fn validate_build(value: &JsonValue) -> Result<()> {
    let build = value
        .get("build")
        .and_then(JsonValue::as_object)
        .ok_or_else(|| ParityError::new("build is not an object"))?;
    if !build
        .iter()
        .all(|(key, value)| !key.is_empty() && value.as_str().is_some())
    {
        return Err(ParityError::new(
            "BUILD_ID fields must have nonempty keys and string values",
        ));
    }
    for key in BUILD_KEYS {
        required_string(value.get("build").expect("build checked"), key)?;
    }
    Ok(())
}

pub fn build_engine_pin(value: &JsonValue) -> Result<&str> {
    let pin = required_string(
        value
            .get("build")
            .ok_or_else(|| ParityError::new("missing build object"))?,
        "engine_upstream",
    )?;
    if pin.len() != 40
        || !pin
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        return Err(ParityError::new(format!(
            "build engine_upstream {pin:?} is not a lowercase commit hash"
        )));
    }
    Ok(pin)
}

fn required_string<'a>(value: &'a JsonValue, key: &str) -> Result<&'a str> {
    value
        .get(key)
        .and_then(JsonValue::as_str)
        .ok_or_else(|| ParityError::new(format!("field {key:?} is not a string")))
}

fn required_usize(value: &JsonValue, key: &str) -> Result<usize> {
    match value.get(key) {
        Some(JsonValue::Number(number)) => number.parse::<usize>().map_err(|error| {
            ParityError::new(format!(
                "field {key:?} is not a nonnegative integer: {error}"
            ))
        }),
        _ => Err(ParityError::new(format!(
            "field {key:?} is not a nonnegative integer"
        ))),
    }
}

fn required_bool(value: &JsonValue, key: &str) -> Result<bool> {
    match value.get(key) {
        Some(JsonValue::Bool(value)) => Ok(*value),
        _ => Err(ParityError::new(format!("field {key:?} is not a boolean"))),
    }
}

fn require_string_field(value: &JsonValue, key: &str, expected: &str) -> Result<()> {
    let found = required_string(value, key)?;
    if found == expected {
        Ok(())
    } else {
        Err(ParityError::new(format!(
            "field {key:?} is {found:?}, expected {expected:?}"
        )))
    }
}

/// Recursively list files with stable relative slash-separated names. Used by
/// save, frame and suite comparisons so an extra output cannot pass silently.
pub fn relative_files(root: &Path) -> Result<Vec<PathBuf>> {
    if !root.is_dir() {
        return Err(ParityError::at(root, "not a directory"));
    }
    let mut pending = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(directory) = pending.pop() {
        let mut entries = fs::read_dir(&directory)
            .map_err(|error| ParityError::at(&directory, error))?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|error| ParityError::at(&directory, error))?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let file_type = entry
                .file_type()
                .map_err(|error| ParityError::at(&path, error))?;
            if file_type.is_dir() {
                pending.push(path);
            } else if file_type.is_file() {
                files.push(
                    path.strip_prefix(root)
                        .expect("recursive entry is beneath its root")
                        .to_path_buf(),
                );
            } else {
                return Err(ParityError::at(&path, "not a regular file or directory"));
            }
        }
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn complete_build(value: &mut JsonValue) {
        let build = JsonValue::Object(
            BUILD_KEYS
                .iter()
                .map(|&key| {
                    let value = if key == "engine_upstream" {
                        "c14fa18b0c94c29904ce834f243a5d2af1152935"
                    } else {
                        "test"
                    };
                    (key.to_owned(), JsonValue::String(value.to_owned()))
                })
                .collect(),
        );
        let fields = value.as_object().unwrap();
        assert!(fields.iter().any(|(key, _)| key == "build"));
        if let JsonValue::Object(fields) = value {
            fields.iter_mut().find(|(key, _)| key == "build").unwrap().1 = build;
        }
    }

    #[test]
    fn vector_loader_validates_identity_and_case_names() {
        let mut value = JsonValue::parse(
            r#"{"format":"angband-rs/vector@1","name":"vec-rng","build":{"impl":"oracle"},"cases":[{"name":"seed-0","value":18446744073709551615}]}"#,
        )
        .unwrap();
        complete_build(&mut value);
        let vector = VectorFile::from_value(value).unwrap();
        assert_eq!(vector.name, "vec-rng");
        assert_eq!(vector.case_count, 1);
        let encoded = vector.to_bytes();
        let decoded = VectorFile::from_value(
            JsonValue::parse(std::str::from_utf8(&encoded).unwrap()).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded, vector);
    }

    #[test]
    fn manifests_allow_equals_and_empty_values_but_not_duplicates() {
        let values = KeyValues::parse("a=\ncc=one=two\n").unwrap();
        assert_eq!(values.require("a").unwrap(), "");
        assert_eq!(values.require("cc").unwrap(), "one=two");
        assert!(KeyValues::parse("a=1\na=2\n").is_err());
        assert_eq!(
            KeyValues::parse(&String::from_utf8(values.to_bytes()).unwrap()).unwrap(),
            values
        );
    }

    #[test]
    fn data_loader_distinguishes_both_initialization_boundaries() {
        let mut records = parse_json_lines(
            "{\"record\":\"header\",\"format\":\"angband-rs/data-dump@1\",\"boundary\":\"after-store-init\",\"build\":{}}\n{\"record\":\"table\",\"table\":\"objects\",\"count\":1}\n{\"record\":\"entry\",\"table\":\"objects\",\"index\":0,\"fields\":{}}\n",
        )
        .unwrap();
        complete_build(&mut records[0]);
        let dump = DataFile::from_records(DataKind::AfterStoreInit, records).unwrap();
        let round_trip = parse_json_lines(std::str::from_utf8(&dump.to_bytes()).unwrap()).unwrap();
        assert_eq!(
            DataFile::from_records(DataKind::AfterStoreInit, round_trip).unwrap(),
            dump
        );
        assert!(DataFile::from_records(DataKind::AfterInit, dump.records.clone()).is_err());
        assert!(DataFile::from_records(DataKind::AfterTextuiInit, dump.records.clone()).is_err());
        // each boundary accepts only its own header, and the third is loadable
        for kind in [DataKind::AfterInit, DataKind::AfterTextuiInit] {
            let mut relabelled = dump.records.clone();
            let header = relabelled[0].to_compact_string().replace(
                "\"after-store-init\"",
                &format!("\"{}\"", kind.boundary().unwrap()),
            );
            relabelled[0] = JsonValue::parse(&header).unwrap();
            assert!(DataFile::from_records(kind, relabelled).is_ok(), "{kind:?}");
        }
        assert!(!DataKind::ALL.contains(&DataKind::AfterTextuiInit));
        assert_eq!(DataKind::selector("after-textui-init"), None);
        let mut missing_entry = dump.records.clone();
        missing_entry.pop();
        assert!(DataFile::from_records(DataKind::AfterStoreInit, missing_entry).is_err());
        let mut wrong_index = dump.records.clone();
        wrong_index[2] = JsonValue::parse(
            "{\"record\":\"entry\",\"table\":\"objects\",\"index\":1,\"fields\":{}}",
        )
        .unwrap();
        assert!(DataFile::from_records(DataKind::AfterStoreInit, wrong_index).is_err());
        let mut wrong_fields = dump.records;
        wrong_fields[2] = JsonValue::parse(
            "{\"record\":\"entry\",\"table\":\"objects\",\"index\":0,\"fields\":[]}",
        )
        .unwrap();
        assert!(DataFile::from_records(DataKind::AfterStoreInit, wrong_fields).is_err());
    }
}
