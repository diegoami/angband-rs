#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
//! Low-level string handling and other utilities (`z-util.c`, `z-util.h`,
//! `h-basic.h`, and the one function of `z-virt.c` that is ported).
//!
//! A C `char *` string is a NUL-terminated byte buffer here: a `&CStr` for a
//! string that is only read, a `&mut [u8]` (terminated inside the slice) for one
//! that is written, and an index into a buffer for a position inside a string
//! (`utf8_fskip`, `utf8_rskip`, `my_stristr`). The process globals of the C
//! (`argv0`, `plog_aux`, `quit_aux`, the `text_*_hook`s) are the [`Log`] and
//! [`TextHooks`] a frontend supplies (ARCHITECTURE §6 "Logging and exit").

use crate::types::misc::{MyRational, Wchar};
use std::ffi::{CStr, CString};

mod printable_c_utf8;

// ---------------------------------------------------------------------------
// h-basic.h: the math macros and the character manipulation.
// ---------------------------------------------------------------------------

/// `MIN(a,b)` (`h-basic.h:168`): the second argument when the first is greater.
pub fn min<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        b
    } else {
        a
    }
}

/// `MAX(a,b)` (`h-basic.h:169`): the second argument when the first is less.
pub fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        b
    } else {
        a
    }
}

/// `ABS(a)` (`h-basic.h:170`). Like the macro, it does not guard `INT_MIN`.
pub fn abs(a: i32) -> i32 {
    if a < 0 {
        a.wrapping_neg()
    } else {
        a
    }
}

/// `SGN(a)` (`h-basic.h:171`).
pub fn sgn(a: i32) -> i32 {
    if a < 0 {
        -1
    } else {
        i32::from(a != 0)
    }
}

/// `CMP(a,b)` (`h-basic.h:172`).
pub fn cmp<T: PartialOrd>(a: T, b: T) -> i32 {
    if a < b {
        -1
    } else if b < a {
        1
    } else {
        0
    }
}

/// `A2I(X)` (`h-basic.h:197`): a lowercase letter to its index.
pub fn a2i(x: i32) -> i32 {
    x - i32::from(b'a')
}

/// `I2A(X)` (`h-basic.h:198`): an index to its lowercase letter.
pub fn i2a(x: i32) -> i32 {
    x + i32::from(b'a')
}

/// `D2I(X)` (`h-basic.h:199`): a digit to its value.
pub fn d2i(x: i32) -> i32 {
    x - i32::from(b'0')
}

/// `I2D(X)` (`h-basic.h:200`): a value to its digit.
pub fn i2d(x: i32) -> i32 {
    x + i32::from(b'0')
}

/// `PLURAL(n)` (`z-util.h:65`).
pub fn plural(n: i32) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

/// `VERB_AGREEMENT(count, singular, plural)` (`z-util.h:70`).
pub fn verb_agreement<'a>(count: i32, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1 {
        singular
    } else {
        plural
    }
}

// ---------------------------------------------------------------------------
// The C locale functions' view of a byte.
// ---------------------------------------------------------------------------

/// `toupper((unsigned char) c)` in the oracle's locale (`LC_ALL=C.UTF-8`):
/// only ASCII letters change, so a byte of a multibyte character is itself.
fn c_toupper(c: u8) -> u8 {
    c.to_ascii_uppercase()
}

/// `tolower((unsigned char) c)`, as `c_toupper`.
fn c_tolower(c: u8) -> u8 {
    c.to_ascii_lowercase()
}

/// The byte at `i` of a string whose terminator the C would read: past the
/// slice is the NUL the C finds there.
fn byte_at(s: &[u8], i: usize) -> u8 {
    s.get(i).copied().unwrap_or(0)
}

/// `strlen` of a buffer terminated inside the slice (the slice's end is the
/// terminator when none is stored).
fn c_strlen(s: &[u8]) -> usize {
    s.iter().position(|&b| b == 0).unwrap_or(s.len())
}

// ---------------------------------------------------------------------------
// UTF-8
// ---------------------------------------------------------------------------

/// Count the number of characters in a UTF-8 encoded string
///
/// Taken from http://canonical.org/~kragen/strlen-utf8.html
/// Port of `src/z-util.c:utf8_strlen:66-74`.
pub fn utf8_strlen(s: &CStr) -> usize {
    let s = s.to_bytes();
    let mut j = 0;
    for &c in s {
        if (c & 0xc0) != 0x80 {
            j += 1;
        }
    }
    j
}

/// Clip a null-terminated UTF-8 string 's' to 'n' unicode characters.
/// e.g. utf8_clipto("example", 4) will clip after 'm', resulting in 'exam'.
///
/// `s` holds the terminator (the C reads and writes it); a buffer without one
/// is the C's out-of-bounds read, here an index panic.
/// Port of `src/z-util.c:utf8_clipto:80-101`.
pub fn utf8_clipto(s: &mut [u8], n: usize) {
    let mut i = 0;
    let mut j = 0usize;
    let mut terminate_next = false;

    if n == 0 {
        s[i] = 0;
        return;
    }

    while s[i] != 0 {
        if (s[i] & 0xc0) != 0x80 {
            j += 1;
            if terminate_next {
                break;
            }
            if j == n {
                terminate_next = true;
            }
        }
        i += 1;
    }
    s[i] = 0;
}

/// Advance a pointer to a UTF-8 buffer by a given number of Unicode code points.
/// \param s Is the pointer to advance.
/// \param n Is the number of code points to skip over.
/// \param lim If not NULL, is the limit for how far to advance.
/// \return If s could be advanced by n code points before reaching lim (if
/// lim is not NULL) or before reaching the end of the input, the returned
/// value is the incremented pointer.  Otherwise, the returned value is NULL.
/// If n is zero, the return value may be different than s if s does not
/// point to the start of a code point.  In that case, the returned value will
/// point to the start of the next code point.
///
/// A pointer is an index into `buf`: `s` and `lim` are the offsets of the C
/// pointers from the start of the buffer, and the result is an offset too
/// (`None` is NULL). The buffer holds its terminator.
/// Port of `src/z-util.c:utf8_fskip:115-134`.
pub fn utf8_fskip(buf: &[u8], s: usize, n: usize, lim: Option<usize>) -> Option<usize> {
    let mut s = s;
    let mut n = n;
    loop {
        if buf[s] == 0 {
            // Reached the end of the input.
            return if n > 0 { None } else { Some(s) };
        }
        if (buf[s] & 0xc0) != 0x80 {
            // It's not marked as a continuation byte.
            if n == 0 {
                return Some(s);
            }
            n -= 1;
        }
        if Some(s) == lim {
            return None;
        }
        s += 1;
    }
}

/// Decrement a pointer to a UTF-8 buffer by a given number of Unicode code
/// points.
/// \param s Is the pointer to decrement.
/// \param n Is the number of code points to skip over.
/// \param lim Is the limit for how far to backtrack.  Must not be NULL.
/// \return If s could be decremented by n code points before reaching lim,
/// the returned value is the decremented pointer.  Otherwise, the returned
/// value is NULL.  If n is zero, the return value may be different than s
/// if s does not point to the start of a code point.  In that case, the
/// returned valued will be the start of the first code point prior to s or
/// NULL, if the start of a code point could not be found before reaching lim.
///
/// Offsets into `buf`, as for [`utf8_fskip`].
/// Port of `src/z-util.c:utf8_rskip:149-164`.
pub fn utf8_rskip(buf: &[u8], s: usize, n: usize, lim: usize) -> Option<usize> {
    let mut s = s;
    let mut n = n;
    loop {
        if (buf[s] & 0xc0) != 0x80 {
            // It's not marked as a continuation byte.
            if n == 0 {
                return Some(s);
            }
            n -= 1;
        }
        if s == lim {
            return None;
        }
        s -= 1;
    }
}

/// Convert a sequence of UTF-32 values, in the native byte order, to UTF-8.
/// \param out Is the pointer to the buffer to hold the conversion.
/// \param n_out Is the number of char-sized units that can be placed in out.
/// \param in Is the pointer to the sequence to convert.
/// \param n_in Is the maximum number of values to convert from in.  Conversion
/// will terminate before that if the sequence to convert contains a zero or
/// something that is not a valid Unicode code point (either larger than
/// 0x10FFFF or in the range of 0xD800 to 0xDFFF reserved for surrogate pairs)
/// or if the next value to convert would cause the output buffer to overflow.
/// \param pn_cnvt If not NULL, *pn_cnvt will be set to the number of UTF-32
/// values converted.
/// \return The returned value is the number of char-sized units, excluding
/// the terminating null character, written to out.  The returned value will
/// be less than n_out if n_out is greater than zero.
/// Port of `src/z-util.c:utf32_to_utf8:182-254`.
pub fn utf32_to_utf8(
    out: &mut [u8],
    n_out: usize,
    r#in: &[u32],
    n_in: usize,
    pn_cnvt: Option<&mut usize>,
) -> usize {
    let mut n_out = n_out;
    let mut nwritten = 0usize;
    let mut i = 0usize;
    let in_lim = n_in;

    loop {
        if i == in_lim {
            break;
        }
        let v = r#in[i];
        if v <= 0x7f {
            // Encoded as single byte.
            if v == 0 {
                break;
            }
            if n_out <= 1 {
                break;
            }
            out[nwritten] = v as u8;
            nwritten += 1;
            n_out -= 1;
        } else if v <= 0x7ff {
            // Encoded as two bytes.
            if n_out <= 2 {
                break;
            }
            out[nwritten] = (0xc0 + ((v & 0x7c0) >> 6)) as u8;
            out[nwritten + 1] = (0x80 + (v & 0x3f)) as u8;
            nwritten += 2;
            n_out -= 2;
        } else if v <= 0xffff {
            // Encoded as three bytes.
            if (0xd800..=0xdfff).contains(&v) {
                // Those are reserved for UTF-16 surrogate pairs and should not
                // be encoded.
                break;
            }
            if n_out <= 3 {
                break;
            }
            out[nwritten] = (0xe0 + ((v & 0xf000) >> 12)) as u8;
            out[nwritten + 1] = (0x80 + ((v & 0xfc0) >> 6)) as u8;
            out[nwritten + 2] = (0x80 + (v & 0x3f)) as u8;
            nwritten += 3;
            n_out -= 3;
        } else if v <= 0x10ffff {
            // Encoded as four bytes.  The upper limit of 0x10ffff is imposed by
            // the limits of UTF-16.  Without that, the four byte encoding can
            // handle values up to 0x1fffff.
            if n_out <= 4 {
                break;
            }
            out[nwritten] = (0xf0 + ((v & 0x1c0000) >> 18)) as u8;
            out[nwritten + 1] = (0x80 + ((v & 0x3f000) >> 12)) as u8;
            out[nwritten + 2] = (0x80 + ((v & 0xfc0) >> 6)) as u8;
            out[nwritten + 3] = (0x80 + (v & 0x3f)) as u8;
            nwritten += 4;
            n_out -= 4;
        } else {
            break;
        }
        i += 1;
    }
    if n_out > 0 {
        out[nwritten] = 0;
    }
    if let Some(pn_cnvt) = pn_cnvt {
        *pn_cnvt = i;
    }
    nwritten
}

