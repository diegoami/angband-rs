#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Count the number of characters in a UTF-8 encoded string
///
/// Taken from http://canonical.org/~kragen/strlen-utf8.html
/// Port of `src/z-util.c:utf8_strlen:66-74`.
pub fn utf8_strlen(s: Option<&std::ffi::CStr>) -> usize {
    todo!()
}
/// Clip a null-terminated UTF-8 string 's' to 'n' unicode characters.
/// e.g. utf8_clipto("example", 4) will clip after 'm', resulting in 'exam'.
/// Port of `src/z-util.c:utf8_clipto:80-101`.
pub fn utf8_clipto(s: Option<&mut std::ffi::CStr>, n: usize) {
    todo!()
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
/// Port of `src/z-util.c:utf8_fskip:115-134`.
pub fn utf8_fskip<'a>(
    s: Option<&'a mut std::ffi::CStr>,
    n: usize,
    lim: Option<&'a mut std::ffi::CStr>,
) -> Option<&'a mut std::ffi::CStr> {
    todo!()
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
/// Port of `src/z-util.c:utf8_rskip:149-164`.
pub fn utf8_rskip<'a>(
    s: Option<&'a mut std::ffi::CStr>,
    n: usize,
    lim: Option<&'a mut std::ffi::CStr>,
) -> Option<&'a mut std::ffi::CStr> {
    todo!()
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
    out: Option<&mut std::ffi::CStr>,
    n_out: usize,
    r#in: Option<&u32>,
    n_in: usize,
    pn_cnvt: Option<&mut usize>,
) -> usize {
    todo!()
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
    todo!()
}
/// Case insensitive comparison between two strings
/// Port of `src/z-util.c:my_stricmp:386-412`.
pub fn my_stricmp(s1: Option<&std::ffi::CStr>, s2: Option<&std::ffi::CStr>) -> i32 {
    todo!()
}
/// Case insensitive comparison between the first n characters of two strings
/// Port of `src/z-util.c:my_strnicmp:418-433`.
pub fn my_strnicmp(a: Option<&std::ffi::CStr>, b: Option<&std::ffi::CStr>, n: i32) -> i32 {
    todo!()
}
/// An ANSI version of strstr() with case insensitivity.
///
/// In the public domain; found at:
/// http://c.snippets.org/code/stristr.c
/// Port of `src/z-util.c:my_stristr:441-467`.
pub fn my_stristr<'a>(
    string: Option<&'a std::ffi::CStr>,
    pattern: Option<&'a std::ffi::CStr>,
) -> Option<&'a mut std::ffi::CStr> {
    todo!()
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
pub fn my_strcpy(
    buf: Option<&mut std::ffi::CStr>,
    src: Option<&std::ffi::CStr>,
    bufsize: usize,
) -> usize {
    todo!()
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
pub fn my_strcat(
    buf: Option<&mut std::ffi::CStr>,
    src: Option<&std::ffi::CStr>,
    bufsize: usize,
) -> usize {
    todo!()
}
/// Capitalise the first letter of string 'str'.
/// Port of `src/z-util.c:my_strcap:529-533`.
pub fn my_strcap(buf: Option<&mut std::ffi::CStr>) {
    todo!()
}
/// Test equality, prefix, suffix
/// Port of `src/z-util.c:streq:540-543`.
pub fn streq(a: Option<&std::ffi::CStr>, b: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Determine if string "t" is a suffix of string "s"
/// Port of `src/z-util.c:suffix:549-559`.
pub fn suffix(s: Option<&std::ffi::CStr>, t: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Determine if string "t" is a suffix of string "s" - case insensitive
/// Port of `src/z-util.c:suffix_i:565-575`.
pub fn suffix_i(s: Option<&std::ffi::CStr>, t: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Determine if string "t" is a prefix of string "s"
/// Port of `src/z-util.c:prefix:581-592`.
pub fn prefix(s: Option<&std::ffi::CStr>, t: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Determine if string "t" is a prefix of string "s" - case insensitive.
/// Port of `src/z-util.c:prefix_i:598-614`.
pub fn prefix_i(s: Option<&std::ffi::CStr>, t: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Rewrite string s in-place "skipping" every occurrence of character c except
/// those preceded by character e
/// Port of `src/z-util.c:strskip:620-646`.
pub fn strskip(s: Option<&mut std::ffi::CStr>, c: i8, e: i8) {
    todo!()
}
/// Rewrite string s in-place removing escape character c
/// note that pairs of c will leave one instance of c in out
/// Port of `src/z-util.c:strescape:652-667`.
pub fn strescape(s: Option<&mut std::ffi::CStr>, c: i8) {
    todo!()
}
/// Gives the integer value of a hexadecimal string
/// hex_str_to_int("4A") returns 74 == 0x4A
/// Returns -1 if invalid
/// Port of `src/z-util.c:hex_str_to_int:688-699`.
pub fn hex_str_to_int(s: Option<&std::ffi::CStr>) -> i32 {
    todo!()
}
/// Rewrite string s in-place, replacing encoded representations of escaped characters
/// ("\\r", etc.) with their literal character counterparts.
/// This does only handle escape sequences visible on the ascii manpage (and "\e" and "\x").
/// Port of `src/z-util.c:strunescape:706-796`.
pub fn strunescape(s: Option<&mut std::ffi::CStr>) {
    todo!()
}
/// returns true if string only contains spaces
/// Port of `src/z-util.c:contains_only_spaces:801-806`.
pub fn contains_only_spaces(s: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Check a char for "vowel-hood"
/// Port of `src/z-util.c:is_a_vowel:811-826`.
pub fn is_a_vowel(ch: i32) -> bool {
    todo!()
}
/// Allow override of the multi-byte to wide char conversion
/// Port of `src/z-util.c:text_mbstowcs:831-837`.
pub fn text_mbstowcs(
    dest: Option<&mut crate::types::misc::Wchar>,
    src: Option<&std::ffi::CStr>,
    n: i32,
) -> usize {
    todo!()
}
/// Convert a wide character to a multibyte representation.
/// \param s Points to a buffer to hold the converted result.  That buffer must
/// have at least text_wcsz() bytes.  With the exception of the case where wchar
/// is 0, the contents written to the buffer will not be null terminated.
/// \param wchar Is the wide character to convert.
/// \return The returned value is the number of bytes in the converted character
/// or -1 if the character could not be recognized and converted.
/// Port of `src/z-util.c:text_wctomb:848-852`.
pub fn text_wctomb(
    game_state: &crate::types::state::GameState,
    s: Option<&mut std::ffi::CStr>,
    wchar: crate::types::misc::Wchar,
) -> i32 {
    todo!()
}
/// Get the maximum size to store a wide character converted to multibyte.
/// Port of `src/z-util.c:text_wcsz:857-860`.
pub fn text_wcsz(game_state: &crate::types::state::GameState) -> i32 {
    todo!()
}
/// Return whether the given wide character is printable.
/// Port of `src/z-util.c:text_iswprint:865-868`.
pub fn text_iswprint(game_state: &crate::types::state::GameState, wc: u32) -> i32 {
    todo!()
}
/// Return pointer to the first occurrence of wc in the wide-character
/// string pointed to by wcs, or NULL if wc does not occur in the
/// string.
/// Port of `src/z-util.c:text_wcschr:875-882`.
pub fn text_wcschr(
    wcs: Option<&crate::types::misc::Wchar>,
    wc: crate::types::misc::Wchar,
) -> Option<&mut crate::types::misc::Wchar> {
    todo!()
}
/// Return the number of wide characters in s.
/// Port of `src/z-util.c:text_wcslen:887-890`.
pub fn text_wcslen(s: Option<&crate::types::misc::Wchar>) -> usize {
    todo!()
}
/// Print (or log) a "warning" message (ala "perror()")
/// Note the use of the (optional) "plog_aux" hook.
/// Port of `src/z-util.c:plog:901-908`.
pub fn plog(log: &mut dyn crate::types::state::Log, str: Option<&std::ffi::CStr>) {
    todo!()
}
/// Exit (ala "exit()").  If 'str' is NULL, do "exit(EXIT_SUCCESS)".
/// Otherwise, plog() 'str' and exit with an error code of -1.
/// But always use 'quit_aux', if set, before anything else.
/// Port of `src/z-util.c:quit:922-935`.
pub fn quit(log: &mut dyn crate::types::state::Log, str: Option<&std::ffi::CStr>) {
    todo!()
}
/// Return a + b coreced to be in [INT_MIN, INT_MAX] if it would overflow.
/// Port of `src/z-util.c:add_guardi:940-947`.
pub fn add_guardi(a: i32, b: i32) -> i32 {
    todo!()
}
/// Return a - b coerced to be in [INT_MIN, INT_MAX] if it would overflow.
/// Port of `src/z-util.c:sub_guardi:952-958`.
pub fn sub_guardi(a: i32, b: i32) -> i32 {
    todo!()
}
/// Return a + b coreced to be in [-32768, 32767] if it would overflow.
/// Port of `src/z-util.c:add_guardi16:963-970`.
pub fn add_guardi16(a: i16, b: i16) -> i32 {
    todo!()
}
/// Return a - b coerced to be in [-32768, 32767] if it would overflow.
/// Port of `src/z-util.c:sub_guardi16:975-981`.
pub fn sub_guardi16(a: i16, b: i16) -> i32 {
    todo!()
}
/// Arithmetic mean of the first 'size' entries of the array 'nums'
/// If frac is NULL, the returned result is rounded to the nearest integer.
/// If frac is not NULL, the returned result is the largest value less than or
/// equal to the true value and *frac is set to the fractional difference
/// between the true value and returned result.
/// Port of `src/z-util.c:mean:1392-1505`.
pub fn mean(
    nums: Option<&i32>,
    size: i32,
    frac: Option<&mut crate::types::misc::MyRational>,
) -> i32 {
    todo!()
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
    nums: Option<&i32>,
    size: i32,
    unbiased: bool,
    of_mean: bool,
    frac: Option<&mut crate::types::misc::MyRational>,
) -> i32 {
    todo!()
}
/// Return the greatest common divisor of the two arguments.
/// Port of `src/z-util.c:gcd:1682-1692`.
pub fn gcd(a: u32, b: u32) -> u32 {
    todo!()
}
/// Construct a rational value.
/// Port of `src/z-util.c:my_rational_construct:1697-1714`.
pub fn my_rational_construct(numerator: u32, denominator: u32) -> crate::types::misc::MyRational {
    todo!()
}
/// Scale a rational value and return the result.
///
/// \param a points to the rational value to scale.
/// \param scale is the scale factor to apply.
/// \param remainder will, if not NULL, be dereferenced and set to numerator
/// of the fraction (denominator is a->d) that is not included in the return
/// value so the caller can use it for rounding or other purposes.
/// Port of `src/z-util.c:my_rational_to_uint:1725-1821`.
pub fn my_rational_to_uint(
    a: Option<&crate::types::misc::MyRational>,
    scale: u32,
    remainder: Option<&mut u32>,
) -> u32 {
    todo!()
}
/// Multiply two rational values and return the result.
/// Port of `src/z-util.c:my_rational_product:1826-1921`.
pub fn my_rational_product(
    a: Option<&crate::types::misc::MyRational>,
    b: Option<&crate::types::misc::MyRational>,
) -> crate::types::misc::MyRational {
    todo!()
}
/// Add two rational values and return the result.
/// Port of `src/z-util.c:my_rational_sum:1926-2038`.
pub fn my_rational_sum(
    a: Option<&crate::types::misc::MyRational>,
    b: Option<&crate::types::misc::MyRational>,
) -> crate::types::misc::MyRational {
    todo!()
}
/// Sorting functions
/// Port of `src/z-util.c:sort:2040-2044`.
pub fn sort(
    base: Option<&mut dyn std::any::Any>,
    nmemb: usize,
    smemb: usize,
    comp: Option<&dyn Fn(Option<&dyn std::any::Any>, Option<&dyn std::any::Any>) -> i32>,
) {
    todo!()
}
/// Create a hash for a string
/// Port of `src/z-util.c:djb2_hash:2046-2058`.
pub fn djb2_hash(str: Option<&std::ffi::CStr>) -> u32 {
    todo!()
}
/// Port of `src/z-virt.c:string_append:96-110`.
pub fn string_append<'a>(
    s1: Option<&'a mut std::ffi::CStr>,
    s2: Option<&'a std::ffi::CStr>,
) -> Option<&'a mut std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
