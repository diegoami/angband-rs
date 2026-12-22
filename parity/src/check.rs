//! Evidence-level checks over separately produced reference and Rust artifacts.
//!
//! T1.22 supplies the comparison machinery. The engine milestones own the
//! producers; until one is wired, the producer-only CLI form fails closed.

use crate::diff::{bytes_difference, json_difference_ordered_with, Difference};
use crate::error::{ParityError, Result};
use crate::json::JsonValue;
use crate::reference::{
    build_engine_pin, load_json_lines, read_bytes, relative_files, DataKind, DataValidator,
    JsonLinesReader, KeyValues, VectorFile,
};
use crate::save::SaveFile;
use crate::transcript::TranscriptCase;
use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Check {
    Vector(String),
    Data(Option<DataKind>),
    Cave,
    Levels,
    Transcript { suite: String, case: String },
    Save(PathBuf),
    Frames,
}

impl Check {
    pub fn name(&self) -> String {
        match self {
            Self::Vector(name) => format!("vector {name}"),
            Self::Data(Some(kind)) => format!("data {}", kind.name()),
            Self::Data(None) => "data (all four dumps)".to_owned(),
            Self::Cave => "cave".to_owned(),
            Self::Levels => "levels".to_owned(),
            Self::Transcript { suite, case } => format!("transcript {suite}/{case}"),
            Self::Save(path) => format!("save {}", path.display()),
            Self::Frames => "frames".to_owned(),
        }
    }

    fn producer_milestone(&self) -> &'static str {
        match self {
            Self::Vector(_) => "M2 and the vector's owning port task",
            Self::Data(_) => "M3/M5/M6",
            Self::Cave => "M4",
            Self::Levels => "M7",
            Self::Transcript { .. } | Self::Save(_) => "M9",
            Self::Frames => "M10",
        }
    }
}

/// Why a check produced no outcome. The CLI's exit status follows the kind: a
/// question that cannot be answered yet is not the same as a wrongly asked one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckError {
    /// A wrong command: a bad selector, a missing or malformed reference or
    /// candidate.
    Invalid(ParityError),
    /// A well-formed check with no Rust producer, or no recorded reference, yet.
    Unavailable(ParityError),
}