/// Return whether a given UTF-32 value corresponds to a printable character.
///
/// The similar standard library functions are isprint() and iswprint().
/// Choose not to use those because both depend on the locale and only want
/// to use the locale when converting a keyboard event to a keycode and when
/// converting internally stored text to a final form for display.  Between
/// those two points, use fixed encodings:  UTF-32 for single keycodes and
/// UTF-8 for bulk storage of text.  Also, isprint() is, in general, limited
/// to distinguishing 8 bits, and the wchar_t for iswprint() is, at least on
/// Windows, a 16-bit type.
/// Port of `src/z-util.c:utf32_isprint:268-381`.
pub fn utf32_isprint(v: u32) -> bool {
    // Switch based on the plane (each plane has 2^16 code points).
    match (v & 0xff0000) >> 16 {
        0 => {
            // Is the basic multilingual plane.  Most things are here.
            match (v & 0xff00) >> 8 {
                0 => {
                    // C0 control characters, DEL, and C1 controls are not
                    // printable.
                    if v <= 0x1f || (0x7f..=0x9f).contains(&v) {
                        return false;
                    }
                }
                0xd8..=0xdf => {
                    // Used for surrogate pairs in UTF-16.
                    return false;
                }
                0xfd => {
                    // Part of the arabic presentation forms-a block is
                    // guaranteed to not be used for characters.
                    if (0xfdd0..=0xfdef).contains(&v) {
                        return false;
                    }
                }
                0xfe => {
                    // The variation selectors indicate how to present a
                    // preceding character.  Treat as not printable.  Also
                    // exclude the byte-order mark, 0xfeff.
                    if (v & 0xfff0) == 0xfe00 || v == 0xfeff {
                        return false;
                    }
                }
                0xff => {
                    // Interlinear annotation marks are not printable.
                    if (0xfff9..=0xfffb).contains(&v) {
                        return false;
                    }
                }
                _ => {
                    // Do no special casing for the rest.
                }
            }
        }
        // The supplemental multilingual plane, the supplemental ideographic
        // plane and the tertiary ideographic plane: no special casing.
        1..=3 => {}
        // Those planes are currently unassigned.  Assume unprintable.
        4..=13 => return false,
        // The supplemental special-purpose plane: tags and variant selectors.
        // Assume all are unprintable.
        14 => return false,
        // These are private use planes.  Assume that no special cases are
        // necessary.
        15 | 16 => {}
        // Is not a valid Unicode code point.
        _ => return false,
    }

    // Assume printable unless it is xxfffe or xxffff which are guaranteed to not
    // be characters (i.e. the code points in the basic multilingual plane used
    // as byte-order marks).
    (v & 0xfffe) != 0xfffe
}

// ---------------------------------------------------------------------------
// Strings
// ---------------------------------------------------------------------------

/// Case insensitive comparison between two strings
/// Port of `src/z-util.c:my_stricmp:386-412`.
pub fn my_stricmp(s1: &CStr, s2: &CStr) -> i32 {
    let s1 = s1.to_bytes();
    let s2 = s2.to_bytes();
    let mut i = 0;

    // Just loop
    loop {
        // We've reached the end of both strings simultaneously
        if byte_at(s1, i) == 0 && byte_at(s2, i) == 0 {
            // We're still here, so s1 and s2 are equal
            return 0;
        }

        // `char` is signed on the oracle's target.
        let ch1 = c_toupper(byte_at(s1, i)) as i8;
        let ch2 = c_toupper(byte_at(s2, i)) as i8;

        // If the characters don't match
        if ch1 != ch2 {
            // return the difference between them
            return i32::from(ch1) - i32::from(ch2);
        }

        // Step on through both strings
        i += 1;
    }
}

/// Case insensitive comparison between the first n characters of two strings
/// Port of `src/z-util.c:my_strnicmp:418-433`.
pub fn my_strnicmp(a: &CStr, b: &CStr, n: i32) -> i32 {
    let a = a.to_bytes();
    let b = b.to_bytes();
    let mut n = n;
    let mut i = 0;

    // Scan the strings
    while n > 0 {
        let z1 = c_toupper(byte_at(a, i)) as i8;
        let z2 = c_toupper(byte_at(b, i)) as i8;
        if z1 < z2 {
            return -1;
        }
        if z1 > z2 {
            return 1;
        }
        if z1 == 0 {
            return 0;
        }
        i += 1;
        n -= 1;
    }

    0
}

/// An ANSI version of strstr() with case insensitivity.
///
/// In the public domain; found at:
/// http://c.snippets.org/code/stristr.c
///
/// The result is the offset of the match in `string`, `None` for NULL.
/// Port of `src/z-util.c:my_stristr:441-467`.
pub fn my_stristr(string: &CStr, pattern: &CStr) -> Option<usize> {
    let string = string.to_bytes();
    let pattern = pattern.to_bytes();
    let mut start = 0;

    while byte_at(string, start) != 0 {
        // Find start of pattern in string
        while byte_at(string, start) != 0
            && c_toupper(byte_at(string, start)) != c_toupper(byte_at(pattern, 0))
        {
            start += 1;
        }
        if byte_at(string, start) == 0 {
            return None;
        }

        let mut pptr = 0;
        let mut sptr = start;

        while c_toupper(byte_at(string, sptr)) == c_toupper(byte_at(pattern, pptr)) {
            sptr += 1;
            pptr += 1;

            // If end of pattern then pattern was found
            if byte_at(pattern, pptr) == 0 {
                return Some(start);
            }
        }
        start += 1;
    }

    None
}

/// The my_strcpy() function copies up to 'bufsize'-1 characters from 'src'
/// to 'buf' and NUL-terminates the result.  The 'buf' and 'src' strings may
/// not overlap.
///
/// my_strcpy() returns strlen(src).  This makes checking for truncation
/// easy.  Example: if (my_strcpy(buf, src, sizeof(buf)) >= sizeof(buf)) ...;
///
/// This function should be equivalent to the strlcpy() function in BSD.
/// Port of `src/z-util.c:my_strcpy:480-497`.
pub fn my_strcpy(buf: &mut [u8], src: &CStr, bufsize: usize) -> usize {
    let src = src.to_bytes();
    let mut len = src.len();
    let ret = len;

    // Paranoia
    if bufsize == 0 {
        return ret;
    }

    // Truncate
    if len >= bufsize {
        len = bufsize - 1;
    }

    // Copy the string and terminate it
    buf[..len].copy_from_slice(&src[..len]);
    buf[len] = 0;

    // Return strlen(src)
    ret
}

/// The my_strcat() tries to append a string to an existing NUL-terminated
/// string.
/// It never writes more characters into the buffer than indicated by 'bufsize'
/// and NUL-terminates the buffer.  The 'buf' and 'src' strings may not overlap.
///
/// my_strcat() returns strlen(buf) + strlen(src).  This makes checking for
/// truncation easy.  Example:
/// if (my_strcat(buf, src, sizeof(buf)) >= sizeof(buf)) ...;
///
/// This function should be equivalent to the strlcat() function in BSD.
/// Port of `src/z-util.c:my_strcat:512-524`.
pub fn my_strcat(buf: &mut [u8], src: &CStr, bufsize: usize) -> usize {
    let dlen = c_strlen(buf);

    // Is there room left in the buffer?
    if dlen + 1 < bufsize {
        // Append as much as possible
        dlen + my_strcpy(&mut buf[dlen..], src, bufsize - dlen)
    } else {
        // Return without appending
        dlen + src.to_bytes().len()
    }
}

/// Capitalise the first letter of string 'str'.
/// Port of `src/z-util.c:my_strcap:529-533`.
pub fn my_strcap(buf: Option<&mut [u8]>) {
    if let Some(buf) = buf {
        if !buf.is_empty() && buf[0] != 0 {
            buf[0] = c_toupper(buf[0]);
        }
    }
}

/// Test equality, prefix, suffix
/// Port of `src/z-util.c:streq:540-543`.
pub fn streq(a: &CStr, b: &CStr) -> bool {
    a == b
}

/// The suffix of `s` that starts `from` bytes in (`s + from`), as a string.
fn cstr_from(s: &CStr, from: usize) -> &CStr {
    CStr::from_bytes_with_nul(&s.to_bytes_with_nul()[from..]).expect("a suffix of a C string")
}

/// Determine if string "t" is a suffix of string "s"
/// Port of `src/z-util.c:suffix:549-559`.
pub fn suffix(s: &CStr, t: &CStr) -> bool {
    let tlen = t.to_bytes().len();
    let slen = s.to_bytes().len();

    // Check for incompatible lengths
    if tlen > slen {
        return false;
    }

    // Compare "t" to the end of "s"
    cstr_from(s, slen - tlen) == t
}

/// Determine if string "t" is a suffix of string "s" - case insensitive
/// Port of `src/z-util.c:suffix_i:565-575`.
pub fn suffix_i(s: &CStr, t: &CStr) -> bool {
    let tlen = t.to_bytes().len();
    let slen = s.to_bytes().len();

    // Check for incompatible lengths
    if tlen > slen {
        return false;
    }

    // Compare "t" to the end of "s"
    my_stricmp(cstr_from(s, slen - tlen), t) == 0
}

/// Determine if string "t" is a prefix of string "s"
/// Port of `src/z-util.c:prefix:581-592`.
pub fn prefix(s: &CStr, t: &CStr) -> bool {
    let s = s.to_bytes();
    let t = t.to_bytes();

    // Scan "t"
    for (i, &c) in t.iter().enumerate() {
        // Compare content and length
        if c != byte_at(s, i) {
            return false;
        }
    }

    // Matched, we have a prefix
    true
}

/// Determine if string "t" is a prefix of string "s" - case insensitive.
/// Port of `src/z-util.c:prefix_i:598-614`.
pub fn prefix_i(s: &CStr, t: &CStr) -> bool {
    let s = s.to_bytes();
    let t = t.to_bytes();

    // Scan "t"
    for (i, &c) in t.iter().enumerate() {
        if c_toupper(c) != c_toupper(byte_at(s, i)) {
            return false;
        }
    }

    // Matched, we have a prefix
    true
}

/// Rewrite string s in-place "skipping" every occurrence of character c except
/// those preceded by character e
/// Port of `src/z-util.c:strskip:620-646`.
pub fn strskip(s: &mut [u8], c: i8, e: i8) {
    let mut in_ = 0;
    let mut out = 0;
    let mut escapeseen = false;
    while s[in_] != 0 {
        let ch = s[in_] as i8;
        if ch != c && (ch != e || escapeseen) {
            if escapeseen {
                // Not escaping anything
                s[out] = e as u8;
                out += 1;
            }
            s[out] = s[in_];
            out += 1;
            escapeseen = false;
        } else if ch == e {
            // Maybe escaping something
            escapeseen = true;
        } else if escapeseen {
            // Add the escaped character
            s[out] = s[in_];
            out += 1;
            escapeseen = false;
        }
        in_ += 1;
    }
    s[out] = 0;
}

/// Rewrite string s in-place removing escape character c
/// note that pairs of c will leave one instance of c in out
/// Port of `src/z-util.c:strescape:652-667`.
pub fn strescape(s: &mut [u8], c: i8) {
    let mut in_ = 0;
    let mut out = 0;
    let mut escapenext = false;
    while s[in_] != 0 {
        if s[in_] as i8 != c || escapenext {
            s[out] = s[in_];
            out += 1;
            escapenext = false;
        } else if s[in_] as i8 == c {
            escapenext = true;
        }
        in_ += 1;
    }
    s[out] = 0;
}

/// Gives the integer value of a hexadecimal character
/// Returns -1 if invalid
/// (The C's static `hex_char_to_int`, `src/z-util.c` lines 672-680.)
fn hex_char_to_int(c: u8) -> i32 {
    match c {
        b'0'..=b'9' => i32::from(c - b'0'),
        b'A'..=b'F' => i32::from(c - b'A') + 10,
        b'a'..=b'f' => i32::from(c - b'a') + 10,
        _ => -1,
    }
}

