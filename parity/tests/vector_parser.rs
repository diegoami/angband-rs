use std::ffi::{CStr, CString};
use std::path::Path;

use angband::base::util::{Log, Quit, TextHooks};
use angband::data::{datafile::*, parser::*};
use angband::types::misc::RandomValue;
use angband::types::state::{EventBus, Messages};
use angband_parity::json::JsonValue;
use angband_parity::reference::VectorFile;

struct TestLog;
impl Log for TestLog {}

fn load(filename: &str) -> VectorFile {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("reference/data")
        .join(filename);
    VectorFile::load(&path).unwrap()
}

fn string<'a>(case: &'a JsonValue, field: &str) -> &'a str {
    case.get(field).and_then(JsonValue::as_str).unwrap()
}

fn number(case: &JsonValue, field: &str) -> i32 {
    let Some(JsonValue::Number(value)) = case.get(field) else {
        panic!("missing numeric field {field}");
    };
    value.parse().unwrap()
}

fn check_number(case: &JsonValue, field: &str, observed: i32) {
    assert_eq!(
        observed,
        number(case, field),
        "{}: {field}",
        string(case, "name")
    );
}

fn check_roll(case: &JsonValue, field: &str, observed: RandomValue) {
    let expected = case.get(field).unwrap();
    for (name, value) in [
        ("base", observed.base),
        ("dice", observed.dice),
        ("sides", observed.sides),
        ("m_bonus", observed.m_bonus),
    ] {
        assert_eq!(
            value,
            number(expected, name),
            "{}: {field}.{name}",
            string(case, "name")
        );
    }
}

struct Observed {
    signed: i32,
    unsigned: u32,
    symbol: CString,
    roll: RandomValue,
    glyph: i32,
    text: Option<CString>,
}

fn record_values(p: &mut Parser<Observed>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    let text = if parser_hasval(p, c"text") {
        Some(parser_getstr(p, log, c"text")?.to_owned())
    } else {
        None
    };
    let observed = Observed {
        signed: parser_getint(p, log, c"signed")?,
        unsigned: parser_getuint(p, log, c"unsigned")?,
        symbol: parser_getsym(p, log, c"symbol")?.to_owned(),
        roll: parser_getrand(p, log, c"roll")?,
        glyph: parser_getchar(p, log, c"glyph")?,
        text,
    };
    parser_setpriv(p, Some(observed));
    Ok(ParserError::None)
}

fn check_text(case: &JsonValue, key: &str, observed: Option<&CStr>) {
    let expected = case.get(key).unwrap().as_str();
    assert_eq!(
        observed.map(|s| s.to_str().unwrap()),
        expected,
        "{}: {key}",
        string(case, "name")
    );
}

#[test]
fn parser_replays_every_c_vector_case() {
    let vector = load("vec-parser.json");
    assert_eq!(vector.name, "vec-parser");
    assert_eq!(vector.case_count, 76);
    let mut p = parser_new();
    let mut state = ParserState::default();
    let mut log = TestLog;
    let text = TextHooks::default();
    let cases = vector.value.get("cases").unwrap().as_array().unwrap();
    let spec = CString::new(string(&cases[0], "spec")).unwrap();
    assert_eq!(parser_reg(&mut p, &spec, record_values), 0);
    let mut error_code = 0;
    for case in cases {
        if case.get("error_code").is_some() {
            check_number(case, "error_code", error_code);
            check_text(case, "message", parser_error_message(error_code));
            error_code += 1;
            continue;
        }
        assert_eq!(string(case, "spec").as_bytes(), spec.as_bytes());
        let line = CString::new(string(case, "line_text")).unwrap();
        parser_setpriv(&mut p, None);
        let result = parser_parse(&mut p, &line, &text, &mut log).unwrap();
        parser_getstate(&p, &mut state);
        check_number(case, "result", result as i32);
        check_number(case, "state_error", state.error as i32);
        check_number(case, "line", state.line as i32);
        check_number(case, "column", state.column as i32);
        check_text(case, "detail", Some(&state.message));
        if let Some(value) = parser_priv(&mut p) {
            check_number(case, "signed", value.signed);
            check_number(case, "unsigned", value.unsigned as i32);
            check_text(case, "symbol", Some(&value.symbol));
            check_roll(case, "roll", value.roll);
            check_number(case, "glyph", value.glyph);
            check_text(case, "text", value.text.as_deref());
        } else {
            assert!(
                case.get("signed").is_none(),
                "hook not reached for {}",
                string(case, "name")
            );
        }
    }
    assert_eq!(error_code, 65);
    assert!(parser_error_message(error_code).is_none());
}

