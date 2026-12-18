#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
//! Text blocks and `text_out()` (`z-textblock.c`, `z-textblock.h`).
//!
//! Text blocks use the internal representation of display characters, i.e. `wchar_t`
//! ([`Wchar`]), since they are expected to display straight to screen. Conversion from
//! the incoming locale-encoded format is done in `textblock_vappend_c()`, through the
//! [`TextHooks`] the frontend installed.
//!
//! The globals of `text_out()` (`text_out_hook`, `text_out_wrap`, `text_out_indent`,
//! `text_out_pad`, `text_out_file` and the position `text_out_to_file` keeps in a
//! function-local static) are the fields of [`TextOut`], which a caller owns.

use crate::base::color::{color_text_to_attr, Colors, COLOUR_WHITE};
use crate::base::file::{
    file_close, file_delete, file_exists, file_get_tempfile, file_move, file_open, file_putf,
    file_write, AngFile, FileMode, FileType, Host,
};
use crate::base::form::{vstrnfmt, FormatArgs};
use crate::base::util::{my_strcpy, text_mbstowcs, text_wcsz, text_wctomb, TextHooks};
use crate::types::misc::{Errr, Wchar};
use crate::types::state::VariadicArg;
use std::ffi::CStr;

const TEXTBLOCK_LEN_INITIAL: usize = 128;

/// `TEXTBLOCK_LEN_INCR(x)` (`z-textblock.c:41`).
const fn textblock_len_incr(x: usize) -> usize {
    x + 128
}

/// `struct textblock` (`z-textblock.c:43-49`): the text and its attributes, the used
/// length and the allocated size, all in characters.
#[derive(Clone, Debug)]
pub struct Textblock {
    text: Vec<Wchar>,
    attrs: Vec<u8>,
    strlen: usize,
    size: usize,
}

/// Create a new textblock object and return it.
/// Port of `src/z-textblock.c:textblock_new:57-66`.
pub fn textblock_new() -> Textblock {
    let size = TEXTBLOCK_LEN_INITIAL;

    Textblock {
        text: vec![0; size],
        attrs: vec![0; size],
        strlen: 0,
        size,
    }
}

/// Free a textblock object (it is dropped).
/// Port of `src/z-textblock.c:textblock_free:71-76`.
pub fn textblock_free(tb: Textblock) {
    drop(tb);
}

/// Resize the internal textblock storage (if needed) to hold additional
/// characters.
///
/// \param tb is the textblock we need to resize.
/// \param additional_size is how many characters we want to add.
/// (The C's static `textblock_resize_if_needed`, `src/z-textblock.c` lines 85-96.)
fn textblock_resize_if_needed(tb: &mut Textblock, additional_size: usize) {
    let remaining = tb.size - tb.strlen;

    // If we need more room, reallocate it
    if remaining < additional_size {
        tb.size = textblock_len_incr(tb.strlen + additional_size);
        tb.text.resize(tb.size, 0);
        tb.attrs.resize(tb.size, 0);
    }
}

/// (The C's static `textblock_vappend_c`, `src/z-textblock.c` lines 98-139.)
fn textblock_vappend_c(
    tb: &mut Textblock,
    hooks: &TextHooks,
    attr: u8,
    fmt: &CStr,
    args: &[VariadicArg],
) {
    let mut temp_len = TEXTBLOCK_LEN_INITIAL;
    let mut temp_space = vec![0u8; temp_len];

    // We have to format the incoming string in native (external) format re-allocating
    // the temporary space as necessary. Once it's been successfully formatted, we can
    // then do the conversion to wide chars
    loop {
        // `va_copy`: every pass reads the arguments from the start
        let mut vp = FormatArgs::new(args);
        let len = vstrnfmt(&mut temp_space, temp_len, Some(fmt), &mut vp);
        if len < temp_len - 1 {
            // Not using all space, therefore it completed
            break;
        }

        temp_len = textblock_len_incr(temp_len);
        temp_space.resize(temp_len, 0);
    }
    let formatted =
        CStr::from_bytes_until_nul(&temp_space).expect("vstrnfmt terminates its output");

    // Get extent of addition in wide chars
    let new_length = text_mbstowcs(hooks, None, formatted, 0);
    if new_length == usize::MAX || new_length == 0 {
        return;
    }
    textblock_resize_if_needed(tb, new_length + 1);

    // Convert to wide chars, into the text block buffer
    let remaining = tb.size - tb.strlen;
    let new_length = text_mbstowcs(
        hooks,
        Some(&mut tb.text[tb.strlen..]),
        formatted,
        remaining as i32,
    );
    if new_length == usize::MAX || new_length == 0 {
        return;
    }

    tb.attrs[tb.strlen..tb.strlen + new_length].fill(attr);
    tb.strlen += new_length;
}

