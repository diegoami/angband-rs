//! Port of `src/tests/parse/parse.c:1-633` at the pin.

#[path = "../common/mod.rs"]
mod common;

use angband::base::util::{Log, Quit, TextHooks};
use angband::data::parser::*;
use angband::types::misc::RandomValue;
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;

#[derive(Default)]
struct Private {
    was_ok: i32,
    roll: RandomValue,
}

type State = Parser<Private>;

struct TestLog;
impl Log for TestLog {}

fn setup(_: &RunOptions) -> Result<State, String> {
    Ok(parser_new())
}

fn teardown(p: &mut State) -> Result<(), String> {
    parser_destroy(std::mem::replace(p, parser_new()));
    Ok(())
}

fn parse(p: &mut State, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn test_priv(p: &mut State, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).is_none());
    parser_setpriv(
        p,
        Some(Private {
            was_ok: 0x42,
            ..Private::default()
        }),
    );
    eq!(parser_priv(p).unwrap().was_ok, 0x42i32);
    ok!()
}

macro_rules! registration {
    ($fn:ident, $spec:literal, $result:expr) => {
        fn $fn(p: &mut State, _: &RunOptions) -> TestResult {
            eq!(parser_reg(p, $spec, ignored), $result);
            ok!()
        }
    };
}

registration!(test_reg0, c"", -22i32);
registration!(test_reg1, c" ", -22i32);
registration!(test_reg2, c"abc int", -22i32);
registration!(test_reg3, c"abc notype name", -22i32);
registration!(test_reg4, c"abc int a ?int b int c", -22i32);
registration!(test_reg5, c"abc str foo int bar", -22i32);
registration!(test_reg_int, c"test-reg-int int foo", 0i32);
registration!(test_reg_sym, c"test-reg-sym sym bar", 0i32);
registration!(test_reg_str, c"test-reg-str str baz", 0i32);

macro_rules! line_case {
    ($fn:ident, $line:literal, $expected:path) => {
        fn $fn(p: &mut State, _: &RunOptions) -> TestResult {
            require!(parse(p, $line) == $expected);
            ok!()
        }
    };
}

line_case!(test_blank, c"", ParserError::None);
line_case!(test_spaces, c"   ", ParserError::None);
line_case!(test_comment0, c"# foo", ParserError::None);
line_case!(test_comment1, c"  # bar", ParserError::None);
line_case!(test_baddir, c"test-baddir", ParserError::UndefinedDirective);

macro_rules! syntax_case {
    ($fn:ident, $spec:literal, $input:literal, $error:path, $line:expr) => {
        fn $fn(p: &mut State, _: &RunOptions) -> TestResult {
            eq!(parser_reg(p, $spec, ignored), 0i32);
            require!(parse(p, $input) == $error);
            let mut state = ParserState::default();
            require!(parser_getstate(p, &mut state));
            eq!(state.line, $line);
            eq!(state.column, 2u32);
            ok!()
        }
    };
}

syntax_case!(
    test_syntax0,
    c"test-syntax0 str s0",
    c"test-syntax0",
    ParserError::MissingField,
    5u32
);
syntax_case!(
    test_syntax1,
    c"test-syntax1 int i0",
    c"test-syntax1:a",
    ParserError::NotNumber,
    6u32
);
syntax_case!(
    test_syntax2,
    c"test-syntax2 int i0 sym s1",
    c"test-syntax2::test",
    ParserError::NotNumber,
    7u32
);

fn check_registered(
    p: &mut State,
    spec: &CStr,
    line: &CStr,
    hook: ParserHook<Private>,
) -> TestResult {
    eq!(parser_reg(p, spec, hook), 0i32);
    parser_setpriv(p, Some(Private::default()));
    require!(parse(p, line) == ParserError::None);
    eq!(parser_priv(p).unwrap().was_ok, 1i32);
    ok!()
}

fn mark(p: &mut State, checked: bool) -> ParserError {
    if !checked {
        return ParserError::Generic;
    }
    parser_priv(p).unwrap().was_ok = 1;
    ParserError::None
}