#[test]
fn datafile_replays_every_c_vector_case() {
    let vector = load("vec-datafile.json");
    assert_eq!(vector.name, "vec-datafile");
    assert_eq!(vector.case_count, 21);
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let types = [Some(c"FIRE"), Some(c"COLD"), None];
    let flags = [None, Some(c"FIRE"), Some(c"COLD"), None];
    for case in vector.value.get("cases").unwrap().as_array().unwrap() {
        let input = CString::new(string(case, "input")).unwrap();
        let other = case
            .get("argument")
            .and_then(JsonValue::as_str)
            .map(|s| CString::new(s).unwrap());
        let mut value = 111;
        let mut index = 222;
        let result = match string(case, "helper") {
            "grab_rand_value" => {
                let mut rolls = [
                    RandomValue {
                        base: 1,
                        dice: 2,
                        sides: 3,
                        m_bonus: 4,
                    },
                    RandomValue {
                        base: 5,
                        dice: 6,
                        sides: 7,
                        m_bonus: 8,
                    },
                ];
                let result = grab_rand_value(&mut rolls, &types, &input);
                check_roll(case, "fire", rolls[0]);
                check_roll(case, "cold", rolls[1]);
                result
            }
            "grab_int_value" => {
                let mut values = [11, 22];
                let result = grab_int_value(&mut values, &types, &input);
                check_number(case, "fire", values[0]);
                check_number(case, "cold", values[1]);
                result
            }
            "grab_int_range" => {
                let result = grab_int_range(&mut value, &mut index, &input, other.as_deref());
                check_number(case, "lo", value);
                check_number(case, "hi", index);
                result
            }
            "grab_index_and_int" => {
                let result = grab_index_and_int(
                    &mut value,
                    &mut index,
                    &types,
                    other.as_deref().unwrap(),
                    &input,
                );
                check_number(case, "value", value);
                check_number(case, "index", index);
                result
            }
            "grab_base_and_int" => {
                let mut base = None;
                let result = grab_base_and_int(&mut value, &mut base, &input);
                check_number(case, "value", value);
                check_text(case, "base", base.as_deref());
                result
            }
            "grab_name" => {
                let result = grab_name(
                    &mut messages,
                    &mut events,
                    other.as_deref().unwrap(),
                    &input,
                    &[c"FIRE", c"COLD"],
                    2,
                    &mut index,
                );
                check_number(case, "index", index);
                result
            }
            "lookup_grab_remove_flag" => {
                let mut bits = [0];
                check_number(case, "index", lookup_flag(&flags, &input));
                let result = grab_flag(&mut bits, 1, &flags, &input);
                check_number(case, "after_grab", i32::from(bits[0]));
                check_number(
                    case,
                    "remove_result",
                    remove_flag(&mut bits, 1, &flags, &input) as i32,
                );
                check_number(case, "after_remove", i32::from(bits[0]));
                result
            }
            helper => panic!("unknown C vector helper {helper}"),
        };
        check_number(case, "result", result as i32);
    }
}

mod common;

#[test]
fn datafile_prefers_user_input_and_preserves_the_first_error() {
    use angband::base::file::StdHost;
    use std::fs;
    use std::os::unix::ffi::OsStrExt;

    struct RecordedLog(Vec<CString>);
    impl Log for RecordedLog {
        fn plog_aux(&mut self, text: &CStr) -> bool {
            self.0.push(text.to_owned());
            true
        }
    }

    fn parser() -> Parser<i32> {
        let mut p = parser_new();
        parser_setpriv(&mut p, Some(0));
        assert_eq!(
            parser_reg(&mut p, c"entry int value", |p, log| {
                let count = parser_getint(p, log, c"value")?;
                *parser_priv(p).unwrap() += count;
                Ok(ParserError::None)
            }),
            0
        );
        p
    }

    let root = common::TempDir::new("parse-user-file");
    let user = root.path().join("user");
    let game = root.path().join("gamedata");
    fs::create_dir(&user).unwrap();
    fs::create_dir(&game).unwrap();
    fs::write(game.join("vector.txt"), b"entry:7\n").unwrap();
    fs::write(user.join("vector.txt"), b"entry:bad\nwrong:99\nentry:4\n").unwrap();

    let user_dir = CString::new(user.as_os_str().as_bytes()).unwrap();
    let gamedata_dir = CString::new(game.as_os_str().as_bytes()).unwrap();
    let mut host = StdHost;
    let text = TextHooks::default();
    let mut log = RecordedLog(Vec::new());
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: &gamedata_dir,
        text: &text,
        host: &mut host,
        log: &mut log,
        error_limit: 2,
    };
    let mut custom = parser();
    assert_eq!(
        parse_file(&mut custom, &mut context, c"vector").unwrap(),
        ParserError::NotNumber
    );
    let mut first = ParserState::default();
    assert!(parser_getstate(&custom, &mut first));
    assert_eq!(
        (first.error, first.line, first.column),
        (ParserError::NotNumber, 1, 2)
    );
    assert_eq!(first.message.as_c_str(), c"value");
    assert_eq!(parser_priv(&mut custom).copied(), Some(0));

    fs::remove_file(user.join("vector.txt")).unwrap();
    let mut fallback = parser();
    assert_eq!(
        parse_file(&mut fallback, &mut context, c"vector").unwrap(),
        ParserError::None
    );
    assert_eq!(parser_priv(&mut fallback).copied(), Some(7));
    assert_eq!(
        parse_file_quit_not_found(&mut fallback, &mut context, c"missing"),
        Err(Quit::Fatal(c"Cannot open 'missing.txt'".to_owned()))
    );
    assert_eq!(log.0.len(), 3);
    assert!(log.0[0]
        .to_bytes()
        .ends_with(b"vector.txt line 1 column 2: value: not a number"));
    assert!(log.0[1]
        .to_bytes()
        .ends_with(b"vector.txt line 2 column 1: wrong: undefined directive"));
    assert_eq!(log.0[2].as_c_str(), c"Cannot open 'missing.txt'");
}
