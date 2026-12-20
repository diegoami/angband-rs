#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::util::{
    contains_only_space_bytes, quit, text_mbstowcs, utf8_fskip, Log, Quit, TextHooks,
};
use crate::types::misc::{Errr, RandomValue, Wchar};
use std::ffi::{CStr, CString};

/// Error discriminants from src/parser.h:35-41 and src/list-parser-errors.h.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ParserError {
    #[default]
    None,
    BadExpressionString,
    ElementNameMismatch,
    FieldTooLong,
    Generic,
    Internal,
    InvalidAllocation,
    InvalidColor,
    InvalidDice,
    InvalidEffect,
    InvalidExpression,
    InvalidFlag,
    InvalidIdType,
    InvalidItemNumber,
    InvalidIterate,
    InvalidLighting,
    InvalidMessage,
    InvalidMonsterBase,
    InvalidMonster,
    InvalidMonsterRole,
    InvalidObjPropCode,
    InvalidOption,
    InvalidOperation,
    InvalidPlayPropCode,
    InvalidProperty,
    InvalidSlay,
    InvalidSpellFreq,
    InvalidSpellName,
    InvalidSpellStat,
    InvalidSubtype,
    InvalidValue,
    MissingBlowEffType,
    MissingField,
    MissingObjPropType,
    MissingPlayPropType,
    MissingRecordHeader,
    NoArtifactName,
    NoBuilderFound,
    NoFileFound,
    NoKindForEgoType,
    NoKindFound,
    NoRoomFound,
    NonSequentialRecords,
    NotNumber,
    NotRandom,
    NotSpecialArtifact,
    NotUtf8,
    ObsoleteFile,
    OutOfBounds,
    OutOfMemory,
    RepeatedDirective,
    TooFewEntries,
    TooManyEntries,
    UnboundExpression,
    UndefinedDirective,
    UnrecognisedBlow,
    UnrecognisedBrand,
    UnrecognisedSlay,
    UnrecognisedCurse,
    UnrecognisedTrap,
    UnrecognisedTval,
    UnrecognisedSval,
    UnrecognisedParameter,
    VaultTooBig,
    VaultDescWrongLength,
}

/// The owned snapshot of src/parser.h:43-48.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParserState {
    pub error: ParserError,
    pub line: u32,
    pub column: u32,
    pub message: CString,
}

/// Parser-private data is owned by this parser instance (src/parser.c:86-95).
pub struct Parser<T = ()> {
    state: ParserState,
    private: Option<T>,
    hooks: Vec<Hook<T>>,
    values: Vec<(CString, Value)>,
}

/// A registered line handler can propagate the result of Angband's quit hook.
pub type ParserHook<T> = fn(&mut Parser<T>, &mut dyn Log) -> Result<ParserError, Quit>;

/// Game data parser diagnostics from src/list-parser-errors.h.
const ERROR_MESSAGES: [&CStr; 65] = [
    c"(none)",
    c"bad expression string",
    c"element name mismatch",
    c"field too long",
    c"generic error",
    c"internal error",
    c"invalid allocation",
    c"invalid colour",
    c"invalid dice",
    c"invalid effect",
    c"invalid expression",
    c"invalid flag",
    c"invalid object property id type",
    c"invalid item number",
    c"invalid power calculation iterate",
    c"invalid lighting",
    c"invalid message",
    c"invalid monster base",
    c"invalid monster race",
    c"invalid monster group role",
    c"invalid object property code",
    c"invalid option",
    c"invalid power calculation operation",
    c"invalid player property code",
    c"invalid object property type",
    c"invalid slay",
    c"invalid spell frequency",
    c"invalid spell name",
    c"invalid spell stat",
    c"invalid object property subtype",
    c"invalid value",
    c"missing blow effect type",
    c"missing field",
    c"missing object property type",
    c"missing player property type",
    c"missing record header",
    c"artifact name not found",
    c"no builder found",
    c"no file found",
    c"no kind for ego type",
    c"no kind found",
    c"no room found",
    c"non-sequential records",
    c"not a number",
    c"not random",
    c"not a special artifact",
    c"invalid UTF-8 or null",
    c"obsolete file",
    c"out of bounds",
    c"out of memory",
    c"directive used more than once",
    c"too few entries",
    c"too many entries",
    c"unbound expression",
    c"undefined directive",
    c"unrecognized blow",
    c"unrecognized brand",
    c"unrecognized slay",
    c"unrecognized curse",
    c"unrecognized trap",
    c"unrecognized tval",
    c"unrecognized sval",
    c"unrecognized parameter",
    c"vault too big",
    c"bad vault description line length",
];

