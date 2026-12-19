#[path = "../common/mod.rs"]
mod common;

use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::datafile::FileParserContext;
use angband::data::parser::{parser_parse, ParserError};
use angband::data::world::{cleanup_world, finish_parse_world, init_parse_world};
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};
use std::ffi::{CStr, CString};
use std::process::ExitCode;

#[derive(Default)]
struct TestLog(Vec<CString>);

impl Log for TestLog {
    fn plog_aux(&mut self, text: &CStr) -> bool {
        self.0.push(text.to_owned());
        true
    }
}

/// Port of `src/tests/parse/world.c:test_complete0:11-61`.
fn world_complete0(_: &mut (), _: &RunOptions) -> TestResult {
    let mut parser = init_parse_world().expect("world parser initialized");
    let mut log = TestLog::default();
    let mut context = FileParserContext {
        user_dir: c".",
        gamedata_dir: c".",
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 20,
    };
    for line in [
        c"level:0:Town:None:Test 1",
        c"level:1:Test 1:Town:Test 2",
        c"level:2:Test 2:Test 1:None",
    ] {
        let result = parser_parse(&mut parser, line, context.text, context.log);
        require!(result == Ok(ParserError::None));
    }
    let mut levels = finish_parse_world(parser, &mut context).expect("world finish succeeds");
    let found: Vec<_> = levels
        .iter()
        .map(|level| {
            (
                level.depth,
                level.name.as_c_str(),
                level.up.as_deref(),
                level.down.as_deref(),
            )
        })
        .collect();
    require!(
        found
            == [
                (0, c"Town", None, Some(c"Test 1")),
                (1, c"Test 1", Some(c"Town"), Some(c"Test 2")),
                (2, c"Test 2", Some(c"Test 1"), None),
            ]
    );
    cleanup_world(&mut levels);
    ok!()
}

fn world_reference_errors(_: &mut (), _: &RunOptions) -> TestResult {
    let expected = [
        c"Invalid up level reference, Above, for level First",
        c"Invalid down level reference, Below, for level First",
        c"Invalid down level reference, Missing, for level Second",
    ];
    for (limit, total) in [(0, 3), (1, 1), (2, 2)] {
        let mut parser = init_parse_world().expect("world parser initialized");
        let mut log = TestLog::default();
        let mut context = FileParserContext {
            user_dir: c".",
            gamedata_dir: c".",
            text: &TextHooks::default(),
            host: &mut StdHost,
            log: &mut log,
            error_limit: limit,
        };
        for line in [
            c"level:0:First:Above:Below",
            c"level:1:Second:First:Missing",
        ] {
            let result = parser_parse(&mut parser, line, context.text, context.log);
            require!(result == Ok(ParserError::None));
        }
        require!(finish_parse_world(parser, &mut context) == Err(ParserError::InvalidValue as i32));
        let found: Vec<_> = log.0.iter().map(CString::as_c_str).collect();
        require!(found == expected[..total]);
    }
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "parse/world",
        no_setup,
        no_teardown,
        &[
            TestCase {
                name: "complete0",
                function: world_complete0,
            },
            TestCase {
                name: "reference_errors",
                function: world_reference_errors,
            },
        ],
    )
}
