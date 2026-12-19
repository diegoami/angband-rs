#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

//! The formatter of `z-form.c`: `strnfmt`, `vstrnfmt`, `strnfcat`, `format`, `vformat`,
//! `vformat_kill`, `plog_fmt` and `quit_fmt`.
//!
//! The C builds each conversion's own format sequence (the `%`, flags, width, precision
//! and length) and hands it to the C library's `snprintf` with the next `va_arg`. The
//! port has no C library and no unsafe code: [`snprintf_conversion`] is glibc's
//! behaviour for exactly the conversions the formatter passes on (`c d i u o x X e E f F
//! g G p s`, the flags `-+ #0`, a width, a precision, the `l` length), checked against
//! glibc 2.39's own answers for 583 recorded cases (the unit tests).
//!
//! **Real numbers (RULES 26).** `%e %E %f %F %g %G` are the C's one use of reals in the
//! formatter (the burden on the character sheet, `ui-player.c:720`, is the one user in the
//! game). They are computed with Rust's exact decimal expansion of the `f64` (correctly
//! rounded, as glibc's), never for a draw. `parity/reference/z/form.json` has no real
//! case (#245), so only the glibc cases below confirm them.
//!
//! Arguments are a slice of [`VariadicArg`] read in order by a [`FormatArgs`] cursor, the
//! C's `va_list`: `Signed` and `Unsigned` serve every integer and `%c`/`*` conversion (the
//! conversion fixes the width, `int` or `long`), `Real` a floating one, `Text` a string
//! and `Pointer` a `%p`; `Pointer(0)` is also the C's NULL for `%s`. A missing or
//! mismatched argument is undefined in the C and a panic here. `%n` (which stores the
//! length through a pointer) has no destination in a slice of values: it consumes its
//! argument and stores nothing; nothing in the C tree at the pin uses it.
//!
//! Truncation (`vstrnfmt`): at most `max - 1` bytes are written plus the terminator; a
//! plain character at the limit ends the scan, a conversion's text is cut at the limit and
//! the scan goes on (so a later error in the format still reports an error); a format
//! error empties the buffer and returns 0. A conversion's own text is at most 1,023
//! bytes, a format sequence at most 101 characters, and a string argument 1,023 bytes
//! (`aux`, `tmp` and `arg2` of the C).

use super::util::{plog, quit, Quit};
use crate::types::state::{GameState, Log, VariadicArg};
use std::ffi::CStr;

/// The `va_list` of the formatter: the arguments of one call and the next one to read.
#[derive(Clone, Debug)]
pub struct FormatArgs<'a> {
    args: &'a [VariadicArg],
    next: usize,
}

impl<'a> FormatArgs<'a> {
    pub fn new(args: &'a [VariadicArg]) -> Self {
        Self { args, next: 0 }
    }

    fn take(&mut self) -> &'a VariadicArg {
        let argument = self.args.get(self.next).unwrap_or_else(|| {
            panic!(
                "the format needs argument {} of {}",
                self.next + 1,
                self.args.len()
            )
        });
        self.next += 1;
        argument
    }

    /// `va_arg(vp, int)`.
    fn int(&mut self) -> i32 {
        match self.take() {
            VariadicArg::Signed(value) => *value as i32,
            VariadicArg::Unsigned(value) => *value as i32,
            other => panic!("an integer argument is needed, not {other:?}"),
        }
    }

    /// `va_arg(vp, long)`.
    fn long(&mut self) -> i64 {
        match self.take() {
            VariadicArg::Signed(value) => *value,
            VariadicArg::Unsigned(value) => *value as i64,
            other => panic!("an integer argument is needed, not {other:?}"),
        }
    }

    fn real(&mut self) -> f64 {
        match self.take() {
            VariadicArg::Real(value) => *value,
            other => panic!("a real argument is needed, not {other:?}"),
        }
    }

    /// `va_arg(vp, const char *)`: the bytes of the string, `None` for the C's NULL.
    fn text(&mut self) -> Option<&'a [u8]> {
        match self.take() {
            VariadicArg::Text(text) => Some(text.as_bytes()),
            VariadicArg::Pointer(0) => None,
            other => panic!("a string argument is needed, not {other:?}"),
        }
    }

    fn pointer(&mut self) -> usize {
        match self.take() {
            VariadicArg::Pointer(value) => *value,
            other => panic!("a pointer argument is needed, not {other:?}"),
        }
    }
}

/// One parsed format sequence: `%`, flags, width, precision, length, conversion.
#[derive(Default)]
struct Spec {
    minus: bool,
    plus: bool,
    space: bool,
    alt: bool,
    zero: bool,
    width: usize,
    precision: Option<usize>,
    conversion: u8,
}

fn parse_spec(aux: &[u8]) -> Option<Spec> {
    let mut spec = Spec::default();
    let mut at = 1;
    // `%` is aux[0]; the conversion is the last byte
    let (&conversion, body) = aux[1..].split_last()?;
    spec.conversion = conversion;
    while at <= body.len() {
        match aux[at] {
            b'-' => spec.minus = true,
            b'+' => spec.plus = true,
            b' ' => spec.space = true,
            b'#' => spec.alt = true,
            b'0' => spec.zero = true,
            _ => break,
        }
        at += 1;
    }
    let digits = |at: &mut usize| {
        let mut value = 0usize;
        while *at <= body.len() && aux[*at].is_ascii_digit() {
            value = value
                .saturating_mul(10)
                .saturating_add(usize::from(aux[*at] - b'0'));
            *at += 1;
        }
        value
    };
    spec.width = digits(&mut at);
    if at <= body.len() && aux[at] == b'.' {
        at += 1;
        spec.precision = Some(digits(&mut at));
    }
    while at <= body.len() && aux[at] == b'l' {
        at += 1;
    }
    // anything else between the flags and the conversion is no sequence glibc formats
    (at > body.len()).then_some(spec)
}

/// Pad `body` (with its sign or radix prefix, `prefix`) to the width: left-justified with
/// spaces, zero-filled between the prefix and the digits when `zeros`, else right-justified.
fn pad(spec: &Spec, prefix: &[u8], body: &[u8], zeros: bool) -> Vec<u8> {
    let length = prefix.len() + body.len();
    let fill = spec.width.saturating_sub(length);
    let mut out = Vec::with_capacity(length + fill);
    if spec.minus {
        out.extend_from_slice(prefix);
        out.extend_from_slice(body);
        out.resize(length + fill, b' ');
    } else if zeros {
        out.extend_from_slice(prefix);
        out.resize(prefix.len() + fill, b'0');
        out.extend_from_slice(body);
    } else {
        out.resize(fill, b' ');
        out.extend_from_slice(prefix);
        out.extend_from_slice(body);
    }
    out
}

/// `%d`, `%i` of a (sign-extended) value.
fn format_signed(spec: &Spec, value: i64) -> Vec<u8> {
    let digits = value.unsigned_abs().to_string().into_bytes();
    let prefix: &[u8] = if value < 0 {
        b"-"
    } else if spec.plus {
        b"+"
    } else if spec.space {
        b" "
    } else {
        b""
    };
    format_digits(spec, prefix, digits, value == 0)
}

/// The digits of an integer conversion with a precision and the width.
fn format_digits(spec: &Spec, prefix: &[u8], digits: Vec<u8>, is_zero: bool) -> Vec<u8> {
    let mut digits = digits;
    // a precision of 0 prints no digits for the value 0
    if spec.precision == Some(0) && is_zero {
        digits.clear();
    }
    if let Some(precision) = spec.precision {
        if digits.len() < precision {
            let mut padded = vec![b'0'; precision - digits.len()];
            padded.extend_from_slice(&digits);
            digits = padded;
        }
    }
    // octal: the `#` flag makes the first digit 0
    if spec.alt && spec.conversion == b'o' && digits.first() != Some(&b'0') {
        digits.insert(0, b'0');
    }
    pad(spec, prefix, &digits, spec.zero && spec.precision.is_none())
}