/// Port of the table in src/datafile.c:34-38, indexed by its numeric code.
pub fn parser_error_message(code: Errr) -> Option<&'static CStr> {
    ERROR_MESSAGES.get(usize::try_from(code).ok()?).copied()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FieldType {
    Int,
    UInt,
    Symbol,
    Text,
    Random,
    Char,
}

struct Spec {
    kind: FieldType,
    name: CString,
    optional: bool,
}

struct Hook<T> {
    directive: CString,
    fields: Vec<Spec>,
    run: ParserHook<T>,
}

enum Value {
    Int(i32),
    UInt(u32),
    Symbol(CString),
    Text(CString),
    Random(RandomValue),
    Char(Wchar),
}

pub(super) fn c_space(byte: u8) -> bool {
    byte.is_ascii_whitespace() || byte == b'\x0b'
}

fn digit(byte: u8) -> Option<u32> {
    char::from(byte).to_digit(16)
}

/// The pinned platform's 64-bit strtol/strtoul scan, including partial reads.
fn magnitude(input: &[u8], radix: u32) -> Option<(Option<u64>, bool, &[u8])> {
    let start = input.iter().position(|&b| !c_space(b))?;
    let mut remaining = &input[start..];
    let negative = remaining[0] == b'-';
    if matches!(remaining[0], b'+' | b'-') {
        remaining = &remaining[1..];
    }
    let radix = if radix != 0 {
        radix
    } else if remaining.starts_with(b"0") {
        if matches!(remaining.get(1), Some(b'x' | b'X'))
            && remaining.get(2).and_then(|&b| digit(b)).is_some()
        {
            remaining = &remaining[2..];
            16
        } else {
            8
        }
    } else {
        10
    };
    let mut consumed = 0;
    let mut value = Some(0u64);
    for &byte in remaining {
        let Some(next) = digit(byte).filter(|&n| n < radix) else {
            break;
        };
        consumed += 1;
        value = value.and_then(|n| {
            n.checked_mul(u64::from(radix))?
                .checked_add(u64::from(next))
        });
    }
    (consumed != 0).then_some((value, negative, &remaining[consumed..]))
}

pub(super) fn parse_long(input: &[u8], radix: u32) -> Option<(i64, &[u8])> {
    let (value, negative, rest) = magnitude(input, radix)?;
    let limit = i64::MAX as u64 + u64::from(negative);
    let value = value.unwrap_or(u64::MAX).min(limit) as i64;
    Some((
        if negative {
            value.wrapping_neg()
        } else {
            value
        },
        rest,
    ))
}

pub(crate) fn parse_ulong(input: &[u8], radix: u32) -> Option<(u64, &[u8])> {
    let (value, negative, rest) = magnitude(input, radix)?;
    let value = match value {
        Some(n) if negative => n.wrapping_neg(),
        Some(n) => n,
        None => u64::MAX,
    };
    Some((value, rest))
}

