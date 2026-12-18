//! Port of `src/tests/z-textblock/textblock.c` at the pin.

#[path = "../common/mod.rs"]
mod common;

use angband::base::color::{COLOUR_L_BLUE, COLOUR_L_GREEN};
use angband::base::textblock::*;
use angband::base::util::{text_wcslen, TextHooks};
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};
use std::process::ExitCode;

/// `wcscmp(textblock_text(tb), L"...")` is zero: the block's text up to its NUL is the
/// string.
fn text_is(tb: &Textblock, hooks: &TextHooks, expected: &str) -> bool {
    let text = textblock_text(tb);
    let length = text_wcslen(hooks, text);
    let wide: Vec<i32> = expected.chars().map(|c| c as i32).collect();
    text[..length] == wide[..]
}

fn test_alloc(_state: &mut (), _options: &RunOptions) -> TestResult {
    let tb = textblock_new();

    textblock_free(tb);

    ok!()
}

fn test_append(_state: &mut (), _options: &RunOptions) -> TestResult {
    let hooks = TextHooks::default();
    let mut tb = textblock_new();

    require!(text_is(&tb, &hooks, ""));

    textblock_append(&mut tb, &hooks, c"Hello", &[]);
    require!(text_is(&tb, &hooks, "Hello"));

    textblock_append(
        &mut tb,
        &hooks,
        c"%d",
        &[angband::types::state::VariadicArg::Signed(20)],
    );
    require!(text_is(&tb, &hooks, "Hello20"));

    textblock_free(tb);

    ok!()
}

fn test_colour(_state: &mut (), _options: &RunOptions) -> TestResult {
    let hooks = TextHooks::default();
    let mut tb = textblock_new();

    let text = c"two";
    let attrs = [COLOUR_L_GREEN, COLOUR_L_GREEN, COLOUR_L_GREEN];

    textblock_append_c(&mut tb, &hooks, COLOUR_L_GREEN, text, &[]);

    require!(textblock_attrs(&tb)[..3] == attrs);

    textblock_free(tb);

    ok!()
}

fn test_length(_state: &mut (), _options: &RunOptions) -> TestResult {
    let hooks = TextHooks::default();
    let mut tb = textblock_new();

    let text = c"1234567";
    let test_text: Vec<i32> = "1234567".chars().map(|c| c as i32).collect();

    // Add it 32 times to make sure that appending definitely works
    for _ in 0..32 {
        textblock_append(&mut tb, &hooks, text, &[]);
    }

    // Now make sure it's all right
    let tb_text = textblock_text(&tb);
    for i in 0..32 {
        let n = text.to_bytes().len();
        let offset = i * n;

        require!(tb_text[offset..offset + n] == test_text[..]);
    }

    textblock_free(tb);

    ok!()
}

fn test_append_textblock(_state: &mut (), _options: &RunOptions) -> TestResult {
    let hooks = TextHooks::default();
    let attrs = [
        COLOUR_L_BLUE,
        COLOUR_L_BLUE,
        COLOUR_L_BLUE,
        COLOUR_L_GREEN,
        COLOUR_L_GREEN,
        COLOUR_L_GREEN,
        COLOUR_L_GREEN,
    ];
    let mut tb1 = textblock_new();
    let mut tb2 = textblock_new();

    textblock_append_c(&mut tb1, &hooks, COLOUR_L_BLUE, c"Hey", &[]);
    textblock_append_c(&mut tb2, &hooks, COLOUR_L_GREEN, c" you", &[]);
    textblock_append_textblock(&mut tb1, &tb2);
    require!(text_is(&tb1, &hooks, "Hey you"));
    require!(textblock_attrs(&tb1)[..attrs.len()] == attrs);
    require!(text_is(&tb2, &hooks, " you"));
    require!(textblock_attrs(&tb2)[..attrs.len() - 3] == attrs[3..]);

    textblock_free(tb2);
    textblock_free(tb1);

    ok!()
}

fn main() -> ExitCode {
    let tests = [
        TestCase {
            name: "alloc",
            function: test_alloc,
        },
        TestCase {
            name: "append",
            function: test_append,
        },
        TestCase {
            name: "colour",
            function: test_colour,
        },
        TestCase {
            name: "length",
            function: test_length,
        },
        TestCase {
            name: "append_textblock",
            function: test_append_textblock,
        },
    ];
    suite_main("z-textblock/textblock", no_setup, no_teardown, &tests)
}
