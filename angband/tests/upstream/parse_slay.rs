#[path = "../common/mod.rs"]
mod common;

use angband::base::util::{Log, TextHooks};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::data::slay::{finish_parse_slay, init_parse_slay, SlayParse};
use angband::list::mon_race_flags::{RF_TROLL, RF_UNIQUE};
use angband::mon::types::MonsterBase;
use angband::obj::types::Slay;
use angband::types::misc::AngbandConstants;
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;
use std::sync::OnceLock;

struct TestLog;
impl Log for TestLog {}

fn parse<T>(p: &mut Parser<T>, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

type SlayParser = Parser<SlayParse<'static>>;

fn setup_slay(_: &RunOptions) -> Result<SlayParser, String> {
    static BASES: OnceLock<[MonsterBase; 2]> = OnceLock::new();
    let bases = BASES.get_or_init(|| {
        [
            MonsterBase {
                name: Some(c"first-base".to_owned()),
                ..MonsterBase::default()
            },
            MonsterBase {
                name: Some(c"second-base".to_owned()),
                ..MonsterBase::default()
            },
        ]
    });
    init_parse_slay(bases).ok_or_else(|| "could not initialize slay parser".to_owned())
}

fn teardown_slay(_: &mut SlayParser) -> Result<(), String> {
    Ok(())
}

fn slay(p: &mut SlayParser) -> &Slay {
    parser_priv(p).unwrap().records.last().unwrap()
}

// src/tests/parse/slay.c:test_missing_record_header0:45-69.
fn slay_missing_header(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().records.is_empty());
    for line in [
        c"name:example",
        c"race-flag:EVIL",
        c"base:first-base",
        c"multiplier:5",
        c"o-multiplier:35",
        c"power:120",
        c"melee-verb:first",
        c"range-verb:second",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/slay.c:test_code0:71-89.
fn slay_code(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"code:EXAMPLE\xFF") == ParserError::None);
    require!(
        *slay(p)
            == Slay {
                code: Some(c"EXAMPLE\xFF".to_owned()),
                ..Slay::default()
            }
    );
    ok!()
}

// src/tests/parse/slay.c:test_race_flag0:107-117, test_multiplier0:119-129,
// test_o_multiplier0:131-141, and test_power0:143-153.
macro_rules! slay_number {
    ($name:literal,$line:literal,$field:ident,$value:expr) => {
        TestCase {
            name: $name,
            function: |p, _| {
                require!(parse(p, $line) == ParserError::None);
                require!(slay(p).$field == $value);
                ok!()
            },
        }
    };
}

// src/tests/parse/slay.c:test_name0:91-105, test_melee_verb0:155-169,
// and test_range_verb0:171-185.
macro_rules! slay_text {
    ($name:literal,$field:ident,$first_line:literal,$first:literal,$second_line:literal,$second:literal) => {
        TestCase {
            name: $name,
            function: |p, _| {
                require!(parse(p, $first_line) == ParserError::None);
                require!(slay(p).$field.as_deref() == Some($first));
                require!(parse(p, $second_line) == ParserError::None);
                require!(slay(p).$field.as_deref() == Some($second));
                ok!()
            },
        }
    };
}

// src/tests/parse/slay.c:test_combined0:187-219.
fn slay_combined(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    for line in [
        c"code:COMBINED",
        c"name:example",
        c"race-flag:TROLL",
        c"multiplier:3",
        c"o-multiplier:25",
        c"power:101",
        c"melee-verb:first",
        c"range-verb:second",
    ] {
        require!(parse(p, line) == ParserError::None);
    }
    let record = slay(p);
    require!(record.code.as_deref() == Some(c"COMBINED"));
    require!(record.name.as_deref() == Some(c"example"));
    require!(record.race_flag == RF_TROLL && record.base.is_none());
    require!((record.multiplier, record.o_multiplier, record.power) == (3, 25, 101));
    require!(record.melee_verb.as_deref() == Some(c"first"));
    require!(record.range_verb.as_deref() == Some(c"second"));
    ok!()
}