/// Port of src/parser.c:parse_random:126-214.
fn parse_random(mut input: &[u8]) -> Option<RandomValue> {
    let negative = input.first() == Some(&b'-');
    if negative {
        input = &input[1..];
    }
    let mut values = [0i32; 4];
    let (mut index, mut minimum) = (0, 1);
    loop {
        match input.first() {
            Some(b'd') => {
                if index > 2 {
                    return None;
                }
                if index < 2 {
                    index = 2;
                    values[1] = 1;
                }
                minimum = 3;
                input = &input[1..];
            }
            Some(b'M') => {
                if index == 2 {
                    return None;
                }
                index = 3;
                minimum = 4;
                input = &input[1..];
            }
            _ => {
                let Some((number, rest)) = parse_ulong(input, 10) else {
                    if index < minimum || !contains_only_space_bytes(input) {
                        return None;
                    }
                    break;
                };
                if number > i32::MAX as u64 || input.first() == Some(&b'+') {
                    return None;
                }
                input = rest;
                if index == 0 {
                    match rest.first() {
                        Some(b'd') => index = 1,
                        Some(b'+') => {
                            input = &rest[1..];
                            minimum = 3;
                        }
                        _ => {
                            if !contains_only_space_bytes(rest) {
                                return None;
                            }
                            values[0] = number as i32;
                            break;
                        }
                    }
                } else if index == 4 {
                    return None;
                }
                values[index] = number as i32;
                index += 1;
            }
        }
    }
    let [mut base, dice, sides, m_bonus] = values;
    if negative {
        base = base.wrapping_neg();
        base = base.wrapping_sub(m_bonus);
        base = base.wrapping_sub(dice.wrapping_mul(sides.wrapping_add(1)));
    }
    Some(RandomValue {
        base,
        dice,
        sides,
        m_bonus,
    })
}

fn colon_token<'a>(input: &mut &'a [u8]) -> Option<&'a [u8]> {
    let first = input.iter().position(|&byte| byte != b':')?;
    let data = &input[first..];
    if let Some(end) = data.iter().position(|&b| b == b':') {
        *input = &data[end + 1..];
        Some(&data[..end])
    } else {
        *input = &[];
        Some(data)
    }
}

fn save_error(state: &mut ParserState, error: ParserError, detail: Option<&[u8]>) -> ParserError {
    state.error = error;
    if let Some(bytes) = detail {
        state.message = CString::new(&bytes[..bytes.len().min(1023)]).unwrap();
    }
    error
}

fn read_field(
    kind: FieldType,
    input: &mut &[u8],
    text: &TextHooks,
) -> Result<Option<Value>, ParserError> {
    if kind == FieldType::Text {
        if input.is_empty() {
            return Ok(None);
        }
        let value = CString::new(*input).unwrap();
        *input = &[];
        return Ok(Some(Value::Text(value)));
    }
    if kind == FieldType::Char {
        if input.is_empty() {
            return Ok(None);
        }
        let token = CString::new(*input).unwrap();
        if let Some(offset) = utf8_fskip(token.as_bytes_with_nul(), 0, 1, None) {
            let tail = &input[offset..];
            *input = match tail {
                [b':', rest @ ..] => rest,
                [] => &[],
                _ => return Err(ParserError::FieldTooLong),
            };
        } else {
            *input = &[];
        }
        let mut wide = [0];
        let count = text_mbstowcs(text, Some(&mut wide), &token, 1);
        return if count == 0 || count == usize::MAX {
            Err(ParserError::NotUtf8)
        } else {
            Ok(Some(Value::Char(wide[0])))
        };
    }

    let Some(token) = colon_token(input) else {
        return Ok(None);
    };
    let value = match kind {
        FieldType::Int => Value::Int(parse_long(token, 0).ok_or(ParserError::NotNumber)?.0 as i32),
        FieldType::UInt => {
            if token[0] == b'-' {
                return Err(ParserError::NotNumber);
            }
            Value::UInt(parse_ulong(token, 0).ok_or(ParserError::NotNumber)?.0 as u32)
        }
        FieldType::Symbol => Value::Symbol(CString::new(token).unwrap()),
        FieldType::Random => Value::Random(parse_random(token).ok_or(ParserError::NotRandom)?),
        FieldType::Text | FieldType::Char => unreachable!(),
    };
    Ok(Some(value))
}

/// Port of `src/parser.c:parser_new:99-102`.
pub fn parser_new<T>() -> Parser<T> {
    Parser {
        state: ParserState::default(),
        private: None,
        hooks: Vec::new(),
        values: Vec::new(),
    }
}