/// Add a graphics tile to a text block.
/// Port of `src/z-textblock.c:textblock_append_pict:148-154`.
pub fn textblock_append_pict(tb: &mut Textblock, attr: u8, c: i32) {
    textblock_resize_if_needed(tb, 1);
    tb.text[tb.strlen] = c;
    tb.attrs[tb.strlen] = attr;
    tb.strlen += 1;
}

/// Append one textblock to another.
///
/// \param tb is the textblock we are appending to.
/// \param tba is the textblock to append.
/// Port of `src/z-textblock.c:textblock_append_textblock:162-169`.
pub fn textblock_append_textblock(tb: &mut Textblock, tba: &Textblock) {
    textblock_resize_if_needed(tb, tba.strlen);
    let at = tb.strlen;
    tb.text[at..at + tba.strlen].copy_from_slice(&tba.text[..tba.strlen]);
    tb.attrs[at..at + tba.strlen].copy_from_slice(&tba.attrs[..tba.strlen]);
    tb.strlen += tba.strlen;
}

/// Add text to a text block, formatted.
/// Port of `src/z-textblock.c:textblock_append:175-183`.
pub fn textblock_append(tb: &mut Textblock, hooks: &TextHooks, fmt: &CStr, args: &[VariadicArg]) {
    textblock_vappend_c(tb, hooks, COLOUR_WHITE, fmt, args);
}

/// Add coloured text to a text block, formatted.
/// Port of `src/z-textblock.c:textblock_append_c:188-197`.
pub fn textblock_append_c(
    tb: &mut Textblock,
    hooks: &TextHooks,
    attr: u8,
    fmt: &CStr,
    args: &[VariadicArg],
) {
    textblock_vappend_c(tb, hooks, attr, fmt, args);
}

/// Return the text inputted thus far (the whole buffer: the used part is terminated by
/// a zero, as the C's string).
/// Port of `src/z-textblock.c:textblock_text:202-205`.
pub fn textblock_text(tb: &Textblock) -> &[Wchar] {
    &tb.text
}

/// Return the text attrs.
/// Port of `src/z-textblock.c:textblock_attrs:210-213`.
pub fn textblock_attrs(tb: &Textblock) -> &[u8] {
    &tb.attrs
}

/// (The C's static `new_line`, `src/z-textblock.c` lines 212-229.)
fn new_line(
    line_starts: &mut Vec<usize>,
    line_lengths: &mut Vec<usize>,
    n_lines: &mut usize,
    cur_line: &mut usize,
    start: usize,
    len: usize,
) {
    if *cur_line == *n_lines {
        // this number is not arbitrary: it's the height of a "standard" term
        *n_lines += 24;

        line_starts.resize(*n_lines, 0);
        line_lengths.resize(*n_lines, 0);
    }

    line_starts[*cur_line] = start;
    line_lengths[*cur_line] = len;

    *cur_line += 1;
}

