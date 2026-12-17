#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Create a new textblock object and return it.
/// Port of `src/z-textblock.c:textblock_new:57-66`.
pub fn textblock_new<'a>() -> Option<&'a mut crate::types::state::OpaqueTextblock> {
    todo!()
}
/// Free a textblock object.
/// Port of `src/z-textblock.c:textblock_free:71-76`.
pub fn textblock_free(tb: Option<&mut crate::types::state::OpaqueTextblock>) {
    todo!()
}
/// Add a graphics tile to a text block.
/// Port of `src/z-textblock.c:textblock_append_pict:148-154`.
pub fn textblock_append_pict(
    tb: Option<&mut crate::types::state::OpaqueTextblock>,
    attr: u8,
    c: i32,
) {
    todo!()
}
/// Append one textblock to another.
///
/// \param tb is the textblock we are appending to.
/// \param tba is the textblock to append.
/// Port of `src/z-textblock.c:textblock_append_textblock:162-169`.
pub fn textblock_append_textblock(
    tb: Option<&mut crate::types::state::OpaqueTextblock>,
    tba: Option<&crate::types::state::OpaqueTextblock>,
) {
    todo!()
}
/// Add text to a text block, formatted.
/// Port of `src/z-textblock.c:textblock_append:175-183`.
pub fn textblock_append(
    tb: Option<&mut crate::types::state::OpaqueTextblock>,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
/// Add coloured text to a text block, formatted.
/// Port of `src/z-textblock.c:textblock_append_c:188-197`.
pub fn textblock_append_c(
    tb: Option<&mut crate::types::state::OpaqueTextblock>,
    attr: u8,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
/// Return a pointer to the text inputted thus far.
/// Port of `src/z-textblock.c:textblock_text:202-205`.
pub fn textblock_text(
    tb: Option<&mut crate::types::state::OpaqueTextblock>,
) -> Option<&crate::types::misc::Wchar> {
    todo!()
}
/// Return a pointer to the text attrs.
/// Port of `src/z-textblock.c:textblock_attrs:210-213`.
pub fn textblock_attrs(tb: Option<&mut crate::types::state::OpaqueTextblock>) -> Option<&u8> {
    todo!()
}
/// Given a certain width, split a textblock into wrapped lines of text. Trailing
/// empty lines are trimmed.
///
/// \param tb The textblock to wrap.
/// \param line_starts On return, an array (indexed by line number) of character
/// indexes to the text of \c tb where each line begins.
/// \param line_lengths On return, an array (indexed by line number) of line
/// lengths.
/// \param width The maximum permitted width of each line.
/// \return Number of lines in output.
/// Port of `src/z-textblock.c:textblock_calculate_lines:247-325`.
pub fn textblock_calculate_lines(
    tb: Option<&mut crate::types::state::OpaqueTextblock>,
    line_starts: Option<&mut Vec<usize>>,
    line_lengths: Option<&mut Vec<usize>>,
    width: usize,
) -> usize {
    todo!()
}
/// Output a textblock to file.
/// Port of `src/z-textblock.c:textblock_to_file:330-366`.
pub fn textblock_to_file(
    game_state: &crate::types::state::GameState,
    tb: Option<&mut crate::types::state::OpaqueTextblock>,
    f: Option<&mut crate::types::state::OpaqueAngFile>,
    indent: i32,
    wrap_at: i32,
) {
    todo!()
}
/// Write text to the given file and apply line-wrapping.
///
/// Hook function for text_out(). Make sure that text_out_file points
/// to an open text-file.
///
/// Long lines will be wrapped at text_out_wrap, or at column 75 if that
/// is not set; or at a newline character.  Note that punctuation can
/// sometimes be placed one column beyond the wrap limit.
///
/// You must be careful to end all file output with a newline character
/// to "flush" the stored line position.
/// Port of `src/z-textblock.c:text_out_to_file:418-520`.
pub fn text_out_to_file(
    game_state: &mut crate::types::state::GameState,
    a: u8,
    str: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Output text to the screen or to a file depending on the selected
/// text_out hook.
/// Port of `src/z-textblock.c:text_out:527-543`.
pub fn text_out(fmt: Option<&std::ffi::CStr>, args: &[crate::types::state::VariadicArg]) {
    todo!()
}
/// Output text to the screen (in color) or to a file depending on the
/// selected hook.
/// Port of `src/z-textblock.c:text_out_c:550-566`.
pub fn text_out_c(a: u8, fmt: Option<&std::ffi::CStr>, args: &[crate::types::state::VariadicArg]) {
    todo!()
}
/// Output text to the screen or to a file depending on the
/// selected hook.  Takes strings with "embedded formatting",
/// such that something within {red}{/} will be printed in red.
///
/// Note that such formatting will be treated as a "breakpoint"
/// for the printing, so if used within words may lead to part of the
/// word being moved to the next line.
/// Port of `src/z-textblock.c:text_out_e:658-703`.
pub fn text_out_e(
    game_state: &crate::types::state::GameState,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
/// Write a text file from given input.
///
/// \param path the path to write to
/// \param writer the text-writing function
/// Port of `src/z-textblock.c:text_lines_to_file:712-746`.
pub fn text_lines_to_file(
    game_state: &mut crate::types::state::GameState,
    path: Option<&std::ffi::CStr>,
    writer: Option<&dyn Fn(Option<&mut crate::types::state::OpaqueAngFile>)>,
) -> crate::types::misc::Errr {
    todo!()
}
// END GENERATED SIGNATURE STUBS