fn test_sym0(p: &mut State, _: &RunOptions) -> TestResult {
    check_registered(p, c"test-sym0 sym foo", c"test-sym0:bar", |p, log| {
        let checked = parser_getsym(p, log, c"foo")? == c"bar";
        Ok(mark(p, checked))
    })
}

fn test_sym1(p: &mut State, _: &RunOptions) -> TestResult {
    check_registered(
        p,
        c"test-sym1 sym foo sym baz",
        c"test-sym1:bar:quxx",
        |p, log| {
            let first = parser_getsym(p, log, c"foo")?;
            let second = parser_getsym(p, log, c"baz")?;
            let checked = first == c"bar" && second == c"quxx";
            Ok(mark(p, checked))
        },
    )
}

fn test_int0(p: &mut State, _: &RunOptions) -> TestResult {
    check_registered(
        p,
        c"test-int0 int i0 int i1",
        c"test-int0:42:81",
        |p, log| {
            let first = parser_getint(p, log, c"i0")?;
            let second = parser_getint(p, log, c"i1")?;
            parser_priv(p).unwrap().was_ok = i32::from(first == 42 && second == 81);
            Ok(ParserError::None)
        },
    )
}

fn test_int1(p: &mut State, _: &RunOptions) -> TestResult {
    check_registered(p, c"test-int1 int i0", c"test-int1:-3", |p, log| {
        let value = parser_getint(p, log, c"i0")?;
        parser_priv(p).unwrap().was_ok = i32::from(value == -3);
        Ok(ParserError::None)
    })
}

fn test_str0(p: &mut State, _: &RunOptions) -> TestResult {
    check_registered(
        p,
        c"test-str0 str s0",
        c"test-str0:foo:bar:baz quxx...",
        |p, log| {
            let checked = parser_getstr(p, log, c"s0")? == c"foo:bar:baz quxx...";
            Ok(mark(p, checked))
        },
    )
}

fn record_roll(p: &mut State, log: &mut dyn Log) -> Result<ParserError, Quit> {
    let value = parser_getrand(p, log, c"r0")?;
    parser_priv(p).unwrap().roll = value;
    Ok(ParserError::None)
}

fn test_rand0(p: &mut State, _: &RunOptions) -> TestResult {
    let cases = [
        (c"test-rand0:2d3", [0, 2, 3, 0]),
        (c"test-rand0:7", [7, 0, 0, 0]),
        (c"test-rand0:d8", [0, 1, 8, 0]),
        (c"test-rand0:M9", [0, 0, 0, 9]),
        (c"test-rand0:3+d10", [3, 1, 10, 0]),
        (c"test-rand0:6+M4", [6, 0, 0, 4]),
        (c"test-rand0:d8M2", [0, 1, 8, 2]),
        (c"test-rand0:4d6M3", [0, 4, 6, 3]),
        (c"test-rand0:9+2d12", [9, 2, 12, 0]),
        (c"test-rand0:7+d2M4", [7, 1, 2, 4]),
        (c"test-rand0:5+3d20M1", [5, 3, 20, 1]),
        (c"test-rand0:-10+4d8M2", [-48, 4, 8, 2]),
    ];
    eq!(parser_reg(p, c"test-rand0 rand r0", record_roll), 0i32);
    parser_setpriv(p, Some(Private::default()));
    for (line, [base, dice, sides, m_bonus]) in cases {
        require!(parse(p, line) == ParserError::None);
        let value = parser_priv(p).unwrap().roll;
        eq!(value.base, base);
        eq!(value.dice, dice);
        eq!(value.sides, sides);
        eq!(value.m_bonus, m_bonus);
    }
    ok!()
}

