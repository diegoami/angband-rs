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
    for arguments in [vec!["--help"], vec!["check", "--help"]] {
        let output = parity(&arguments);
        assert!(output.status.success());
        assert!(stdout(&output).contains("Usage:"));
        assert!(stdout(&output).contains("Exit status:"));
        assert!(!stdout(&output).lines().any(|line| line.starts_with("OK ")));
    }
    // Asking for nothing is a usage error with the usage on stderr, not a pass.
    let output = parity(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("no command given"));
    assert!(stderr(&output).contains("Usage:"));
    assert!(stdout(&output).is_empty());
}

#[test]
fn producer_only_commands_fail_closed_with_their_own_exit_status() {
    let saves = repository_root().join("harness/reference/scenarios/save-quit/save");
    let saves = saves.to_str().unwrap();
    for (selector, milestone) in [
        (vec!["check", "--vector", "rng"], "M2"),
        (vec!["check", "--data", "options"], "M3"),
        (vec!["check", "--cave"], "M4"),
        (vec!["check", "--levels"], "M7"),
        (vec!["check", "--transcript", "scenarios/walk"], "M9"),
        (vec!["check", "--save", saves], "M9"),
        (vec!["check", "--frames"], "M10"),
    ] {
        let output = parity(&selector);
        // 3: well formed, nothing to check it with yet; 2 is for a wrong command
        assert_eq!(output.status.code(), Some(3), "{selector:?}");
        assert!(stderr(&output).contains(milestone), "{selector:?}");
        assert!(!stderr(&output).contains("Try `parity"), "{selector:?}");
        assert!(!stdout(&output).contains("OK "), "{selector:?}");
    }
}

/// F5: a question that names nothing is an error of its own, not the owning
/// milestone's message (`--save unused` used to print the M9 text and exit 2).
#[test]
fn a_wrong_selector_or_reference_is_reported_before_the_producer_is_missed() {
    let temp = TempDir::new("invalid");
    let empty = temp.path().join("empty");
    fs::create_dir(&empty).unwrap();
    let junk = temp.path().join("junk");
    fs::create_dir(&junk).unwrap();
    fs::write(junk.join("T1"), "not a save").unwrap();
    for (arguments, expected) in [
        (vec!["check", "--save", "unused"], "unused"),
        (
            vec!["check", "--save", empty.to_str().unwrap()],
            "no reference files",
        ),
        (vec!["check", "--save", junk.to_str().unwrap()], "T1"),
        (
            vec!["check", "--vector", "no-such-vector"],
            "no-such-vector",
        ),
        (
            vec!["check", "--transcript", "scenarios/no-such-case"],
            "no-such-case",
        ),
        (
            vec!["check", "--transcript", "no-such-suite/walk"],
            "no-such-suite",
        ),
        (
            vec!["check", "--transcript", "scenarios/walk..x"],
            "invalid case",
        ),
    ] {
        let output = parity(&arguments);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{arguments:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains(expected),
            "{arguments:?}: {}",
            stderr(&output)
        );
        assert!(
            !stderr(&output).contains("no Rust producer"),
            "{arguments:?}"
        );
        assert!(stderr(&output).contains("Try `parity"), "{arguments:?}");
    }
}