/// Port of `src/parser.c:parser_parse:221-364`.
pub fn parser_parse<T>(
    p: &mut Parser<T>,
    line: &CStr,
    text: &TextHooks,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    p.values.clear();
    p.state.line = p.state.line.wrapping_add(1);
    p.state.column = 1;

    let bytes = line.to_bytes();
    let mut input = &bytes[bytes.iter().take_while(|&&b| c_space(b)).count()..];
    if input.is_empty() || input[0] == b'#' {
        return Ok(ParserError::None);
    }
    let Some(directive) = colon_token(&mut input) else {
        return Ok(save_error(&mut p.state, ParserError::MissingField, None));
    };
    let Some(hook) = p
        .hooks
        .iter()
        .rev()
        .find(|h| h.directive.as_bytes() == directive)
    else {
        return Ok(save_error(
            &mut p.state,
            ParserError::UndefinedDirective,
            Some(directive),
        ));
    };

    for spec in &hook.fields {
        p.state.column = p.state.column.wrapping_add(1);
        match read_field(spec.kind, &mut input, text) {
            Ok(Some(value)) => p.values.push((spec.name.clone(), value)),
            Ok(None) if spec.optional => break,
            Ok(None) => {
                return Ok(save_error(
                    &mut p.state,
                    ParserError::MissingField,
                    Some(spec.name.as_bytes()),
                ))
            }
            Err(error) => {
                let name = (error != ParserError::NotUtf8).then_some(spec.name.as_bytes());
                return Ok(save_error(&mut p.state, error, name));
            }
        }
    }
    let run = hook.run;
    p.state.error = run(p, log)?;
    Ok(p.state.error)
}

/// Port of `src/parser.c:parser_priv:369-371`.
pub fn parser_priv<T>(p: &mut Parser<T>) -> Option<&mut T> {
    p.private.as_mut()
}

/// Port of `src/parser.c:parser_setpriv:378-380`.
pub fn parser_setpriv<T>(p: &mut Parser<T>, v: Option<T>) {
    p.private = v;
}

/// Port of `src/parser.c:parser_destroy:417-427`.
pub fn parser_destroy<T>(p: Parser<T>) {
    drop(p);
}

/// Port of src/parser.c:parse_type:382-401 and parse_specs:429-487.
fn parse_specs(fmt: &CStr) -> Option<(CString, Vec<Spec>)> {
    let mut words = fmt
        .to_bytes()
        .split(|&b| b == b' ')
        .filter(|w| !w.is_empty());
    let directive = CString::new(words.next()?).unwrap();
    let mut specs: Vec<Spec> = Vec::new();
    while let Some(word) = words.next() {
        let name = CString::new(words.next()?).unwrap();
        let optional = word[0] == b'?';
        let kind = match word.strip_prefix(b"?").unwrap_or(word) {
            b"int" => FieldType::Int,
            b"uint" => FieldType::UInt,
            b"sym" => FieldType::Symbol,
            b"str" => FieldType::Text,
            b"rand" => FieldType::Random,
            b"char" => FieldType::Char,
            _ => return None,
        };
        if let Some(previous) = specs.last() {
            if previous.kind == FieldType::Text || (previous.optional && !optional) {
                return None;
            }
        }
        specs.push(Spec {
            kind,
            name,
            optional,
        });
    }
    Some((directive, specs))
}

/// Port of `src/parser.c:parser_reg:501-526`.
pub fn parser_reg<T>(p: &mut Parser<T>, fmt: &CStr, func: ParserHook<T>) -> Errr {
    let Some((directive, fields)) = parse_specs(fmt) else {
        return -22; // EINVAL on the pinned platform.
    };
    p.hooks.push(Hook {
        directive,
        fields,
        run: func,
    });
    0
}

/// Port of `src/parser.c:ignored:531-533`.
pub fn ignored<T>(p: &mut Parser<T>, _log: &mut dyn Log) -> Result<ParserError, Quit> {
    Ok(ParserError::None)
}

/// Port of `src/parser.c:parser_hasval:540-547`.
pub fn parser_hasval<T>(p: &Parser<T>, name: &CStr) -> bool {
    p.values.iter().any(|(key, _)| key.as_c_str() == name)
}

/// Port of src/parser.c:parser_getval:549-558.
fn parser_getval<'a, T>(
    p: &'a Parser<T>,
    log: &mut dyn Log,
    name: &CStr,
) -> Result<&'a Value, Quit> {
    if let Some((_, value)) = p.values.iter().find(|(key, _)| key.as_c_str() == name) {
        return Ok(value);
    }
    let mut message = b"parser_getval error: name is ".to_vec();
    message.extend_from_slice(name.to_bytes());
    message.push(b'\n');
    Err(quit(log, Some(&CString::new(message).unwrap())))
}

