#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::flag_on;
use angband::base::util::{Log, TextHooks};
use angband::data::monster_base::{finish_parse_mon_base, init_parse_mon_base, MonsterBaseParse};
use angband::data::pain::{finish_parse_pain, init_parse_pain};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::list::mon_race_flags::{
    RF_HURT_FIRE, RF_MALE, RF_NEVER_MOVE, RF_NO_SLEEP, RF_UNAWARE, RF_UNIQUE,
};
use angband::mon::types::{MonsterBase, MonsterPain, MonsterPainId};
use angband::mon::util::lookup_monster_base;
use angband::types::misc::{AngbandConstants, MonsterBaseId, RF_SIZE};
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::{CStr, CString};
use std::process::ExitCode;

type PainParser = Parser<Vec<MonsterPain>>;
type BaseParser = Parser<MonsterBaseParse>;

struct TestLog;
impl Log for TestLog {}

fn parse<T>(p: &mut Parser<T>, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn setup_pain(_: &RunOptions) -> Result<PainParser, String> {
    init_parse_pain().ok_or_else(|| "could not initialize pain parser".to_owned())
}

fn teardown_pain(_: &mut PainParser) -> Result<(), String> {
    Ok(())
}

// src/tests/parse/pain.c:test_missing_record_header:31-40.
fn pain_missing_header(p: &mut PainParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().is_empty());
    require!(parse(p, c"message:example") == ParserError::MissingRecordHeader);
    ok!()
}

// src/tests/parse/pain.c:test_type0:42-56.
fn pain_type(p: &mut PainParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"type:1") == ParserError::None);
    let pain = parser_priv(p).unwrap().last().unwrap();
    require!(pain.pain_idx == 1 && pain.messages.iter().all(Option::is_none));
    ok!()
}

// src/tests/parse/pain.c:test_message0:58-91.
fn pain_message(p: &mut PainParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"type:2") == ParserError::None);
    let messages = [
        c"first",
        c"second",
        c"third",
        c"fourth",
        c"fifth",
        c"sixth",
        c"seventh\xFF",
    ];
    for message in messages {
        let mut line = b"message:".to_vec();
        line.extend_from_slice(message.to_bytes());
        require!(parse(p, &CString::new(line).unwrap()) == ParserError::None);
    }
    let pain = parser_priv(p).unwrap().last().unwrap();
    require!(pain.messages.each_ref().map(|message| message.as_deref()) == messages.map(Some));
    ok!()
}

// src/tests/parse/pain.c:test_message_bad0:93-117.
fn pain_bad_message(p: &mut PainParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"type:3") == ParserError::None);
    for _ in 0..7 {
        require!(parse(p, c"message:example") == ParserError::None);
    }
    require!(parse(p, c"message:overflow") == ParserError::TooManyEntries);
    ok!()
}

fn pain_finish(_: &mut PainParser, _: &RunOptions) -> TestResult {
    let mut p = init_parse_pain().unwrap();
    for line in [
        c"type:2",
        c"message:first\xFE",
        c"type:0",
        c"message:second",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let table = finish_parse_pain(p, &mut constants).unwrap();
    require!(constants.mp_max == 3 && table.len() == 3);
    require!(table[0].next == Some(MonsterPainId(2)));
    require!(table[0].messages[0].as_deref() == Some(c"second"));
    require!(table[1] == MonsterPain::default());
    require!(table[2].messages[0].as_deref() == Some(c"first\xFE"));
    ok!()
}

fn setup_base(_: &RunOptions) -> Result<BaseParser, String> {
    let constants = AngbandConstants {
        mp_max: 3,
        ..AngbandConstants::default()
    };
    init_parse_mon_base(&constants)
        .ok_or_else(|| "could not initialize monster base parser".to_owned())
}

fn teardown_base(_: &mut BaseParser) -> Result<(), String> {
    Ok(())
}

fn base(p: &mut BaseParser) -> &MonsterBase {
    parser_priv(p).unwrap().records.last().unwrap()
}

// src/tests/parse/mbase.c:test_missing_record_header0:71-86.
fn base_missing_header(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().records.is_empty());
    for line in [
        c"glyph:D",
        c"pain:1",
        c"flags:DRAGON | NO_CONF",
        c"desc:example",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/mbase.c:test_name0:88-103.
fn base_name(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:example\xFF") == ParserError::None);
    require!(
        *base(p)
            == MonsterBase {
                name: Some(c"example\xFF".to_owned()),
                ..MonsterBase::default()
            }
    );
    ok!()
}

// src/tests/parse/mbase.c:test_glyph0:105-131.
fn base_glyph(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"glyph:D") == ParserError::None);
    require!(base(p).d_char == i32::from(b'D'));
    require!(parse(p, c"glyph:¥") == ParserError::None);
    require!(base(p).d_char == '¥' as i32);
    ok!()
}