/// `%u %o %x %X` of an unsigned value.
fn format_unsigned(spec: &Spec, value: u64) -> Vec<u8> {
    let digits = match spec.conversion {
        b'o' => format!("{value:o}"),
        b'x' => format!("{value:x}"),
        b'X' => format!("{value:X}"),
        _ => value.to_string(),
    }
    .into_bytes();
    let prefix: &[u8] = match (spec.conversion, spec.alt && value != 0) {
        (b'x', true) => b"0x",
        (b'X', true) => b"0X",
        _ => b"",
    };
    format_digits(spec, prefix, digits, value == 0)
}

/// `%c`: the byte, padded; no zero filling.
fn format_char(spec: &Spec, value: u8) -> Vec<u8> {
    pad(spec, b"", &[value], false)
}

/// `%s`: at most `precision` bytes, padded with spaces (the `0` flag does not apply).
fn format_string(spec: &Spec, text: &[u8]) -> Vec<u8> {
    let text = match spec.precision {
        Some(precision) if precision < text.len() => &text[..precision],
        _ => text,
    };
    pad(spec, b"", text, false)
}

/// `%p`: `0x` and lower-case hex, or `(nil)`.
fn format_pointer(spec: &Spec, value: usize) -> Vec<u8> {
    if value == 0 {
        // glibc prints `(nil)` as a string: the `0` flag does not fill it with zeros
        return pad(spec, b"", b"(nil)", false);
    }
    format_digits(spec, b"0x", format!("{value:x}").into_bytes(), false)
}

/// The exponent notation of C: at least two exponent digits and a sign.
fn c_exponent(rust: &str, upper: bool) -> String {
    let (mantissa, exponent) = rust.split_once('e').expect("an exponent");
    let value: i32 = exponent.parse().expect("an exponent");
    let sign = if value < 0 { '-' } else { '+' };
    let letter = if upper { 'E' } else { 'e' };
    format!("{mantissa}{letter}{sign}{:02}", value.abs())
}

/// The digits of `|x|` as `%e` (`precision` digits after the point).
fn exponent_digits(x: f64, precision: usize, upper: bool, alt: bool) -> String {
    let text = c_exponent(&format!("{x:.precision$e}"), upper);
    if alt && precision == 0 {
        // `#` keeps the decimal point
        text.replacen(
            if upper { "E" } else { "e" },
            if upper { ".E" } else { ".e" },
            1,
        )
    } else {
        text
    }
}

/// `%f`, `%e`, `%g` and their capital forms of a finite or special `f64`.
fn format_real(spec: &Spec, x: f64) -> Vec<u8> {
    let upper = spec.conversion.is_ascii_uppercase();
    let negative = x.is_sign_negative();
    let prefix: &[u8] = if negative {
        b"-"
    } else if spec.plus {
        b"+"
    } else if spec.space {
        b" "
    } else {
        b""
    };
    if x.is_nan() || x.is_infinite() {
        let word = match (x.is_nan(), upper) {
            (true, false) => "nan",
            (true, true) => "NAN",
            (false, false) => "inf",
            (false, true) => "INF",
        };
        return pad(spec, prefix, word.as_bytes(), false);
    }
    let magnitude = x.abs();
    let precision = spec.precision.unwrap_or(6);
    let body = match spec.conversion.to_ascii_lowercase() {
        b'f' => {
            let mut text = format!("{magnitude:.precision$}");
            if spec.alt && precision == 0 {
                text.push('.');
            }
            text
        }
        b'e' => exponent_digits(magnitude, precision, upper, spec.alt),
        _ => {
            // %g: P significant digits; style e when the exponent X < -4 or X >= P
            let p = if precision == 0 { 1 } else { precision };
            let exponent: i32 = if magnitude == 0.0 {
                0
            } else {
                let rendered = format!("{:.*e}", p - 1, magnitude);
                rendered
                    .split_once('e')
                    .expect("an exponent")
                    .1
                    .parse()
                    .expect("an exponent")
            };
            let mut text = if exponent < -4 || exponent >= p as i32 {
                // At the transition from fixed to exponent notation, glibc
                // keeps the decimal point and the fixed form's zero fractional
                // digits. The carry can only come from a fractional value.
                let carried_to_exponent = spec.alt
                    && exponent == p as i32
                    && magnitude.fract() != 0.0
                    && magnitude < 10.0_f64.powi(exponent);
                let fractional_digits = if carried_to_exponent { 0 } else { p - 1 };
                exponent_digits(magnitude, fractional_digits, upper, spec.alt)
            } else {
                let decimals = (p as i32 - 1 - exponent) as usize;
                let mut fixed = format!("{magnitude:.decimals$}");
                if spec.alt && decimals == 0 {
                    fixed.push('.');
                }
                fixed
            };
            if !spec.alt {
                text = strip_trailing_zeros(&text);
            }
            text
        }
    };
    pad(spec, prefix, body.as_bytes(), spec.zero)
}

/// `%g` without `#`: drop trailing zeros of the fraction (and a bare point), keeping an exponent.
fn strip_trailing_zeros(text: &str) -> String {
    let (number, exponent) = match text.find(['e', 'E']) {
        Some(at) => (&text[..at], &text[at..]),
        None => (text, ""),
    };
    if !number.contains('.') {
        return text.to_owned();
    }
    let trimmed = number.trim_end_matches('0').trim_end_matches('.');
    format!("{trimmed}{exponent}")
}

/// What the C library's `snprintf(tmp, 1024, aux, arg)` produces for one conversion the
/// formatter passes on, up to its first NUL and at most 1,023 bytes; `None` for a
/// sequence glibc would not format as a conversion.
pub fn snprintf_conversion(aux: &[u8], argument: &Conversion) -> Vec<u8> {
    let Some(spec) = parse_spec(aux) else {
        return Vec::new();
    };
    let mut out = match argument {
        Conversion::Int(value) => match spec.conversion {
            b'c' => format_char(&spec, *value as u8),
            _ => format_signed(&spec, i64::from(*value)),
        },
        Conversion::Long(value) => format_signed(&spec, *value),
        Conversion::UInt(value) => format_unsigned(&spec, u64::from(*value)),
        Conversion::ULong(value) => format_unsigned(&spec, *value),
        Conversion::Real(value) => format_real(&spec, *value),
        Conversion::Pointer(value) => format_pointer(&spec, *value),
        Conversion::Text(text) => format_string(&spec, text),
    };
    // tmp[1024] holds a C string
    if let Some(nul) = out.iter().position(|&byte| byte == 0) {
        out.truncate(nul);
    }
    out.truncate(1023);
    out
}

/// The argument of one conversion, with the C type the formatter reads it as.
#[derive(Clone, Debug)]
pub enum Conversion {
    Int(i32),
    Long(i64),
    UInt(u32),
    ULong(u64),
    Real(f64),
    Pointer(usize),
    Text(Vec<u8>),
}

