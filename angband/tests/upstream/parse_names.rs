//! Port of `src/tests/parse/names.c:1-94` at the pin.

#[path = "../common/mod.rs"]
mod common;

use angband::base::form::strnfmt;
use angband::base::util::{Log, TextHooks};
use angband::data::names::{NamesParse, NAMES_PARSER};
use angband::data::parser::{parser_destroy, parser_new, parser_parse, Parser, ParserError};
use angband::data::randname::RANDNAME_NUM_TYPES;
use angband::types::state::VariadicArg;
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;

type State = Parser<NamesParse>;

struct TestLog;
impl Log for TestLog {}

fn setup(_: &RunOptions) -> Result<State, String> {
    (NAMES_PARSER.init)().ok_or_else(|| "could not initialize the names parser".to_owned())
}

fn teardown(p: &mut State) -> Result<(), String> {
    parser_destroy(std::mem::replace(p, parser_new()));
    Ok(())
}

fn parse(p: &mut State, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn test_section0(p: &mut State, _: &RunOptions) -> TestResult {
    require!(parse(p, c"section:1") == ParserError::None);
    ok!()
}

fn test_word0(p: &mut State, _: &RunOptions) -> TestResult {
    require!(parse(p, c"word:foo") == ParserError::None);
    require!(parse(p, c"word:bar") == ParserError::None);
    ok!()
}

fn test_section1(p: &mut State, _: &RunOptions) -> TestResult {
    require!(parse(p, c"section:2") == ParserError::None);
    ok!()
}

fn test_word1(p: &mut State, _: &RunOptions) -> TestResult {
    require!(parse(p, c"word:baz") == ParserError::None);
    require!(parse(p, c"word:quxx") == ParserError::None);
    ok!()
}

fn test_section_bad0(p: &mut State, _: &RunOptions) -> TestResult {
    let mut buffer = [0; 80];
    let capacity = buffer.len();
    let length = strnfmt(
        &mut buffer,
        capacity,
        Some(c"section:%d"),
        &[VariadicArg::Signed(RANDNAME_NUM_TYPES as i64)],
    );
    require!(length < capacity - 1);
    let line = CStr::from_bytes_until_nul(&buffer).unwrap();
    require!(parse(p, line) == ParserError::OutOfBounds);
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "parse/names",
        setup,
        teardown,
        &[
            TestCase {
                name: "section0",
                function: test_section0,
            },
            TestCase {
                name: "word0",
                function: test_word0,
            },
            TestCase {
                name: "section1",
                function: test_section1,
            },
            TestCase {
                name: "word1",
                function: test_word1,
            },
            TestCase {
                name: "section_bad0",
                function: test_section_bad0,
            },
        ],
    )
}