impl CheckError {
    pub fn is_unavailable(&self) -> bool {
        matches!(self, Self::Unavailable(_))
    }
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(error) | Self::Unavailable(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for CheckError {}

impl From<ParityError> for CheckError {
    fn from(error: ParityError) -> Self {
        Self::Invalid(error)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckOutcome {
    Match(String),
    Different(Difference),
}

impl fmt::Display for CheckOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Match(summary) => write!(f, "OK {summary}"),
            Self::Different(difference) => difference.fmt(f),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Repository {
    root: PathBuf,
}

impl Repository {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The repository this process runs in, found at run time: `ANGBAND_RS_ROOT`
    /// if set, else the nearest ancestor of the working directory that holds
    /// `pins.json` and `parity/reference`. Neither the tree the binary was built
    /// in nor the binary's own location is consulted: a binary copied elsewhere,
    /// or built in another worktree, reads the references of the tree it is run on.
    pub fn discover() -> Result<Self> {
        if let Some(root) = std::env::var_os("ANGBAND_RS_ROOT") {
            let root = PathBuf::from(root);
            return if is_repository(&root) {
                Ok(Self::new(root))
            } else {
                Err(ParityError::at(
                    &root,
                    "ANGBAND_RS_ROOT is not an angband-rs checkout (no pins.json and parity/reference)",
                ))
            };
        }
        let directory = std::env::current_dir().map_err(|error| {
            ParityError::new(format!("cannot read the working directory: {error}"))
        })?;
        directory
            .ancestors()
            .find(|path| is_repository(path))
            .map(Self::new)
            .ok_or_else(|| {
                ParityError::new(
                    "cannot find the angband-rs checkout: run inside it or set ANGBAND_RS_ROOT",
                )
            })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Run one check. `actual` is a file for `--vector`, a case directory for
    /// `--transcript`, and an output directory for the other levels. Omitting it
    /// is an explicit unavailable-producer error, never a reference self-check.
    pub fn check(
        &self,
        check: &Check,
        actual: Option<&Path>,
    ) -> std::result::Result<CheckOutcome, CheckError> {
        let Some(actual) = actual else {
            // A malformed question is an error of its own, whatever the producer's
            // state: validate the selector and the reference first.
            self.validate_reference(check)?;
            return Err(CheckError::Unavailable(ParityError::unavailable(
                &check.name(),
                check.producer_milestone(),
            )));
        };
        Ok(self.compare(check, actual)?)
    }

    fn compare(&self, check: &Check, actual: &Path) -> Result<CheckOutcome> {
        match check {
            Check::Vector(name) => self.check_vector(name, actual),
            Check::Data(selection) => self.check_data(*selection, actual),
            Check::Cave => {
                let reference = self.root.join("parity/reference/cave");
                compare_vector_tree("cave", &reference, actual, cave_vector_files(&reference)?)
            }
            Check::Levels => {
                let reference = self.root.join("parity/reference/levels");
                compare_vector_tree("levels", &reference, actual, relative_files(&reference)?)
            }
            Check::Transcript { suite, case } => {
                validate_component(suite, "suite")?;
                validate_component(case, "case")?;
                let reference = self.root.join("harness/reference").join(suite).join(case);
                let expected = TranscriptCase::load(&reference)?;
                let found = TranscriptCase::load(actual)?;
                let context = format!("{suite}/{case}");
                Ok(match expected.compare(&found, &context)? {
                    Some(difference) => CheckOutcome::Different(difference),
                    None => CheckOutcome::Match(format!(
                        "transcript {context}: {} keys and all recorded outputs",
                        found.summary.value.get("keys").unwrap().to_compact_string()
                    )),
                })
            }
            Check::Save(reference) => compare_save_tree(reference, actual),
            Check::Frames => {
                let reference = self.root.join("harness/reference/frames");
                compare_frames_tree(&reference, actual)
            }
        }
    }

    /// Everything that can be wrong with the question itself: a selector that
    /// names nothing, a reference that is missing or malformed. A reference of a
    /// level whose milestone has not recorded one yet is "unavailable", not wrong.
    fn validate_reference(&self, check: &Check) -> std::result::Result<(), CheckError> {
        match check {
            Check::Vector(name) => {
                validate_component(name, "vector")?;
                VectorFile::load(
                    &self
                        .root
                        .join("parity/reference/z")
                        .join(format!("{name}.json")),
                )?;
            }
            Check::Data(selection) => {
                let root = self.root.join("parity/reference/data");
                KeyValues::load(&root.join("BUILD_ID"))?;
                let kinds: Vec<DataKind> =
                    selection.map_or_else(|| DataKind::ALL.to_vec(), |kind| vec![kind]);
                for kind in kinds {
                    let path = root.join(kind.filename());
                    if !path.is_file() {
                        return Err(ParityError::at(&path, "no such data reference").into());
                    }
                }
            }
            Check::Cave | Check::Levels | Check::Frames => {
                let (name, directory) = match check {
                    Check::Cave => ("cave", "parity/reference/cave"),
                    Check::Levels => ("levels", "parity/reference/levels"),
                    _ => ("frames", "harness/reference/frames"),
                };
                let reference = self.root.join(directory);
                if !reference.exists() {
                    return Err(CheckError::Unavailable(ParityError::new(format!(
                        "{name}: no reference is recorded yet (owned by {})",
                        check.producer_milestone()
                    ))));
                }
                let files = if matches!(check, Check::Cave) {
                    cave_vector_files(&reference)?
                } else {
                    relative_files(&reference)?
                };
                if files.is_empty() {
                    return Err(ParityError::at(&reference, "no reference files selected").into());
                }
            }
            Check::Transcript { suite, case } => {
                validate_component(suite, "suite")?;
                validate_component(case, "case")?;
                TranscriptCase::load(&self.root.join("harness/reference").join(suite).join(case))?;
            }
            Check::Save(reference) => {
                let files = relative_files(reference)?;
                if files.is_empty() {
                    return Err(ParityError::at(reference, "no reference files selected").into());
                }
                for relative in files {
                    SaveFile::load(&reference.join(relative))?;
                }
            }
        }
        Ok(())
    }

    fn check_vector(&self, name: &str, actual: &Path) -> Result<CheckOutcome> {
        validate_component(name, "vector")?;
        let reference_path = self
            .root
            .join("parity/reference/z")
            .join(format!("{name}.json"));
        let reference = VectorFile::load(&reference_path)?;
        let found = VectorFile::load(actual)?;
        if found.name != format!("vec-{name}") {
            return Err(ParityError::at(
                actual,
                format!(
                    "vector is named {:?}, requested {:?}",
                    found.name,
                    format!("vec-{name}")
                ),
            ));
        }
        if let Some(mut difference) = pin_difference(&reference.value, &found.value)? {
            difference.context = format!("vector {name}");
            return Ok(CheckOutcome::Different(difference));
        }
        Ok(
            match json_difference_ordered_with(&reference.value, &found.value, "$", &|path| {
                path == "$.build"
            }) {
                Some(mut difference) => {
                    difference.context = format!("vector {name}");
                    CheckOutcome::Different(difference)
                }
                None => {
                    CheckOutcome::Match(format!("vector {name}: {} cases", reference.case_count))
                }
            },
        )
    }

    fn check_data(&self, selection: Option<DataKind>, actual: &Path) -> Result<CheckOutcome> {
        let reference_root = self.root.join("parity/reference/data");
        let kinds: Vec<DataKind> =
            selection.map_or_else(|| DataKind::ALL.to_vec(), |kind| vec![kind]);
        // The candidate holds exactly BUILD_ID and the selected dumps, as the tree
        // checks require of theirs: a missing dump or an unexpected file differs.
        let mut expected_files = vec![PathBuf::from("BUILD_ID")];
        expected_files.extend(kinds.iter().map(|kind| PathBuf::from(kind.filename())));
        if let Some(difference) =
            file_set_difference("data", &expected_files, &relative_files(actual)?)
        {
            return Ok(CheckOutcome::Different(difference));
        }
        let expected_build = KeyValues::load(&reference_root.join("BUILD_ID"))?;
        let found_build = KeyValues::load(&actual.join("BUILD_ID"))?;
        if expected_build.require("engine_upstream")? != found_build.require("engine_upstream")? {
            return Ok(CheckOutcome::Different(Difference::new(
                "data",
                "BUILD_ID.engine_upstream",
                expected_build.require("engine_upstream")?,
                found_build.require("engine_upstream")?,
            )));
        }
        let mut records = 0usize;
        for kind in kinds {
            match compare_data_file(
                kind,
                &reference_root.join(kind.filename()),
                &actual.join(kind.filename()),
            )? {
                Ok(count) => records += count,
                Err(mut difference) => {
                    difference.context = format!("data {}", kind.name());
                    return Ok(CheckOutcome::Different(difference));
                }
            }
        }
        Ok(CheckOutcome::Match(format!(
            "data {}: {records} records",
            selection.map_or_else(|| "all".to_owned(), |kind| kind.name().to_owned())
        )))
    }
}

fn pin_difference(reference: &JsonValue, actual: &JsonValue) -> Result<Option<Difference>> {
    let expected = build_engine_pin(reference)?;
    let found = build_engine_pin(actual)?;
    if expected == found {
        Ok(None)
    } else {
        Ok(Some(Difference::new(
            "build identity",
            "build.engine_upstream",
            expected,
            found,
        )))
    }
}

fn compare_data_file(
    kind: DataKind,
    reference: &Path,
    actual: &Path,
) -> Result<std::result::Result<usize, Difference>> {
    let mut expected_reader = JsonLinesReader::open(reference)?;
    let mut found_reader = JsonLinesReader::open(actual)?;
    let mut expected_validator = DataValidator::new(kind);
    let mut found_validator = DataValidator::new(kind);
    let mut index = 0usize;
    loop {
        let expected = expected_reader.next_value()?;
        let found = found_reader.next_value()?;
        match (&expected, &found) {
            (Some(expected), Some(found)) => {
                expected_validator.push(expected).map_err(|error| {
                    ParityError::at(reference, format!("record {index}: {error}"))
                })?;
                found_validator
                    .push(found)
                    .map_err(|error| ParityError::at(actual, format!("record {index}: {error}")))?;
                if index == 0 && matches!(kind, DataKind::AfterStoreInit | DataKind::AfterInit) {
                    if let Some(difference) = pin_difference(expected, found)? {
                        return Ok(Err(difference));
                    }
                }
                if let Some(difference) =
                    json_difference_ordered_with(expected, found, &format!("$[{index}]"), &|path| {
                        matches!(kind, DataKind::AfterStoreInit | DataKind::AfterInit)
                            && path == "$[0].build"
                    })
                {
                    return Ok(Err(difference));
                }
            }
            (None, None) => break,
            _ => {
                return Ok(Err(Difference::new(
                    "JSONL",
                    format!("$[{index}] (record count)"),
                    if expected.is_some() {
                        "record"
                    } else {
                        "<missing record>"
                    },
                    if found.is_some() {
                        "record"
                    } else {
                        "<missing record>"
                    },
                )));
            }
        }
        index += 1;
    }
    let expected_count = expected_validator
        .finish()
        .map_err(|error| ParityError::at(reference, error))?;
    found_validator
        .finish()
        .map_err(|error| ParityError::at(actual, error))?;
    Ok(Ok(expected_count))
}

fn cave_vector_files(reference: &Path) -> Result<Vec<PathBuf>> {
    let mut files = relative_files(reference)?;
    files.retain(|file| file.as_path() != Path::new("capture.case"));
    Ok(files)
}

fn compare_vector_tree(
    context: &str,
    reference: &Path,
    actual: &Path,
    reference_files: Vec<PathBuf>,
) -> Result<CheckOutcome> {
    if reference_files.is_empty() {
        return Err(ParityError::at(reference, "no reference files selected"));
    }
    let actual_files = relative_files(actual)?;
    if let Some(difference) = file_set_difference(context, &reference_files, &actual_files) {
        return Ok(CheckOutcome::Different(difference));
    }
    let count = reference_files.len();
    for relative in reference_files {
        let name = relative.to_string_lossy().replace('\\', "/");
        let expected_path = reference.join(&relative);
        let found_path = actual.join(&relative);
        let difference = if name.ends_with(".json") {
            let expected = VectorFile::load(&expected_path)?;
            let found = VectorFile::load(&found_path)?;
            if let Some(difference) = pin_difference(&expected.value, &found.value)? {
                Some(difference)
            } else {
                json_difference_ordered_with(&expected.value, &found.value, "$", &|path| {
                    path == "$.build"
                })
            }
        } else if name.ends_with(".jsonl") {
            let expected = JsonValue::Array(load_json_lines(&expected_path)?);
            let found = JsonValue::Array(load_json_lines(&found_path)?);
            json_difference_ordered_with(&expected, &found, "$", &|path| path == "$[0].build")
        } else {
            return Err(ParityError::at(
                &expected_path,
                "cave/level references must be .json vectors or .jsonl dumps",
            ));
        };
        if let Some(mut difference) = difference {
            difference.context = format!("{context}: {name}");
            return Ok(CheckOutcome::Different(difference));
        }
    }
    Ok(CheckOutcome::Match(format!(
        "{context}: {count} reference files"
    )))
}

fn compare_save_tree(reference: &Path, actual: &Path) -> Result<CheckOutcome> {
    let reference_files = relative_files(reference)?;
    if reference_files.is_empty() {
        return Err(ParityError::at(reference, "no reference files selected"));
    }
    let actual_files = relative_files(actual)?;
    if let Some(difference) = file_set_difference("save", &reference_files, &actual_files) {
        return Ok(CheckOutcome::Different(difference));
    }
    let count = reference_files.len();
    for relative in reference_files {
        let name = relative.to_string_lossy().replace('\\', "/");
        let expected = SaveFile::load(&reference.join(&relative))?;
        let found = SaveFile::load(&actual.join(&relative))?;
        if let Some(difference) = expected.difference(&format!("save/{name}"), &found) {
            return Ok(CheckOutcome::Different(difference));
        }
    }
    Ok(CheckOutcome::Match(format!("save: {count} files")))
}

fn compare_bytes_tree(context: &str, reference: &Path, actual: &Path) -> Result<CheckOutcome> {
    let reference_files = relative_files(reference)?;
    if reference_files.is_empty() {
        return Err(ParityError::at(reference, "no reference files selected"));
    }
    let actual_files = relative_files(actual)?;
    if let Some(difference) = file_set_difference(context, &reference_files, &actual_files) {
        return Ok(CheckOutcome::Different(difference));
    }
    let count = reference_files.len();
    for relative in reference_files {
        let name = relative.to_string_lossy().replace('\\', "/");
        let expected = read_bytes(&reference.join(&relative))?;
        let found = read_bytes(&actual.join(&relative))?;
        if let Some(difference) = bytes_difference(&format!("{context}/{name}"), &expected, &found)
        {
            return Ok(CheckOutcome::Different(difference));
        }
    }
    Ok(CheckOutcome::Match(format!("{context}: {count} files")))
}

fn compare_frames_tree(reference: &Path, actual: &Path) -> Result<CheckOutcome> {
    // Frame references have their own terminal formats in M10. Until then the
    // safe common denominator is exact files and exact bytes; no made-up frame
    // schema or normalization is introduced in M1.
    compare_bytes_tree("frames", reference, actual)
}

fn file_set_difference(
    context: &str,
    reference: &[PathBuf],
    actual: &[PathBuf],
) -> Option<Difference> {
    let expected: BTreeSet<_> = reference.iter().collect();
    let found: BTreeSet<_> = actual.iter().collect();
    if let Some(missing) = expected.difference(&found).next() {
        return Some(Difference::new(
            context,
            format!("file {}", missing.display()),
            "present",
            "missing",
        ));
    }
    found.difference(&expected).next().map(|extra| {
        Difference::new(
            context,
            format!("file {}", extra.display()),
            "missing",
            "present (unexpected output)",
        )
    })
}

fn is_repository(path: &Path) -> bool {
    path.join("pins.json").is_file() && path.join("parity/reference").is_dir()
}

fn validate_component(value: &str, kind: &str) -> Result<()> {
    if value.is_empty()
        || value == "."
        || value == ".."
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(ParityError::new(format!(
            "invalid {kind} {value:?}: use ASCII letters, digits, `-` and `_`"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_producer_is_not_a_passing_self_check() {
        let repository =
            Repository::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap());
        let error = repository
            .check(&Check::Vector("rng".to_owned()), None)
            .unwrap_err();
        assert!(error.is_unavailable());
        assert!(error.to_string().contains("no Rust producer"));
        assert!(error.to_string().contains("M2"));
        assert!(error.to_string().contains("--actual"));
    }

    #[test]
    fn file_sets_report_both_missing_and_extra_outputs() {
        let expected = vec![PathBuf::from("a"), PathBuf::from("b")];
        let actual = vec![PathBuf::from("a"), PathBuf::from("c")];
        assert!(file_set_difference("save", &expected, &actual)
            .unwrap()
            .field
            .ends_with('b'));
        assert!(file_set_difference("save", &actual, &expected)
            .unwrap()
            .field
            .ends_with('c'));
        let extra = file_set_difference("save", &expected[..1], &actual).unwrap();
        assert!(extra.field.ends_with('c'));
        assert!(extra.actual.contains("unexpected"));
    }

    #[test]
    fn selectors_cannot_escape_the_reference_root() {
        for invalid in ["", ".", "..", "../rng", "z/rng", "rng.json", "rng json"] {
            assert!(
                validate_component(invalid, "vector").is_err(),
                "accepted {invalid:?}"
            );
        }
        assert!(validate_component("data-after_init-2", "vector").is_ok());
    }
}