/// Basic "vararg" format function.
///
/// This function takes a buffer, a max byte count, a format string, and the arguments of
/// the format string, and uses the format string and the arguments to create a string in
/// the buffer. The string is derived from the format string and the arguments in the
/// manner of the "sprintf()" function, but with some extra "format" commands. Note that
/// this function will never use more than the given number of bytes in the buffer. It
/// returns the total number of non-null bytes written into the buffer.
///
/// Method: let "str" be the (unlimited) created string, and let "len" be the smaller of
/// "max-1" and "strlen(str)". The first "len" bytes of "str" are copied into "buf", "\0"
/// is placed into buf[len], and "len" is returned. Error detection is not graceful: if an
/// error is detected in the format string, buf[0] is set to NUL and 0 returned.
/// Port of `src/z-form.c:vstrnfmt:185-533`.
pub fn vstrnfmt(buf: &mut [u8], max: usize, fmt: Option<&CStr>, vp: &mut FormatArgs) -> usize {
    assert!(max != 0);
    let fmt = fmt.expect("a format string is needed");
    assert!(buf.len() >= max, "the buffer is shorter than max");
    let fmt = fmt.to_bytes();
    // Bytes used in buffer
    let mut n: usize = 0;
    // Begin the format string
    let mut s = 0;

    // Scan the format string
    loop {
        // All done
        if s >= fmt.len() {
            break;
        }

        // Normal character
        if fmt[s] != b'%' {
            // Check total length
            if n == max - 1 {
                break;
            }
            // Save the character
            buf[n] = fmt[s];
            n += 1;
            s += 1;
            // Continue
            continue;
        }

        // Skip the "percent"
        s += 1;

        // Pre-process "%%"
        if s < fmt.len() && fmt[s] == b'%' {
            // Check total length
            if n == max - 1 {
                break;
            }
            // Save the percent
            buf[n] = b'%';
            n += 1;
            // Skip the "%"
            s += 1;
            // Continue
            continue;
        }

        // Pre-process "%n"
        if s < fmt.len() && fmt[s] == b'n' {
            // Get the next argument: the C saves the current length through it; a slice of
            // values has no such destination (the argument is consumed, nothing stored)
            vp.take();
            // Skip the "n"
            s += 1;
            // Continue
            continue;
        }

        // Begin the "aux" string, saving the "percent"
        let mut aux: Vec<u8> = vec![b'%'];
        // The argument is "long"
        let mut do_long = false;

        // Build the "aux" string
        loop {
            // Error -- format sequence is not terminated
            if s >= fmt.len() {
                // Terminate the buffer
                buf[0] = 0;
                // Return "error"
                return 0;
            }
            // Error -- format sequence may be too long
            if aux.len() > 100 {
                // Terminate the buffer
                buf[0] = 0;
                // Return "error"
                return 0;
            }
            // Handle "alphabetic" or "non-alphabetic" chars
            if fmt[s].is_ascii_alphabetic() {
                // Handle "long" request
                if fmt[s] == b'l' {
                    // Save the character
                    aux.push(fmt[s]);
                    s += 1;
                    // Note the "long" flag
                    do_long = true;
                } else {
                    // Save the character
                    aux.push(fmt[s]);
                    s += 1;
                    // Stop processing the format sequence
                    break;
                }
            } else if fmt[s] == b'*' {
                // Handle 'star' (for "variable length" argument)
                // Get the next argument and append the "length"
                let arg = vp.int();
                aux.extend_from_slice(arg.to_string().as_bytes());
                // Skip the "*"
                s += 1;
            } else {
                // Save the normal character (digits, "-", "+", ".", etc)
                aux.push(fmt[s]);
                s += 1;
            }
        }

        let q = aux.len();
        // Process the "format" symbol
        let tmp: Vec<u8> = match aux[q - 1] {
            // Simple Character -- standard format
            b'c' => snprintf_conversion(&aux, &Conversion::Int(vp.int())),
            // Signed Integers -- standard format
            b'd' | b'i' => {
                if do_long {
                    snprintf_conversion(&aux, &Conversion::Long(vp.long()))
                } else {
                    snprintf_conversion(&aux, &Conversion::Int(vp.int()))
                }
            }
            // Unsigned Integers -- various formats
            b'u' | b'o' | b'x' | b'X' => {
                if do_long {
                    snprintf_conversion(&aux, &Conversion::ULong(vp.long() as u64))
                } else {
                    snprintf_conversion(&aux, &Conversion::UInt(vp.int() as u32))
                }
            }
            // Floating Point -- various formats
            b'f' | b'e' | b'E' | b'g' | b'G' => {
                snprintf_conversion(&aux, &Conversion::Real(vp.real()))
            }
            // Pointer -- implementation varies
            b'p' => snprintf_conversion(&aux, &Conversion::Pointer(vp.pointer())),
            // String
            b's' => {
                // Convert NULL to EMPTY; prevent buffer overflows (arg2 is 1024 bytes)
                let text = vp.text().unwrap_or(b"");
                let limit = if do_long { 767 } else { 1023 };
                let text = &text[..text.len().min(limit)];
                if do_long {
                    // Remove the l from aux, since we no longer have wchar_t as input
                    aux[q - 2] = b's';
                    aux.truncate(q - 1);
                }
                snprintf_conversion(&aux, &Conversion::Text(text.to_vec()))
            }
            // Oops
            _ => {
                // Error -- illegal format char
                buf[0] = 0;
                // Return "error"
                return 0;
            }
        };

        // Now append "tmp" to "buf"
        for &byte in &tmp {
            // Check total length
            if n == max - 1 {
                break;
            }
            // Save the character
            buf[n] = byte;
            n += 1;
        }
    }

    // Terminate buffer
    buf[n] = 0;
    // Return length
    n
}

/// Add a formatted string to the end of a string
/// Port of `src/z-form.c:strnfcat:539-559`.
pub fn strnfcat(
    str: &mut [u8],
    max: usize,
    end: &mut usize,
    fmt: Option<&CStr>,
    args: &[VariadicArg],
) {
    // Paranoia
    if *end >= max {
        return;
    }
    // Build the string
    let mut vp = FormatArgs::new(args);
    let len = vstrnfmt(&mut str[*end..], max - *end, fmt, &mut vp);
    // Change the end value
    *end += len;
}

/// The (growable) buffer of `vformat`, the C's `format_buf` and `format_len`: usable for very
/// short term formatting of results. Empty until the first use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormatBuffer {
    buf: Vec<u8>,
}

impl FormatBuffer {
    /// The string the last `vformat` left (empty if none).
    fn as_cstr(&self) -> &CStr {
        let end = self.buf.iter().position(|&byte| byte == 0).unwrap_or(0);
        CStr::from_bytes_with_nul(&self.buf[..=end.min(self.buf.len().saturating_sub(1))])
            .unwrap_or_default()
    }
}

/// Do a vstrnfmt (see above) into a (growable) static buffer. This buffer is usable for
/// very short term formatting of results. A `None` format yields the last result.
/// Port of `src/z-form.c:vformat:570-602`.
pub fn vformat<'a>(
    format_buffer: &'a mut FormatBuffer,
    fmt: Option<&CStr>,
    vp: &FormatArgs,
) -> &'a CStr {
    // Initial allocation
    if format_buffer.buf.is_empty() {
        format_buffer.buf = vec![0; 1024];
    }
    // Null format yields last result
    let Some(fmt) = fmt else {
        return format_buffer.as_cstr();
    };
    // Keep going until successful
    loop {
        // Build the string (from a copy of the arguments: va_copy)
        let mut args = vp.clone();
        let format_len = format_buffer.buf.len();
        let len = vstrnfmt(&mut format_buffer.buf, format_len, Some(fmt), &mut args);
        // Success
        if len < format_len - 1 {
            break;
        }
        // Grow the buffer
        format_buffer.buf.resize(format_len * 2, 0);
    }
    // Return the new buffer
    format_buffer.as_cstr()
}

/// Release the buffer of `vformat` (the C frees it and leaves a dangling pointer).
/// Port of `src/z-form.c:vformat_kill:604-607`.
pub fn vformat_kill(format_buffer: &mut FormatBuffer) {
    format_buffer.buf = Vec::new();
}

/// Do a vstrnfmt (see above) into a buffer of a given size.
/// Port of `src/z-form.c:strnfmt:613-630`.
pub fn strnfmt(buf: &mut [u8], max: usize, fmt: Option<&CStr>, args: &[VariadicArg]) -> usize {
    let mut vp = FormatArgs::new(args);
    // Do the va_arg fmt to the buffer; return the number of bytes written
    vstrnfmt(buf, max, fmt, &mut vp)
}

/// Do a vstrnfmt() into (see above) into a (growable) static buffer. This buffer is usable
/// for very short term formatting of results.
/// Port of `src/z-form.c:format:639-655`.
pub fn format<'a>(
    format_buffer: &'a mut FormatBuffer,
    fmt: Option<&CStr>,
    args: &[VariadicArg],
) -> &'a CStr {
    vformat(format_buffer, fmt, &FormatArgs::new(args))
}

/// Vararg interface to plog()
/// Port of `src/z-form.c:plog_fmt:663-679`.
pub fn plog_fmt(
    game_state: &mut GameState,
    log: &mut dyn Log,
    fmt: Option<&CStr>,
    args: &[VariadicArg],
) {
    // Format the args (the buffer is a local one: no caller can observe "the last result")
    let mut format_buffer = FormatBuffer::default();
    let res = format(&mut format_buffer, fmt, args).to_owned();
    // Call plog
    plog(log, &res);
}