// src/tests/parse/slay.c:test_base0:221-237.
fn slay_base(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"code:FIRST_BASE") == ParserError::None);
    require!(parse(p, c"base:first-base") == ParserError::None);
    require!(slay(p).base.as_deref() == Some(c"first-base"));
    ok!()
}

// src/tests/parse/slay.c:test_base_bad0:239-272.
fn slay_bad_base(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    for (line, result) in [
        (c"code:UNKNOWN", ParserError::None),
        (c"base:unknown", ParserError::InvalidMonsterBase),
        (c"code:KNOWN", ParserError::None),
        (c"base:first-base", ParserError::None),
        (c"race-flag:UNIQUE", ParserError::InvalidSlay),
        (c"code:DUPLICATE", ParserError::None),
        (c"base:first-base", ParserError::None),
        (c"base:second-base", ParserError::InvalidSlay),
    ] {
        require!(parse(p, line) == result);
    }
    ok!()
}

// src/tests/parse/slay.c:test_race_flag_bad0:274-308.
fn slay_bad_flag(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    for (line, result) in [
        (c"code:UNKNOWN", ParserError::None),
        (c"race-flag:XYZZY", ParserError::InvalidFlag),
        (c"code:BASE", ParserError::None),
        (c"base:first-base", ParserError::None),
        (c"race-flag:ANIMAL", ParserError::InvalidSlay),
        (c"code:FLAG", ParserError::None),
        (c"race-flag:ORC", ParserError::None),
        (c"race-flag:ANIMAL", ParserError::InvalidSlay),
    ] {
        require!(parse(p, line) == result);
    }
    ok!()
}

fn slay_finish(_: &mut SlayParser, options: &RunOptions) -> TestResult {
    let mut p = setup_slay(options).unwrap();
    for line in [c"code:one\xFF", c"power:4294967295", c"code:two"] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let table = finish_parse_slay(p, &mut constants, &mut TestLog).unwrap();
    require!(constants.slay_max == 3 && table.len() == 3);
    require!(table[0] == Slay::default());
    require!(table[1].code.as_deref() == Some(c"two"));
    require!(table[2].code.as_deref() == Some(c"one\xFF") && table[2].power == -1);
    require!(table.iter().all(|record| record.next.is_none()));

    let mut p = setup_slay(options).unwrap();
    for _ in 0..255 {
        require!(parse(&mut p, c"code:example") == ParserError::None);
    }
    require!(
        finish_parse_slay(p, &mut constants, &mut TestLog)
            == Err(ParserError::TooManyEntries as i32)
    );
    require!(constants.slay_max == 255);
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "parse/slay",
        setup_slay,
        teardown_slay,
        &[
            TestCase {
                name: "missing_record_header0",
                function: slay_missing_header,
            },
            TestCase {
                name: "code0",
                function: slay_code,
            },
            slay_text!(
                "name0",
                name,
                c"name:first",
                c"first",
                c"name:second",
                c"second"
            ),
            slay_number!("race_flag0", c"race-flag:UNIQUE", race_flag, RF_UNIQUE),
            slay_number!("multiplier0", c"multiplier:5", multiplier, 5),
            slay_number!("o_multiplier0", c"o-multiplier:35", o_multiplier, 35),
            slay_number!("power0", c"power:115", power, 115),
            slay_text!(
                "melee_verb0",
                melee_verb,
                c"melee-verb:first",
                c"first",
                c"melee-verb:second",
                c"second"
            ),
            slay_text!(
                "range_verb0",
                range_verb,
                c"range-verb:first",
                c"first",
                c"range-verb:second",
                c"second"
            ),
            TestCase {
                name: "combined0",
                function: slay_combined,
            },
            TestCase {
                name: "base0",
                function: slay_base,
            },
            TestCase {
                name: "base_bad0",
                function: slay_bad_base,
            },
            TestCase {
                name: "race_flag_bad0",
                function: slay_bad_flag,
            },
            TestCase {
                name: "finish_order_and_limit",
                function: slay_finish,
            },
        ],
    )
}
