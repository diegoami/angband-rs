#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Angband datafile parsing routines
/// ------------------------------------------------------------------------
/// Port of `src/datafile.c:run_parser:45-61`.
pub fn run_parser(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    fp: Option<&mut crate::types::state::OpaqueFileParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// The basic file parsing function.  Attempt to load filename through
/// parser and perform a quit if the file is not found.
///
/// \return PARSE_ERROR_NONE if no errors occurred.  Otherwise, return the
/// PARSE_ERROR_* constant for the first error detected.  In that case,
/// calling parser_getstate() will return the context of that error.
/// Port of `src/datafile.c:parse_file_quit_not_found:71-78`.
pub fn parse_file_quit_not_found(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
    filename: Option<&std::ffi::CStr>,
) -> crate::types::misc::Errr {
    todo!()
}
/// The basic file parsing function.
///
/// \return PARSE_ERROR_NONE if no errors occurred.  Otherwise, return the
/// PARSE_ERROR_* constant for the first error detected.  In that case,
/// calling parser_getstate() will return the context of that error.
/// Port of `src/datafile.c:parse_file:87-142`.
pub fn parse_file(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
    filename: Option<&std::ffi::CStr>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/datafile.c:cleanup_parser:144-147`.
pub fn cleanup_parser(fp: Option<&mut crate::types::state::OpaqueFileParser>) {
    todo!()
}
/// Port of `src/datafile.c:lookup_flag:149-159`.
pub fn lookup_flag(
    flag_table: Option<&Option<&std::ffi::CStr>>,
    flag_name: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Port of `src/datafile.c:code_index_in_array:161-173`.
pub fn code_index_in_array(
    code_name: Option<&Option<&std::ffi::CStr>>,
    code: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Get the random value argument from a value expression and put it into the
/// appropriate place in an array
/// \param value the target array of values
/// \param value_type the possible value strings
/// \param name_and_value the value expression being matched
/// \return 0 if successful, otherwise an error value
/// Port of `src/datafile.c:grab_rand_value:245-277`.
pub fn grab_rand_value(
    game_state: &mut crate::types::state::GameState,
    value: Option<&mut crate::types::misc::RandomValue>,
    value_type: Option<&Option<&std::ffi::CStr>>,
    name_and_value: Option<&std::ffi::CStr>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Get the integer argument from a value expression and put it into the
/// appropriate place in an array
/// \param value the target array of integers
/// \param value_type the possible value strings
/// \param name_and_value the value expression being matched
/// \return 0 if successful, otherwise an error value
/// Port of `src/datafile.c:grab_int_value:287-308`.
pub fn grab_int_value(
    value: Option<&mut i32>,
    value_type: Option<&Option<&std::ffi::CStr>>,
    name_and_value: Option<&std::ffi::CStr>,
) -> crate::types::misc::Errr {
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
/// Port of `src/datafile.c:grab_int_range:323-362`.
pub fn grab_int_range(
    lo: Option<&mut i32>,
    hi: Option<&mut i32>,
    range: Option<&std::ffi::CStr>,
    sep: Option<&std::ffi::CStr>,
) -> crate::types::misc::Errr {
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
/// Port of `src/datafile.c:grab_index_and_int:374-402`.
pub fn grab_index_and_int(
    value: Option<&mut i32>,
    index: Option<&mut i32>,
    value_type: Option<&Option<&std::ffi::CStr>>,
    prefix: Option<&std::ffi::CStr>,
    name_and_value: Option<&std::ffi::CStr>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Get the integer argument from a slay value expression and the monster base
/// name it is slaying
/// \param value the integer value
/// \param base the monster base name
/// \param name_and_value the value expression being matched
/// \return 0 if successful, otherwise an error value
/// Port of `src/datafile.c:grab_base_and_int:412-433`.
pub fn grab_base_and_int(
    value: Option<&mut i32>,
    base: Option<&mut Option<&mut std::ffi::CStr>>,
    name_and_value: Option<&std::ffi::CStr>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/datafile.c:grab_name:435-453`.
pub fn grab_name(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    from: Option<&std::ffi::CStr>,
    what: Option<&std::ffi::CStr>,
    list: Option<&Option<&std::ffi::CStr>>,
    max: i32,
    num: Option<&mut i32>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/datafile.c:grab_flag:455-463`.
pub fn grab_flag(
    flags: Option<&mut crate::types::misc::Bitflag>,
    size: usize,
    flag_table: Option<&Option<&std::ffi::CStr>>,
    flag_name: Option<&std::ffi::CStr>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/datafile.c:remove_flag:465-474`.
pub fn remove_flag(
    flags: Option<&mut crate::types::misc::Bitflag>,
    size: usize,
    flag_table: Option<&Option<&std::ffi::CStr>>,
    flag_name: Option<&std::ffi::CStr>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Write the flag lines for a set of flags.
/// Port of `src/datafile.c:write_flags:484-532`.
pub fn write_flags(
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
    intro_text: Option<&std::ffi::CStr>,
    flags: Option<&crate::types::misc::Bitflag>,
    flag_size: i32,
    names: Option<&Option<&std::ffi::CStr>>,
) {
    todo!()
}
/// Write value lines for a set of modifiers.
/// Port of `src/datafile.c:write_mods:537-602`.
pub fn write_mods(fff: Option<&mut crate::types::state::OpaqueAngFile>, values: Option<&i32>) {
    todo!()
}
/// Write value lines for a set of resistances.
/// Port of `src/datafile.c:write_elements:607-672`.
pub fn write_elements(
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
    el_info: Option<&crate::obj::types::ElementInfo>,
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