/// Given a certain width, split a textblock into wrapped lines of text. Trailing
/// empty lines are trimmed.
///
/// \param tb The textblock to wrap.
/// \param line_starts On return, an array (indexed by line number) of character
///          indexes to the text of \c tb where each line begins.
/// \param line_lengths On return, an array (indexed by line number) of line
///          lengths.
/// \param width The maximum permitted width of each line.
/// \return Number of lines in output.
///
/// The arrays grow 24 lines at a time, as the C's do; a `None` argument is the
/// C's NULL and gives no lines.
/// Port of `src/z-textblock.c:textblock_calculate_lines:247-325`.
pub fn textblock_calculate_lines(
    tb: Option<&Textblock>,
    line_starts: Option<&mut Vec<usize>>,
    line_lengths: Option<&mut Vec<usize>>,
    width: usize,
) -> usize {
    let (Some(tb), Some(line_starts), Some(line_lengths)) = (tb, line_starts, line_lengths) else {
        return 0;
    };
    if width == 0 {
        return 0;
    }

    let mut text_offset = 0usize;
    let mut alloc_lines = 0usize;
    let mut total_lines = 0usize;
    let mut current_line_index = 0usize;
    let mut current_line_length = 0usize;
    let mut breaking_char_offset = 0usize;

    let text = textblock_text(tb);

    if tb.strlen == 0 {
        return 0;
    }

    // Start a line, since we have at least one.
    new_line(
        line_starts,
        line_lengths,
        &mut alloc_lines,
        &mut total_lines,
        0,
        0,
    );

    while text_offset < tb.strlen {
        if text[text_offset] == Wchar::from(b'\n') {
            line_lengths[current_line_index] = current_line_length;
            new_line(
                line_starts,
                line_lengths,
                &mut alloc_lines,
                &mut total_lines,
                text_offset + 1,
                0,
            );
            current_line_index += 1;
            current_line_length = 0;
        } else if text[text_offset] == Wchar::from(b' ') {
            breaking_char_offset = text_offset;
            current_line_length += 1;
        } else {
            current_line_length += 1;
        }

        if current_line_length == width {
            // We're out of space on the line and need to break it.

            let current_line_start = line_starts[current_line_index];
            let next_line_start_offset;
            let adjusted_line_length;

            if breaking_char_offset > current_line_start {
                // If we found a breaking character on the current line, break there and
                // start the next line on the next character. The loop then backtracks to
                // add the already-processed characters to the next line.
                adjusted_line_length = breaking_char_offset - current_line_start;
                next_line_start_offset = breaking_char_offset + 1;
                text_offset = breaking_char_offset + 1;
            } else {
                // There was no breaking character on the current line, so we just break at
                // the current character. This can happen with a word that takes up the
                // whole line, for example.
                adjusted_line_length = width;
                next_line_start_offset = text_offset + 1;
                text_offset += 1;
            }

            line_lengths[current_line_index] = adjusted_line_length;
            new_line(
                line_starts,
                line_lengths,
                &mut alloc_lines,
                &mut total_lines,
                next_line_start_offset,
                0,
            );
            current_line_index += 1;
            current_line_length = 0;
        } else {
            // There is still space on the line, so just add the character.
            line_lengths[current_line_index] = current_line_length;
            text_offset += 1;
        }
    }

    // Trim the last line if it doesn't contain any characters.
    if line_lengths[total_lines - 1] == 0 {
        total_lines -= 1;
    }

    total_lines
}

/// Output a textblock to file.
/// Port of `src/z-textblock.c:textblock_to_file:330-366`.
pub fn textblock_to_file(
    tb: &Textblock,
    hooks: &TextHooks,
    f: Option<&mut AngFile>,
    indent: i32,
    wrap_at: i32,
) {
    let mut f = f;
    let mut line_starts = Vec::new();
    let mut line_lengths = Vec::new();

    let width = wrap_at - indent;
    assert!(width > 0);

    let n_lines = textblock_calculate_lines(
        Some(tb),
        Some(&mut line_starts),
        Some(&mut line_lengths),
        width as usize,
    );
    let mut mbbuf = vec![0u8; text_wcsz(hooks) as usize + 1];

    for i in 0..n_lines {
        if indent > 0 {
            file_putf(
                f.as_deref_mut(),
                c"%*c",
                &[
                    VariadicArg::Signed(i64::from(indent)),
                    VariadicArg::Signed(i64::from(b' ')),
                ],
            );
        }
        for j in 0..line_lengths[i] {
            let nc = text_wctomb(hooks, &mut mbbuf, tb.text[line_starts[i] + j]);

            if nc > 0 {
                mbbuf[nc as usize] = 0;
            } else {
                mbbuf[0] = b' ';
                mbbuf[1] = 0;
            }
            let piece = CStr::from_bytes_until_nul(&mbbuf).expect("a terminated character");
            file_putf(
                f.as_deref_mut(),
                c"%s",
                &[VariadicArg::Text(piece.to_owned())],
            );
        }
        file_putf(f.as_deref_mut(), c"\n", &[]);
    }
}

