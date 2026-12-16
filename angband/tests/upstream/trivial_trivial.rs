//! Port of `src/tests/trivial/trivial.c:1-22` at the pin.

#[path = "../common/mod.rs"]
mod common;

use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};
use std::process::ExitCode;

fn test_empty(_state: &mut (), _options: &RunOptions) -> TestResult {
    ok!()
}

fn test_require(_state: &mut (), _options: &RunOptions) -> TestResult {
    require!(1i32 != 0);
    ok!()
}

fn main() -> ExitCode {
    let tests = [
        TestCase {
            name: "empty",
            function: test_empty,
        },
        TestCase {
            name: "require",
            function: test_require,
        },
    ];
    suite_main("trivial/trivial", no_setup, no_teardown, &tests)
}