/// Vararg interface to quit()
/// Port of `src/z-form.c:quit_fmt:686-702`.
pub fn quit_fmt(
    game_state: &mut GameState,
    log: &mut dyn Log,
    fmt: Option<&CStr>,
    args: &[VariadicArg],
) -> Quit {
    // Format (a local buffer, as in `plog_fmt`)
    let mut format_buffer = FormatBuffer::default();
    let res = format(&mut format_buffer, fmt, args).to_owned();
    // Call quit()
    quit(log, Some(res.as_c_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    /// Cases recorded from glibc 2.39's own `snprintf` on x86-64 (the oracle's C library),
    /// by Python's `ctypes`: `format <TAB> kind <TAB> argument <TAB> result in hex`, the kind
    /// being `i` int, `l` long, `u` unsigned int, `L` unsigned long (decimal), `d` double
    /// (its 8 bytes, little-endian hex), `p` pointer (decimal) or `s` string (hex bytes).
    /// The 583 cases are a seeded sample of 6,727 (flags, widths, precisions, values
    /// including 0, the extremes, inf and nan).
    const GLIBC_CASES: &str = r#"%-12lX	L	18446744073709551615	46464646464646464646464646464646
%12lX	L	18446744073709551615	46464646464646464646464646464646
%#12lX	L	18446744073709551615	305846464646464646464646464646464646
%012lX	L	3735928559	303030304445414442454546
%12lX	L	0	202020202020202020202030
%12lX	L	1	202020202020202020202031
%-12lX	L	0	302020202020202020202020
%012lX	L	0	303030303030303030303030
%-12lo	L	3735928559	333336353333333733353720
%-12lo	L	1	312020202020202020202020
%12lo	L	0	202020202020202020202030
%-12lo	L	0	302020202020202020202020
%12lo	L	3735928559	203333363533333337333537
%012lo	L	1	303030303030303030303031
%12lo	L	1	202020202020202020202031
%#12lo	L	18446744073709551615	3031373737373737373737373737373737373737373737
%012lu	L	1	303030303030303030303031
%12lu	L	1	202020202020202020202031
%12lu	L	3735928559	202033373335393238353539
%012lu	L	18446744073709551615	3138343436373434303733373039353531363135
%-12lu	L	0	302020202020202020202020
%#12lu	L	18446744073709551615	3138343436373434303733373039353531363135
%12lu	L	0	202020202020202020202030
%012lu	L	0	303030303030303030303030
%#12lx	L	3735928559	202030786465616462656566
%-12lx	L	18446744073709551615	66666666666666666666666666666666
%012lx	L	18446744073709551615	66666666666666666666666666666666
%-12lx	L	1	312020202020202020202020
%12lx	L	0	202020202020202020202030
%012lx	L	0	303030303030303030303030
%012lx	L	1	303030303030303030303031
%#12lx	L	18446744073709551615	307866666666666666666666666666666666
%-12lx	L	3735928559	646561646265656620202020
%12lx	L	1	202020202020202020202031
%012lx	L	3735928559	303030306465616462656566
%#12lx	L	0	202020202020202020202030
% E	d	000000000000f87f	204e414e
%-+1.10E	d	112d4454fb210940	2b332e31343135393236353336452b3030
%-#1.10E	d	0000000000000440	322e35303030303030303030452b3030
% .E	d	112d4454fb210940	2033452b3030
%+12E	d	000000000000f8ff	20202020202020202d4e414e
%+0E	d	000000205fa00242	2b312e303030303030452b3130
%0.0E	d	0000000000000080	2d30452b3030
%+1E	d	0000000000000080	2d302e303030303030452b3030
%0.E	d	7dc39425ad49b254	31452b313030
% 01.2E	d	00000000000004c0	2d322e3530452b3030
%+.10E	d	756b7e54346f9d41	2b312e32333435363738393132452b3038
%-1.0E	d	000000000000f07f	494e46
%-1E	d	000000000000e03f	352e303030303030452d3031
%012E	d	0000000000000440	322e353030303030452b3030
%+ .E	d	000000007f842e41	2b31452b3036
%-#12F	d	000000205fa00242	31303030303030303030302e303030303030
%+0.2F	d	000000000000f87f	2b4e414e
%#01.10F	d	0000000000000440	322e35303030303030303030
%#0.F	d	00003426f56b0c43	313030303030303030303030303030302e
% 0.10F	d	112d4454fb210940	20332e31343135393236353336
%-+12.2F	d	00000000000004c0	2d322e353020202020202020
%#1.F	d	0000000000000080	2d302e
%0.0F	d	00003426f56b0c43	31303030303030303030303030303030
%#1.10F	d	000000000000f0ff	2d494e46
%-12.2F	d	bbbdd7d9df7cdb3d	302e30302020202020202020
%-+12.2F	d	7dc39425ad49b254	2b31303030303030303030303030303030303135393032383931313039373539393138303436383336303830383536333934353238313338393738313332373535373734373833383737323137303338313036303831333436393938353835363831353130342e3030
%+ 12.F	d	000000007f842e41	202020202b31303030303030
%+ .10F	d	000000000000e03f	2b302e35303030303030303030
%+012.2F	d	000000000000f87f	20202020202020202b4e414e
%#0.10F	d	000000000000f8ff	2d4e414e
%-+1.10G	d	756b7e54346f9d41	2b3132333435363738392e31
%-1.G	d	0000000000000080	2d30
%+12G	d	000000205fa00242	2020202020202b31452b3130
%+ 1.G	d	00003426f56b0c43	2b31452b3135
%-#1.2G	d	00003426f56b0c43	312e30452b3135
% 12.0G	d	00003426f56b0c43	2020202020202031452b3135
%+012.0G	d	dd9409f77e2e203f	2b3030303030302e30303031
% 1.0G	d	7dc39425ad49b254	2031452b313030
%+ .0G	d	756b7e54346f9d41	2b31452b3038
%-#1.10G	d	000000000000f0ff	2d494e46
%12.10G	d	000000205fa00242	2020202020202031452b3130
%-12.0G	d	00003426f56b0c43	31452b313520202020202020
%+0.2G	d	000000000000e03f	2b302e35
%+012.0G	d	756b7e54346f9d41	2b30303030303031452b3038
%+012.G	d	dd9409f77e2e203f	2b3030303030302e30303031
%+ .G	d	000000000000f8ff	2d4e414e
%#01G	d	756b7e54346f9d41	312e3233343537452b3038
%-1.10G	d	000000000000f87f	4e414e
%+.0G	d	0000000000000440	2b32
%-+.2G	d	000000007f842e41	2b31452b3036
%#012.0e	d	000000000000f87f	2020202020202020206e616e
%-1.2e	d	0000000000000440	322e3530652b3030
%-1e	d	00000000000004c0	2d322e353030303030652b3030
%+0e	d	0000000000000440	2b322e353030303030652b3030
%#0.2e	d	000000000000f87f	6e616e
%-+1.2e	d	9a9999999999a93f	2b352e3030652d3032
% 012.0e	d	dd9409f77e2e203f	2030303030303031652d3034
%+012.10e	d	dd9409f77e2e203f	2b312e32333435363030303030652d3034
%1.2e	d	000000007f842e41	312e3030652b3036
%#01.2e	d	00000000000004c0	2d322e3530652b3030
% 0.0e	d	0000000000000440	2032652b3030
% 12.2e	d	000000000000f0ff	20202020202020202d696e66
%+1.e	d	7dc39425ad49b254	2b31652b313030
%+ .10e	d	7dc39425ad49b254	2b312e30303030303030303030652b313030
%-1e	d	bbbdd7d9df7cdb3d	312e303030303030652d3130
%012.e	d	dd9409f77e2e203f	3030303030303031652d3034
%-+1.10e	d	000000000000f83f	2b312e35303030303030303030652b3030
%+12.e	d	0000000000000440	2020202020202b32652b3030
%#1.e	d	000000000000f83f	322e652b3030
%-#e	d	dd9409f77e2e203f	312e323334353630652d3034
% 012.10e	d	dd9409f77e2e203f	20312e32333435363030303030652d3034
%+ .e	d	0000000000000440	2b32652b3030
%-12.2e	d	9a9999999999a93f	352e3030652d303220202020
% 12.0e	d	756b7e54346f9d41	2020202020202031652b3038
%#0.10e	d	9a9999999999a93f	352e30303030303030303030652d3032
%-#.2e	d	0000000000000000	302e3030652b3030
%-+.e	d	756b7e54346f9d41	2b31652b3038
% .0e	d	000000205fa00242	2031652b3130
%-#12.0e	d	000000000000f87f	6e616e202020202020202020
%-+1e	d	000000000000f83f	2b312e353030303030652b3030
%-#1.0e	d	00000000000004c0	2d322e652b3030
% 0.2e	d	9a9999999999a93f	20352e3030652d3032
% 01.e	d	000000000000f07f	20696e66
%#.10e	d	000000205fa00242	312e30303030303030303030652b3130
% 1.0e	d	000000007f842e41	2031652b3036
%-12.10f	d	bbbdd7d9df7cdb3d	302e30303030303030303031
%0f	d	9a9999999999a93f	302e303530303030
% 1.0f	d	756b7e54346f9d41	20313233343536373839
%#.f	d	9a9999999999a93f	302e
%#.f	d	000000205fa00242	31303030303030303030302e
%.f	d	112d4454fb210940	33
%+ f	d	756b7e54346f9d41	2b3132333435363738392e313233343537
%0.2f	d	000000205fa00242	31303030303030303030302e3030
%#12.f	d	000000000000f8ff	20202020202020202d6e616e
%-+1.0f	d	00003426f56b0c43	2b31303030303030303030303030303030
%.0f	d	000000000000f83f	32
% .f	d	dd9409f77e2e203f	2030
%-#1.10f	d	000000000000e03f	302e35303030303030303030
% 01.0f	d	00003426f56b0c43	2031303030303030303030303030303030
%+0.10f	d	000000000000e03f	2b302e35303030303030303030
%+12.2f	d	0000000000000080	202020202020202d302e3030
%+ 12f	d	000000000000f07f	20202020202020202b696e66
%-.10f	d	00000000000004c0	2d322e35303030303030303030
%#01f	d	0000000000000080	2d302e303030303030
% 012.10f	d	000000000000f83f	20312e35303030303030303030
%-#f	d	000000000000f07f	696e66
%-#.0f	d	000000007f842e41	313030303030302e
% 012.f	d	112d4454fb210940	203030303030303030303033
%+1f	d	00003426f56b0c43	2b313030303030303030303030303030302e303030303030
%#012.f	d	756b7e54346f9d41	30303132333435363738392e
%-#.0f	d	9a9999999999a93f	302e
%-1.0f	d	0000000000000440	32
%01f	d	112d4454fb210940	332e313431353933
%-1.2f	d	112d4454fb210940	332e3134
%012.0f	d	756b7e54346f9d41	303030313233343536373839
%#0f	d	0000000000000080	2d302e303030303030
% 12f	d	00000000000004c0	2020202d322e353030303030
%+1.2f	d	000000000000f0ff	2d696e66
%+012.0f	d	dd9409f77e2e203f	2b3030303030303030303030
%-.2f	d	dd9409f77e2e203f	302e3030
%+.f	d	0000000000000080	2d30
%f	d	bbbdd7d9df7cdb3d	302e303030303030
%+.f	d	000000000000f07f	2b696e66
% 0.f	d	000000000000f0ff	2d696e66
%1.10f	d	000000007f842e41	3939393939392e35303030303030303030
%-1.f	d	0080e03779c34143	3130303030303030303030303030303030
%012f	d	000000000000f07f	202020202020202020696e66
% 01.10f	d	00000000000004c0	2d322e35303030303030303030
% 1f	d	000000000000f8ff	2d6e616e
%#12.0f	d	000000000000f87f	2020202020202020206e616e
%+012.10g	d	000000000000f8ff	20202020202020202d6e616e
% 0.g	d	000000000000f0ff	2d696e66
%#012.0g	d	7dc39425ad49b254	3030303030312e652b313030
%+12.0g	d	000000000000e03f	20202020202020202b302e35
%+1.g	d	112d4454fb210940	2b33
%+ .0g	d	0000000000000000	2b30
%#01.g	d	7dc39425ad49b254	312e652b313030
%#012.10g	d	000000000000e03f	302e35303030303030303030
%+ g	d	000000000000f07f	2b696e66
%+0.0g	d	0080e03779c34143	2b31652b3136
%-12.g	d	000000000000f8ff	2d6e616e2020202020202020
% .g	d	000000000000f07f	20696e66
%+.g	d	756b7e54346f9d41	2b31652b3038
%+012.0g	d	0000000000000080	2d3030303030303030303030
%-+g	d	9a9999999999a93f	2b302e3035
%#012.10g	d	7dc39425ad49b254	312e303030303030303030652b313030
% 12g	d	bbbdd7d9df7cdb3d	2020202020202031652d3130
%+ 12.0g	d	0000000000000080	202020202020202020202d30
%1.2g	d	0080e03779c34143	31652b3136
%012g	d	112d4454fb210940	3030303030332e3134313539
% 0.10g	d	000000000000f83f	20312e35
% 1g	d	000000205fa00242	2031652b3130
%1.g	d	9a9999999999a93f	302e3035
%-+12.0g	d	0000000000000080	2d3020202020202020202020
%+.0g	d	000000000000f83f	2b32
%#12.g	d	0080e03779c34143	202020202020312e652b3136
%+ 12.0g	d	bbbdd7d9df7cdb3d	2020202020202b31652d3130
% 01g	d	7dc39425ad49b254	2031652b313030
% 12.2g	d	000000000000f83f	202020202020202020312e35
% 0.0g	d	0080e03779c34143	2031652b3136
%#.0g	d	0000000000000080	2d302e
%+ 1.0g	d	000000000000f87f	2b6e616e
%+01.2g	d	00003426f56b0c43	2b31652b3135
%01.0g	d	756b7e54346f9d41	31652b3038
%#1.0g	d	000000000000f83f	322e
%-#.0g	d	000000000000f8ff	2d6e616e
%#.2g	d	0000000000000080	2d302e30
%01.10g	d	0080e03779c34143	31652b3136
%+ .10g	d	dd9409f77e2e203f	2b302e303030313233343536
%1.g	d	7dc39425ad49b254	31652b313030
%1.g	d	0080e03779c34143	31652b3136
%-+1g	d	00003426f56b0c43	2b31652b3135
%#012.0g	d	00000000000004c0	2d303030303030303030322e
%#12.10g	d	000000000000f87f	2020202020202020206e616e
%01.0g	d	0000000000000000	30
%06c	i	0	2020202020
%01c	i	122	7a
%-1c	i	32	20
%-6c	i	122	7a2020202020
%+1c	i	255	ff
%+c	i	255	ff
%+6c	i	32	202020202020
%-1c	i	122	7a
%1c	i	65	41
%6c	i	0	2020202020
%1c	i	255	ff
%+1c	i	65	41
%0c	i	65	41
%6c	i	32	202020202020
%-1c	i	255	ff
%6c	i	122	20202020207a
%+c	i	32	20
%01c	i	0	
%06c	i	32	202020202020
%c	i	65	41
%06c	i	122	20202020207a
%+1c	i	122	7a
%+6c	i	65	202020202041
%1c	i	32	20
%-1c	i	0	
%+1c	i	0	
%06c	i	255	2020202020ff
%6c	i	255	2020202020ff
%-6c	i	32	202020202020
%-6c	i	65	412020202020
%-+5.8d	i	-42	2d3030303030303432
%-1.d	i	-42	2d3432
%+012d	i	42	2b3030303030303030303432
% 012.8d	i	42	202020203030303030303432
%+012.3d	i	1	20202020202020202b303031
%-1.8d	i	0	3030303030303030
%+5.d	i	42	20202b3432
%+12.8d	i	0	2020202b3030303030303030
%+.8d	i	42	2b3030303030303432
%1.d	i	-2147483648	2d32313437343833363438
%+5.0d	i	2147483647	2b32313437343833363437
% 012.8d	i	1	202020203030303030303031
%+1.d	i	0	2b
%+ .0d	i	-42	2d3432
%-+12.d	i	0	2b2020202020202020202020
%+5.8d	i	42	2b3030303030303432
%+.d	i	-42	2d3432
%1.3d	i	-2147483648	2d32313437343833363438
%.d	i	2147483647	32313437343833363437
%-12d	i	-2147483648	2d3231343734383336343820
%+ 12.d	i	1	202020202020202020202b31
%+1.3d	i	0	2b303030
% 01.8d	i	1	203030303030303031
% 1.0d	i	2147483647	2032313437343833363437
% 5.3d	i	2147483647	2032313437343833363437
%01d	i	1	31
% 5.3d	i	42	2020303432
%012.d	i	1	202020202020202020202031
%+ 5.0d	i	2147483647	2b32313437343833363437
%0.3d	i	-2147483648	2d32313437343833363438
%-+5.0d	i	-1	2d31202020
%01.8d	i	42	3030303030303432
% 0.8d	i	2147483647	2032313437343833363437
%-d	i	2147483647	32313437343833363437
%+0d	i	0	2b30
% 012.0d	i	-2147483648	202d32313437343833363438
%+ 12.0d	i	0	20202020202020202020202b
% 0.8d	i	42	203030303030303432
%+.d	i	0	2b
%+5.0d	i	-42	20202d3432
%+ 12.8d	i	42	2020202b3030303030303432
%+ 5.d	i	0	202020202b
%1.0d	i	1	31
% 05d	i	42	2030303432
% .3d	i	-1	2d303031
%.0d	i	0	
%+5.0d	i	-1	2020202d31
%+12.8d	i	-2147483648	202d32313437343833363438
%+1.8d	i	0	2b3030303030303030
%+ .0d	i	-2147483648	2d32313437343833363438
%+.0d	i	-1	2d31
%-.0d	i	42	3432
%+ 12.0d	i	2147483647	202b32313437343833363437
%+ .d	i	-1	2d31
%-12.0d	i	2147483647	323134373438333634372020
%12.d	i	-42	2020202020202020202d3432
%0.d	i	-1	2d31
% 1d	i	42	203432
%05.d	i	-2147483648	2d32313437343833363438
%5.d	i	2147483647	32313437343833363437
%-5.8d	i	-42	2d3030303030303432
%+ 5.8d	i	42	2b3030303030303432
% 05.d	i	-1	2020202d31
%-.0d	i	-42	2d3432
% 05.0d	i	1	2020202031
%+ 5.3d	i	1	202b303031
%+ 5.d	i	-1	2020202d31
% 1.8d	i	0	203030303030303030
%+ 5.8d	i	-2147483648	2d32313437343833363438
%+ .8d	i	-1	2d3030303030303031
%+ 5.8i	i	1	2b3030303030303031
%0.i	i	1	31
%+ 12.8i	i	0	2020202b3030303030303030
%01.8i	i	42	3030303030303432
% 1.i	i	0	20
% 05.3i	i	-1	202d303031
%+1.0i	i	-42	2d3432
% 0.3i	i	0	20303030
%+.0i	i	-2147483648	2d32313437343833363438
%+05.8i	i	42	2b3030303030303432
% 05i	i	-42	2d30303432
%-+1.3i	i	-1	2d303031
%-.i	i	0	
%0.3i	i	0	303030
% 01.0i	i	-2147483648	2d32313437343833363438
% 5.3i	i	-2147483648	2d32313437343833363438
%-+.8i	i	-1	2d3030303030303031
%+.0i	i	-42	2d3432
%+5.3i	i	-42	202d303432
%+0.i	i	0	2b
%+1.8i	i	42	2b3030303030303432
%01.0i	i	0	20
% 012.i	i	0	202020202020202020202020
% 5.i	i	-1	2020202d31
%-5.3i	i	0	3030302020
%+012i	i	0	2b3030303030303030303030
%+ 1.0i	i	-1	2d31
%+12i	i	42	2020202020202020202b3432
% 12.0i	i	-42	2020202020202020202d3432
%+12i	i	1	202020202020202020202b31
%#8ld	l	-1	2020202020202d31
% ld	l	-9223372036854775808	2d39323233333732303336383534373735383038
%0ld	l	0	30
% ld	l	-1	2d31
%+8ld	l	-1	2020202020202d31
% ld	l	9223372036854775807	2039323233333732303336383534373735383037
%-8ld	l	0	3020202020202020
%+8ld	l	9223372036854775807	2b39323233333732303336383534373735383037
%+8ld	l	0	2020202020202b30
%8ld	l	-1	2020202020202d31
%+8ld	l	-9223372036854775808	2d39323233333732303336383534373735383038
%ld	l	-1	2d31
%#ld	l	-9223372036854775808	2d39323233333732303336383534373735383038
% 8ld	l	-1	2020202020202d31
% 8li	l	0	2020202020202030
%#8li	l	-1	2020202020202d31
%li	l	-1	2d31
% li	l	0	2030
%+8li	l	-1	2020202020202d31
%0li	l	-1	2d31
%08li	l	-9223372036854775808	2d39323233333732303336383534373735383038
%+li	l	9223372036854775807	2b39323233333732303336383534373735383037
%0li	l	0	30
%8li	l	0	2020202020202030
%6p	p	0	20286e696c29
%024p	p	305441741	307830303030303030303030303030303132333461626364
%24p	p	305441741	202020202020202020202020202030783132333461626364
%024p	p	956397711122	307830303030303030303030303064656164626565663132
%p	p	956397711122	307864656164626565663132
%24p	p	956397711122	202020202020202020202020307864656164626565663132
%06p	p	0	20286e696c29
%p	p	305441741	30783132333461626364
%6p	p	956397711122	307864656164626565663132
%0p	p	956397711122	307864656164626565663132
%6p	p	305441741	30783132333461626364
%-6p	p	305441741	30783132333461626364
%-24p	p	0	286e696c2920202020202020202020202020202020202020
%-p	p	305441741	30783132333461626364
%-24p	p	305441741	307831323334616263642020202020202020202020202020
%24p	p	0	20202020202020202020202020202020202020286e696c29
%06p	p	305441741	30783132333461626364
%-24p	p	956397711122	307864656164626565663132202020202020202020202020
%#12.3s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	202020202020202020787878
%+1s	s	616263	616263
%+5.8s	s	616263	2020616263
%+.8s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	7878787878787878
% 1.s	s	616263	20
%0.0s	s	616263	
%5.0s	s	616263	2020202020
%-12s	s	68656c6c6f20776f726c64	68656c6c6f20776f726c6420
%1.3s	s	68656c6c6f20776f726c64	68656c
%#.3s	s		
% 1.8s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	7878787878787878
%-.8s	s		
%05.s	s		2020202020
%1.s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	20
%-5.s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	2020202020
%.3s	s	616263	616263
% .0s	s		
%#12.0s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	202020202020202020202020
%#.3s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	787878
%-5.8s	s	68656c6c6f20776f726c64	68656c6c6f20776f
%5s	s	68656c6c6f20776f726c64	68656c6c6f20776f726c64
%+12.3s	s	616263	202020202020202020616263
%-1.8s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	7878787878787878
%1.8s	s		20
%-5.8s	s	616263	6162632020
%12s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	78787878787878787878787878787878787878787878787878787878787878787878787878787878
%012.8s	s		202020202020202020202020
%.0s	s	616263	
%0.8s	s		
%+5s	s	68656c6c6f20776f726c64	68656c6c6f20776f726c64
%05.8s	s		2020202020
%#5.3s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	2020787878
%+12.s	s		202020202020202020202020
%12.0s	s	68656c6c6f20776f726c64	202020202020202020202020
%1s	s	68656c6c6f20776f726c64	68656c6c6f20776f726c64
%+1.3s	s		20
% 5s	s	68656c6c6f20776f726c64	68656c6c6f20776f726c64
%-5s	s	68656c6c6f20776f726c64	68656c6c6f20776f726c64
%5.s	s	616263	2020202020
%-s	s	616263	616263
%#1.3s	s		20
%1.0s	s	616263	20
%#5.s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	2020202020
%-1s	s		20
%-12.s	s		202020202020202020202020
% s	s		
%-12.s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	202020202020202020202020
%+1.3s	s	616263	616263
%-1.0s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	20
%-12.3s	s		202020202020202020202020
%012.3s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	202020202020202020787878
%+.s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	
% 1.0s	s	68656c6c6f20776f726c64	20
%-.3s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	787878
%-5.s	s		2020202020
%0.s	s		
%#5.3s	s	616263	2020616263
%-5.3s	s	616263	6162632020
%.s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	
%.0s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	
% 5.0s	s	616263	2020202020
%+.s	s	68656c6c6f20776f726c64	
%#1s	s	68656c6c6f20776f726c64	68656c6c6f20776f726c64
%-.s	s		
%#12.s	s	616263	202020202020202020202020
%+s	s		
%-5.0s	s	616263	2020202020
% 5.s	s	78787878787878787878787878787878787878787878787878787878787878787878787878787878	2020202020
%5.8s	s	68656c6c6f20776f726c64	68656c6c6f20776f
% .s	s	616263	
%#01.X	u	0	20
% 01.0X	u	255	4646
%#5X	u	4294967295	30584646464646464646
% 01.8X	u	4294967295	4646464646464646
%-+1.0X	u	4294967295	4646464646464646
%-+12.X	u	255	464620202020202020202020
%#05.8X	u	255	30583030303030304646
%+ 1.3X	u	4294967295	4646464646464646
%#X	u	4294967295	30584646464646464646
%-+1.X	u	4294967295	4646464646464646
% 12.8X	u	255	202020203030303030304646
% 012.0X	u	1	202020202020202020202031
%+12X	u	3735928559	202020204445414442454546
%+12.8X	u	0	202020203030303030303030
%01.3X	u	4294967295	4646464646464646
%+5X	u	255	2020204646
%#05.8X	u	0	3030303030303030
%+ 1X	u	1	31
%-#X	u	255	30584646
%-#1.0X	u	0	20
% 0.3X	u	4294967295	4646464646464646
%-12X	u	0	302020202020202020202020
%#.8X	u	0	3030303030303030
%01.8X	u	255	3030303030304646
%5.8X	u	3735928559	4445414442454546
%#05.o	u	255	2030333737
%-5.8o	u	4294967295	3337373737373737373737
%.8o	u	255	3030303030333737
%12.8o	u	4294967295	203337373737373737373737
% 0o	u	1	31
%-#1.o	u	3735928559	303333363533333337333537
%+ 1o	u	255	333737
% 1o	u	255	333737
%#5o	u	4294967295	303337373737373737373737
%+.0o	u	0	
%5.o	u	1	2020202031
%-.0o	u	3735928559	3333363533333337333537
% 05o	u	4294967295	3337373737373737373737
%#012o	u	4294967295	303337373737373737373737
%012.3o	u	3735928559	203333363533333337333537
%+ .3o	u	255	333737
%-+1.o	u	255	333737
% 05.0o	u	1	2020202031
% 5.3o	u	3735928559	3333363533333337333537
%+05.8o	u	0	3030303030303030
% .3o	u	3735928559	3333363533333337333537
% 012.3o	u	255	202020202020202020333737
% 12o	u	1	202020202020202020202031
%5.0o	u	255	2020333737
%#12.3o	u	255	202020202020202030333737
%+1.3o	u	4294967295	3337373737373737373737
%+o	u	0	30
% 1.8o	u	4294967295	3337373737373737373737
%#5.o	u	4294967295	303337373737373737373737
%o	u	1	31
% 1.3o	u	3735928559	3333363533333337333537
%05.8o	u	4294967295	3337373737373737373737
%0.o	u	4294967295	3337373737373737373737
%+0o	u	4294967295	3337373737373737373737
%0.3o	u	255	333737
% .3u	u	255	323535
%1.8u	u	4294967295	34323934393637323935
%+ 1u	u	3735928559	33373335393238353539
% 12.u	u	1	202020202020202020202031
%+12u	u	1	202020202020202020202031
%05.0u	u	255	2020323535
%+1.0u	u	0	20
%u	u	4294967295	34323934393637323935
%01u	u	1	31
%012.3u	u	3735928559	202033373335393238353539
%-.0u	u	1	31
%-+.0u	u	3735928559	33373335393238353539
% 5.0u	u	255	2020323535
%-+1.8u	u	1	3030303030303031
% 01.3u	u	3735928559	33373335393238353539
%+5.0u	u	0	2020202020
% .8u	u	4294967295	34323934393637323935
%-+1.u	u	4294967295	34323934393637323935
%-#12.8u	u	0	303030303030303020202020
%.0u	u	0	
%-.8u	u	0	3030303030303030
% 1.3u	u	4294967295	34323934393637323935
%#01.u	u	0	20
%-.3u	u	0	303030
%-12.0u	u	0	202020202020202020202020
%#.3u	u	1	303031
%+05u	u	255	3030323535
%5u	u	3735928559	33373335393238353539
%#u	u	1	31
%1u	u	4294967295	34323934393637323935
% 12.0u	u	4294967295	202034323934393637323935
% 12.3u	u	3735928559	202033373335393238353539
% 0.0u	u	255	323535
%+12.u	u	4294967295	202034323934393637323935
%-.0u	u	255	323535
%+01.x	u	4294967295	6666666666666666
%-+12x	u	4294967295	666666666666666620202020
%#012.8x	u	0	202020203030303030303030
%-#5.3x	u	1	3078303031
%-12.x	u	4294967295	666666666666666620202020
% 01.8x	u	4294967295	6666666666666666
%+ 1.8x	u	1	3030303030303031
%-#.8x	u	3735928559	30786465616462656566
%#0x	u	255	30786666
%+ 1x	u	1	31
%+05.3x	u	4294967295	6666666666666666
%012.x	u	4294967295	202020206666666666666666
%-#12x	u	3735928559	307864656164626565662020
%0.8x	u	0	3030303030303030
%-#.x	u	1	307831
%-+1.0x	u	3735928559	6465616462656566
%-12.8x	u	3735928559	646561646265656620202020
% 5.3x	u	3735928559	6465616462656566
%-#1x	u	4294967295	30786666666666666666
%+012.8x	u	3735928559	202020206465616462656566
% 0.x	u	1	31
%-12.3x	u	255	306666202020202020202020
%5.0x	u	3735928559	6465616462656566
%#05.0x	u	1	2020307831
%#05.8x	u	255	30783030303030306666
%+ 1.8x	u	0	3030303030303030
%-+5.0x	u	0	2020202020
% 0x	u	1	31
%#1.x	u	0	20
%-#1.3x	u	4294967295	30786666666666666666
% 012.x	u	4294967295	202020206666666666666666
%#01.3x	u	1	3078303031
%-+1.x	u	3735928559	6465616462656566
%-12x	u	3735928559	646561646265656620202020
%+ 5.3x	u	0	2020303030
"#;

    fn conversion(kind: &str, argument: &str) -> Conversion {
        match kind {
            "i" => Conversion::Int(argument.parse::<i64>().unwrap() as i32),
            "l" => Conversion::Long(argument.parse().unwrap()),
            "u" => Conversion::UInt(argument.parse().unwrap()),
            "L" => Conversion::ULong(argument.parse().unwrap()),
            "p" => Conversion::Pointer(argument.parse().unwrap()),
            "d" => {
                let bytes: Vec<u8> = (0..8)
                    .map(|i| u8::from_str_radix(&argument[2 * i..2 * i + 2], 16).unwrap())
                    .collect();
                Conversion::Real(f64::from_le_bytes(bytes.try_into().unwrap()))
            }
            "s" => Conversion::Text(hex(argument)),
            other => panic!("kind {other}"),
        }
    }

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len() / 2)
            .map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn every_conversion_matches_the_c_library() {
        let mut checked = 0;
        for line in GLIBC_CASES.lines().filter(|line| !line.is_empty()) {
            let fields: Vec<&str> = line.split('\t').collect();
            let (aux, kind, argument, expected) = (fields[0], fields[1], fields[2], hex(fields[3]));
            let got = snprintf_conversion(aux.as_bytes(), &conversion(kind, argument));
            assert_eq!(
                got,
                expected,
                "{aux:?} ({kind} {argument}): {:?} != {:?}",
                String::from_utf8_lossy(&got),
                String::from_utf8_lossy(&expected)
            );
            checked += 1;
        }
        assert_eq!(checked, 583);
    }

    fn cstr(text: &str) -> CString {
        CString::new(text).unwrap()
    }

    fn run(max: usize, fmt: &str, args: &[VariadicArg]) -> (usize, Vec<u8>) {
        let mut buffer = [b'#'; 128];
        let result = strnfmt(&mut buffer, max, Some(&cstr(fmt)), args);
        let end = buffer.iter().position(|&byte| byte == 0).unwrap();
        (result, buffer[..end].to_vec())
    }

    fn text(value: &str) -> VariadicArg {
        VariadicArg::Text(cstr(value))
    }

    #[test]
    fn the_oracle_form_vector_cases_are_reproduced() {
        // `vec-form` (parity/reference/z/form.json): the same calls the capture makes
        let args = |s: &str, number: i64, unsigned: u64, c: i64| {
            vec![
                text(s),
                VariadicArg::Signed(number),
                VariadicArg::Unsigned(unsigned),
                VariadicArg::Signed(c),
            ]
        };
        // the capture passes four arguments to five conversions: `%x` takes `c` and `%c` takes
        // a fifth that is whatever the C left on the stack (here 0x5d)
        let mut mixed = args("x", -12, 0xbeef, b'Z'.into());
        mixed.push(VariadicArg::Signed(0x5d));
        let (n, out) = run(64, "%s:%d:%u:%x:%c", &mixed);
        assert_eq!((n, out), (16, b"x:-12:48879:5a:]".to_vec()));
        let (n, out) = run(
            64,
            "[%.3s][%+06d][%08x]",
            &args("truncate", 42, 0x2a, b'x'.into()),
        );
        assert_eq!((n, out), (23, b"[tru][+00042][0000002a]".to_vec()));
        let (n, out) = run(5, "%s:%d", &args("abcdef", 1234, 0, b'x'.into()));
        assert_eq!((n, out), (4, b"abcd".to_vec()));
        let (n, out) = run(1, "%s", &args("abc", 0, 0, b'x'.into()));
        assert_eq!((n, out), (0, Vec::new()));
        // `%c` takes the first argument, the string pointer, whose low byte was 0x61
        let (n, out) = run(64, "100%% %c", &[VariadicArg::Signed(0x61)]);
        assert_eq!((n, out), (6, b"100% a".to_vec()));
    }

    #[test]
    fn a_format_error_empties_the_buffer_and_returns_zero() {
        // an illegal conversion, an unterminated sequence, a sequence over 100 characters
        for fmt in ["ab%q", "abc%", "abc%5", "%hd", "x%zd"] {
            let (n, out) = run(64, fmt, &[VariadicArg::Signed(1)]);
            assert_eq!((n, out), (0, Vec::new()), "{fmt}");
        }
        let long = format!("x%{}d", "5".repeat(120));
        assert_eq!(run(64, &long, &[VariadicArg::Signed(1)]), (0, Vec::new()));
        // the scan goes on after the buffer is full, so a later error still empties it
        let (n, out) = run(4, "abcdef%q", &[]);
        assert_eq!((n, out), (3, b"abc".to_vec()));
        let (n, out) = run(4, "%s%q", &[text("abcdef")]);
        assert_eq!((n, out), (0, Vec::new()));
    }

    #[test]
    fn star_takes_its_value_from_the_arguments_and_a_negative_one_left_justifies() {
        let args = [VariadicArg::Signed(6), VariadicArg::Signed(42)];
        assert_eq!(run(64, "[%*d]", &args), (8, b"[    42]".to_vec()));
        let args = [VariadicArg::Signed(-6), VariadicArg::Signed(42)];
        assert_eq!(run(64, "[%*d]", &args), (8, b"[42    ]".to_vec()));
        let args = [VariadicArg::Signed(2), text("hello")];
        assert_eq!(run(64, "[%-.*s]", &args), (4, b"[he]".to_vec()));
        let args = [
            VariadicArg::Signed(7),
            VariadicArg::Signed(3),
            text("hello"),
        ];
        assert_eq!(run(64, "[%*.*s]", &args), (9, b"[    hel]".to_vec()));
    }

    #[test]
    fn strings_integers_and_the_length_modifier_follow_the_c() {
        // NULL (Pointer(0)) is the empty string; `%ld` reads 64 bits, `%d` the low 32
        assert_eq!(
            run(64, "[%s]", &[VariadicArg::Pointer(0)]),
            (2, b"[]".to_vec())
        );
        assert_eq!(
            run(64, "%ld", &[VariadicArg::Signed(-9_000_000_000)]).1,
            b"-9000000000"
        );
        assert_eq!(run(64, "%d", &[VariadicArg::Signed(0x1_0000_0005)]).1, b"5");
        assert_eq!(
            run(64, "%lu", &[VariadicArg::Unsigned(u64::MAX)]).1,
            b"18446744073709551615"
        );
        assert_eq!(
            run(64, "%x", &[VariadicArg::Unsigned(u64::MAX)]).1,
            b"ffffffff"
        );
        assert_eq!(
            run(
                64,
                "%c%c",
                &[VariadicArg::Signed(65), VariadicArg::Signed(66)]
            )
            .1,
            b"AB"
        );
        // a NUL character ends the conversion's text: nothing is appended
        assert_eq!(run(64, "a%cb", &[VariadicArg::Signed(0)]).1, b"ab");
        // `%ls` takes the string as its code units and keeps the `%s` rules
        assert_eq!(run(64, "[%-6ls]", &[text("abc")]).1, b"[abc   ]");
    }

    #[test]
    fn the_real_conversions_are_the_c_librarys() {
        let real = |fmt: &str, value: f64| run(128, fmt, &[VariadicArg::Real(value)]).1;
        assert_eq!(real("%f", 6.28125), b"6.281250");
        assert_eq!(real("%.2f", 2.675), b"2.67");
        assert_eq!(real("%e", 12345.678), b"1.234568e+04");
        assert_eq!(real("%g", 0.0001), b"0.0001");
        assert_eq!(real("%g", 1e-5), b"1e-05");
        assert_eq!(real("%G", 1e20), b"1E+20");
        assert_eq!(real("%8.1f", -0.05), b"    -0.1");
    }

    #[test]
    fn strnfcat_appends_within_the_limit_and_formatting_resizes_its_buffer() {
        let mut buffer = *b"ab\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
        let mut end = 2;
        strnfcat(
            &mut buffer,
            16,
            &mut end,
            Some(&cstr("%s-%d")),
            &[text("xy"), VariadicArg::Signed(7)],
        );
        assert_eq!((end, &buffer[..end]), (6, &b"abxy-7"[..]));
        // a full buffer is left alone (paranoia)
        let mut full = 16;
        strnfcat(&mut buffer, 16, &mut full, Some(&cstr("zzz")), &[]);
        assert_eq!(full, 16);
        // `format` grows its buffer: a result longer than 1,023 bytes
        let mut format_buffer = FormatBuffer::default();
        let long = "q".repeat(3000);
        let formatted = format(&mut format_buffer, Some(&cstr("<%s>")), &[text(&long)]);
        assert_eq!(formatted.to_bytes().len(), 1023 + 2);
        let again = format(&mut format_buffer, None, &[]);
        assert_eq!(
            again.to_bytes().len(),
            1025,
            "a NULL format yields the last result"
        );
        vformat_kill(&mut format_buffer);
        assert_eq!(format_buffer, FormatBuffer::default());
    }
}