/// Gives the integer value of a hexadecimal string
/// hex_str_to_int("4A") returns 74 == 0x4A
/// Returns -1 if invalid
///
/// The C's `int` accumulation is signed arithmetic with no overflow guard;
/// a string of more than seven digits wraps here where the C is undefined.
/// Port of `src/z-util.c:hex_str_to_int:688-699`.
pub fn hex_str_to_int(s: &CStr) -> i32 {
    let mut result = 0i32;
    for &c in s.to_bytes() {
        let current = hex_char_to_int(c);
        if current == -1 {
            return -1;
        }
        result = result.wrapping_mul(16);
        result = result.wrapping_add(current);
    }
    result
}

/// Rewrite string s in-place, replacing encoded representations of escaped characters
/// ("\\r", etc.) with their literal character counterparts.
/// This does only handle escape sequences visible on the ascii manpage (and "\e" and "\x").
///
/// An invalid `\x` pair writes the sequence back and then a stray 0xFF byte (the
/// C stores `(char) -1` after the four characters). That byte lands on the
/// terminator the loop is about to read, so the C reads on past the string:
/// undefined behaviour at the pin, and an index panic here. Data files do not
/// contain such a pair.
/// Port of `src/z-util.c:strunescape:706-796`.
pub fn strunescape(s: &mut [u8]) {
    let mut in_ = 0;
    let mut out = 0;
    let mut unescapenext = false;

    while s[in_] != 0 {
        if unescapenext {
            unescapenext = false;

            match s[in_] {
                b'0' => {
                    s[out] = 0;
                    out += 1;
                }
                b'a' => {
                    s[out] = 0x07;
                    out += 1;
                }
                b'b' => {
                    s[out] = 0x08;
                    out += 1;
                }
                b't' => {
                    s[out] = b'\t';
                    out += 1;
                }
                b'n' => {
                    s[out] = b'\n';
                    out += 1;
                }
                b'v' => {
                    s[out] = 0x0b;
                    out += 1;
                }
                b'f' => {
                    s[out] = 0x0c;
                    out += 1;
                }
                b'r' => {
                    s[out] = b'\r';
                    out += 1;
                }
                b'\\' => {
                    s[out] = b'\\';
                    out += 1;
                }
                b'e' => {
                    s[out] = 0x1b;
                    out += 1;
                }
                b'x' => {
                    in_ += 1;
                    if s[in_] == 0 {
                        // Add back the unmodified sequence
                        s[out] = b'\\';
                        s[out + 1] = b'x';
                        out += 2;
                        continue;
                    }
                    let hex0 = s[in_];
                    in_ += 1;
                    if s[in_] == 0 {
                        // Add back the unmodified sequence
                        s[out] = b'\\';
                        s[out + 1] = b'x';
                        s[out + 2] = hex0;
                        out += 3;
                        continue;
                    }
                    let hex1 = s[in_];
                    let hex = [hex0, hex1, 0];
                    let result =
                        hex_str_to_int(CStr::from_bytes_with_nul(&hex).expect("two bytes, a NUL"));
                    if result == -1 {
                        // Add back the unmodified sequence
                        s[out] = b'\\';
                        s[out + 1] = b'x';
                        s[out + 2] = hex0;
                        s[out + 3] = hex1;
                        out += 4;
                    }
                    s[out] = result as u8;
                    out += 1;
                }
                _ => {
                    // Add back the unmodified sequence
                    s[out] = b'\\';
                    s[out + 1] = s[in_];
                    out += 2;
                }
            }

            in_ += 1;
            continue;
        }

        if s[in_] == b'\\' {
            unescapenext = true;
            in_ += 1;
            continue;
        }

        s[out] = s[in_];
        out += 1;
        in_ += 1;
    }

    s[out] = 0;
}

/// returns true if string only contains spaces
/// Port of `src/z-util.c:contains_only_spaces:801-806`.
pub fn contains_only_spaces(s: &CStr) -> bool {
    contains_only_space_bytes(s.to_bytes())
}

/// Apply the same rule to a byte slice without a NUL terminator.
pub(crate) fn contains_only_space_bytes(bytes: &[u8]) -> bool {
    bytes.iter().all(|&byte| matches!(byte, b' ' | b'\t'))
}

/// Check a char for "vowel-hood"
/// Port of `src/z-util.c:is_a_vowel:811-826`.
pub fn is_a_vowel(ch: i32) -> bool {
    // `(unsigned char) ch`: the low byte.
    matches!(c_tolower(ch as u8), b'a' | b'e' | b'i' | b'o' | b'u')
}

// ---------------------------------------------------------------------------
// Wide text: the hooks of z-util.h and the locale functions they replace.
// ---------------------------------------------------------------------------

/// `MB_LEN_MAX` of the oracle's libc (glibc).
pub const MB_LEN_MAX: i32 = 16;

/// The platform hooks of `z-util.h:46-51` (`text_mbcs_hook`,
/// `text_wctomb_hook`, `text_wcsz_hook`, `text_iswprint_hook`,
/// `text_wcschr_hook`, `text_wcslen_hook`). A frontend that needs one installs
/// it in its own value; `None` is a NULL hook and runs the default below.
///
/// The defaults stand for the C library calls the C falls back to
/// (`mbstowcs`, `wctomb`, `MB_LEN_MAX`, `iswprint`, `wcschr`, `wcslen`) in the
/// oracle's `C.UTF-8` locale. The default `iswprint` uses the return values
/// captured from the pinned oracle in `vec-util`.
#[derive(Default)]
pub struct TextHooks {
    /// `size_t (*)(wchar_t *dest, const char *src, int n)`.
    pub mbcs: Option<Box<dyn Fn(Option<&mut [Wchar]>, &CStr, i32) -> usize>>,
    /// `int (*)(char *s, wchar_t wchar)`.
    pub wctomb: Option<Box<dyn Fn(&mut [u8], Wchar) -> i32>>,
    /// `int (*)(void)`.
    pub wcsz: Option<Box<dyn Fn() -> i32>>,
    /// `int (*)(wint_t wc)`.
    pub iswprint: Option<Box<dyn Fn(u32) -> i32>>,
    /// `wchar_t *(*)(const wchar_t *wcs, wchar_t wc)`; the result is an offset.
    pub wcschr: Option<Box<dyn Fn(&[Wchar], Wchar) -> Option<usize>>>,
    /// `size_t (*)(const wchar_t *s)`.
    pub wcslen: Option<Box<dyn Fn(&[Wchar]) -> usize>>,
}

/// glibc's UTF-8 decoder: sequences of up to six bytes (values to 0x7fffffff),
/// not overlong, no surrogates. `None` is an invalid sequence.
fn glibc_utf8_decode(bytes: &[u8]) -> Option<(u32, usize)> {
    let b0 = byte_at(bytes, 0);
    let (len, init) = match b0 {
        0x00..=0x7f => return Some((u32::from(b0), 1)),
        0xc2..=0xdf => (2, u32::from(b0 & 0x1f)),
        0xe0..=0xef => (3, u32::from(b0 & 0x0f)),
        0xf0..=0xf7 => (4, u32::from(b0 & 0x07)),
        0xf8..=0xfb => (5, u32::from(b0 & 0x03)),
        0xfc..=0xfd => (6, u32::from(b0 & 0x01)),
        _ => return None,
    };
    let mut value = init;
    for k in 1..len {
        let b = byte_at(bytes, k);
        if (b & 0xc0) != 0x80 {
            return None;
        }
        value = (value << 6) | u32::from(b & 0x3f);
    }
    // Reject overlong forms and the surrogates.
    let minimum = [0, 0, 0x80, 0x800, 0x10000, 0x20_0000, 0x400_0000][len];
    if value < minimum || (0xd800..=0xdfff).contains(&value) {
        return None;
    }
    Some((value, len))
}

/// glibc's `mbstowcs` in a UTF-8 locale.
fn default_mbstowcs(dest: Option<&mut [Wchar]>, src: &CStr, n: i32) -> usize {
    let src = src.to_bytes();
    let mut i = 0;
    let mut count = 0usize;
    match dest {
        None => {
            // Count the wide characters; the limit applies to dest only.
            while i < src.len() {
                match glibc_utf8_decode(&src[i..]) {
                    Some((_, len)) => {
                        i += len;
                        count += 1;
                    }
                    None => return usize::MAX,
                }
            }
            count
        }
        Some(dest) => {
            let n = n.max(0) as usize;
            while count < n {
                if i >= src.len() {
                    dest[count] = 0;
                    return count;
                }
                match glibc_utf8_decode(&src[i..]) {
                    Some((value, len)) => {
                        dest[count] = value as Wchar;
                        i += len;
                        count += 1;
                    }
                    None => return usize::MAX,
                }
            }
            count
        }
    }
}

/// glibc's `wctomb` in a UTF-8 locale: a value up to 0x7fffffff, no surrogates,
/// as one to six bytes; -1 for the rest. A zero stores a NUL and returns 1.
fn default_wctomb(s: &mut [u8], wchar: Wchar) -> i32 {
    if wchar < 0 || (0xd800..=0xdfff).contains(&wchar) {
        return -1;
    }
    let v = wchar as u32;
    let (len, lead) = match v {
        0..=0x7f => {
            s[0] = v as u8;
            return 1;
        }
        0x80..=0x7ff => (2, 0xc0),
        0x800..=0xffff => (3, 0xe0),
        0x1_0000..=0x1f_ffff => (4, 0xf0),
        0x20_0000..=0x3ff_ffff => (5, 0xf8),
        _ => (6, 0xfc),
    };
    for k in (1..len).rev() {
        s[k] = 0x80 | ((v >> (6 * (len - 1 - k))) & 0x3f) as u8;
    }
    s[0] = lead | (v >> (6 * (len - 1))) as u8;
    len as i32
}

/// Allow override of the multi-byte to wide char conversion
/// Port of `src/z-util.c:text_mbstowcs:831-837`.
pub fn text_mbstowcs(hooks: &TextHooks, dest: Option<&mut [Wchar]>, src: &CStr, n: i32) -> usize {
    match &hooks.mbcs {
        Some(hook) => hook(dest, src, n),
        None => default_mbstowcs(dest, src, n),
    }
}

/// Convert a wide character to a multibyte representation.
/// \param s Points to a buffer to hold the converted result.  That buffer must
/// have at least text_wcsz() bytes.  With the exception of the case where wchar
/// is 0, the contents written to the buffer will not be null terminated.
/// \param wchar Is the wide character to convert.
/// \return The returned value is the number of bytes in the converted character
/// or -1 if the character could not be recognized and converted.
/// Port of `src/z-util.c:text_wctomb:848-852`.
pub fn text_wctomb(hooks: &TextHooks, s: &mut [u8], wchar: Wchar) -> i32 {
    match &hooks.wctomb {
        Some(hook) => hook(s, wchar),
        None => default_wctomb(s, wchar),
    }
}

/// Get the maximum size to store a wide character converted to multibyte.
/// Port of `src/z-util.c:text_wcsz:857-860`.
pub fn text_wcsz(hooks: &TextHooks) -> i32 {
    match &hooks.wcsz {
        Some(hook) => hook(),
        None => MB_LEN_MAX,
    }
}

/// Return whether the given wide character is printable.
/// Port of `src/z-util.c:text_iswprint:865-868`.
pub fn text_iswprint(hooks: &TextHooks, wc: u32) -> i32 {
    match &hooks.iswprint {
        Some(hook) => hook(wc),
        None => printable_c_utf8::classify(wc),
    }
}