fn test_rand1(p: &mut State, _: &RunOptions) -> TestResult {
    check_registered(
        p,
        c"test-rand1 rand r0 rand r1",
        c"test-rand1:2d3:4d5",
        |p, log| {
            let v = parser_getrand(p, log, c"r0")?;
            let u = parser_getrand(p, log, c"r1")?;
            Ok(mark(
                p,
                v.dice == 2 && v.sides == 3 && u.dice == 4 && u.sides == 5,
            ))
        },
    )
}

fn test_rand_bad0(p: &mut State, _: &RunOptions) -> TestResult {
    eq!(parser_reg(p, c"test-rand-bad0 rand r0", record_roll), 0i32);
    parser_setpriv(p, Some(Private::default()));
    for line in [
        c"test-rand-bad0: ",
        c"test-rand-bad0:a",
        c"test-rand-bad0:ad10",
        c"test-rand-bad0:8dc",
        c"test-rand-bad0:Ma",
        c"test-rand-bad0:829683929682968396829683928",
        c"test-rand-bad0:8+1924726926926829462782936363d1",
        c"test-rand-bad0:5d2938626926810682748296287296823962",
        c"test-rand-bad0:M728468357283683793784367389463839483373",
        c"test-rand-bad0:8-3d7M4",
        c"test-rand-bad0:8+-3d4",
        c"test-rand-bad0:8+7d-6",
        c"test-rand-bad0:8+3d6M-1",
        c"test-rand-bad0:8+4d",
        c"test-rand-bad0:10+M",
        c"test-rand-bad0:8dM1",
        c"test-rand-bad0:8M3",
        c"test-rand-bad0:8+Md3",
        c"test-rand-bad0:8+7d4M3+8",
    ] {
        require!(parse(p, line) == ParserError::NotRandom);
    }
    ok!()
}

fn test_opt0(p: &mut State, _: &RunOptions) -> TestResult {
    let hook: ParserHook<Private> = |p, log| {
        if parser_getsym(p, log, c"s0")? != c"foo" {
            return Ok(ParserError::Generic);
        }
        let present = parser_hasval(p, c"s1") && parser_getsym(p, log, c"s1")? == c"bar";
        parser_priv(p).unwrap().was_ok = 1 + i32::from(present);
        Ok(ParserError::None)
    };
    eq!(parser_reg(p, c"test-opt0 sym s0 ?sym s1", hook), 0i32);
    parser_setpriv(p, Some(Private::default()));
    require!(parse(p, c"test-opt0:foo") == ParserError::None);
    eq!(parser_priv(p).unwrap().was_ok, 1i32);
    require!(parser_hasval(p, c"s0"));
    require!(!parser_hasval(p, c"s1"));
    require!(parse(p, c"test-opt0:foo:bar") == ParserError::None);
    eq!(parser_priv(p).unwrap().was_ok, 2i32);
    require!(parser_hasval(p, c"s0"));
    require!(parser_hasval(p, c"s1"));
    ok!()
}

fn test_uint0(p: &mut State, _: &RunOptions) -> TestResult {
    check_registered(p, c"test-uint0 uint u0", c"test-uint0:42", |p, log| {
        let checked = parser_getuint(p, log, c"u0")? == 42;
        Ok(mark(p, checked))
    })
}

fn test_uint1(p: &mut State, _: &RunOptions) -> TestResult {
    eq!(parser_reg(p, c"test-uint1 uint u0", ignored), 0i32);
    require!(parse(p, c"test-uint1:-2") == ParserError::NotNumber);
    ok!()
}

fn test_char0(p: &mut State, _: &RunOptions) -> TestResult {
    check_registered(p, c"test-char0 char c", c"test-char0:C", |p, log| {
        let checked = parser_getchar(p, log, c"c")? == i32::from(b'C');
        Ok(mark(p, checked))
    })?;
    require!(parse(p, c"test-char0:CC") == ParserError::FieldTooLong);
    ok!()
}