/// Port of `src/parser.c:parser_getsym:563-567`.
pub fn parser_getsym<'a, T>(
    p: &'a Parser<T>,
    log: &mut dyn Log,
    name: &CStr,
) -> Result<&'a CStr, Quit> {
    let Value::Symbol(value) = parser_getval(p, log, name)? else {
        panic!("expected a parser symbol")
    };
    Ok(value)
}

/// Port of `src/parser.c:parser_getint:572-576`.
pub fn parser_getint<T>(p: &Parser<T>, log: &mut dyn Log, name: &CStr) -> Result<i32, Quit> {
    let Value::Int(value) = parser_getval(p, log, name)? else {
        panic!("expected a parser int")
    };
    Ok(*value)
}

/// Port of `src/parser.c:parser_getuint:581-585`.
pub fn parser_getuint<T>(p: &Parser<T>, log: &mut dyn Log, name: &CStr) -> Result<u32, Quit> {
    let Value::UInt(value) = parser_getval(p, log, name)? else {
        panic!("expected a parser uint")
    };
    Ok(*value)
}

/// Port of `src/parser.c:parser_getstr:590-594`.
pub fn parser_getstr<'a, T>(
    p: &'a Parser<T>,
    log: &mut dyn Log,
    name: &CStr,
) -> Result<&'a CStr, Quit> {
    let Value::Text(value) = parser_getval(p, log, name)? else {
        panic!("expected a parser string")
    };
    Ok(value)
}

/// Port of `src/parser.c:parser_getrand:599-603`.
pub fn parser_getrand<T>(
    p: &Parser<T>,
    log: &mut dyn Log,
    name: &CStr,
) -> Result<RandomValue, Quit> {
    let Value::Random(value) = parser_getval(p, log, name)? else {
        panic!("expected a parser random value")
    };
    Ok(*value)
}

/// Port of `src/parser.c:parser_getchar:608-612`.
pub fn parser_getchar<T>(p: &Parser<T>, log: &mut dyn Log, name: &CStr) -> Result<Wchar, Quit> {
    let Value::Char(value) = parser_getval(p, log, name)? else {
        panic!("expected a parser character")
    };
    Ok(*value)
}

/// Port of `src/parser.c:parser_getstate:618-624`.
pub fn parser_getstate<T>(p: &Parser<T>, s: &mut ParserState) -> bool {
    *s = p.state.clone();
    s.error != ParserError::None
}

/// Port of `src/parser.c:parser_setstate:629-635`.
pub fn parser_setstate<T>(p: &mut Parser<T>, ecode: ParserError, line: u32, col: u32, msg: &CStr) {
    p.state.line = line;
    p.state.column = col;
    save_error(&mut p.state, ecode, Some(msg.to_bytes()));
}

/// Port of `src/parser.c:get_parser_error_limit:642-663`.
pub fn get_parser_error_limit(env_limit: Option<&CStr>) -> i32 {
    const DEFAULT_LIMIT: i32 = 20;
    env_limit
        .and_then(|value| parse_long(value.to_bytes(), 10))
        .filter(|(limit, rest)| *limit >= 0 && rest.is_empty())
        .map_or(DEFAULT_LIMIT, |(limit, _)| {
            limit.min(i64::from(i32::MAX)) as i32
        })
}

#[test]
fn simple_random_value_accepts_only_trailing_space_and_tab() {
    assert!(parse_random(b"\r7 \t").is_some());
    for input in [b"7 \n", b"7 \r", b"7 \x0b", b"7 \x0c"] {
        assert!(parse_random(input).is_none(), "accepted {input:?}");
    }
}

#[test]
fn dice_random_value_accepts_only_trailing_space_and_tab() {
    assert!(parse_random(b"2d6 \t").is_some());
    for input in [b"2d6 \n", b"2d6 \r", b"2d6 \x0b", b"2d6 \x0c"] {
        assert!(parse_random(input).is_none(), "accepted {input:?}");
    }
}