/// Return pointer to the first occurrence of wc in the wide-character
/// string pointed to by wcs, or NULL if wc does not occur in the
/// string.
///
/// `wcs` holds its terminator; the result is the offset of the match, `None`
/// for NULL. Like `wcschr`, a search for 0 finds the terminator.
/// Port of `src/z-util.c:text_wcschr:875-882`.
pub fn text_wcschr(hooks: &TextHooks, wcs: &[Wchar], wc: Wchar) -> Option<usize> {
    if let Some(hook) = &hooks.wcschr {
        return hook(wcs, wc);
    }
    let mut i = 0;
    loop {
        let c = wcs.get(i).copied().unwrap_or(0);
        if c == wc {
            return Some(i);
        }
        if c == 0 {
            return None;
        }
        i += 1;
    }
}

/// Return the number of wide characters in s.
/// Port of `src/z-util.c:text_wcslen:887-890`.
pub fn text_wcslen(hooks: &TextHooks, s: &[Wchar]) -> usize {
    match &hooks.wcslen {
        Some(hook) => hook(s),
        None => s.iter().position(|&c| c == 0).unwrap_or(s.len()),
    }
}

// ---------------------------------------------------------------------------
// plog and quit: the error seam
// ---------------------------------------------------------------------------

/// The frontend's log and exit adapter: `argv0`, `plog_aux` and `quit_aux` of
/// the C (`z-util.c:896-935`). Every method has the C's NULL-hook behaviour as
/// its default, so a frontend implements only what it installs.
pub trait Log {
    /// `argv0`, the program name `plog` labels its stderr line with.
    fn argv0(&self) -> Option<&CStr> {
        None
    }

    /// `plog_aux`, when one is installed: handle `text` and return true. The
    /// default is a NULL hook (false), and `plog` writes to stderr.
    fn plog_aux(&mut self, _text: &CStr) -> bool {
        false
    }

    /// `quit_aux`: called first by `quit`, with the same argument. The default
    /// is a NULL hook.
    fn quit_aux(&mut self, _text: Option<&CStr>) {}
}

/// What `quit` decided: the C calls `exit`, the Rust returns the outcome and
/// the frontend adapter exits once (ARCHITECTURE §6, "Logging and exit").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quit {
    /// `quit(NULL)`: `exit(EXIT_SUCCESS)`.
    Clean,
    /// `quit(text)`: the text was sent to `plog` and the process exits with
    /// `EXIT_FAILURE`.
    Fatal(CString),
}

/// Print (or log) a "warning" message (ala "perror()")
/// Note the use of the (optional) "plog_aux" hook.
/// Port of `src/z-util.c:plog:901-908`.
pub fn plog(log: &mut dyn Log, str: &CStr) {
    // Use the "alternative" function if possible
    if log.plog_aux(str) {
        return;
    }

    // Just do a labeled fprintf to stderr
    let label = log.argv0().map(CStr::to_bytes).unwrap_or(b"?").to_vec();
    let mut line = label;
    line.extend_from_slice(b": ");
    line.extend_from_slice(str.to_bytes());
    line.push(b'\n');
    use std::io::Write;
    let _ = std::io::stderr().write_all(&line);
}

/// Exit (ala "exit()").  If 'str' is NULL, do "exit(EXIT_SUCCESS)".
/// Otherwise, plog() 'str' and exit with an error code of -1.
/// But always use 'quit_aux', if set, before anything else.
/// Port of `src/z-util.c:quit:922-935`.
pub fn quit(log: &mut dyn Log, str: Option<&CStr>) -> Quit {
    // Attempt to use the aux function
    log.quit_aux(str);

    // Success
    let Some(str) = str else {
        return Quit::Clean;
    };

    // Send the string to plog()
    plog(log, str);

    // Failure
    Quit::Fatal(str.to_owned())
}

// ---------------------------------------------------------------------------
// Guarded arithmetic
// ---------------------------------------------------------------------------

/// Return a + b coreced to be in [INT_MIN, INT_MAX] if it would overflow.
/// Port of `src/z-util.c:add_guardi:940-947`.
pub fn add_guardi(a: i32, b: i32) -> i32 {
    if a < 0 {
        return if b >= 0 || (b > i32::MIN && a >= i32::MIN - b) {
            a + b
        } else {
            i32::MIN
        };
    }
    if b <= 0 || a <= i32::MAX - b {
        a + b
    } else {
        i32::MAX
    }
}

/// Return a - b coerced to be in [INT_MIN, INT_MAX] if it would overflow.
/// Port of `src/z-util.c:sub_guardi:952-958`.
pub fn sub_guardi(a: i32, b: i32) -> i32 {
    if a < 0 {
        return if b <= 0 || a >= i32::MIN + b {
            a - b
        } else {
            i32::MIN
        };
    }
    if b >= 0 || a <= i32::MAX + b {
        a - b
    } else {
        i32::MAX
    }
}

/// Return a + b coreced to be in [-32768, 32767] if it would overflow.
/// Port of `src/z-util.c:add_guardi16:963-970`.
pub fn add_guardi16(a: i16, b: i16) -> i32 {
    let (a, b) = (i32::from(a), i32::from(b));
    if a < 0 {
        return if b >= 0 || (b > -32768 && a >= -32768 - b) {
            a + b
        } else {
            -32768
        };
    }
    if b <= 0 || a <= 32767 - b {
        a + b
    } else {
        32767
    }
}

/// Return a - b coerced to be in [-32768, 32767] if it would overflow.
/// Port of `src/z-util.c:sub_guardi16:975-981`.
pub fn sub_guardi16(a: i16, b: i16) -> i32 {
    let (a, b) = (i32::from(a), i32::from(b));
    if a < 0 {
        return if b <= 0 || a >= -32768 + b {
            a - b
        } else {
            -32768
        };
    }
    if b >= 0 || a <= 32767 + b {
        a - b
    } else {
        32767
    }
}

// ---------------------------------------------------------------------------
// Multiprecision integers in base 2^16, most significant digit first
// (`z-util.c:983-1385`). Each helper takes the digit slices whole: the C's
// `n` parameters are the slices' lengths.
// ---------------------------------------------------------------------------

/// The number of base 2^16 digits of an unsigned int (`MP_DIGITS`).
const MP_DIGITS: usize =
    (std::mem::size_of::<u32>() + (std::mem::size_of::<u16>() - 1)) / std::mem::size_of::<u16>();

/// Initialize a multiprecision integer from an unsigned int.
///
/// \param r the digits to store the result.
/// \param a is the unsigned value to copy.
/// \return true if a is greater than or equal to 2^(16*n) or false if a is
/// less than 2^(16*n) (i.e. fits in r without overflow).
/// (The C's static `ini_u16n`, `src/z-util.c` lines 983-1006.)
fn ini_u16n(r: &mut [u16], a: u32) -> bool {
    let mask = (1u32 << 16) - 1;
    let mut a = a;
    let mut i = r.len();

    while i > 0 {
        i -= 1;
        r[i] = (a & mask) as u16;
        a >>= 16;
    }
    a != 0
}

/// Set all digits of a multiprecision integer to zero.
/// (The C's static `zer_u16n`, `src/z-util.c` lines 1008-1020.)
fn zer_u16n(r: &mut [u16]) {
    for digit in r.iter_mut() {
        *digit = 0;
    }
}

/// Extract the least significant CHAR_BIT * sizeof(unsigned int) bits of a
/// multiprecision integer into an unsigned int.
/// (The C's static `ext_u16n`, `src/z-util.c` lines 1022-1051.)
fn ext_u16n(a: &[u16]) -> u32 {
    let mut result = 0u32;
    let mut i = a.len();
    let mut rb = u32::BITS as usize;
    let mut shift = 0;

    loop {
        if i == 0 || rb == 0 {
            break;
        }
        i -= 1;
        if rb < 16 {
            result = result.wrapping_add((u32::from(a[i]) & ((1u32 << rb) - 1)) << shift);
            break;
        }
        result = result.wrapping_add(u32::from(a[i]) << shift);
        rb -= 16;
        shift += 16;
    }
    result
}

/// Return the most significant nonzero bit in a multiprecision integer.
/// \return the 1-based index of the most significant nonzero bit (1 is
/// the least significant bit) or zero if the value is zero.
/// (The C's static `msb_u16n`, `src/z-util.c` lines 1053-1091.)
fn msb_u16n(a: &[u16]) -> usize {
    let n = a.len();
    let mut i = 0;

    loop {
        if i == n {
            return 0;
        }
        if a[i] != 0 {
            let mut lo = 0u32;
            let mut hi = 16u32;

            while lo < hi - 1 {
                // Is a bit set in the upper part of the range?
                let half = (hi - lo).div_ceil(2);
                let mask = ((((1u32 << half) - 1) << (hi - half)) & 0xffff) as u16;

                if a[i] & mask != 0 {
                    lo = hi - half;
                } else {
                    hi -= half;
                }
            }
            return lo as usize + 1 + 16 * ((n - 1) - i);
        }
        i += 1;
    }
}

/// Compare the multiprecision integers a and b.
///
/// \return 1 if a is greater than b, 0 if a equals b, and -1 if a is less
/// than b.
/// (The C's static `cmp_u16n`, `src/z-util.c` lines 1093-1135.)
fn cmp_u16n(a: &[u16], b: &[u16]) -> i32 {
    let (na, nb) = (a.len(), b.len());
    let mut ia = 0;
    let mut ib = 0;

    if na >= nb {
        while ia < na - nb {
            if a[ia] != 0 {
                return 1;
            }
            ia += 1;
        }
    } else {
        while ib < nb - na {
            if b[ib] != 0 {
                return -1;
            }
            ib += 1;
        }
    }
    while ia < na {
        assert!(ib < nb);
        if a[ia] > b[ib] {
            return 1;
        }
        if a[ia] < b[ib] {
            return -1;
        }
        ia += 1;
        ib += 1;
    }
    0
}

/// Add b to a returning the result in a. `b` is at most as long as `a` and does
/// not overlap it (no caller of the C uses the overlapping form).
/// \return the amount of overflow in the result.
/// (The C's static `addip_u16n`, `src/z-util.c` lines 1137-1177.)
fn addip_u16n(a: &mut [u16], b: &[u16]) -> u16 {
    let mask = (1u32 << 16) - 1;
    let mut carry = 0u16;
    let mut ia = a.len();
    let mut ib = b.len();

    while ib > 0 {
        assert!(ia != 0);
        ia -= 1;
        ib -= 1;
        let t = u32::from(a[ia]) + u32::from(b[ib]) + u32::from(carry);
        a[ia] = (t & mask) as u16;
        carry = (t >> 16) as u16;
    }
    while ia > 0 && carry != 0 {
        ia -= 1;
        let t = u32::from(a[ia]) + u32::from(carry);
        a[ia] = (t & mask) as u16;
        carry = (t >> 16) as u16;
    }
    carry
}

/// Subtract b from a returning the result in a. `cmp_u16n(a, b)` must be
/// greater than or equal to zero.
/// (The C's static `subip_u16n`, `src/z-util.c` lines 1179-1226.)
fn subip_u16n(a: &mut [u16], b: &[u16]) {
    let mut carry = false;
    let mut ia = a.len();
    let mut ib = b.len();

    while ib > 0 && ia > 0 {
        ia -= 1;
        ib -= 1;
        if carry {
            if a[ia] > b[ib] {
                a[ia] -= b[ib] + 1;
                carry = false;
            } else {
                a[ia] = a[ia].wrapping_add(65535 - b[ib]);
                carry = true;
            }
        } else if a[ia] >= b[ib] {
            a[ia] -= b[ib];
        } else {
            a[ia] = a[ia].wrapping_add(65535 - (b[ib] - 1));
            carry = true;
        }
    }
    while ib > 0 {
        ib -= 1;
        assert!(b[ib] == 0);
    }
    while ia > 0 && carry {
        ia -= 1;
        if a[ia] != 0 {
            a[ia] -= 1;
            carry = false;
        } else {
            a[ia] = 65535;
        }
    }
    assert!(!carry);
}

