//! The oracle's `upstream` suite against upstream's own expected outputs (M1 review F23,
//! T2.36). Upstream's `tests/run-test` runs `angband -mtest < <test>/input`, then
//! `<test>/matcher` if it is executable and otherwise `diff run.out <test>/output`.
//! The `upstream` suite replays the same inputs through the oracle's driver and records
//! `stdout.log`; nothing compared that recording with what upstream expects. This does,
//! for every test of `engine/angband/tests/{birth,trivial}`:
//!
//! - the suite names exactly those tests;
//! - the suite's case is the test's `input` after the driver's `seed 1` and `--` lines;
//! - the recorded run exited 0 and its `stdout.log` equals `output` byte for byte, or,
//!   where the test has a `matcher`, the matcher accepts the recording as `run.out`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// `(suite name, test directory)` of every upstream end-to-end test, by name.
fn upstream_tests() -> Vec<(String, PathBuf)> {
    let tests = root().join("engine/angband/tests");
    let mut found = Vec::new();
    for group in ["birth", "trivial"] {
        for entry in fs::read_dir(tests.join(group)).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                found.push((
                    format!("{group}-{}", path.file_name().unwrap().to_str().unwrap()),
                    path,
                ));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn the_suite_names_exactly_upstreams_tests() {
    let listing = fs::read_to_string(root().join("harness/suites/upstream")).unwrap();
    let mut named: Vec<String> = listing
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| line.split_whitespace().next().unwrap().to_owned())
        .collect();
    named.sort();
    let tests: Vec<String> = upstream_tests().into_iter().map(|(name, _)| name).collect();
    assert_eq!(named, tests);
    assert_eq!(tests.len(), 5);
}

#[test]
fn each_case_is_the_tests_input_after_the_drivers_seed_line() {
    for (name, directory) in upstream_tests() {
        let case =
            fs::read_to_string(root().join(format!("harness/suites/cases/upstream/{name}.case")))
                .unwrap();
        let input = fs::read_to_string(directory.join("input")).unwrap();
        assert_eq!(case, format!("seed 1\n--\n{input}"), "{name}");
    }
}

#[test]
fn each_recorded_stdout_is_what_upstream_expects() {
    let scratch =
        std::env::temp_dir().join(format!("angband-upstream-expected-{}", std::process::id()));
    let mut checked = 0;
    for (name, directory) in upstream_tests() {
        let recorded = root().join("harness/reference/upstream").join(&name);
        assert_eq!(
            fs::read_to_string(recorded.join("run_exit"))
                .unwrap()
                .trim(),
            "0",
            "{name}: the recorded run did not exit 0"
        );
        let stdout = fs::read(recorded.join("stdout.log")).unwrap();
        let output = directory.join("output");
        if output.is_file() {
            // `diff run.out output`
            assert_eq!(
                stdout,
                fs::read(&output).unwrap(),
                "{name}: stdout.log differs from upstream's output"
            );
        } else {
            // `<test>/matcher <test>`, with the recording as run.out
            let matcher = directory.join("matcher");
            assert!(matcher.is_file(), "{name}: neither an output nor a matcher");
            let work = scratch.join(&name);
            fs::create_dir_all(&work).unwrap();
            fs::write(work.join("run.out"), &stdout).unwrap();
            let status = Command::new("sh")
                .arg(&matcher)
                .arg(&work)
                .status()
                .unwrap();
            assert!(
                status.success(),
                "{name}: the matcher rejects the recording"
            );
        }
        checked += 1;
    }
    let _ = fs::remove_dir_all(&scratch);
    assert_eq!(checked, 5);
}

#[test]
fn the_comparison_detects_a_changed_recording() {
    // The same comparison on bytes that differ: `output` of one test is not the other's.
    let tests = upstream_tests();
    let outputs: Vec<Vec<u8>> = tests
        .iter()
        .filter_map(|(_, directory)| fs::read(directory.join("output")).ok())
        .collect();
    assert!(outputs.len() >= 2);
    assert!(outputs.iter().any(|a| outputs.iter().any(|b| a != b)));
    let (name, _) = tests
        .iter()
        .find(|(name, _)| name == "birth-Dw-Pa")
        .unwrap();
    let recorded = fs::read(
        root()
            .join("harness/reference/upstream")
            .join(name)
            .join("stdout.log"),
    )
    .unwrap();
    let other = fs::read(root().join("engine/angband/tests/birth/Hu-Wa/output")).unwrap();
    assert_ne!(recorded, other);
}