// src/tests/parse/mbase.c:test_pain0:133-143.
fn base_pain(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"pain:1") == ParserError::None);
    require!(base(p).pain == Some(MonsterPainId(1)));
    ok!()
}

// src/tests/parse/mbase.c:test_pain_bad0:145-157.
fn base_bad_pain(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"pain:3") == ParserError::OutOfBounds);
    ok!()
}

fn flags(expected: &[i32]) -> [u8; RF_SIZE] {
    let mut result = [0; RF_SIZE];
    for &flag in expected {
        flag_on(&mut result, RF_SIZE, flag);
    }
    result
}

// src/tests/parse/mbase.c:test_flags0:159-183.
fn base_flags(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"flags:") == ParserError::None);
    require!(base(p).flags == [0; RF_SIZE]);
    require!(parse(p, c"flags:UNIQUE") == ParserError::None);
    require!(parse(p, c"flags:MALE | UNAWARE") == ParserError::None);
    require!(base(p).flags == flags(&[RF_UNIQUE, RF_MALE, RF_UNAWARE]));
    ok!()
}

// src/tests/parse/mbase.c:test_flags_bad0:185-192.
fn base_bad_flag(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"flags:XYZZY") == ParserError::InvalidFlag);
    ok!()
}

// src/tests/parse/mbase.c:test_desc0:194-210.
fn base_desc(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"desc:first") == ParserError::None);
    require!(base(p).text.as_deref() == Some(c"first"));
    require!(parse(p, c"desc: second\xFE") == ParserError::None);
    require!(base(p).text.as_deref() == Some(c"first second\xFE"));
    ok!()
}

// src/tests/parse/mbase.c:test_combined0:212-245.
fn base_combined(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    for line in [
        c"name:second",
        c"glyph:,",
        c"pain:2",
        c"flags:NEVER_MOVE",
        c"flags:HURT_FIRE | NO_SLEEP",
        c"desc:example description",
    ] {
        require!(parse(p, line) == ParserError::None);
    }
    let record = base(p);
    require!(record.name.as_deref() == Some(c"second"));
    require!(record.d_char == i32::from(b','));
    require!(record.pain == Some(MonsterPainId(2)));
    require!(record.flags == flags(&[RF_NEVER_MOVE, RF_HURT_FIRE, RF_NO_SLEEP]));
    require!(record.text.as_deref() == Some(c"example description"));
    ok!()
}

fn base_finish_lookup(_: &mut BaseParser, options: &RunOptions) -> TestResult {
    let mut p = setup_base(options).unwrap();
    for line in [c"name:first", c"name:second", c"name:first"] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let bases = finish_parse_mon_base(p).unwrap();
    require!(lookup_monster_base(&bases, Some(c"first")) == Some(MonsterBaseId(0)));
    require!(lookup_monster_base(&bases, Some(c"second")) == Some(MonsterBaseId(1)));
    require!(lookup_monster_base(&bases, Some(c"FIRST")).is_none());
    require!(lookup_monster_base(&bases, Some(c"missing")).is_none());
    require!(bases[0].next == Some(MonsterBaseId(1)) && bases[2].next.is_none());
    ok!()
}

fn main() -> ExitCode {
    let pain = suite_main(
        "parse/pain",
        setup_pain,
        teardown_pain,
        &[
            TestCase {
                name: "missing_record_header",
                function: pain_missing_header,
            },
            TestCase {
                name: "type0",
                function: pain_type,
            },
            TestCase {
                name: "message0",
                function: pain_message,
            },
            TestCase {
                name: "message_bad0",
                function: pain_bad_message,
            },
            TestCase {
                name: "finish_order",
                function: pain_finish,
            },
        ],
    );
    let bases = suite_main(
        "parse/mbase",
        setup_base,
        teardown_base,
        &[
            TestCase {
                name: "missing_record_header0",
                function: base_missing_header,
            },
            TestCase {
                name: "name0",
                function: base_name,
            },
            TestCase {
                name: "glyph0",
                function: base_glyph,
            },
            TestCase {
                name: "pain0",
                function: base_pain,
            },
            TestCase {
                name: "pain_bad0",
                function: base_bad_pain,
            },
            TestCase {
                name: "flags0",
                function: base_flags,
            },
            TestCase {
                name: "flags_bad0",
                function: base_bad_flag,
            },
            TestCase {
                name: "desc0",
                function: base_desc,
            },
            TestCase {
                name: "combined0",
                function: base_combined,
            },
            TestCase {
                name: "finish_lookup",
                function: base_finish_lookup,
            },
        ],
    );
    if pain == ExitCode::SUCCESS && bases == ExitCode::SUCCESS {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
