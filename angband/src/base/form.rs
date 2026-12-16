#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Basic "vararg" format function.
///
/// This function takes a buffer, a max byte count, a format string, and
/// a va_list of arguments to the format string, and uses the format string
/// and the arguments to create a string to the buffer.  The string is
/// derived from the format string and the arguments in the manner of the
/// "sprintf()" function, but with some extra "format" commands.  Note that
/// this function will never use more than the given number of bytes in the
/// buffer, preventing messy invalid memory references.  This function then
/// returns the total number of non-null bytes written into the buffer.
///
/// Method: Let "str" be the (unlimited) created string, and let "len" be the
/// smaller of "max-1" and "strlen(str)".  We copy the first "len" chars of
/// "str" into "buf", place "\0" into buf[len], and return "len".
///
/// In English, we do a sprintf() into "buf", a buffer with size "max",
/// and we return the resulting value of "strlen(buf)", but we allow some
/// special format commands, and we are more careful than "sprintf()".
///
/// Typically, "max" is in fact the "size" of "buf", and thus represents
/// the "number" of chars in "buf" which are ALLOWED to be used.  An
/// alternative definition would have required "buf" to hold at least
/// "max+1" characters, and would have used that extra character only
/// in the case where "buf" was too short for the result.  This would
/// give an easy test for "overflow", but a less "obvious" semantics.
///
/// Note that if the buffer was "too short" to hold the result, we will
/// always return "max-1", but we also return "max-1" if the buffer was
/// "just long enough".  We could have returned "max" if the buffer was
/// too short, not written a null, and forced the programmer to deal with
/// this special case, but I felt that it is better to at least give a
/// "usable" result when the buffer was too long instead of either giving
/// a memory overwrite like "sprintf()" or a non-terminted string like
/// "strncpy()".  Note that "strncpy()" also "null-pads" the result.
///
/// Note that in most cases "just long enough" is probably "too short".
///
/// As of 4.0, we use snprintf (for safety, and to quieten picky compilers)
///
/// We should also consider extracting and processing the "width" and other
/// "flags" by hand, it might be more "accurate", and it would allow us to
/// remove the limit (1000 chars) on the result of format sequences.
///
/// Also, some sequences, such as "%+d" by hand, do not work on all machines,
/// and could thus be correctly handled here.
///
/// Error detection in this routine is not very graceful, in particular,
/// if an error is detected in the format string, we simply "pre-terminate"
/// the given buffer to a length of zero, and return a "length" of zero.
/// The contents of "buf", except for "buf[0]", may then be undefined.
/// Port of `src/z-form.c:vstrnfmt:185-533`.
pub fn vstrnfmt(
    buf: Option<&mut std::ffi::CStr>,
    max: usize,
    fmt: Option<&std::ffi::CStr>,
    vp: Option<&mut crate::types::state::VaList>,
) -> usize {
    todo!()
}
/// Add a formatted string to the end of a string
/// Port of `src/z-form.c:strnfcat:539-559`.
pub fn strnfcat(
    str: Option<&mut std::ffi::CStr>,
    max: usize,
    end: Option<&mut usize>,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
/// Do a vstrnfmt (see above) into a (growable) static buffer.
/// This buffer is usable for very short term formatting of results.
/// Port of `src/z-form.c:vformat:570-602`.
pub fn vformat<'a>(
    game_state: &'a mut crate::types::state::GameState,
    fmt: Option<&'a std::ffi::CStr>,
    vp: Option<&'a mut crate::types::state::VaList>,
) -> Option<&'a mut std::ffi::CStr> {
    todo!()
}
/// Free the memory allocated for the format buffer
/// Port of `src/z-form.c:vformat_kill:604-607`.
pub fn vformat_kill(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// Do a vstrnfmt (see above) into a buffer of a given size.
/// Port of `src/z-form.c:strnfmt:613-630`.
pub fn strnfmt(
    buf: Option<&mut std::ffi::CStr>,
    max: usize,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) -> usize {
    todo!()
}
/// Do a vstrnfmt() into (see above) into a (growable) static buffer.
/// This buffer is usable for very short term formatting of results.
/// Note that the buffer is (technically) writable, but only up to
/// the length of the string contained inside it.
/// Port of `src/z-form.c:format:639-655`.
pub fn format<'a>(
    game_state: &'a mut crate::types::state::GameState,
    fmt: Option<&'a std::ffi::CStr>,
    args: &'a [crate::types::state::VariadicArg],
) -> Option<&'a mut std::ffi::CStr> {
    todo!()
}
/// Vararg interface to plog()
/// Port of `src/z-form.c:plog_fmt:663-679`.
pub fn plog_fmt(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
/// Vararg interface to quit()
/// Port of `src/z-form.c:quit_fmt:686-702`.
pub fn quit_fmt(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
