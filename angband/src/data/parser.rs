#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Allocates a new parser.
/// Port of `src/parser.c:parser_new:99-102`.
pub fn parser_new<'a>() -> Option<&'a mut crate::types::state::OpaqueParser> {
    todo!()
}
/// Parses the provided line.
///
/// This runs the first parser hook registered with `p` that matches `line`.
/// Port of `src/parser.c:parser_parse:221-364`.
pub fn parser_parse(
    p: Option<&mut crate::types::state::OpaqueParser>,
    line: Option<&std::ffi::CStr>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Gets parser's private data.
/// Port of `src/parser.c:parser_priv:369-371`.
pub fn parser_priv(
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> Option<&mut dyn std::any::Any> {
    todo!()
}
/// Sets parser's private data.
///
/// This is commonly used to store context for stateful parsing.
/// Port of `src/parser.c:parser_setpriv:378-380`.
pub fn parser_setpriv(
    p: Option<&mut crate::types::state::OpaqueParser>,
    v: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Destroys a parser.
/// Port of `src/parser.c:parser_destroy:417-427`.
pub fn parser_destroy(p: Option<&mut crate::types::state::OpaqueParser>) {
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
/// Port of `src/parser.c:parser_reg:501-526`.
pub fn parser_reg(
    p: Option<&mut crate::types::state::OpaqueParser>,
    fmt: Option<&std::ffi::CStr>,
    func: Option<
        &dyn Fn(
            Option<&mut crate::types::state::OpaqueParser>,
        ) -> crate::types::state::OpaqueParserError,
    >,
) -> crate::types::misc::Errr {
    todo!()
}
/// A placeholder parse hook indicating a value is ignored
/// Port of `src/parser.c:ignored:531-533`.
pub fn ignored(
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Returns whether the parser has a value named `name`.
///
/// Used to test for presence of optional values.
/// Port of `src/parser.c:parser_hasval:540-547`.
pub fn parser_hasval(
    p: Option<&mut crate::types::state::OpaqueParser>,
    name: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Returns the symbol named `name`. This symbol must exist.
/// Port of `src/parser.c:parser_getsym:563-567`.
pub fn parser_getsym<'a>(
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::types::state::OpaqueParser>,
    name: Option<&'a std::ffi::CStr>,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Returns the integer named `name`. This symbol must exist.
/// Port of `src/parser.c:parser_getint:572-576`.
pub fn parser_getint(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Returns the unsigned integer named `name`. This symbol must exist.
/// Port of `src/parser.c:parser_getuint:581-585`.
pub fn parser_getuint(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
    name: Option<&std::ffi::CStr>,
) -> u32 {
    todo!()
}
/// Returns the string named `name`. This symbol must exist.
/// Port of `src/parser.c:parser_getstr:590-594`.
pub fn parser_getstr<'a>(
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::types::state::OpaqueParser>,
    name: Option<&'a std::ffi::CStr>,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Returns the random value named `name`. This symbol must exist.
/// Port of `src/parser.c:parser_getrand:599-603`.
pub fn parser_getrand(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
    name: Option<&std::ffi::CStr>,
) -> crate::types::misc::RandomValue {
    todo!()
}
/// Returns the character named `name`. This symbol must exist.
/// Port of `src/parser.c:parser_getchar:608-612`.
pub fn parser_getchar(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
    name: Option<&std::ffi::CStr>,
) -> crate::types::misc::Wchar {
    todo!()
}
/// Fills the provided struct with the parser's state, if any. Returns true if
/// the parser is in an error state, and false otherwise.
/// Port of `src/parser.c:parser_getstate:618-624`.
pub fn parser_getstate(
    p: Option<&mut crate::types::state::OpaqueParser>,
    s: Option<&mut crate::types::state::OpaqueParserState>,
) -> i32 {
    todo!()
}
/// Sets the parser's detailed error description and field number.
/// Port of `src/parser.c:parser_setstate:629-635`.
pub fn parser_setstate(
    p: Option<&mut crate::types::state::OpaqueParser>,
    ecode: crate::types::state::OpaqueParserError,
    line: u32,
    col: u32,
    msg: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Return the maximum number of error messages to display while parsing a file.
///
/// If the maximum is zero, then there is no limit.
/// Port of `src/parser.c:get_parser_error_limit:642-663`.
pub fn get_parser_error_limit(game_state: &mut crate::types::state::GameState) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