fn test_char1(p: &mut State, _: &RunOptions) -> TestResult {
    check_registered(
        p,
        c"test-char1 char c0 int i0 char c1 str s",
        c"test-char1:::34:::lala",
        |p, log| {
            let c0 = parser_getchar(p, log, c"c0")?;
            let c1 = parser_getchar(p, log, c"c1")?;
            let int = parser_getint(p, log, c"i0")?;
            let text = parser_getstr(p, log, c"s")?;
            let checked =
                c0 == i32::from(b':') && c1 == i32::from(b':') && int == 34 && text == c"lala";
            Ok(mark(p, checked))
        },
    )
}

fn test_char2(p: &mut State, _: &RunOptions) -> TestResult {
    check_registered(
        p,
        c"test-char2 char c int i",
        c"test-char2:£:3",
        |p, log| {
            let c = parser_getchar(p, log, c"c")?;
            let i = parser_getint(p, log, c"i")?;
            let checked = c == '£' as i32 && i == 3;
            Ok(mark(p, checked))
        },
    )?;
    require!(parse(p, c"test-char2:££:3") == ParserError::FieldTooLong);
    require!(parse(p, c"test-char2:0x81:3") == ParserError::FieldTooLong);
    for bytes in [
        &b"test-char2:\xE1\xA0:3\0"[..],
        &b"test-char2:\xC0\xBF:3\0"[..],
        &b"test-char2:\xED\xA3:3\0"[..],
    ] {
        require!(parse(p, CStr::from_bytes_with_nul(bytes).unwrap()) == ParserError::NotUtf8);
    }
    let out_of_range = c"test-char2:\xF4\x91\x80\x80:3";
    let result = parse(p, out_of_range);
    require!(matches!(
        result,
        ParserError::NotUtf8 | ParserError::Generic
    ));
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "parse/parser",
        setup,
        teardown,
        &[
            TestCase {
                name: "priv",
                function: test_priv,
            },
            TestCase {
                name: "reg0",
                function: test_reg0,
            },
            TestCase {
                name: "reg1",
                function: test_reg1,
            },
            TestCase {
                name: "reg2",
                function: test_reg2,
            },
            TestCase {
                name: "reg3",
                function: test_reg3,
            },
            TestCase {
                name: "reg4",
                function: test_reg4,
            },
            TestCase {
                name: "reg5",
                function: test_reg5,
            },
            TestCase {
                name: "reg-int",
                function: test_reg_int,
            },
            TestCase {
                name: "reg-sym",
                function: test_reg_sym,
            },
            TestCase {
                name: "reg-str",
                function: test_reg_str,
            },
            TestCase {
                name: "blank",
                function: test_blank,
            },
            TestCase {
                name: "spaces",
                function: test_spaces,
            },
            TestCase {
                name: "comment0",
                function: test_comment0,
            },
            TestCase {
                name: "comment1",
                function: test_comment1,
            },
            TestCase {
                name: "syntax0",
                function: test_syntax0,
            },
            TestCase {
                name: "syntax1",
                function: test_syntax1,
            },
            TestCase {
                name: "syntax2",
                function: test_syntax2,
            },
            TestCase {
                name: "sym0",
                function: test_sym0,
            },
            TestCase {
                name: "sym1",
                function: test_sym1,
            },
            TestCase {
                name: "int0",
                function: test_int0,
            },
            TestCase {
                name: "int1",
                function: test_int1,
            },
            TestCase {
                name: "str0",
                function: test_str0,
            },
            TestCase {
                name: "rand0",
                function: test_rand0,
            },
            TestCase {
                name: "rand1",
                function: test_rand1,
            },
            TestCase {
                name: "rand_bad0",
                function: test_rand_bad0,
            },
            TestCase {
                name: "opt0",
                function: test_opt0,
            },
            TestCase {
                name: "uint0",
                function: test_uint0,
            },
            TestCase {
                name: "uint1",
                function: test_uint1,
            },
            TestCase {
                name: "char0",
                function: test_char0,
            },
            TestCase {
                name: "char1",
                function: test_char1,
            },
            TestCase {
                name: "char2",
                function: test_char2,
            },
            TestCase {
                name: "baddir",
                function: test_baddir,
            },
        ],
    )
}