/// Multiply two multiprecision integers.  Both have the most significant digit
/// first. `r` does not overlap `a` or `b`.
/// \return true if the result is larger than can be stored in r or false if
/// the result fits in r without overflow.
/// (The C's static `mul_u16n`, `src/z-util.c` lines 1229-1279.)
fn mul_u16n(r: &mut [u16], a: &[u16], b: &[u16]) -> bool {
    let mask = (1u32 << 16) - 1;
    let (nr, na, nb) = (r.len(), a.len(), b.len());
    let mut ia = na;
    let mut over = false;

    zer_u16n(r);
    while ia > 0 {
        let mut ib = nb;

        ia -= 1;
        while ib > 0 {
            let rir = (na - 1 - ia) + (nb - ib);

            if rir >= nr {
                over = true;
                break;
            }
            ib -= 1;
            let mut ir = (nr - rir) - 1;
            let p = u32::from(a[ia]) * u32::from(b[ib]);
            let mut carry = p >> 16;
            let mut t = u32::from(r[ir]) + (p & mask);
            r[ir] = (t & mask) as u16;
            carry += t >> 16;
            while carry > 0 {
                if ir == 0 {
                    over = true;
                    break;
                }
                ir -= 1;
                t = u32::from(r[ir]) + carry;
                r[ir] = (t & mask) as u16;
                carry = t >> 16;
            }
        }
    }
    over
}

/// Divide two multiprecision integer.  Both have the most significant digit
/// first.
///
/// `q` is the quotient (`nq` digits), `r` the remainder with as many digits as
/// `num`, `w` the working space of at least `den.len() + 1` digits.
/// \return zero if the divisor is greater than zero and the quotient could
/// be stored without overflow, one if the divisor is greater than zero and
/// only the least significant bits of the quotient could be stored, or two
/// if the divisor is zero.  If the divisor is zero, the contents or q and r
/// are not modified.
/// (The C's static `div_u16n`, `src/z-util.c` lines 1281-1385.)
fn div_u16n(q: &mut [u16], r: &mut [u16], w: &mut [u16], num: &[u16], den: &[u16]) -> i32 {
    let nq = q.len();
    let n = r.len();
    let nd = den.len();
    assert!(num.len() == n);
    let msb_d = msb_u16n(den);
    let mut msb_r;

    if msb_d == 0 {
        return 2;
    }
    msb_r = msb_u16n(num);
    let nqu = if msb_r > msb_d {
        (msb_r - msb_d).div_ceil(16)
    } else {
        1
    };

    r[..n].copy_from_slice(&num[..n]);

    let top = max(nq, nqu);
    let mut iqr = top;
    let mut iqrb = top * 16;
    while iqr > 0 {
        if msb_d + iqrb - 16 > msb_r {
            if iqr <= nq {
                q[nq - iqr] = 0;
            }
            iqr -= 1;
            iqrb = iqrb.wrapping_sub(16);
            continue;
        }
        // Use binary search to determine the digit in the quotient.
        let mut lo = 0u16;
        let mut hi = 1u32 << min(16, msb_r - msb_d + 1 - (iqrb - 16));
        let mut redo_w;
        assert!(u32::from(lo) < hi - 1);
        loop {
            let try_ = ((u32::from(lo) + hi) / 2) as u16;
            let over = mul_u16n(&mut w[..nd + 1], den, &[try_]);
            assert!(!over);
            let c = cmp_u16n(&r[..n - (iqr - 1)], &w[..nd + 1]);
            if c < 0 {
                hi = u32::from(try_);
                redo_w = true;
            } else {
                lo = try_;
                redo_w = false;
            }
            if c == 0 || u32::from(lo) == hi - 1 {
                if redo_w {
                    let over = mul_u16n(&mut w[..nd + 1], den, &[lo]);
                    assert!(!over);
                    assert!(cmp_u16n(&r[..n - (iqr - 1)], &w[..nd + 1]) >= 0);
                }
                if iqr <= nq {
                    q[nq - iqr] = lo;
                }
                subip_u16n(&mut r[..n - (iqr - 1)], &w[..nd + 1]);
                msb_r = msb_u16n(r);
                break;
            }
        }
        iqr -= 1;
        iqrb = iqrb.wrapping_sub(16);
    }
    i32::from(nqu > nq)
}

// ---------------------------------------------------------------------------
// Mean and variance
// ---------------------------------------------------------------------------

/// Arithmetic mean of the first 'size' entries of the array 'nums'
/// If frac is NULL, the returned result is rounded to the nearest integer.
/// If frac is not NULL, the returned result is the largest value less than or
/// equal to the true value and *frac is set to the fractional difference
/// between the true value and returned result.
/// Port of `src/z-util.c:mean:1392-1505`.
pub fn mean(nums: &[i32], size: i32, frac: Option<&mut MyRational>) -> i32 {
    // Holds the absolute value of INT_MIN in an unsigned int.
    let abs_int_min = (-(i32::MIN + 1)) as u32 + 1;
    // Store the positive constructions to sum(nums[i]) in sp and the negative
    // contributions to sum(nums[i]) in sn.
    let mut sp = [0u16; 2 * MP_DIGITS];
    let mut sn = [0u16; 2 * MP_DIGITS];
    let mut q = [0u16; MP_DIGITS];
    let mut r = [0u16; 2 * MP_DIGITS];
    let mut w = [0u16; MP_DIGITS + 1];
    let mut sz = [0u16; MP_DIGITS];

    if size <= 0 {
        if let Some(frac) = frac {
            *frac = my_rational_construct(0, 1);
        }
        return 0;
    }

    zer_u16n(&mut sp);
    zer_u16n(&mut sn);

    for &num in &nums[..size as usize] {
        let mut v = [0u16; MP_DIGITS];

        if num == 0 {
            continue;
        }
        if num > 0 {
            assert!(!ini_u16n(&mut v, num as u32));
            assert!(addip_u16n(&mut sp, &v) == 0);
        } else {
            let magnitude = abs_int_min - (num.wrapping_sub(i32::MIN)) as u32;
            assert!(!ini_u16n(&mut v, magnitude));
            assert!(addip_u16n(&mut sn, &v) == 0);
        }
    }

    assert!(!ini_u16n(&mut sz, size as u32));
    if cmp_u16n(&sp, &sn) < 0 {
        subip_u16n(&mut sn, &sp);
        let i = div_u16n(&mut q, &mut r, &mut w, &sn, &sz);
        assert!(i == 0);
        assert!(msb_u16n(&q) <= u32::BITS as usize);
        let mut result = ext_u16n(&q);
        assert!(result <= abs_int_min);
        assert!(cmp_u16n(&sz, &r) > 0);
        let f = my_rational_construct(ext_u16n(&r), size as u32);
        if let Some(frac) = frac {
            // Will be negating m, but the returned fraction must be non-negative
            // so increment m and replace the fractional part with
            // (size - remainder) / size.
            if f.n > 0 {
                assert!(result < abs_int_min);
                result += 1;
                assert!(f.n < f.d);
                frac.n = f.d - f.n;
                frac.d = f.d;
            } else {
                *frac = f;
            }
        } else {
            // Round to nearest.
            if f.n >= f.d.div_ceil(2) {
                assert!(result < abs_int_min);
                result += 1;
            }
        }
        return if result == 0 {
            0
        } else {
            i32::MIN.wrapping_add(abs_int_min.wrapping_sub(result) as i32)
        };
    }
    subip_u16n(&mut sp, &sn);
    let i = div_u16n(&mut q, &mut r, &mut w, &sp, &sz);
    assert!(i == 0);
    assert!(msb_u16n(&q) <= u32::BITS as usize);
    let mut result = ext_u16n(&q);
    assert!(result <= i32::MAX as u32);
    assert!(cmp_u16n(&sz, &r) > 0);
    let f = my_rational_construct(ext_u16n(&r), size as u32);
    if let Some(frac) = frac {
        *frac = f;
    } else {
        // Round to nearest.
        if f.n >= f.d.div_ceil(2) {
            assert!(result < i32::MAX as u32);
            result += 1;
        }
    }

    result as i32
}

