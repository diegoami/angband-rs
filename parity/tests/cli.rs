mod common;

use common::{copy_directory, repository_root, TempDir};
use std::fs;
use std::process::{Command, Output};

fn parity(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_parity"))
        .args(arguments)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn help_is_not_reported_as_a_parity_pass() {
    for arguments in [vec![], vec!["--help"], vec!["check", "--help"]] {
        let output = parity(&arguments);
        assert!(output.status.success());
        assert!(stdout(&output).contains("Usage:"));
        assert!(!stdout(&output).contains("OK "));
    }
}

#[test]
fn producer_only_commands_fail_closed_and_name_their_milestone() {
    for (selector, milestone) in [
        (vec!["check", "--vector", "rng"], "M2"),
        (vec!["check", "--data", "options"], "M3"),
        (vec!["check", "--cave"], "M4"),
        (vec!["check", "--levels"], "M7"),
        (vec!["check", "--transcript", "scenarios/walk"], "M9"),
        (vec!["check", "--save", "unused"], "M9"),
        (vec!["check", "--frames"], "M10"),
    ] {
        let output = parity(&selector);
        assert_eq!(output.status.code(), Some(2), "{selector:?}");
        assert!(stderr(&output).contains("no Rust producer"), "{selector:?}");
        assert!(stderr(&output).contains(milestone), "{selector:?}");
        assert!(!stdout(&output).contains("OK "), "{selector:?}");
    }
}

#[test]
fn vector_check_passes_a_real_candidate_and_names_a_mutated_digest() {
    let root = repository_root();
    let reference = root.join("parity/reference/z/rng.json");
    let reference_text = fs::read_to_string(&reference).unwrap();
    let output = parity(&[
        "check",
        "--vector",
        "rng",
        "--actual",
        reference.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("OK vector rng:"));

    let temp = TempDir::new("wrong-vector");
    let actual = temp.path().join("rng.json");
    let old = "\"digest_fnv1a64_le_u32\": \"4e2b72d3fa9ac32c\"";
    assert!(reference_text.contains(old));
    fs::write(
        &actual,
        reference_text.replacen(old, "\"digest_fnv1a64_le_u32\": \"5e2b72d3fa9ac32c\"", 1),
    )
    .unwrap();
    let output = parity(&[
        "check",
        "--vector",
        "rng",
        "--actual",
        actual.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("$.cases[0].digest_fnv1a64_le_u32"));
    assert!(stdout(&output).contains("4e2b72d3fa9ac32c"));
    assert!(stdout(&output).contains("5e2b72d3fa9ac32c"));

    let wrong_pin = temp.path().join("wrong-pin.json");
    fs::write(
        &wrong_pin,
        reference_text.replacen(
            "c14fa18b0c94c29904ce834f243a5d2af1152935",
            "0000000000000000000000000000000000000000",
            1,
        ),
    )
    .unwrap();
    let output = parity(&[
        "check",
        "--vector",
        "rng",
        "--actual",
        wrong_pin.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("build.engine_upstream"));
}

#[test]
fn data_check_reports_a_mutated_named_option_field() {
    let root = repository_root();
    let reference = root.join("parity/reference/data/options.jsonl");
    let temp = TempDir::new("wrong-option");
    fs::copy(
        root.join("parity/reference/data/BUILD_ID"),
        temp.path().join("BUILD_ID"),
    )
    .unwrap();
    let actual = temp.path().join("options.jsonl");
    let text = fs::read_to_string(&reference).unwrap();
    let changed = text.replacen(
        "{\"record\":\"option\",\"index\":0,\"name\":\"none\",\"description\":\"\",\"kind\":\"special\",\"default\":false",
        "{\"record\":\"option\",\"index\":0,\"name\":\"none\",\"description\":\"\",\"kind\":\"special\",\"default\":true",
        1,
    );
    assert_ne!(changed, text);
    fs::write(&actual, changed).unwrap();
    let output = parity(&[
        "check",
        "--data",
        "options",
        "--actual",
        temp.path().to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("data options"));
    assert!(stdout(&output).contains("$[0].default"));
}

#[test]
fn transcript_check_compares_the_whole_case_and_names_summary_fields() {
    let root = repository_root();
    let reference = root.join("harness/reference/scenarios/walk");
    let temp = TempDir::new("transcript");
    let actual = temp.path().join("walk");
    copy_directory(&reference, &actual);
    let output = parity(&[
        "check",
        "--transcript",
        "scenarios/walk",
        "--actual",
        actual.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    assert!(stdout(&output).contains("OK transcript scenarios/walk"));

    let summary = actual.join("summary.json");
    let text = fs::read_to_string(&summary).unwrap();
    let changed = text.replacen("\"hp\": 20", "\"hp\": 19", 1);
    assert_ne!(text, changed);
    fs::write(&summary, changed).unwrap();
    let output = parity(&[
        "check",
        "--transcript",
        "scenarios/walk",
        "--actual",
        actual.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("summary.json"),
        "{}",
        stdout(&output)
    );
    assert!(stdout(&output).contains("$.hp"), "{}", stdout(&output));
}

#[test]
fn save_check_compares_exact_files_and_bytes() {
    let root = repository_root();
    let reference = root.join("harness/reference/scenarios/save-quit/save");
    let temp = TempDir::new("save");
    let actual = temp.path().join("save");
    copy_directory(&reference, &actual);
    let mut bytes = fs::read(actual.join("T1_8")).unwrap();
    assert!(bytes.len() > 36);
    let payload_size = u32::from_le_bytes(bytes[28..32].try_into().unwrap()) as usize;
    bytes[36] ^= 1;
    let checksum = bytes[36..36 + payload_size]
        .iter()
        .fold(0u32, |sum, &byte| sum.wrapping_add(u32::from(byte)));
    bytes[32..36].copy_from_slice(&checksum.to_le_bytes());
    fs::write(actual.join("T1_8"), bytes).unwrap();
    let output = parity(&[
        "check",
        "--save",
        reference.to_str().unwrap(),
        "--actual",
        actual.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("save/T1_8"));
    assert!(stdout(&output).contains("byte 0"));
}

#[test]
fn empty_save_directories_do_not_pass_vacuously() {
    let reference = TempDir::new("empty-reference");
    let actual = TempDir::new("empty-actual");
    let output = parity(&[
        "check",
        "--save",
        reference.path().to_str().unwrap(),
        "--actual",
        actual.path().to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("no reference files selected"));
    assert!(!stdout(&output).contains("OK "));
}

#[test]
fn invalid_or_ambiguous_selectors_are_errors() {
    for arguments in [
        vec!["check"],
        vec!["check", "--vector"],
        vec!["check", "--vector", "../rng"],
        vec!["check", "--vector", "rng", "--cave"],
        vec!["check", "--transcript", "scenarios"],
        vec!["check", "--data", "unknown"],
        vec!["unknown"],
    ] {
        let output = parity(&arguments);
        assert_eq!(output.status.code(), Some(2), "{arguments:?}");
        assert!(!stdout(&output).contains("OK "), "{arguments:?}");
    }
}
