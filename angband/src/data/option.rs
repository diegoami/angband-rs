#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{
    parser_destroy, parser_error_message, parser_getstate, parser_getstr, parser_getsym,
    parser_new, parser_parse, parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
    ParserState,
};
use crate::base::file::{
    file_close, file_exists, file_getl, file_open, file_put, file_putf, path_build, FileMode,
    FileType, Host,
};
use crate::base::form::{format, strnfmt, FormatBuffer};
use crate::base::util::{contains_only_spaces, plog, Log, Quit};
use crate::list::options::OPT_NONE;
use crate::player::types::Player;
use crate::types::option::{
    PlayerOptions, OPT_MAX, OPT_PAGE_MAX, OP_BIRTH, OP_CHEAT, OP_INTERFACE, OP_SCORE, OP_SPECIAL,
};
use crate::types::state::VariadicArg;
use std::ffi::CStr;

/// The indexed, sentinel-terminated pages in `src/option.c:25-27,345-366`.
pub type OptionPages = [Vec<i32>; OPT_PAGE_MAX as usize];

/// The option table in `src/option.c:29-39`, expanded from the ordered C list.
#[derive(Clone, Copy)]
struct OptionEntry {
    name: &'static CStr,
    description: &'static CStr,
    page: i32,
    normal: bool,
}

const fn option_text(terminated: &'static [u8]) -> &'static CStr {
    match CStr::from_bytes_with_nul(terminated) {
        Ok(text) => text,
        Err(_) => panic!("option text must be a C string"),
    }
}

macro_rules! option_page {
    (INTERFACE) => {
        OP_INTERFACE
    };
    (BIRTH) => {
        OP_BIRTH
    };
    (CHEAT) => {
        OP_CHEAT
    };
    (SCORE) => {
        OP_SCORE
    };
    (SPECIAL) => {
        OP_SPECIAL
    };
}

const OPTIONS: [OptionEntry; OPT_MAX] = {
    let mut options = [OptionEntry {
        name: c"",
        description: c"",
        page: OP_SPECIAL,
        normal: false,
    }; OPT_MAX];
    let mut index = 0;
    macro_rules! add_option {
        ($name:ident, $description:literal, $page:ident, $normal:literal) => {
            options[index] = OptionEntry {
                name: option_text(concat!(stringify!($name), "\0").as_bytes()),
                description: option_text(concat!($description, "\0").as_bytes()),
                page: option_page!($page),
                normal: $normal,
            };
            index += 1;
        };
    }
    crate::list_options_entries!(add_option);
    assert!(index == options.len());
    options
};

struct OptionParserContext<'a> {
    opts: &'a mut PlayerOptions,
    page: i32,
}

// Customized default directive from src/option.c:parse_option:45-79.
fn parse_option(
    p: &mut Parser<OptionParserContext<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let Some(page) = parser_priv(p).map(|state| state.page) else {
        return Ok(ParserError::Internal);
    };
    let name = parser_getsym(p, log, c"name")?;
    let Some(index) = OPTIONS
        .iter()
        .position(|entry| entry.page == page && entry.name == name)
    else {
        return Ok(ParserError::InvalidOption);
    };
    let raw = parser_getstr(p, log, c"yno")?.to_bytes_with_nul();
    for (word, value) in [(c"yes", true), (c"no", false)] {
        if raw
            .strip_prefix(word.to_bytes())
            .is_some_and(|tail| contains_only_spaces(CStr::from_bytes_with_nul(tail).unwrap()))
        {
            parser_priv(p).expect("option parser state").opts.opt[index] = value;
            return Ok(ParserError::None);
        }
    }
    Ok(ParserError::InvalidValue)
}

/// Port of `src/option.c:option_type_name:87-118`.
pub fn option_type_name(page: i32) -> &'static CStr {
    match page {
        OP_INTERFACE => c"interface",
        OP_BIRTH => c"birth",
        OP_CHEAT => c"cheat",
        OP_SCORE => c"score",
        OP_SPECIAL => c"special",
        _ => c"unknown",
    }
}

/// Port of `src/option.c:option_name:123-127`.
pub fn option_name(opt: i32) -> Option<&'static CStr> {
    OPTIONS.get(opt as usize).map(|entry| entry.name)
}

/// Port of `src/option.c:option_desc:132-136`.
pub fn option_desc(opt: i32) -> Option<&'static CStr> {
    OPTIONS.get(opt as usize).map(|entry| entry.description)
}

/// Port of `src/option.c:option_type:141-146`.
pub fn option_type(opt: i32) -> i32 {
    OPTIONS.get(opt as usize).map_or(0, |entry| entry.page)
}

// src/option.c:option_is_cheat:148-151.
fn option_is_cheat(opt: i32) -> bool {
    option_type(opt) == OP_CHEAT
}

/// Port of `src/option.c:option_set:156-173`.
pub fn option_set(player: &mut Player, name: Option<&CStr>, val: i32) -> bool {
    let Some(index) = OPTIONS.iter().position(|entry| Some(entry.name) == name) else {
        return false;
    };
    player.opts.opt[index] = val != 0;
    if val != 0 && option_is_cheat(index as i32) {
        player.opts.opt[index + 1] = true;
    }
    true
}

/// Port of `src/option.c:options_init_cheat:178-188`.
pub fn options_init_cheat(player: &mut Player) {
    for index in 0..OPT_MAX {
        if option_is_cheat(index as i32) {
            player.opts.opt[index] = false;
            player.opts.opt[index + 1] = false;
        }
    }
}

