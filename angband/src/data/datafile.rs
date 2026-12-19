#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::parser::{Parser, ParserError};
use crate::base::file::Host;
use crate::base::util::{Log, Quit, TextHooks};
use crate::types::misc::{Bitflag, Errr, RandomValue};
use crate::types::state::{EventBus, Messages};
use std::ffi::{CStr, CString};

/// File locations, host hooks and parse limits supplied by the caller.
pub struct FileParserContext<'a> {
    pub user_dir: &'a CStr,
    pub gamedata_dir: &'a CStr,
    pub text: &'a TextHooks,
    pub host: &'a mut dyn Host,
    pub log: &'a mut dyn Log,
    pub error_limit: i32,
}

/// The init, run, finish and cleanup callbacks in src/datafile.h:25-31.
/// A successful finish transfers the loaded data to the caller.
pub struct FileParser<T = (), O = ()> {
    pub name: &'static CStr,
    pub init: fn() -> Option<Parser<T>>,
    pub run: fn(&mut Parser<T>, &mut FileParserContext<'_>) -> Result<ParserError, Quit>,
    pub finish: fn(Parser<T>) -> Result<O, Errr>,
    pub cleanup: fn(&mut O),
}

/// The file driver returns the C error code or propagates a requested exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileParseError {
    Parse(Errr),
    Quit(Quit),
}