// ---------------------------------------------------------------------------
// text_out()
// ---------------------------------------------------------------------------

/// `text_out_hook`: where `text_out()` sends its text.
pub enum TextOutHook {
    /// `text_out_to_file`.
    ToFile,
    /// A frontend's function (the screen).
    Custom(Box<dyn FnMut(u8, &CStr)>),
}

/// The globals of `text_out()` (`z-textblock.c:347-390`) and the line position
/// `text_out_to_file` keeps between calls.
#[derive(Default)]
pub struct TextOut {
    /// Function hook to output (colored) text to the screen or to a file. A NULL hook
    /// (`None`) is a crash in the C and a panic here.
    pub hook: Option<TextOutHook>,
    /// Where to wrap the text when using text_out().  Use the default value (for
    /// example the screen width) when 'text_out_wrap' is 0.
    pub wrap: i32,
    /// Indentation for the text when using text_out().
    pub indent: i32,
    /// Padding after wrapping
    pub pad: i32,
    /// The destination file for text_out_to_file.
    pub file: Option<AngFile>,
    /// `static int pos`: the current position on the line.
    pub pos: i32,
}

impl std::fmt::Debug for TextOut {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TextOut")
            .field("wrap", &self.wrap)
            .field("indent", &self.indent)
            .field("pad", &self.pad)
            .field("file", &self.file)
            .field("pos", &self.pos)
            .finish_non_exhaustive()
    }
}