/// Port of `src/option.c:options_init_defaults:193-209`.
pub fn options_init_defaults(
    context: &mut FileParserContext<'_>,
    opts: &mut PlayerOptions,
) -> Result<(), Quit> {
    for (value, entry) in opts.opt.iter_mut().zip(OPTIONS) {
        *value = entry.normal;
    }
    options_restore_custom(context, opts, OP_BIRTH)?;
    options_restore_custom(context, opts, OP_INTERFACE)?;
    opts.delay_factor = 40;
    opts.hitpoint_warn = 3;
    Ok(())
}

/// The default-file path on the pinned build in `src/option.c:218-229,282-289`.
fn options_path(host: &dyn Host, user_dir: &CStr, page: i32) -> [u8; 1024] {
    let args = [VariadicArg::Text(option_type_name(page).to_owned())];
    let mut filename = [0; 80];
    strnfmt(&mut filename, 80, Some(c"customized_%s_options.txt"), &args);
    let mut path = [0; 1024];
    let filename = CStr::from_bytes_until_nul(&filename).unwrap();
    path_build(host, &mut path, 1024, Some(user_dir), Some(filename));
    path
}

/// Port of `src/option.c:options_save_custom:216-264`.
pub fn options_save_custom(
    user_dir: &CStr,
    host: &mut dyn Host,
    opts: &PlayerOptions,
    page: i32,
) -> bool {
    let path = options_path(host, user_dir, page);
    let path = CStr::from_bytes_until_nul(&path).unwrap();
    let Some(mut file) = file_open(host, path, FileMode::Write, FileType::Text) else {
        return false;
    };
    let args = [VariadicArg::Text(option_type_name(page).to_owned())];
    let mut success = file_putf(
        Some(&mut file),
        c"# These are customized defaults for the %s options.\n",
        &args,
    );
    success &= file_put(
        Some(&mut file),
        c"# All lines begin with \"option:\" followed by the internal option name.\n",
    );
    success &= file_put(
        Some(&mut file),
        c"# After the name is a colon followed by yes or no for the option's state.\n",
    );
    for (&value, entry) in opts
        .opt
        .iter()
        .zip(OPTIONS)
        .filter(|(_, entry)| entry.page == page)
    {
        let args = [VariadicArg::Text(entry.description.to_owned())];
        success &= file_putf(Some(&mut file), c"# %s\n", &args);
        let value = if value { c"yes" } else { c"no" };
        let args = [
            VariadicArg::Text(entry.name.to_owned()),
            VariadicArg::Text(value.to_owned()),
        ];
        success &= file_putf(Some(&mut file), c"option:%s:%s\n", &args);
    }
    success &= file_close(file);
    success
}

/// Port of `src/option.c:options_restore_custom:274-328`.
pub fn options_restore_custom(
    context: &mut FileParserContext<'_>,
    opts: &mut PlayerOptions,
    page: i32,
) -> Result<bool, Quit> {
    let path = options_path(context.host, context.user_dir, page);
    let path = CStr::from_bytes_until_nul(&path).unwrap();
    if !file_exists(path) {
        options_restore_maintainer(opts, page);
        return Ok(true);
    }
    let Some(mut file) = file_open(context.host, path, FileMode::Read, FileType::Text) else {
        return Ok(false);
    };
    let mut parser = parser_new();
    parser_setpriv(&mut parser, Some(OptionParserContext { opts, page }));
    parser_reg(&mut parser, c"option sym name str yno", parse_option);
    let mut errors = 0;
    let mut line = [0; 1024];
    let mut buffer = FormatBuffer::default();
    while file_getl(&mut file, &mut line, 1024) {
        let line = CStr::from_bytes_until_nul(&line).unwrap();
        if parser_parse(&mut parser, line, context.text, context.log)? != ParserError::None {
            let mut state = ParserState::default();
            parser_getstate(&parser, &mut state);
            let args = [
                VariadicArg::Text(path.to_owned()),
                VariadicArg::Signed(i64::from(state.line as i32)),
                VariadicArg::Signed(i64::from(state.column as i32)),
                VariadicArg::Text(state.message),
                VariadicArg::Text(parser_error_message(state.error as i32).unwrap().to_owned()),
            ];
            plog(
                context.log,
                format(
                    &mut buffer,
                    Some(c"Parse error in %s line %d column %d: %s: %s"),
                    &args,
                ),
            );
            if context.error_limit != 0 {
                errors += 1;
                if errors >= context.error_limit {
                    break;
                }
            }
        }
    }
    parser_destroy(parser);
    file_close(file);
    Ok(true)
}

/// Port of `src/option.c:options_restore_maintainer:333-340`.
pub fn options_restore_maintainer(opts: &mut PlayerOptions, page: i32) {
    for (value, entry) in opts.opt.iter_mut().zip(OPTIONS) {
        if entry.page == page {
            *value = entry.normal;
        }
    }
}

/// Port of `src/option.c:init_options:345-366`.
pub fn init_options() -> OptionPages {
    std::array::from_fn(|page| {
        OPTIONS
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.page == page as i32)
            .map(|(index, _)| index as i32)
            .chain(std::iter::once(OPT_NONE))
            .collect()
    })
}

/// Port of `src/option.c:clean_options:371-379`.
pub fn clean_options(pages: &mut OptionPages) {
    *pages = OptionPages::default();
}