/// Variance of the first 'size' entries of the array 'nums'
/// If unbiased is true, the variance is computed as
/// sum((nums[i] - mean(nums))^2) / (size - 1); otherwise it is
/// sum((nums[i] - mean(nums))^2) / size.
/// If of_mean is true, the returned variance is scaled by an additional
/// 1 / size to correspond to the variance of the estimate of the mean.
/// If frac is NULL, the result is rounded to the nearest integer.  If frac
/// is not NULL, the result is rounded down and *frac is set to the fractional
/// part (perhaps approximated).  If the result would be larger than INT_MAX,
/// the returned result is INT_MAX and *frac, if frac is not NULL, will be zero.
/// Port of `src/z-util.c:variance:1519-1677`.
pub fn variance(
    nums: &[i32],
    size: i32,
    unbiased: bool,
    of_mean: bool,
    frac: Option<&mut MyRational>,
) -> i32 {
    // Holds the absolute value of INT_MIN in an unsigned int.
    let abs_int_min = (-(i32::MIN + 1)) as u32 + 1;
    // The unbiased variance estimator, sum((nums[i] - sum(nums[i]) /
    // size)^2) / (size - 1), is equivalent to (sum(nums[i]^2) -
    // (sum(nums[i]))^2 / size) / (size - 1).  Store sum(nums[i]^2) in ss, the
    // positive contributions to sum(nums[i]) in sp, and the negative
    // contributions to sum(nums[i]) in sn.
    let mut ss = [0u16; 3 * MP_DIGITS];
    let mut sp = [0u16; 2 * MP_DIGITS];
    let mut sn = [0u16; 2 * MP_DIGITS];
    let mut sqs = [0u16; 4 * MP_DIGITS];
    let mut q = [0u16; 4 * MP_DIGITS];
    let mut r0 = [0u16; 4 * MP_DIGITS];
    let mut r1 = [0u16; 3 * MP_DIGITS];
    let mut r2 = [0u16; 3 * MP_DIGITS];
    let mut sz = [0u16; MP_DIGITS];
    let mut nm = [0u16; MP_DIGITS];
    let mut w = [0u16; MP_DIGITS + 1];

    if size <= 1 {
        if let Some(frac) = frac {
            *frac = my_rational_construct(0, 1);
        }
        return 0;
    }

    let norm = size - i32::from(unbiased);
    zer_u16n(&mut ss);
    zer_u16n(&mut sp);
    zer_u16n(&mut sn);

    for &num in &nums[..size as usize] {
        let mut a = [0u16; MP_DIGITS];
        let mut a2 = [0u16; 2 * MP_DIGITS];

        if num == 0 {
            continue;
        }
        if num > 0 {
            assert!(!ini_u16n(&mut a, num as u32));
            assert!(addip_u16n(&mut sp, &a) == 0);
        } else {
            let magnitude = abs_int_min - (num.wrapping_sub(i32::MIN)) as u32;
            assert!(!ini_u16n(&mut a, magnitude));
            assert!(addip_u16n(&mut sn, &a) == 0);
        }
        assert!(!mul_u16n(&mut a2, &a, &a));
        assert!(addip_u16n(&mut ss, &a2) == 0);
    }

    if cmp_u16n(&sp, &sn) >= 0 {
        subip_u16n(&mut sp, &sn);
        assert!(!mul_u16n(&mut sqs, &sp, &sp));
    } else {
        subip_u16n(&mut sn, &sp);
        assert!(!mul_u16n(&mut sqs, &sn, &sn));
    }
    assert!(!ini_u16n(&mut sz, size as u32));
    let i = div_u16n(&mut q, &mut r0, &mut w, &sqs, &sz);
    assert!(i == 0);
    if msb_u16n(&r0) > 0 {
        // Since this remainder is subtracted, add one to the quotient and
        // convert the remainder to size - r0.  That way later calculations can
        // treat it as a non-negative term, like the other fractional parts.
        let mut tmp = [0u16; 4 * MP_DIGITS];

        assert!(!ini_u16n(&mut tmp[..MP_DIGITS], 1));
        addip_u16n(&mut q, &tmp[..MP_DIGITS]);
        tmp.copy_from_slice(&r0);
        assert!(!ini_u16n(&mut r0, size as u32));
        assert!(cmp_u16n(&r0, &tmp) > 0);
        subip_u16n(&mut r0, &tmp);
    }
    assert!(cmp_u16n(&ss, &q) >= 0);
    subip_u16n(&mut ss, &q);
    assert!(!ini_u16n(&mut nm, norm as u32));
    let i = div_u16n(&mut q[..3 * MP_DIGITS], &mut r1, &mut w, &ss, &nm);
    assert!(i == 0);
    if of_mean {
        let mut qcpy = [0u16; 3 * MP_DIGITS];

        qcpy.copy_from_slice(&q[..3 * MP_DIGITS]);
        let i = div_u16n(&mut q[..3 * MP_DIGITS], &mut r2, &mut w, &qcpy, &sz);
        assert!(i == 0);
    }
    if msb_u16n(&q[..3 * MP_DIGITS]) > u32::BITS as usize {
        // Variance is greater than UINT_MAX.
        if let Some(frac) = frac {
            *frac = my_rational_construct(0, 1);
        }
        return i32::MAX;
    }
    let mut var = ext_u16n(&q[..3 * MP_DIGITS]);
    if var > i32::MAX as u32 {
        if let Some(frac) = frac {
            *frac = my_rational_construct(0, 1);
        }
        return i32::MAX;
    }
    // Account for the fractional part.  If of_mean is false, that is
    // r1 / norm + r0 / (size * norm).  If of_mean is true, that is
    // r2 / size + r1 / (size * norm) + r0 / (size * size * norm).  Since
    // 0 <= r0 < size, 0 <= r1 < norm, and 0 <= r2 < size, the total of the
    // fractional terms is greater than or equal to zero and less than one.
    assert!(cmp_u16n(&sz, &r0) > 0);
    assert!(cmp_u16n(&nm, &r1) > 0);
    assert!(!of_mean || cmp_u16n(&sz, &r2) > 0);
    let mut f = my_rational_construct(ext_u16n(&r0), size as u32);
    let mut part = my_rational_construct(1, norm as u32);
    f = my_rational_product(&f, &part);
    part = my_rational_construct(ext_u16n(&r1), norm as u32);
    f = my_rational_sum(&f, &part);
    if of_mean {
        part = my_rational_construct(1, size as u32);
        f = my_rational_product(&f, &part);
        part = my_rational_construct(ext_u16n(&r2), size as u32);
        f = my_rational_sum(&f, &part);
    }
    if let Some(frac) = frac {
        *frac = f;
    } else {
        // Round to nearest.
        if f.n >= f.d.div_ceil(2) && var < i32::MAX as u32 {
            var += 1;
        }
    }

    var as i32
}

// ---------------------------------------------------------------------------
// Rational values
// ---------------------------------------------------------------------------

/// Return the greatest common divisor of the two arguments.
/// Port of `src/z-util.c:gcd:1682-1692`.
pub fn gcd(a: u32, b: u32) -> u32 {
    let mut a = a;
    let mut b = b;
    // Use the division-based version of Euclid's algorithm.
    while b != 0 {
        let t = b;

        b = a % b;
        a = t;
    }
    a
}

/// Construct a rational value.
/// Port of `src/z-util.c:my_rational_construct:1697-1714`.
pub fn my_rational_construct(numerator: u32, denominator: u32) -> MyRational {
    assert!(denominator > 0);
    if numerator == 0 {
        // Use 0 / 1 as the way to represent zero.
        MyRational { n: 0, d: 1 }
    } else {
        let g = gcd(numerator, denominator);

        MyRational {
            n: numerator / g,
            d: denominator / g,
        }
    }
}

/// Scale a rational value and return the result.
///
/// \param a points to the rational value to scale.
/// \param scale is the scale factor to apply.
/// \param remainder will, if not NULL, be dereferenced and set to numerator
/// of the fraction (denominator is a->d) that is not included in the return
/// value so the caller can use it for rounding or other purposes.
/// Port of `src/z-util.c:my_rational_to_uint:1725-1821`.
pub fn my_rational_to_uint(a: &MyRational, scale: u32, remainder: Option<&mut u32>) -> u32 {
    let mut remainder = remainder;
    let want_remainder = remainder.is_some();
    let mut set_remainder = |value: u32| {
        if let Some(remainder) = remainder.as_deref_mut() {
            *remainder = value;
        }
    };

    if scale == 0 {
        set_remainder(0);
        return 0;
    }
    let mut result = a.n / a.d;
    if result > u32::MAX / scale {
        set_remainder(0);
        return u32::MAX;
    }
    result *= scale;
    let r = a.n % a.d;
    let mut q = scale / a.d;
    if result > u32::MAX - q * r {
        set_remainder(0);
        return u32::MAX;
    }
    result += q * r;
    let r2 = scale - q * a.d;
    if r != 0 && r2 > u32::MAX / r {
        // The product of the remainders overflows in the native arithmetic so
        // use multiprecision integers.
        let mut r_u16n = [0u16; MP_DIGITS];
        let mut r2_u16n = [0u16; MP_DIGITS];
        let mut d_u16n = [0u16; MP_DIGITS];
        let mut p_u16n = [0u16; 2 * MP_DIGITS];
        let mut qr_u16n = [0u16; MP_DIGITS];
        let mut rr_u16n = [0u16; 2 * MP_DIGITS];
        let mut w_u16n = [0u16; MP_DIGITS + 1];

        assert!(!ini_u16n(&mut r_u16n, r));
        assert!(!ini_u16n(&mut r2_u16n, r2));
        assert!(!ini_u16n(&mut d_u16n, a.d));
        assert!(!mul_u16n(&mut p_u16n, &r_u16n, &r2_u16n));
        assert!(div_u16n(&mut qr_u16n, &mut rr_u16n, &mut w_u16n, &p_u16n, &d_u16n) == 0);
        assert!(msb_u16n(&qr_u16n) <= u32::BITS as usize);
        q = ext_u16n(&qr_u16n);
        if result <= u32::MAX - q {
            result += q;
            if want_remainder {
                assert!(msb_u16n(&rr_u16n) <= u32::BITS as usize);
                let value = ext_u16n(&rr_u16n);
                assert!(value < a.d);
                set_remainder(value);
            }
        } else {
            result = u32::MAX;
            set_remainder(0);
        }
        return result;
    }
    let t = r * r2;
    q = t / a.d;
    if result > u32::MAX - q {
        set_remainder(0);
        return u32::MAX;
    }
    result += q;
    set_remainder(t - q * a.d);
    result
}

/// Multiply two rational values and return the result.
/// Port of `src/z-util.c:my_rational_product:1826-1921`.
pub fn my_rational_product(a: &MyRational, b: &MyRational) -> MyRational {
    let g1 = gcd(a.n, b.d);
    let g2 = gcd(a.d, b.n);
    let anr = a.n / g1;
    let adr = a.d / g2;
    let bnr = b.n / g2;
    let bdr = b.d / g1;

    if (bnr != 0 && anr > u32::MAX / bnr) || (adr > u32::MAX / bdr) {
        // Overflows in native arithmetic so approximate.
        let mut a_u16n = [0u16; MP_DIGITS];
        let mut b_u16n = [0u16; MP_DIGITS];
        let mut n_u16n = [0u16; 2 * MP_DIGITS];
        let mut d_u16n = [0u16; 2 * MP_DIGITS];
        let mut q_u16n = [0u16; MP_DIGITS];
        let mut r_u16n = [0u16; 3 * MP_DIGITS];
        let mut sr_u16n = [0u16; 3 * MP_DIGITS];
        let mut w_u16n = [0u16; 2 * MP_DIGITS + 1];
        let rn;
        let rd;

        assert!(!ini_u16n(&mut a_u16n, anr));
        assert!(!ini_u16n(&mut b_u16n, bnr));
        assert!(!mul_u16n(&mut n_u16n, &a_u16n, &b_u16n));
        assert!(!ini_u16n(&mut a_u16n, adr));
        assert!(!ini_u16n(&mut b_u16n, bdr));
        assert!(!mul_u16n(&mut d_u16n, &a_u16n, &b_u16n));
        let over = div_u16n(
            &mut q_u16n,
            &mut r_u16n[..2 * MP_DIGITS],
            &mut w_u16n,
            &n_u16n,
            &d_u16n,
        ) != 0;
        if !over && msb_u16n(&q_u16n) <= u32::BITS as usize {
            let mut value = ext_u16n(&q_u16n);
            // Use as large as possible of a denominator so the approximation is
            // as accurate as possible.
            rd = if value < u32::MAX {
                u32::MAX / (value + 1)
            } else {
                1
            };
            value *= rd;
            assert!(!ini_u16n(&mut a_u16n, rd));
            assert!(!mul_u16n(&mut sr_u16n, &r_u16n[..2 * MP_DIGITS], &a_u16n));
            let over = div_u16n(&mut q_u16n, &mut r_u16n, &mut w_u16n, &sr_u16n, &d_u16n) != 0;
            assert!(!over);
            assert!(msb_u16n(&q_u16n) <= u32::BITS as usize);
            let t = ext_u16n(&q_u16n);
            assert!(value <= u32::MAX - t);
            value += t;
            // Approximate rounding to the nearest.
            if msb_u16n(&r_u16n) + 1 >= msb_u16n(&d_u16n) {
                assert!(value < u32::MAX);
                value += 1;
            }
            rn = value;
        } else {
            rn = u32::MAX;
            rd = 1;
        }
        return my_rational_construct(rn, rd);
    }
    MyRational {
        n: anr * bnr,
        d: adr * bdr,
    }
}

