#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::util::{Log, Quit, TextHooks};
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
}

/// A registered line handler can propagate the result of Angband's quit hook.
pub type ParserHook<T> = fn(&mut Parser<T>, &mut dyn Log) -> Result<ParserError, Quit>;

// Owned API signatures. T3.2 supplies the parser behavior.

// BEGIN GENERATED SIGNATURE STUBS

/// Allocates a new parser.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_new:99-102`.
pub fn parser_new<T>() -> Parser<T> {
    todo!()
}
/// Parses the provided line.
///
/// This runs the first parser hook registered with `p` that matches `line`.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_parse:221-364`.
pub fn parser_parse<T>(
    p: &mut Parser<T>,
    line: &CStr,
    text: &TextHooks,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Gets parser's private data.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_priv:369-371`.
pub fn parser_priv<T>(p: &mut Parser<T>) -> Option<&mut T> {
    todo!()
}
/// Sets parser's private data.
///
/// This is commonly used to store context for stateful parsing.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_setpriv:378-380`.
pub fn parser_setpriv<T>(p: &mut Parser<T>, v: Option<T>) {
    todo!()
}
/// Destroys a parser.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_destroy:417-427`.
pub fn parser_destroy<T>(p: Parser<T>) {
    todo!()
}
/// Registers a parser hook.
///
/// Hooks have the following format:
/// `fmt`  ::= `name` [`type` `name`]* [?`type` `name`]*
/// `type` ::= int | str | sym | rand | char
/// The first `name` is called the directive for this hook. Any other hooks with
/// the same directive are superseded by this hook. It is an error for a
/// mandatory field to follow an optional field. It is an error for any field to
/// follow a field of type `str`, since `str` fields are not delimited and will
/// consume the entire rest of the line.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_reg:501-526`.
pub fn parser_reg<T>(p: &mut Parser<T>, fmt: &CStr, func: ParserHook<T>) -> Errr {
    todo!()
}
/// A placeholder parse hook indicating a value is ignored
/// Rust ownership signature.
/// Port of `src/parser.c:ignored:531-533`.
pub fn ignored<T>(p: &mut Parser<T>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    todo!()
}
/// Returns whether the parser has a value named `name`.
///
/// Used to test for presence of optional values.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_hasval:540-547`.
pub fn parser_hasval<T>(p: &Parser<T>, name: &CStr) -> bool {
    todo!()
}
/// Returns the symbol named `name`. This symbol must exist.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_getsym:563-567`.
pub fn parser_getsym<'a, T>(
    p: &'a Parser<T>,
    log: &mut dyn Log,
    name: &CStr,
) -> Result<&'a CStr, Quit> {
    todo!()
}
/// Returns the integer named `name`. This symbol must exist.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_getint:572-576`.
pub fn parser_getint<T>(p: &Parser<T>, log: &mut dyn Log, name: &CStr) -> Result<i32, Quit> {
    todo!()
}
/// Returns the unsigned integer named `name`. This symbol must exist.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_getuint:581-585`.
pub fn parser_getuint<T>(p: &Parser<T>, log: &mut dyn Log, name: &CStr) -> Result<u32, Quit> {
    todo!()
}
/// Returns the string named `name`. This symbol must exist.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_getstr:590-594`.
pub fn parser_getstr<'a, T>(
    p: &'a Parser<T>,
    log: &mut dyn Log,
    name: &CStr,
) -> Result<&'a CStr, Quit> {
    todo!()
}
/// Returns the random value named `name`. This symbol must exist.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_getrand:599-603`.
pub fn parser_getrand<T>(
    p: &Parser<T>,
    log: &mut dyn Log,
    name: &CStr,
) -> Result<RandomValue, Quit> {
    todo!()
}
/// Returns the character named `name`. This symbol must exist.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_getchar:608-612`.
pub fn parser_getchar<T>(p: &Parser<T>, log: &mut dyn Log, name: &CStr) -> Result<Wchar, Quit> {
    todo!()
}
/// Fills the provided struct with the parser's state, if any. Returns true if
/// the parser is in an error state, and false otherwise.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_getstate:618-624`.
pub fn parser_getstate<T>(p: &Parser<T>, s: &mut ParserState) -> bool {
    todo!()
}
/// Sets the parser's detailed error description and field number.
/// Rust ownership signature.
/// Port of `src/parser.c:parser_setstate:629-635`.
pub fn parser_setstate<T>(p: &mut Parser<T>, ecode: ParserError, line: u32, col: u32, msg: &CStr) {
    todo!()
}
/// Return the maximum number of error messages to display while parsing a file.
///
/// If the maximum is zero, then there is no limit.
/// Rust ownership signature.
/// Port of `src/parser.c:get_parser_error_limit:642-663`.
pub fn get_parser_error_limit(env_limit: Option<&CStr>) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