/// F5: the references are those of the tree the command runs in, not of the tree
/// the binary was built in.
#[test]
fn the_reference_root_is_found_at_run_time() {
    let root = repository_root();
    let temp = TempDir::new("runtime-root");
    let tree = temp.path().join("tree");
    fs::create_dir_all(tree.join("parity/reference/z")).unwrap();
    fs::write(tree.join("pins.json"), "{}").unwrap();
    let vector = root.join("parity/reference/z/bitflag.json");
    fs::copy(&vector, tree.join("parity/reference/z/bitflag.json")).unwrap();
    let outside = temp.path().join("outside");
    fs::create_dir(&outside).unwrap();
    let run = |directory: &std::path::Path, root_variable: Option<&std::path::Path>| {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_parity"));
        command
            .current_dir(directory)
            .args([
                "check",
                "--vector",
                "bitflag",
                "--actual",
                vector.to_str().unwrap(),
            ])
            .env_remove("ANGBAND_RS_ROOT");
        if let Some(variable) = root_variable {
            command.env("ANGBAND_RS_ROOT", variable);
        }
        command.output().unwrap()
    };

    // a stand-in checkout selected by ANGBAND_RS_ROOT, from a directory in no checkout
    let output = run(&outside, Some(&tree));
    assert!(
        output.status.success(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    assert!(stdout(&output).contains("OK vector bitflag"));
    // ... whose reference is now a different one: the candidate differs
    let reference = tree.join("parity/reference/z/bitflag.json");
    let text = fs::read_to_string(&reference).unwrap();
    let changed = text.replacen(
        "\"name\": \"vec-bitflag\"",
        "\"name\": \"vec-bitflag\",\n  \"x\": 1",
        1,
    );
    assert_ne!(
        text, changed,
        "the vector's name is not where the test expects it"
    );
    fs::write(&reference, changed).unwrap();
    let output = run(&outside, Some(&tree));
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    // no checkout and no variable: an error, not the build tree's references
    let output = run(&outside, None);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("cannot find the angband-rs checkout"));
    // a variable that names no checkout
    let output = run(&outside, Some(&outside));
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("ANGBAND_RS_ROOT"));
    // inside a checkout, the working directory finds it without the variable
    let output = run(&root.join("parity"), None);
    assert!(
        output.status.success(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

/// F5: a data candidate holds exactly BUILD_ID and the selected dumps.
#[test]
fn cave_check_compares_the_vectors_and_reports_incorrect_candidate_output() {
    let reference = repository_root().join("parity/reference/cave");
    let scratch = TempDir::new("cave-vectors");
    let actual = scratch.path().join("candidate");
    copy_directory(&reference, &actual);
    let recipe = actual.join("capture.case");
    fs::remove_file(&recipe).unwrap();
    let check = ["check", "--cave", "--actual", actual.to_str().unwrap()];

    let output = parity(&check);
    assert!(
        output.status.success(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    assert_eq!(stdout(&output).trim(), "OK cave: 6 reference files");

    let distance = actual.join("vec-distance.json");
    let recorded = fs::read_to_string(&distance).unwrap();
    let changed = recorded.replacen("\"distance\":0", "\"distance\":1", 1);
    assert_ne!(recorded, changed);
    fs::write(&distance, changed).unwrap();
    let output = parity(&check);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("vec-distance.json"));
    assert!(stdout(&output).contains("$.cases[0].distance"));

    fs::remove_file(&distance).unwrap();
    let output = parity(&check);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("file vec-distance.json"));
    assert!(stdout(&output).contains("missing"));

    fs::write(&distance, recorded).unwrap();
    fs::copy(reference.join("capture.case"), &recipe).unwrap();
    let output = parity(&check);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("file capture.case"));
    assert!(stdout(&output).contains("unexpected output"));
}

#[test]
fn data_candidates_with_missing_or_extra_files_differ() {
    let root = repository_root();
    let reference = root.join("parity/reference/data");
    let candidate = |label: &str, files: &[&str]| {
        let temp = TempDir::new(label);
        for file in files {
            fs::copy(reference.join(file), temp.path().join(file)).unwrap();
        }
        temp
    };
    let check = |selection: &str, directory: &TempDir| {
        parity(&[
            "check",
            "--data",
            selection,
            "--actual",
            directory.path().to_str().unwrap(),
        ])
    };

    let exact = candidate("data-exact", &["BUILD_ID", "options.jsonl"]);
    let output = check("options", &exact);
    assert!(
        output.status.success(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );

    let missing = candidate("data-missing", &["BUILD_ID"]);
    let output = check("options", &missing);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("file options.jsonl"),
        "{}",
        stdout(&output)
    );
    assert!(stdout(&output).contains("missing"));

    let no_build = candidate("data-no-build", &["options.jsonl"]);
    let output = check("options", &no_build);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("file BUILD_ID"),
        "{}",
        stdout(&output)
    );

    let extra = candidate(
        "data-extra",
        &["BUILD_ID", "options.jsonl", "graphics.jsonl"],
    );
    let output = check("options", &extra);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("file graphics.jsonl"),
        "{}",
        stdout(&output)
    );
    assert!(stdout(&output).contains("unexpected output"));

    fs::write(extra.path().join("notes.txt"), "x").unwrap();
    let all = candidate(
        "data-all-missing-one",
        &["BUILD_ID", "options.jsonl", "graphics.jsonl"],
    );
    let output = parity(&["check", "--data", "--actual", all.path().to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("file data-after-"),
        "{}",
        stdout(&output)
    );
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

/// T2.16: the transcript comparator runs against an explicit candidate. A
/// reference whose RNG prefix is the whole log (the two short deaths) is its own
/// complete candidate; the others only have their prefix, so a copy is rightly
/// not a match.
#[test]
fn traced_transcript_check_compares_observations_and_the_rng_log() {
    let root = repository_root();
    let name = "defaults-smoke-mage-overexert-4";
    let selector = format!("smoke-trace/{name}");
    let temp = TempDir::new("traced");
    let actual = temp.path().join(name);
    copy_directory(
        &root.join("harness/reference/smoke-trace").join(name),
        &actual,
    );
    let run = |dir: &std::path::Path| {
        parity(&[
            "check",
            "--transcript",
            &selector,
            "--actual",
            dir.to_str().unwrap(),
        ])
    };

    let output = run(&actual);
    assert!(
        output.status.success(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    assert!(stdout(&output).contains(&format!("OK transcript {selector}")));

    // one digit of one observation line: the observation, not just the file
    let trace = actual.join("trace.log.xz");
    let text = String::from_utf8(angband_parity::reference::read_bytes(&trace).unwrap()).unwrap();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let target = &mut lines[3];
    let flipped = if target.contains(" command ") {
        target.replacen("0", "1", 1)
    } else {
        target.clone()
    };
    assert_ne!(*target, flipped);
    *target = flipped;
    fs::remove_file(&trace).unwrap();
    fs::write(actual.join("trace.log"), lines.join("\n") + "\n").unwrap();
    let output = run(&actual);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("observation 4")
            && stdout(&output).contains("first difference at"),
        "{}",
        stdout(&output)
    );

    // a different draw: named by its sequence
    let candidate = temp.path().join("rng");
    copy_directory(
        &root.join("harness/reference/smoke-trace").join(name),
        &candidate,
    );
    let rng = candidate.join("rng.log.xz");
    let text = String::from_utf8(angband_parity::reference::read_bytes(&rng).unwrap()).unwrap();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let fields: Vec<String> = lines[1000].split(' ').map(str::to_owned).collect();
    let result: u64 = fields[4].parse().unwrap();
    lines[1000] = format!(
        "{} {} {} {} {} {}",
        fields[0],
        fields[1],
        fields[2],
        fields[3],
        result ^ 1,
        fields[5]
    );
    fs::remove_file(&rng).unwrap();
    fs::write(candidate.join("rng.log"), lines.join("\n") + "\n").unwrap();
    let output = run(&candidate);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("draw 1001 (sequence 1000)"),
        "{}",
        stdout(&output)
    );
    assert!(stdout(&output).contains("result"), "{}", stdout(&output));

    // a case whose reference holds only a prefix of the log: its copy is a prefix
    let partial = "smoke-warrior-1";
    let copy = temp.path().join(partial);
    copy_directory(
        &root.join("harness/reference/smoke-trace").join(partial),
        &copy,
    );
    let output = parity(&[
        "check",
        "--transcript",
        &format!("smoke-trace/{partial}"),
        "--actual",
        copy.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("draw count"),
        "{}",
        stdout(&output)
    );
}