/// Add two rational values and return the result.
/// Port of `src/z-util.c:my_rational_sum:1926-2038`.
pub fn my_rational_sum(a: &MyRational, b: &MyRational) -> MyRational {
    let g = gcd(a.d, b.d);
    let adr = a.d / g;
    let bdr = b.d / g;
    let resn;
    let resd;

    if adr <= u32::MAX / b.d
        && a.n <= u32::MAX / bdr
        && b.n <= u32::MAX / adr
        && a.n * bdr <= u32::MAX - b.n * adr
    {
        resn = a.n * bdr + b.n * adr;
        resd = adr * b.d;
    } else {
        // Overflows in native arithmetic so approximate.
        let mut a_u16n = [0u16; MP_DIGITS];
        let mut b_u16n = [0u16; MP_DIGITS];
        let mut n_u16n = [0u16; 2 * MP_DIGITS + 1];
        let mut d_u16n = [0u16; 2 * MP_DIGITS];
        let mut q_u16n = [0u16; MP_DIGITS];
        let mut r_u16n = [0u16; 2 * MP_DIGITS + 1];
        let mut sr_u16n = [0u16; 3 * MP_DIGITS + 1];
        let mut rr_u16n = [0u16; 3 * MP_DIGITS + 1];
        let mut w_u16n = [0u16; 2 * MP_DIGITS + 1];

        assert!(!ini_u16n(&mut a_u16n, a.n));
        assert!(!ini_u16n(&mut b_u16n, bdr));
        assert!(!mul_u16n(&mut sr_u16n[..2 * MP_DIGITS], &a_u16n, &b_u16n));
        assert!(!ini_u16n(&mut a_u16n, adr));
        assert!(!ini_u16n(&mut b_u16n, b.n));
        assert!(!mul_u16n(&mut n_u16n[1..], &a_u16n, &b_u16n));
        n_u16n[0] = addip_u16n(&mut n_u16n[1..], &sr_u16n[..2 * MP_DIGITS]);
        assert!(!ini_u16n(&mut b_u16n, b.d));
        assert!(!mul_u16n(&mut d_u16n, &a_u16n, &b_u16n));
        let over = div_u16n(&mut q_u16n, &mut r_u16n, &mut w_u16n, &n_u16n, &d_u16n) != 0;
        if !over && msb_u16n(&q_u16n) <= u32::BITS as usize {
            let mut n = ext_u16n(&q_u16n);
            // Use as large as a numerator as possible so the approximation is
            // as accurate as possible.
            let d = if n < u32::MAX { u32::MAX / (n + 1) } else { 1 };
            n *= d;
            assert!(!ini_u16n(&mut a_u16n, d));
            assert!(!mul_u16n(&mut sr_u16n, &r_u16n, &a_u16n));
            let over = div_u16n(&mut q_u16n, &mut rr_u16n, &mut w_u16n, &sr_u16n, &d_u16n) != 0;
            assert!(!over);
            assert!(msb_u16n(&q_u16n) <= u32::BITS as usize);
            let t = ext_u16n(&q_u16n);
            if n <= u32::MAX - t {
                n += t;
                // Approximate rounding to the nearest.
                if msb_u16n(&rr_u16n) + 1 >= msb_u16n(&d_u16n) && n < u32::MAX {
                    n += 1;
                }
            } else {
                assert!(d == 1);
                n = u32::MAX;
            }
            resn = n;
            resd = d;
        } else {
            resn = u32::MAX;
            resd = 1;
        }
    }
    my_rational_construct(resn, resd)
}

/// Sorting functions
///
/// The C calls `qsort`, which glibc implements as a merge sort when it can
/// allocate (a stable sort), the order the transcripts see; `slice::sort_by` is
/// the stable sort. A comparison that is not a total order is the C's undefined
/// behaviour; Rust may panic on one.
///
/// `nmemb` elements of `base` are sorted; `smemb` is the C's element size and
/// must be the size of `T`.
/// Port of `src/z-util.c:sort:2040-2044`.
pub fn sort<T>(base: &mut [T], nmemb: usize, smemb: usize, comp: impl Fn(&T, &T) -> i32) {
    assert_eq!(smemb, std::mem::size_of::<T>());
    base[..nmemb].sort_by(|a, b| comp(a, b).cmp(&0));
}

/// Create a hash for a string
/// Port of `src/z-util.c:djb2_hash:2046-2058`.
pub fn djb2_hash(str: &CStr) -> u32 {
    let mut hash = 5381u32;

    // `int c = *str` reads a signed `char`.
    for &c in str.to_bytes() {
        hash = (hash << 5)
            .wrapping_add(hash)
            .wrapping_add((c as i8) as u32); // hash * 33 + c
    }

    hash
}

