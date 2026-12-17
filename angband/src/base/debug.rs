#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
//! Debug output (`debug.c`, `debug.h`).

use crate::base::form::strnfmt;
use crate::types::state::VariadicArg;
use std::ffi::CStr;
use std::io::Write;

/// `typedef void debug_hook(const char *)` (`debug.c:23`).
pub type DebugHook = fn(&[u8]);

/// Simple printing to stderr
/// (The C's static `to_stderr`, `src/debug.c` lines 29-33.)
fn to_stderr(out: &[u8]) {
    let mut stderr = std::io::stderr();
    let _ = stderr.write_all(out);
    let _ = stderr.write_all(b"\n");
}

/// Output some text.
///
/// Amongst other things, this should use the message package so that ports can
/// display e.g. a debugging window, or send the output to file.
///
/// `d_out` is a file-scope pointer that nothing in the C ever reassigns
/// (`debug.c:25`), so the hook is always [`to_stderr`] and carries no state.
/// The `va_list` is the explicit argument list `strnfmt` takes.
/// Port of `src/debug.c:debug:42-55`.
pub fn debug(fmt: &CStr, args: &[VariadicArg]) {
    let mut buffer = [0u8; 1024];
    let len = strnfmt(&mut buffer, 1024, Some(fmt), args);

    let d_out: DebugHook = to_stderr;
    d_out(&buffer[..buffer.iter().position(|&b| b == 0).unwrap_or(len)]);
}