// Owned API signatures. T3.2 supplies the datafile behavior.

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Angband datafile parsing routines
/// ------------------------------------------------------------------------
/// Rust ownership signature.
/// Port of `src/datafile.c:run_parser:45-61`.
pub fn run_parser<T, O>(
    fp: &FileParser<T, O>,
    context: &mut FileParserContext<'_>,
) -> Result<O, FileParseError> {
    todo!()
}
/// The basic file parsing function.  Attempt to load filename through
/// parser and perform a quit if the file is not found.
///
/// \return PARSE_ERROR_NONE if no errors occurred.  Otherwise, return the
/// PARSE_ERROR_* constant for the first error detected.  In that case,
/// calling parser_getstate() will return the context of that error.
/// Rust ownership signature.
/// Port of `src/datafile.c:parse_file_quit_not_found:71-78`.
pub fn parse_file_quit_not_found<T>(
    p: &mut Parser<T>,
    context: &mut FileParserContext<'_>,
    filename: &CStr,
) -> Result<ParserError, Quit> {
    todo!()
}
/// The basic file parsing function.
///
/// \return PARSE_ERROR_NONE if no errors occurred.  Otherwise, return the
/// PARSE_ERROR_* constant for the first error detected.  In that case,
/// calling parser_getstate() will return the context of that error.
/// Rust ownership signature.
/// Port of `src/datafile.c:parse_file:87-142`.
pub fn parse_file<T>(
    p: &mut Parser<T>,
    context: &mut FileParserContext<'_>,
    filename: &CStr,
) -> Result<ParserError, Quit> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/datafile.c:cleanup_parser:144-147`.
pub fn cleanup_parser<T, O>(fp: &FileParser<T, O>, data: &mut O) {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/datafile.c:lookup_flag:149-159`.
pub fn lookup_flag(flag_table: &[Option<&CStr>], flag_name: &CStr) -> i32 {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/datafile.c:code_index_in_array:161-173`.
pub fn code_index_in_array(code_name: &[Option<&CStr>], code: &CStr) -> i32 {
    todo!()
}
/// Get the random value argument from a value expression and put it into the
/// appropriate place in an array
/// \param value the target array of values
/// \param value_type the possible value strings
/// \param name_and_value the value expression being matched
/// \return 0 if successful, otherwise an error value
/// Rust ownership signature.
/// Port of `src/datafile.c:grab_rand_value:245-277`.
pub fn grab_rand_value(
    value: &mut [RandomValue],
    value_type: &[Option<&CStr>],
    name_and_value: &CStr,
) -> ParserError {
    todo!()
}
/// Get the integer argument from a value expression and put it into the
/// appropriate place in an array
/// \param value the target array of integers
/// \param value_type the possible value strings
/// \param name_and_value the value expression being matched
/// \return 0 if successful, otherwise an error value
/// Rust ownership signature.
/// Port of `src/datafile.c:grab_int_value:287-308`.
pub fn grab_int_value(
    value: &mut [i32],
    value_type: &[Option<&CStr>],
    name_and_value: &CStr,
) -> ParserError {
    todo!()
}
/// Parse a string expected to be of the form "<int><whitespace>
/// <optional fixed string><whitespace><int>".
///
/// \param lo will be dereferenced and set to the first integer in the string
/// if the return value is PARSE_ERROR_NONE.
/// \param hi will be dereferenced and set to the second integer in the string
/// if the return value is PARSE_ERROR_NONE.
/// \param range is the string to parse.
/// \param sep is the optional string separating the two integers.  It may be
/// NULL.  If not NULL, it must neither start nor end with whitespace.
/// \return PARSE_ERROR_NONE if successful, otherwise an error value.
/// Rust ownership signature.
/// Port of `src/datafile.c:grab_int_range:323-362`.
pub fn grab_int_range(lo: &mut i32, hi: &mut i32, range: &CStr, sep: Option<&CStr>) -> ParserError {
    todo!()
}
/// Get the integer argument from a value expression and the index in the
/// value_type array of the suffix used to build the value string
/// \param value the integer value
/// \param index the information on where to put it (eg array index)
/// \param value_type the variable suffix of the possible value strings
/// \param prefix the constant prefix of the possible value strings
/// \param name_and_value the value expression being matched
/// \return 0 if successful, otherwise an error value
/// Rust ownership signature.
/// Port of `src/datafile.c:grab_index_and_int:374-402`.
pub fn grab_index_and_int(
    value: &mut i32,
    index: &mut i32,
    value_type: &[Option<&CStr>],
    prefix: &CStr,
    name_and_value: &CStr,
) -> ParserError {
    todo!()
}
/// Get the integer argument from a slay value expression and the monster base
/// name it is slaying
/// \param value the integer value
/// \param base the monster base name
/// \param name_and_value the value expression being matched
/// \return 0 if successful, otherwise an error value
/// Rust ownership signature.
/// Port of `src/datafile.c:grab_base_and_int:412-433`.
pub fn grab_base_and_int(
    value: &mut i32,
    base: &mut Option<CString>,
    name_and_value: &CStr,
) -> ParserError {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/datafile.c:grab_name:435-453`.
pub fn grab_name(
    messages: &mut Messages,
    event_bus: &mut EventBus,
    from: &CStr,
    what: &CStr,
    list: &[&CStr],
    max: i32,
    num: &mut i32,
) -> ParserError {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/datafile.c:grab_flag:455-463`.
pub fn grab_flag(
    flags: &mut [Bitflag],
    size: usize,
    flag_table: &[Option<&CStr>],
    flag_name: &CStr,
) -> ParserError {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/datafile.c:remove_flag:465-474`.
pub fn remove_flag(
    flags: &mut [Bitflag],
    size: usize,
    flag_table: &[Option<&CStr>],
    flag_name: &CStr,
) -> ParserError {
    todo!()
}
/// Write the flag lines for a set of flags.
/// Port of `src/datafile.c:write_flags:484-532`.
pub fn write_flags(
    fff: Option<&mut crate::base::file::AngFile>,
    intro_text: Option<&std::ffi::CStr>,
    flags: &[crate::types::misc::Bitflag],
    flag_size: i32,
    names: &mut [Option<&std::ffi::CStr>],
) {
    todo!()
}
/// Write value lines for a set of modifiers.
/// Port of `src/datafile.c:write_mods:537-602`.
pub fn write_mods(fff: Option<&mut crate::base::file::AngFile>, values: &[i32]) {
    todo!()
}
/// Write value lines for a set of resistances.
/// Port of `src/datafile.c:write_elements:607-672`.
pub fn write_elements(
    fff: Option<&mut crate::base::file::AngFile>,
    el_info: &[crate::obj::types::ElementInfo],
) {
    todo!()
}
/// Set the prefix to use for the current user when archiving files.
/// \param pfx Is the new prefix to use.  May be NULL which is treated
/// like an empty string.
/// Port of `src/datafile.c:set_archive_user_prefix:679-683`.
pub fn set_archive_user_prefix(
    game_state: &mut crate::types::state::GameState,
    pfx: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Archive a data file from ANGBAND_DIR_USER into ANGBAND_DIR_ARCHIVE
/// Port of `src/datafile.c:file_archive:688-715`.
pub fn file_archive(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    fname: Option<&std::ffi::CStr>,
    append: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Check if an archived randart file for the current seed exists
/// Port of `src/datafile.c:randart_file_exists:720-730`.
pub fn randart_file_exists(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
) -> bool {
    todo!()
}
/// Prepare the randart file for the current seed to be loaded
/// Port of `src/datafile.c:activate_randart_file:735-749`.
pub fn activate_randart_file(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
/// Move the randart file to the archive directory
/// Port of `src/datafile.c:deactivate_randart_file:754-759`.
pub fn deactivate_randart_file(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