/// Append `s2` to the owned string `s1` and return it (`z-virt.c`'s
/// `string_append`; the C reallocates, the Rust moves the string). A missing
/// `s1` makes a copy of `s2`; both missing is NULL.
/// Port of `src/z-virt.c:string_append:96-110`.
pub fn string_append(s1: Option<CString>, s2: Option<&CStr>) -> Option<CString> {
    match (s1, s2) {
        (None, None) => None,
        (Some(s1), None) => Some(s1),
        (None, Some(s2)) => Some(s2.to_owned()),
        (Some(s1), Some(s2)) => {
            let mut bytes = s1.into_bytes();
            bytes.extend_from_slice(s2.to_bytes());
            Some(CString::new(bytes).expect("two C strings have no interior NUL"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> CString {
        CString::new(s).unwrap()
    }

    #[test]
    fn the_math_macros_follow_the_c_definitions() {
        // MIN and MAX return the second argument on a tie, like the macros
        assert_eq!(min(1.0f32, 1.0), 1.0);
        assert_eq!(
            (min(3, 2), max(3, 2), min(-1, 4), max(-1, 4)),
            (2, 3, -1, 4)
        );
        assert_eq!((abs(-5), abs(5), abs(0)), (5, 5, 0));
        assert_eq!(abs(i32::MIN), i32::MIN);
        assert_eq!((sgn(-9), sgn(0), sgn(9)), (-1, 0, 1));
        assert_eq!((cmp(1, 2), cmp(2, 1), cmp(2, 2)), (-1, 1, 0));
        assert_eq!(
            (a2i(i32::from(b'c')), i2a(2), d2i(i32::from(b'7')), i2d(7)),
            (2, i32::from(b'c'), 7, i32::from(b'7'))
        );
        assert_eq!((plural(1), plural(0), plural(2)), ("", "s", "s"));
        assert_eq!(
            (
                verb_agreement(1, "is", "are"),
                verb_agreement(2, "is", "are")
            ),
            ("is", "are")
        );
    }

    #[test]
    fn the_string_helpers_match_the_c_on_their_edges() {
        assert_eq!(my_stricmp(&c(""), &c("")), 0);
        assert_eq!(my_stricmp(&c("abc"), &c("ABD")), -1);
        assert_eq!(my_stricmp(&c("abcd"), &c("ABC")), i32::from(b'D'));
        // the difference is taken in a signed char
        assert_eq!(
            my_stricmp(&c("\u{e9}"), &c("a")),
            i32::from(0xc3u8 as i8) - i32::from(b'A')
        );
        assert_eq!(my_strnicmp(&c("abcX"), &c("ABCy"), 3), 0);
        assert_eq!(my_strnicmp(&c("abcX"), &c("ABCy"), 4), -1);
        assert_eq!(my_strnicmp(&c("b"), &c("a"), 1), 1);
        assert_eq!(my_strnicmp(&c("a"), &c("a"), 0), 0);
        assert_eq!(my_stristr(&c("abc"), &c("")), None);
        assert_eq!(my_stristr(&c(""), &c("a")), None);
        assert_eq!(my_stristr(&c("xxAbAbC"), &c("abc")), Some(4));
        assert_eq!(my_stristr(&c("abab"), &c("abc")), None);
        assert!(prefix(&c("abc"), &c("")));
        assert!(!prefix(&c("ab"), &c("abc")));
        assert!(!prefix_i(&c("ab"), &c("ABC")));
        assert!(suffix(&c("abc"), &c("")));
        assert!(!suffix(&c("bc"), &c("abc")));
        assert!(suffix_i(&c("abC"), &c("BC")));
        assert!(contains_only_spaces(&c("")));
        assert!(!contains_only_spaces(&c(" x ")));
        assert!(streq(&c("a"), &c("a")) && !streq(&c("a"), &c("A")));
        assert!(is_a_vowel(i32::from(b'E')) && !is_a_vowel(i32::from(b'y')));
    }

    #[test]
    fn my_strcpy_and_my_strcat_truncate_and_report_the_full_length() {
        let mut buf = [b'x'; 8];
        assert_eq!(my_strcpy(&mut buf, &c("abc"), 0), 3);
        assert_eq!(buf, [b'x'; 8]);
        assert_eq!(my_strcpy(&mut buf, &c("abcdefghij"), 4), 10);
        assert_eq!(&buf[..5], b"abc\0x");
        let mut buf = [0u8; 8];
        buf[..3].copy_from_slice(b"abc");
        assert_eq!(my_strcat(&mut buf, &c("de"), 8), 5);
        assert_eq!(text_of(&buf), b"abcde");
        // no room left: nothing is appended, the length that was wanted is returned
        assert_eq!(my_strcat(&mut buf, &c("fghijkl"), 6), 5 + 7);
        assert_eq!(text_of(&buf), b"abcde");
        my_strcap(None);
        my_strcap(Some(&mut []));
        let mut word = *b"ab\0";
        my_strcap(Some(&mut word));
        assert_eq!(&word, b"Ab\0");
    }

    fn text_of(buffer: &[u8]) -> &[u8] {
        &buffer[..buffer.iter().position(|&b| b == 0).unwrap()]
    }

    #[test]
    fn strskip_and_strescape_follow_the_c_state_machine() {
        let run = |input: &[u8], f: fn(&mut [u8])| {
            let mut buffer = input.to_vec();
            buffer.push(0);
            f(&mut buffer);
            text_of(&buffer).to_vec()
        };
        assert_eq!(
            run(b"xxabc;def", |s| strskip(s, b'x' as i8, b';' as i8)),
            b"abc;def"
        );
        // an escaped skip character is kept, the escape that precedes another character stays
        assert_eq!(
            run(b"a;xb;cx", |s| strskip(s, b'x' as i8, b';' as i8)),
            b"axb;c"
        );
        assert_eq!(run(b"a\\\\b\\nc", |s| strescape(s, b'\\' as i8)), b"a\\bnc");
        assert_eq!(run(b"", |s| strescape(s, b'x' as i8)), b"");
    }

    #[test]
    fn strunescape_handles_every_escape_and_keeps_the_c_quirk() {
        let run = |input: &[u8]| {
            let mut buffer = input.to_vec();
            buffer.extend_from_slice(&[0, 0]);
            strunescape(&mut buffer);
            text_of(&buffer).to_vec()
        };
        assert_eq!(
            run(b"\\a\\b\\t\\n\\v\\f\\r\\\\\\e"),
            b"\x07\x08\t\n\x0b\x0c\r\\\x1b"
        );
        assert_eq!(run(b"a\\0b"), b"a");
        assert_eq!(run(b"\\q"), b"\\q");
        assert_eq!(run(b"\\"), b"");
    }

    #[test]
    fn hex_str_to_int_edges() {
        assert_eq!(hex_str_to_int(&c("")), 0);
        assert_eq!(hex_str_to_int(&c("fF")), 255);
        assert_eq!(hex_str_to_int(&c("g")), -1);
        assert_eq!(hex_str_to_int(&c("\u{e9}")), -1);
    }

    #[test]
    fn the_utf8_helpers_handle_the_limits() {
        assert_eq!(utf8_strlen(&c("")), 0);
        let mut buffer = *b"ab\0";
        utf8_clipto(&mut buffer, 1);
        assert_eq!(&buffer, b"a\0\0");
        // a limit that ends exactly at the end of the input
        let buffer = b"ab\0";
        assert_eq!(utf8_fskip(buffer, 0, 2, Some(2)), Some(2));
        assert_eq!(utf8_fskip(buffer, 0, 2, Some(1)), None);
        assert_eq!(utf8_rskip(buffer, 1, 1, 0), Some(0));
        assert_eq!(utf8_rskip(buffer, 1, 2, 0), None);
    }

    #[test]
    fn utf32_isprint_planes() {
        for (v, expected) in [
            (0x1f, false),
            (0x20, true),
            (0x7e, true),
            (0x7f, false),
            (0x9f, false),
            (0xa0, true),
            (0xd7ff, true),
            (0xd800, false),
            (0xdfff, false),
            (0xe000, true),
            (0xfdcf, true),
            (0xfdd0, false),
            (0xfdef, false),
            (0xfdf0, true),
            (0xfdff, true),
            (0xfe00, false),
            (0xfe0f, false),
            (0xfe10, true),
            (0xfeff, false),
            (0xfff8, true),
            (0xfff9, false),
            (0xfffb, false),
            (0xfffc, true),
            (0xfffe, false),
            (0xffff, false),
            (0x1_0000, true),
            (0x1_fffe, false),
            (0x3_ffff, false),
            (0x4_0000, false),
            (0xd_ffff, false),
            (0xe_0000, false),
            (0xf_0000, true),
            (0xf_ffff, false),
            (0x10_0000, true),
            (0x10_ffff, false),
            (0x11_0000, false),
            (0xff_ffff, false),
            (0x100_0000, true),
        ] {
            assert_eq!(utf32_isprint(v), expected, "{v:#x}");
        }
    }

    // The values below are what glibc 2.39 answers in the C.UTF-8 locale (the
    // oracle's), taken with a throwaway C program: mbstowcs, wctomb, MB_LEN_MAX.
    #[test]
    fn the_default_text_functions_match_glibc_in_a_utf8_locale() {
        let hooks = TextHooks::default();
        let mut s = [0u8; 16];
        for (wchar, bytes) in [
            (0, 1),
            (0x24, 1),
            (0xa2, 2),
            (0xd7ff, 3),
            (0xe000, 3),
            (0x10ffff, 4),
            (0x110000, 4),
            (0x1fffff, 4),
            (0x200000, 5),
            (0x7fffffff, 6),
        ] {
            assert_eq!(text_wctomb(&hooks, &mut s, wchar), bytes, "{wchar:#x}");
        }
        for wchar in [0xd800, 0xdfff, -1] {
            assert_eq!(text_wctomb(&hooks, &mut s, wchar), -1, "{wchar:#x}");
        }
        assert_eq!(text_wctomb(&hooks, &mut s, 0xa2), 2);
        assert_eq!(&s[..2], "\u{a2}".as_bytes());
        assert_eq!(text_wcsz(&hooks), 16);
        let mut w = [0; 8];
        assert_eq!(text_mbstowcs(&hooks, Some(&mut w), &c("a\u{a2}z"), 8), 3);
        assert_eq!(&w[..4], &[0x61, 0xa2, 0x7a, 0]);
        assert_eq!(text_mbstowcs(&hooks, Some(&mut w), &c("abc"), 2), 2);
        assert_eq!(
            text_mbstowcs(&hooks, None, &CString::new(*b"abc\xc2\xa2").unwrap(), 0),
            4
        );
        for bad in [&b"a\xffz"[..], b"\xc0\x80", b"\xed\xa0\x80"] {
            assert_eq!(
                text_mbstowcs(&hooks, Some(&mut w), &CString::new(bad).unwrap(), 8),
                usize::MAX
            );
        }
        // glibc accepts the five-byte form and values beyond U+10FFFF
        assert_eq!(
            text_mbstowcs(
                &hooks,
                Some(&mut w),
                &CString::new(*b"\xf8\x88\x80\x80\x80").unwrap(),
                8
            ),
            1
        );
        assert_eq!(
            text_mbstowcs(
                &hooks,
                Some(&mut w),
                &CString::new(*b"\xf4\x90\x80\x80").unwrap(),
                8
            ),
            1
        );
        let wide = [0x61, 0x62, 0x63, 0];
        assert_eq!(text_wcslen(&hooks, &wide), 3);
        assert_eq!(text_wcschr(&hooks, &wide, 0x62), Some(1));
        assert_eq!(text_wcschr(&hooks, &wide, 0x7a), None);
        assert_eq!(text_wcschr(&hooks, &wide, 0), Some(3));
        assert_eq!(text_iswprint(&hooks, 0x41), 0x4000);
        assert_eq!(text_iswprint(&hooks, 0x7f), 0);
    }

    #[test]
    fn an_installed_hook_replaces_the_default() {
        let hooks = TextHooks {
            wcsz: Some(Box::new(|| 7)),
            iswprint: Some(Box::new(|wc| i32::from(wc == 0x41))),
            wcslen: Some(Box::new(|_| 99)),
            wctomb: Some(Box::new(|s, wchar| {
                s[0] = b'?';
                wchar
            })),
            wcschr: Some(Box::new(|_, _| Some(5))),
            mbcs: Some(Box::new(|_, _, n| n as usize)),
        };
        let mut s = [0u8; 4];
        assert_eq!(text_wcsz(&hooks), 7);
        assert_eq!(text_iswprint(&hooks, 0x41), 1);
        assert_eq!(text_iswprint(&hooks, 0x42), 0);
        assert_eq!(text_wcslen(&hooks, &[0]), 99);
        assert_eq!(text_wctomb(&hooks, &mut s, 3), 3);
        assert_eq!(s[0], b'?');
        assert_eq!(text_wcschr(&hooks, &[0], 1), Some(5));
        assert_eq!(text_mbstowcs(&hooks, None, &c("x"), 6), 6);
    }

    #[derive(Default)]
    struct Recorder {
        argv0: Option<CString>,
        handled: bool,
        plogged: Vec<CString>,
        quits: Vec<Option<CString>>,
    }

    impl Log for Recorder {
        fn argv0(&self) -> Option<&CStr> {
            self.argv0.as_deref()
        }
        fn plog_aux(&mut self, text: &CStr) -> bool {
            self.plogged.push(text.to_owned());
            self.handled
        }
        fn quit_aux(&mut self, text: Option<&CStr>) {
            self.quits.push(text.map(CStr::to_owned));
        }
    }

    #[test]
    fn quit_calls_the_hook_first_and_reports_the_outcome() {
        let mut log = Recorder {
            handled: true,
            ..Default::default()
        };
        assert_eq!(quit(&mut log, None), Quit::Clean);
        assert_eq!(log.quits, vec![None]);
        assert!(log.plogged.is_empty(), "quit(NULL) does not plog");
        assert_eq!(
            quit(&mut log, Some(c"Out of Memory!")),
            Quit::Fatal(c("Out of Memory!"))
        );
        assert_eq!(log.quits.len(), 2);
        assert_eq!(log.plogged, vec![c("Out of Memory!")]);
    }

    #[test]
    fn plog_uses_the_hook_when_it_handles_the_text() {
        let mut log = Recorder {
            handled: true,
            ..Default::default()
        };
        plog(&mut log, c"warning");
        assert_eq!(log.plogged, vec![c("warning")]);
        // a NULL hook: the default trait methods fall back to stderr
        struct Bare;
        impl Log for Bare {}
        plog(&mut Bare, c"printed to stderr as `?: ...`");
        assert_eq!(quit(&mut Bare, None), Quit::Clean);
    }

    #[test]
    fn sort_is_stable_like_a_merge_sort() {
        let mut pairs = vec![(2, 'a'), (1, 'b'), (2, 'c'), (1, 'd'), (0, 'e')];
        let n = pairs.len();
        sort(&mut pairs, n, std::mem::size_of::<(i32, char)>(), |a, b| {
            a.0 - b.0
        });
        assert_eq!(
            pairs,
            vec![(0, 'e'), (1, 'b'), (1, 'd'), (2, 'a'), (2, 'c')]
        );
        // only the first nmemb elements are sorted
        let mut v = vec![3, 2, 1, 0];
        sort(&mut v, 3, 4, |a: &i32, b: &i32| a - b);
        assert_eq!(v, vec![1, 2, 3, 0]);
    }

    #[test]
    fn djb2_hash_reads_signed_chars() {
        assert_eq!(djb2_hash(&c("")), 5381);
        assert_eq!(djb2_hash(&c("a")), 5381 * 33 + 97);
        // a byte of 0x80 or more is a negative `char` in `hash * 33 + c`
        assert_eq!(djb2_hash(&c("\u{a2}")), djb2_by_hand("\u{a2}"));
        assert_ne!(djb2_by_hand("\u{a2}"), 5381 * 33 * 33 + 0xc2 * 33 + 0xa2);
    }

    fn djb2_by_hand(s: &str) -> u32 {
        let mut hash = 5381u32;
        for &b in s.as_bytes() {
            hash = hash
                .wrapping_mul(33)
                .wrapping_add(i32::from(b as i8) as u32);
        }
        hash
    }

    #[test]
    fn rational_edge_cases_against_exact_arithmetic() {
        // products and sums with a native-size result are exact
        for (an, ad, bn, bd) in [
            (1u32, 2u32, 2u32, 3u32),
            (6, 7, 7, 6),
            (0, 1, 5, 9),
            (65535, 65536, 1, 65535),
        ] {
            let a = my_rational_construct(an, ad);
            let b = my_rational_construct(bn, bd);
            let p = my_rational_product(&a, &b);
            assert_eq!(
                u64::from(p.n) * u64::from(ad) * u64::from(bd),
                u64::from(an) * u64::from(bn) * u64::from(p.d)
            );
            let s = my_rational_sum(&a, &b);
            assert_eq!(
                u64::from(s.n) * u64::from(ad) * u64::from(bd),
                (u64::from(an) * u64::from(bd) + u64::from(bn) * u64::from(ad)) * u64::from(s.d)
            );
        }
        // my_rational_to_uint splits a scaled value into whole part and remainder exactly
        for (n, d, scale) in [
            (7u32, 9u32, 100u32),
            (4_000_000_000, 4_000_000_007, 3_000_000_000),
            (5, 3, u32::MAX / 7),
        ] {
            let a = my_rational_construct(n, d);
            let mut remainder = 0;
            let whole = my_rational_to_uint(&a, scale, Some(&mut remainder));
            let exact = u128::from(a.n) * u128::from(scale);
            assert_eq!(u128::from(whole), exact / u128::from(a.d));
            assert_eq!(u128::from(remainder), exact % u128::from(a.d));
        }
    }

    #[test]
    fn mean_and_variance_agree_with_exact_arithmetic() {
        // the multiprecision integers against i128 over a spread of inputs
        let mut seed = 12345u64;
        let mut next = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as u32
        };
        for round in 0..400 {
            let size = 1 + (next() % 9) as usize;
            let extreme = round % 4 == 0;
            let nums: Vec<i32> = (0..size)
                .map(|_| {
                    if extreme {
                        [i32::MIN, i32::MAX, 0, -1, 1][(next() % 5) as usize]
                    } else {
                        (next() as i32) >> (next() % 31)
                    }
                })
                .collect();
            let sum: i128 = nums.iter().map(|&x| i128::from(x)).sum();
            let n = size as i128;
            let mut frac = MyRational::default();
            let m = mean(&nums, size as i32, Some(&mut frac));
            // floor(sum / n) with the fraction (sum - n * m) / n
            let floor = sum.div_euclid(n);
            assert_eq!(i128::from(m), floor, "{nums:?}");
            let remainder = sum - n * floor;
            assert_eq!(
                i128::from(frac.n) * n,
                remainder * i128::from(frac.d),
                "{nums:?}"
            );
            let rounded = mean(&nums, size as i32, None);
            // without a fraction the C rounds the magnitude half up, so a negative
            // mean rounds half away from zero
            let magnitude = sum.abs();
            let whole = magnitude / n;
            let part = my_rational_construct((magnitude - whole * n) as u32, size as u32);
            let rounded_magnitude = whole + i128::from(part.n >= part.d.div_ceil(2));
            let expected = if sum < 0 {
                -rounded_magnitude
            } else {
                rounded_magnitude
            };
            assert_eq!(
                i128::from(rounded),
                expected.max(i128::from(i32::MIN)).min(i128::from(i32::MAX)),
                "{nums:?}"
            );
        }
    }
}