impl TextOut {
    /// `text_out_hook(a, str)`.
    fn send(&mut self, a: u8, text: &CStr) {
        match self.hook.take() {
            Some(TextOutHook::ToFile) => {
                self.hook = Some(TextOutHook::ToFile);
                text_out_to_file(self, a, text);
            }
            Some(TextOutHook::Custom(mut hook)) => {
                hook(a, text);
                self.hook = Some(TextOutHook::Custom(hook));
            }
            None => panic!("text_out_hook is NULL"),
        }
    }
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
pub fn text_out_to_file(state: &mut TextOut, a: u8, str: &CStr) {
    // Wrap width
    let wrap = if state.wrap != 0 { state.wrap } else { 75 };

    // Copy to a rewriteable string
    let mut buf = [0u8; 1024];
    my_strcpy(&mut buf, str, 1024);

    // Current location within "buf"
    let mut s = 0usize;
    let at = |buf: &[u8], i: usize| buf.get(i).copied().unwrap_or(0);

    // Process the string
    while at(&buf, s) != 0 {
        let mut n = 0i32;
        let mut len = wrap - state.pos;
        let mut l_space = -1i32;

        // In case we are already past the wrap point (which can happen with punctuation at
        // the end of the line), make sure we don't overrun.
        if len < 0 {
            len = 0;
        }

        // If we are at the start of the line...
        if state.pos == 0 {
            // Output the indent
            for _ in 0..state.indent {
                file_write(state.file.as_mut(), b" ", 1);
                state.pos += 1;
            }
        }

        // Find length of line up to next newline or end-of-string
        while n < len && !(at(&buf, s + n as usize) == b'\n' || at(&buf, s + n as usize) == 0) {
            // Mark the most recent space in the string
            if at(&buf, s + n as usize) == b' ' {
                l_space = n;
            }

            // Increment
            n += 1;
        }

        // If we have encountered no spaces
        if l_space == -1 && n == len {
            // If we are at the start of a new line
            if state.pos == state.indent {
                len = n;
            } else if at(&buf, s) == b' ' || at(&buf, s) == b',' || at(&buf, s) == b'.' {
                // HACK - Output punctuation at the end of the line
                len = 1;
            } else {
                // Begin a new line
                file_write(state.file.as_mut(), b"\n", 1);

                // Reset
                state.pos = 0;

                continue;
            }
        } else {
            // Wrap at the newline
            if at(&buf, s + n as usize) == b'\n' || at(&buf, s + n as usize) == 0 {
                len = n;
            } else {
                // Wrap at the last space
                len = l_space;
            }
        }

        // Write that line to file
        file_write(state.file.as_mut(), &buf[s..s + len as usize], len as usize);
        state.pos += len;

        // Move 's' past the stuff we've written
        s += len as usize;

        // If we are at the end of the string, end
        if at(&buf, s) == 0 {
            return;
        }

        // Skip newlines
        if at(&buf, s) == b'\n' {
            s += 1;
        }

        // Begin a new line
        file_write(state.file.as_mut(), b"\n", 1);

        // Reset
        state.pos = 0;

        // Skip whitespace
        while at(&buf, s) == b' ' {
            s += 1;
        }
    }

    // We are done
}

/// The `buf[1024]` and `vstrnfmt` of the `text_out` functions.
fn format_1024(fmt: &CStr, args: &[VariadicArg]) -> Vec<u8> {
    let mut buf = vec![0u8; 1024];
    let mut vp = FormatArgs::new(args);
    let _ = vstrnfmt(&mut buf, 1024, Some(fmt), &mut vp);
    buf
}

/// Output text to the screen or to a file depending on the selected text_out hook.
/// Port of `src/z-textblock.c:text_out:527-543`.
pub fn text_out(state: &mut TextOut, fmt: &CStr, args: &[VariadicArg]) {
    let buf = format_1024(fmt, args);

    // Output now
    state.send(
        COLOUR_WHITE,
        CStr::from_bytes_until_nul(&buf).expect("vstrnfmt terminates"),
    );
}

/// Output text to the screen (in color) or to a file depending on the selected hook.
/// Port of `src/z-textblock.c:text_out_c:550-566`.
pub fn text_out_c(state: &mut TextOut, a: u8, fmt: &CStr, args: &[VariadicArg]) {
    let buf = format_1024(fmt, args);

    // Output now
    state.send(
        a,
        CStr::from_bytes_until_nul(&buf).expect("vstrnfmt terminates"),
    );
}

/// One section of a formatted text, as `next_section` finds it: the printable text,
/// the tag that applies to it (a range in the source) and where the next section
/// starts. All are offsets into the source.
struct Section {
    text: usize,
    len: usize,
    tag: Option<(usize, usize)>,
    end: usize,
}

/// Given a "formatted" chunk of text (i.e. one including tags like {red}{/})
/// in 'source', with starting point 'init', this finds the next section of
/// text and any tag that goes with it, return true if it finds something to
/// print.
///
/// If it returns true, then it also fills 'text' with a pointer to the start
/// of the next printable section of text, and 'len' with the length of that
/// text, and 'end' with a pointer to the start of the next section.  This
/// may differ from "text + len" because of the presence of tags.  If a tag
/// applies to the section of text, it returns a pointer to the start of that
/// tag in 'tag' and the length in 'taglen'.  Otherwise, 'tag' is filled with
/// NULL.
///
/// See text_out_e for an example of its use.
/// (The C's static `next_section`, `src/z-textblock.c` lines 590-651; offsets stand for
/// the C's pointers into `source`.)
fn next_section(source: &[u8], init: usize) -> Option<Section> {
    let at = |i: usize| source.get(i).copied().unwrap_or(0);
    let find = |from: usize, byte: u8| (from..source.len()).find(|&i| source[i] == byte);
    let text = init;
    if at(text) == 0 {
        return None;
    }
    let rest_len = |from: usize| {
        source[from..]
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(source.len() - from)
    };

    let mut next = find(text, b'{');
    while let Some(brace) = next {
        let mut s = brace + 1;
        while at(s) != 0 && (at(s).is_ascii_alphabetic() || is_c_space(at(s))) {
            s += 1;
        }

        // Woo!  valid opening tag thing
        if at(s) == b'}' {
            let close = source[s..]
                .windows(3)
                .position(|w| w == b"{/}")
                .map(|p| p + s);
            // There's a closing thing, so it's valid.
            if let Some(close) = close {
                // If this tag is at the start of the fragment
                if brace == text {
                    return Some(Section {
                        tag: Some((text + 1, s - text - 1)),
                        text: s + 1,
                        len: close - (s + 1),
                        end: close + 3,
                    });
                } else {
                    // Otherwise return the chunk up to this
                    let len = brace - text;
                    return Some(Section {
                        text,
                        len,
                        tag: None,
                        end: text + len,
                    });
                }
            } else {
                // No closing thing, therefore all one lump of text.
                let len = rest_len(text);
                return Some(Section {
                    text,
                    len,
                    tag: None,
                    end: text + len,
                });
            }
        } else if at(s) == 0 {
            // End of the string, that's fine.
            let len = rest_len(text);
            return Some(Section {
                text,
                len,
                tag: None,
                end: text + len,
            });
        } else {
            // An invalid tag, skip it.
            next = Some(brace + 1);
        }

        next = find(next.expect("set above"), b'{');
    }

    // Default to the rest of the string
    let len = rest_len(text);
    Some(Section {
        text,
        len,
        tag: None,
        end: text + len,
    })
}

/// `isspace((unsigned char) c)` of the C locale.
fn is_c_space(c: u8) -> bool {
    matches!(c, b' ' | 0x0c | b'\n' | b'\r' | b'\t' | 0x0b)
}

/// Output text to the screen or to a file depending on the
/// selected hook.  Takes strings with "embedded formatting",
/// such that something within {red}{/} will be printed in red.
///
/// Note that such formatting will be treated as a "breakpoint"
/// for the printing, so if used within words may lead to part of the
/// word being moved to the next line.
/// Port of `src/z-textblock.c:text_out_e:658-703`.
pub fn text_out_e(state: &mut TextOut, colors: &Colors, fmt: &CStr, args: &[VariadicArg]) {
    let buf = format_1024(fmt, args);
    let source = &buf[..buf.iter().position(|&b| b == 0).unwrap_or(buf.len())];

    let mut start = 0usize;
    while let Some(section) = next_section(source, start) {
        let mut smallbuf = source[section.text..section.text + section.len].to_vec();
        smallbuf.push(0);
        let mut a: i32 = -1;
        if let Some((tag, taglen)) = section.tag {
            // Colour names are less than 16 characters long.
            assert!(taglen < 16);
            let mut tagbuffer = source[tag..tag + taglen].to_vec();
            tagbuffer.push(0);
            a = color_text_to_attr(
                colors,
                CStr::from_bytes_with_nul(&tagbuffer).expect("a tag holds no NUL"),
            );
        }

        if a == -1 {
            a = i32::from(COLOUR_WHITE);
        }

        // Output now
        state.send(
            a as u8,
            CStr::from_bytes_with_nul(&smallbuf).expect("a section holds no NUL"),
        );
        start = section.end;
    }
}

/// Write a text file from given input.
///
/// \param path the path to write to
/// \param writer the text-writing function: it writes through `state.file`, the file
/// opened here (the C passes it too, and also sets `text_out_file`)
/// Port of `src/z-textblock.c:text_lines_to_file:712-746`.
pub fn text_lines_to_file(
    host: &mut dyn Host,
    state: &mut TextOut,
    path: &CStr,
    writer: &mut dyn FnMut(&mut TextOut),
) -> Errr {
    let mut new_fname = [0u8; 1024];
    let mut old_fname = [0u8; 1024];

    // Format filenames
    file_get_tempfile(&mut new_fname, 1024, path, c"new");
    file_get_tempfile(&mut old_fname, 1024, path, c"old");
    let new_name = CStr::from_bytes_until_nul(&new_fname).expect("a terminated name");
    let old_name = CStr::from_bytes_until_nul(&old_fname).expect("a terminated name");

    // Write new file
    let Some(new_file) = file_open(host, new_name, FileMode::Write, FileType::Text) else {
        return -1;
    };

    state.file = Some(new_file);
    writer(state);
    let new_file = state
        .file
        .take()
        .expect("the writer leaves text_out_file alone");
    file_close(new_file);

    // Move files around
    if !file_exists(path) {
        file_move(new_name, path);
    } else if file_move(path, old_name) {
        file_move(new_name, path);
        file_delete(old_name);
    } else {
        file_delete(new_name);
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::file::StdHost;
    use crate::base::util::text_wcslen;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "angband-textblock-test-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn lines(tb: &Textblock, width: usize) -> (usize, Vec<(usize, usize)>) {
        let (mut starts, mut lengths) = (Vec::new(), Vec::new());
        let n = textblock_calculate_lines(Some(tb), Some(&mut starts), Some(&mut lengths), width);
        (n, (0..n).map(|i| (starts[i], lengths[i])).collect())
    }

    fn sample() -> Textblock {
        let mut tb = textblock_new();
        textblock_append(
            &mut tb,
            &TextHooks::default(),
            c"The quick brown fox jumps over\nthe lazy dog  and a verylongwordthatexceedsthewidth ok",
            &[],
        );
        tb
    }

    // The expectations below are what a C program built on the pin's z-textblock.c
    // printed for the same text and widths.
    #[test]
    fn calculate_lines_follows_the_c() {
        let tb = sample();
        let (n, spans) = lines(&tb, 6);
        assert_eq!(n, 16);
        assert_eq!(
            spans,
            [
                (0, 3),
                (4, 5),
                (10, 5),
                (16, 3),
                (20, 5),
                (26, 4),
                (31, 3),
                (35, 4),
                (40, 4),
                (45, 5),
                (51, 6),
                (57, 6),
                (63, 6),
                (69, 6),
                (75, 6),
                (81, 4)
            ]
        );
        assert_eq!(
            lines(&tb, 11).1,
            [
                (0, 9),
                (10, 9),
                (20, 10),
                (31, 8),
                (40, 10),
                (51, 11),
                (62, 11),
                (73, 9),
                (83, 2)
            ]
        );
        assert_eq!(
            lines(&tb, 16).1,
            [
                (0, 15),
                (16, 14),
                (31, 13),
                (45, 5),
                (51, 16),
                (67, 15),
                (83, 2)
            ]
        );
        // a width of one makes a zero-length line at the newline, kept
        let (n, spans) = lines(&tb, 1);
        assert_eq!(n, 85);
        assert_eq!(spans[30], (30, 0));
        // no text, no width, or a NULL anywhere: no lines
        assert_eq!(lines(&textblock_new(), 10).0, 0);
        assert_eq!(lines(&tb, 0).0, 0);
        let (mut a, mut b) = (Vec::new(), Vec::new());
        assert_eq!(
            textblock_calculate_lines(None, Some(&mut a), Some(&mut b), 10),
            0
        );
        assert_eq!(
            textblock_calculate_lines(Some(&tb), None, Some(&mut b), 10),
            0
        );
        assert_eq!(
            textblock_calculate_lines(Some(&tb), Some(&mut a), None, 10),
            0
        );
        // the arrays grow 24 lines at a time
        assert_eq!(a.len(), 0);
        let _ = textblock_calculate_lines(Some(&tb), Some(&mut a), Some(&mut b), 6);
        assert_eq!((a.len(), b.len()), (24, 24));
    }

    #[test]
    fn a_textblock_is_written_to_a_file_indented_and_wrapped() {
        let dir = temp_dir("tofile");
        let path = std::ffi::CString::new(dir.join("tb.txt").to_str().unwrap()).unwrap();
        let mut host = StdHost;
        let mut f = file_open(&mut host, &path, FileMode::Write, FileType::Text).unwrap();
        textblock_to_file(&sample(), &TextHooks::default(), Some(&mut f), 3, 22);
        file_close(f);
        assert_eq!(
            std::fs::read_to_string(dir.join("tb.txt")).unwrap(),
            "   The quick brown\n   fox jumps over\n   the lazy dog  and\n   a\n   verylongwordthatexc\n   eedsthewidth ok\n"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_picture_and_unconvertible_text() {
        let hooks = TextHooks::default();
        let mut tb = textblock_new();
        textblock_append_pict(&mut tb, 5, 0x1234);
        textblock_append_c(&mut tb, &hooks, 7, c"\xff bad", &[]);
        // an invalid multibyte string adds nothing
        assert_eq!(&textblock_text(&tb)[..2], &[0x1234, 0]);
        assert_eq!(textblock_attrs(&tb)[0], 5);
        // a long addition grows the block by the C's increments
        let mut big = textblock_new();
        for _ in 0..40 {
            textblock_append(&mut big, &hooks, c"0123456789", &[]);
        }
        assert_eq!(big.strlen, 400);
        assert!(big.size >= 401);
        assert_eq!(text_wcslen(&hooks, textblock_text(&big)), 400);
    }

    fn written(
        state: &mut TextOut,
        dir: &std::path::Path,
        run: impl FnOnce(&mut TextOut),
    ) -> String {
        let path = std::ffi::CString::new(dir.join("out.txt").to_str().unwrap()).unwrap();
        let mut host = StdHost;
        state.file = file_open(&mut host, &path, FileMode::Write, FileType::Text);
        run(state);
        file_close(state.file.take().unwrap());
        std::fs::read_to_string(dir.join("out.txt")).unwrap()
    }

    #[test]
    fn text_out_to_file_wraps_like_the_c() {
        let dir = temp_dir("textout");
        let mut state = TextOut {
            hook: Some(TextOutHook::ToFile),
            wrap: 20,
            indent: 2,
            ..Default::default()
        };
        let out = written(&mut state, &dir, |state| {
            text_out(
                state,
                c"The quick brown fox jumps over the lazy dog, and then some more words follow.\nSecond para here.",
                &[],
            );
            text_out(state, c" tail\n", &[]);
        });
        assert_eq!(
            out,
            "  The quick brown fox\n  jumps over the lazy\n  dog, and then some\n  more words follow.\n  Second para here.\n  tail\n"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn text_out_e_splits_tags_and_colours() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        let mut state = TextOut {
            hook: Some(TextOutHook::Custom(Box::new(move |a, text| {
                sink.borrow_mut()
                    .push((a, text.to_str().unwrap().to_owned()));
            }))),
            ..Default::default()
        };
        let colors = Colors::default();
        text_out_e(
            &mut state,
            &colors,
            c"plain {red}red text{/} more {bogus {blue}blue{/} end {nonclosed",
            &[],
        );
        text_out_e(&mut state, &colors, c"{l_green}x{/}{white}y{/}", &[]);
        let expected: Vec<(u8, String)> = [
            (1, "plain "),
            (4, "red text"),
            (1, " more {bogus "),
            (6, "blue"),
            (1, " end {nonclosed"),
            (1, "{l_green}x{/}"),
            (1, "y"),
        ]
        .iter()
        .map(|&(a, s)| (a, s.to_owned()))
        .collect();
        // what the C printed (a tag whose name is not a colour gives white)
        assert_eq!(*seen.borrow(), expected);
        text_out_c(&mut state, 9, c"%s", &[VariadicArg::Text(c"c".to_owned())]);
        assert_eq!(seen.borrow().last().unwrap(), &(9, "c".to_owned()));
    }

    #[test]
    #[should_panic(expected = "text_out_hook is NULL")]
    fn text_out_with_no_hook_is_the_c_crash() {
        text_out(&mut TextOut::default(), c"x", &[]);
    }

    #[test]
    fn text_lines_to_file_replaces_the_file_and_removes_the_old_one() {
        let dir = temp_dir("lines");
        let target = dir.join("target.txt");
        std::fs::write(&target, "old contents\n").unwrap();
        let path = std::ffi::CString::new(target.to_str().unwrap()).unwrap();
        let mut host = StdHost;
        let mut state = TextOut {
            hook: Some(TextOutHook::ToFile),
            ..Default::default()
        };
        let result = text_lines_to_file(&mut host, &mut state, &path, &mut |state| {
            text_out(state, c"new\n", &[]);
        });
        assert_eq!(result, 0);
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "new\n");
        assert!(state.file.is_none());
        assert!(!dir.join("target.txt.old").exists() && !dir.join("target.txt.new").exists());
        // a path that cannot be created is -1
        let missing = std::ffi::CString::new("/nonexistent/dir/f.txt").unwrap();
        assert_eq!(
            text_lines_to_file(&mut host, &mut state, &missing, &mut |_| {}),
            -1
        );
        // a file that does not exist yet is simply moved into place
        let fresh = std::ffi::CString::new(dir.join("fresh.txt").to_str().unwrap()).unwrap();
        assert_eq!(
            text_lines_to_file(&mut host, &mut state, &fresh, &mut |s| text_out(
                s,
                c"f\n",
                &[]
            )),
            0
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("fresh.txt")).unwrap(),
            "f\n"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
