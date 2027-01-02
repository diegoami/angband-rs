#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::parser::{
    c_space, parse_long, parser_error_message, parser_getstate, parser_parse, parser_setstate,
    Parser, ParserError, ParserState,
};
use crate::base::bitflag::{flag_next, flag_off, flag_on, FLAG_END, FLAG_START};
use crate::base::dice::{dice_new, dice_parse_string, dice_random_value};
use crate::base::file::{
    file_close, file_getl, file_open, file_putf, path_build, AngFile, FileMode, FileType, Host,
};
use crate::base::form::{format, FormatBuffer};
use crate::base::util::{contains_only_space_bytes, plog, quit, Log, Quit, TextHooks};
use crate::game::message::msg;
use crate::obj::types::ElementInfo;
use crate::types::misc::{Bitflag, Errr, RandomValue};
use crate::types::state::{EventBus, Messages, VariadicArg};
use std::ffi::{CStr, CString};

/// File locations, host hooks and parse limits supplied by the caller.
pub struct FileParserContext<'a> {
    pub user_dir: &'a CStr,
    pub gamedata_dir: &'a CStr,
    pub text: &'a TextHooks,
    pub host: &'a mut dyn Host,
    pub log: &'a mut dyn Log,
    pub error_limit: i32,
}

/// The init, run, finish and cleanup callbacks in src/datafile.h:25-31.
/// A successful finish transfers the loaded data to the caller.
pub struct FileParser<T = (), O = ()> {
    pub name: &'static CStr,
    pub init: fn() -> Option<Parser<T>>,
    pub run: fn(&mut Parser<T>, &mut FileParserContext<'_>) -> Result<ParserError, Quit>,
    pub finish: fn(Parser<T>) -> Result<O, Errr>,
    pub cleanup: fn(&mut O),
}

/// The file driver returns the C error code or propagates a requested exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileParseError {
    Parse(Errr),
    Quit(Quit),
}

/// Port of `src/datafile.c:run_parser:45-61`.
pub fn run_parser<T, O>(
    fp: &FileParser<T, O>,
    context: &mut FileParserContext<'_>,
) -> Result<O, FileParseError> {
    run_parser_with_contextual_finish(fp.name, fp.init, fp.run, context, |parser, _| {
        (fp.finish)(parser)
    })
}

/// Run a file parser whose final validation uses the caller's context.
pub fn run_parser_with_contextual_finish<T, O>(
    name: &CStr,
    init: impl FnOnce() -> Option<Parser<T>>,
    run: fn(&mut Parser<T>, &mut FileParserContext<'_>) -> Result<ParserError, Quit>,
    context: &mut FileParserContext<'_>,
    finish: impl FnOnce(Parser<T>, &mut FileParserContext<'_>) -> Result<O, Errr>,
) -> Result<O, FileParseError> {
    let mut parser = init().ok_or(FileParseError::Parse(ParserError::Generic as Errr))?;
    let result = run(&mut parser, context).map_err(FileParseError::Quit)?;
    if result != ParserError::None {
        return Err(FileParseError::Parse(result as Errr));
    }
    finish(parser, context).map_err(|code| {
        if code != 0 {
            let error = if code > 0 {
                parser_error_message(code)
            } else {
                None
            };
            let args = [
                VariadicArg::Text(name.to_owned()),
                VariadicArg::Text(error.unwrap_or(c"unspecified error").to_owned()),
            ];
            let mut buffer = FormatBuffer::default();
            let message = format(&mut buffer, Some(c"Parser finish error in %s: %s"), &args);
            plog(context.log, message);
        }
        FileParseError::Parse(code)
    })
}

/// Port of `src/datafile.c:parse_file_quit_not_found:71-78`.
pub fn parse_file_quit_not_found<T>(
    p: &mut Parser<T>,
    context: &mut FileParserContext<'_>,
    filename: &CStr,
) -> Result<ParserError, Quit> {
    let result = parse_file(p, context, filename)?;
    if result == ParserError::NoFileFound {
        let args = [VariadicArg::Text(filename.to_owned())];
        let mut buffer = FormatBuffer::default();
        let message = format(&mut buffer, Some(c"Cannot open '%s.txt'"), &args);
        return Err(quit(context.log, Some(message)));
    }
    Ok(result)
}

/// Port of `src/datafile.c:parse_file:87-142`.
pub fn parse_file<T>(
    p: &mut Parser<T>,
    context: &mut FileParserContext<'_>,
    filename: &CStr,
) -> Result<ParserError, Quit> {
    let mut basename = filename.to_bytes().to_vec();
    basename.extend_from_slice(b".txt");
    let basename = CString::new(basename).unwrap();
    let mut path = [0; 1024];
    let dirs = [context.user_dir, context.gamedata_dir];
    let opened = dirs.into_iter().find_map(|dir| {
        path_build(context.host, &mut path, 1024, Some(dir), Some(&basename));
        file_open(
            context.host,
            CStr::from_bytes_until_nul(&path).unwrap(),
            FileMode::Read,
            FileType::Text,
        )
    });
    let Some(mut file) = opened else {
        return Ok(ParserError::NoFileFound);
    };

    let path = CStr::from_bytes_until_nul(&path).unwrap();
    let mut line = [0; 1024];
    let mut first_error = None;
    let mut errors = 0;
    while file_getl(&mut file, &mut line, 1024) {
        let raw = CStr::from_bytes_until_nul(&line).unwrap();
        let result = parser_parse(p, raw, context.text, context.log)?;
        if result == ParserError::None {
            continue;
        }
        let mut state = ParserState::default();
        parser_getstate(p, &mut state);
        if first_error.is_none() {
            first_error = Some((result, state.clone()));
        }
        let args = [
            VariadicArg::Text(path.to_owned()),
            VariadicArg::Signed(i64::from(state.line as i32)),
            VariadicArg::Signed(i64::from(state.column as i32)),
            VariadicArg::Text(state.message),
            VariadicArg::Text(
                parser_error_message(state.error as Errr)
                    .unwrap()
                    .to_owned(),
            ),
        ];
        let mut buffer = FormatBuffer::default();
        let message = format(
            &mut buffer,
            Some(c"Parse error in %s line %d column %d: %s: %s"),
            &args,
        );
        plog(context.log, message);
        if context.error_limit != 0 {
            errors += 1;
            if errors >= context.error_limit {
                break;
            }
        }
    }
    file_close(file);
    if let Some((result, first)) = first_error {
        parser_setstate(p, result, first.line, first.column, &first.message);
        return Ok(result);
    }
    Ok(ParserError::None)
}

/// Port of `src/datafile.c:cleanup_parser:144-147`.
pub fn cleanup_parser<T, O>(fp: &FileParser<T, O>, data: &mut O) {
    (fp.cleanup)(data);
}

fn table_index(table: &[Option<&CStr>], name: &[u8]) -> Option<usize> {
    table
        .iter()
        .map_while(|entry| *entry)
        .position(|entry| entry.to_bytes() == name)
}

/// Port of `src/datafile.c:lookup_flag:149-159`.
pub fn lookup_flag(flag_table: &[Option<&CStr>], flag_name: &CStr) -> i32 {
    let names = flag_table.get(FLAG_START as usize..).unwrap_or_default();
    table_index(names, flag_name.to_bytes()).map_or(FLAG_END, |index| index as i32 + FLAG_START)
}

/// Port of `src/datafile.c:code_index_in_array:161-173`.
pub fn code_index_in_array(code_name: &[Option<&CStr>], code: &CStr) -> i32 {
    table_index(code_name, code.to_bytes()).map_or(-1, |index| index as i32)
}

fn value_argument(input: &CStr) -> Option<(&[u8], &[u8])> {
    let bytes = input.to_bytes();
    let open = bytes.iter().position(|&b| b == b'[')?;
    Some((&bytes[..open], &bytes[open + 1..]))
}

fn bounded_i32(value: i64) -> Option<i32> {
    i32::try_from(value)
        .ok()
        .filter(|n| !matches!(*n, i32::MIN | i32::MAX))
}

/// Integer branch of src/datafile.c:find_value_arg:189-235.
fn integer_argument(input: &CStr) -> Option<(&[u8], i32)> {
    let (name, argument) = value_argument(input)?;
    let (number, rest) = parse_long(argument, 10).unwrap_or((0, argument));
    if rest.first() != Some(&b']') {
        return None;
    }
    Some((name, bounded_i32(number)?))
}

/// Port of `src/datafile.c:grab_rand_value:245-277`.
pub fn grab_rand_value(
    value: &mut [RandomValue],
    value_type: &[Option<&CStr>],
    name_and_value: &CStr,
) -> ParserError {
    let Some((name, argument)) = value_argument(name_and_value) else {
        return ParserError::InvalidValue;
    };
    let Some(close) = argument
        .iter()
        .position(|&b| b == b']')
        .filter(|&idx| idx < 40)
    else {
        return ParserError::InvalidValue;
    };
    let Some(index) = table_index(value_type, name) else {
        return ParserError::Internal;
    };
    let mut dice = dice_new();
    let spec = CString::new(&argument[..close]).unwrap();
    if !dice_parse_string(Some(&mut dice), Some(&spec)) {
        return ParserError::NotRandom;
    }
    dice_random_value(&dice, Some(&mut value[index]));
    ParserError::None
}

/// Port of `src/datafile.c:grab_int_value:287-308`.
pub fn grab_int_value(
    value: &mut [i32],
    value_type: &[Option<&CStr>],
    name_and_value: &CStr,
) -> ParserError {
    let Some((name, number)) = integer_argument(name_and_value) else {
        return ParserError::InvalidValue;
    };
    let Some(index) = table_index(value_type, name) else {
        return ParserError::Internal;
    };
    value[index] = number;
    ParserError::None
}

/// Port of `src/datafile.c:grab_int_range:323-362`.
pub fn grab_int_range(lo: &mut i32, hi: &mut i32, range: &CStr, sep: Option<&CStr>) -> ParserError {
    let Some((lower, mut tail)) = parse_long(range.to_bytes(), 10) else {
        return ParserError::InvalidValue;
    };
    let Some(lower) = bounded_i32(lower) else {
        return ParserError::InvalidValue;
    };
    if !tail.first().copied().is_some_and(c_space) {
        return ParserError::InvalidValue;
    }
    if let Some(separator) = sep {
        let separator = separator.to_bytes();
        let leading = tail
            .iter()
            .take_while(|&&ch| ch == b' ' || ch == b'\t')
            .count();
        let occurrence = if separator.is_empty() {
            Some(0)
        } else {
            tail.windows(separator.len()).position(|at| at == separator)
        };
        if occurrence != Some(leading) {
            return ParserError::InvalidValue;
        }
        tail = &tail[leading + separator.len()..];
        if !tail.first().copied().is_some_and(c_space) {
            return ParserError::InvalidValue;
        }
    }
    let Some((upper, tail)) = parse_long(tail, 10) else {
        return ParserError::InvalidValue;
    };
    let Some(upper) = bounded_i32(upper) else {
        return ParserError::InvalidValue;
    };
    if !contains_only_space_bytes(tail) {
        return ParserError::InvalidValue;
    }
    *lo = lower;
    *hi = upper;
    ParserError::None
}

/// Port of `src/datafile.c:grab_index_and_int:374-402`.
pub fn grab_index_and_int(
    value: &mut i32,
    index: &mut i32,
    value_type: &[Option<&CStr>],
    prefix: &CStr,
    name_and_value: &CStr,
) -> ParserError {
    let Some((name, number)) = integer_argument(name_and_value) else {
        return ParserError::InvalidValue;
    };
    *value = number;
    let Some(position) = name
        .strip_prefix(prefix.to_bytes())
        .and_then(|suffix| table_index(value_type, suffix))
    else {
        return ParserError::Internal;
    };
    *index = position as i32;
    ParserError::None
}

/// Port of `src/datafile.c:grab_base_and_int:412-433`.
pub fn grab_base_and_int(
    value: &mut i32,
    base: &mut Option<CString>,
    name_and_value: &CStr,
) -> ParserError {
    let Some((name, number)) = integer_argument(name_and_value) else {
        return ParserError::InvalidValue;
    };
    *value = number;
    let Some(name) = name.strip_prefix(b"SLAY_") else {
        return ParserError::InvalidValue;
    };
    *base = Some(CString::new(name).unwrap());
    ParserError::None
}

/// Port of `src/datafile.c:grab_name:435-453`.
pub fn grab_name(
    messages: &mut Messages,
    event_bus: &mut EventBus,
    from: &CStr,
    what: &CStr,
    list: &[&CStr],
    max: i32,
    num: &mut i32,
) -> ParserError {
    if let Some(index) = list
        .iter()
        .take(max.max(0) as usize)
        .position(|&name| name == what)
    {
        *num = index as i32;
        return ParserError::None;
    }
    msg(
        messages,
        event_bus,
        Some(c"Unknown %s '%s'."),
        &[
            VariadicArg::Text(from.to_owned()),
            VariadicArg::Text(what.to_owned()),
        ],
    );
    ParserError::Generic
}

/// Port of `src/datafile.c:grab_flag:455-463`.
pub fn grab_flag(
    flags: &mut [Bitflag],
    size: usize,
    flag_table: &[Option<&CStr>],
    flag_name: &CStr,
) -> ParserError {
    let flag = lookup_flag(flag_table, flag_name);
    if flag == FLAG_END {
        return ParserError::InvalidFlag;
    }
    flag_on(flags, size, flag);
    ParserError::None
}

/// Port of `src/datafile.c:remove_flag:465-474`.
pub fn remove_flag(
    flags: &mut [Bitflag],
    size: usize,
    flag_table: &[Option<&CStr>],
    flag_name: &CStr,
) -> ParserError {
    let flag = lookup_flag(flag_table, flag_name);
    if flag == FLAG_END {
        return ParserError::InvalidFlag;
    }
    flag_off(flags, size, flag);
    ParserError::None
}

#[test]
fn integer_range_accepts_only_trailing_space_and_tab() {
    let (mut lo, mut hi) = (0, 0);
    for (range, separator) in [(c"4 \tto \t7 \t", Some(c"to")), (c"4\r7 \t", None)] {
        assert_eq!(
            grab_int_range(&mut lo, &mut hi, range, separator),
            ParserError::None
        );
        assert_eq!((lo, hi), (4, 7));
    }
    for range in [c"4 7\n", c"4 7\r", c"4 7\x0b", c"4 7\x0c"] {
        let (mut lo, mut hi) = (17, 23);
        assert_eq!(
            grab_int_range(&mut lo, &mut hi, range, None),
            ParserError::InvalidValue,
            "accepted {range:?}"
        );
        assert_eq!((lo, hi), (17, 23));
    }
}

#[test]
fn finish_uses_the_caller_context_before_the_driver_reports_its_error() {
    use crate::base::file::StdHost;
    use crate::data::parser::parser_new;

    #[derive(Default)]
    struct TestLog(Vec<CString>);

    impl Log for TestLog {
        fn plog_aux(&mut self, message: &CStr) -> bool {
            self.0.push(message.to_owned());
            true
        }
    }

    let mut log = TestLog::default();
    let mut context = FileParserContext {
        user_dir: c".",
        gamedata_dir: c".",
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 2,
    };
    let result: Result<(), _> = run_parser_with_contextual_finish(
        c"example",
        || Some(parser_new::<()>()),
        |_, _| Ok(ParserError::None),
        &mut context,
        |_, context| {
            assert_eq!(context.error_limit, 2);
            plog(context.log, c"Invalid example record");
            Err(ParserError::InvalidValue as Errr)
        },
    );
    assert_eq!(
        result,
        Err(FileParseError::Parse(ParserError::InvalidValue as Errr))
    );
    assert_eq!(
        log.0.iter().map(CString::as_c_str).collect::<Vec<_>>(),
        [
            c"Invalid example record",
            c"Parser finish error in example: invalid value"
        ],
    );
}

/// Write the flag lines for a set of flags.
/// Port of `src/datafile.c:write_flags:484-532`.
pub fn write_flags(
    fff: Option<&mut AngFile>,
    intro_text: Option<&CStr>,
    flags: &[Bitflag],
    flag_size: i32,
    names: &mut [Option<&CStr>],
) {
    let count = usize::try_from(flag_size)
        .unwrap_or_default()
        .min(flags.len());
    let mut next = FLAG_START;
    let tokens = std::iter::from_fn(|| {
        let flag = flag_next(flags, count, next);
        if flag == FLAG_END {
            return None;
        }
        next = flag + 1;
        names.get(flag as usize)?.map(CStr::to_bytes)
    });
    write_data_entries(fff, intro_text.unwrap_or(c""), tokens);
}

/// Write value lines for a set of modifiers.
/// Port of `src/datafile.c:write_mods:537-602`.
pub fn write_mods(fff: Option<&mut AngFile>, values: &[i32]) {
    write_data_values(
        fff,
        &super::shape::MODIFIER_NAMES,
        values.iter().copied(),
        "",
    );
}

/// Write value lines for a set of resistances.
/// Port of `src/datafile.c:write_elements:607-672`.
pub fn write_elements(fff: Option<&mut AngFile>, el_info: &[ElementInfo]) {
    write_data_values(
        fff,
        &super::p_race::ELEMENT_NAMES,
        el_info.iter().map(|element| i32::from(element.res_level)),
        "RES_",
    );
}

fn write_data_values(
    fff: Option<&mut AngFile>,
    names: &[Option<&CStr>],
    values: impl Iterator<Item = i32>,
    prefix: &str,
) {
    let tokens = names
        .iter()
        .map_while(|name| *name)
        .zip(values)
        .filter(|(_, value)| *value != 0)
        .map(|(name, value)| format!("{prefix}{}[{value}]", name.to_string_lossy()));
    write_data_entries(fff, c"values:", tokens);
}

/// Each list writer appends a complete token before deciding to start the next line.
fn write_data_entries(
    fff: Option<&mut AngFile>,
    intro: &CStr,
    tokens: impl Iterator<Item = impl AsRef<[u8]>>,
) {
    let Some(file) = fff else {
        return;
    };
    let intro = intro.to_bytes();
    let mut line = intro.to_vec();
    let mut flush_line = |line: &mut Vec<u8>| {
        let body = CString::new(line.as_slice()).expect("datafile entries contain no NUL");
        file_putf(Some(file), c"%s\n", &[VariadicArg::Text(body)]);
        line.truncate(intro.len());
    };
    for token in tokens {
        if line.len() > intro.len() {
            line.extend_from_slice(b" | ");
        }
        line.extend_from_slice(token.as_ref());
        if line.len() - intro.len() >= 60 {
            flush_line(&mut line);
        }
    }
    if line.len() > intro.len() {
        flush_line(&mut line);
    }
}

#[test]
fn datafile_value_writers_match_pinned_c_bytes() {
    use crate::base::bitflag::flag_on;
    use crate::base::file::{file_put, StdHost};
    use crate::list::elements::ELEM_COUNT;
    use crate::obj::types::OBJ_MOD_MAX;

    let path = std::env::temp_dir().join(format!(
        "angband-datafile-values-{}.txt",
        std::process::id()
    ));
    let cpath = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let mut file = file_open(&mut StdHost, &cpath, FileMode::Write, FileType::Text).unwrap();
    let mut flags = [0];
    let twenty = CString::new(vec![b'a'; 20]).unwrap();
    let thirty_seven = CString::new(vec![b'b'; 37]).unwrap();
    let three_hundred = CString::new(vec![b'c'; 300]).unwrap();
    let long_flag = CString::new(vec![b'd'; 1100]).unwrap();
    let mut names = [
        None,
        Some(twenty.as_c_str()),
        Some(thirty_seven.as_c_str()),
        Some(c"end"),
        Some(three_hundred.as_c_str()),
        Some(c""),
        Some(c"beyond"),
        None,
        Some(c"ignored"),
    ];

    file_put(Some(&mut file), c"# flags\n");
    write_flags(Some(&mut file), Some(c"flags:"), &flags, 1, &mut names);
    for flag in 1..=8 {
        flag_on(&mut flags, 1, flag);
    }
    write_flags(Some(&mut file), Some(c"flags:"), &flags, 1, &mut names);
    names[2] = Some(&three_hundred);
    write_flags(Some(&mut file), Some(c"prefix:"), &flags, 1, &mut names);
    names[1] = Some(&long_flag);
    file_put(Some(&mut file), c"# long flag\n");
    write_flags(Some(&mut file), Some(c"long:"), &flags, 1, &mut names);

    file_put(Some(&mut file), c"\n# modifiers\n");
    let mut mods = [0; OBJ_MOD_MAX];
    write_mods(Some(&mut file), &mods);
    mods[0] = -1;
    mods[OBJ_MOD_MAX - 1] = 17;
    write_mods(Some(&mut file), &mods);
    mods = std::array::from_fn(|index| if index % 2 == 0 { i32::MIN } else { i32::MAX });
    write_mods(Some(&mut file), &mods);

    file_put(Some(&mut file), c"# resistances\n");
    let mut elements = [ElementInfo::default(); ELEM_COUNT];
    write_elements(Some(&mut file), &elements);
    elements[1].res_level = -1;
    elements[ELEM_COUNT - 1].res_level = 3;
    write_elements(Some(&mut file), &elements);
    for (index, element) in elements.iter_mut().enumerate() {
        element.res_level = (index % 7) as i16 - 3;
    }
    write_elements(Some(&mut file), &elements);

    assert!(file_close(file));
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let expected = include_bytes!("../../../parity/tests/fixtures/datafile-values.txt");
    assert_eq!(bytes.as_slice(), expected);
}

/// Set the per-game prefix used when archiving user files.
/// Port of `src/datafile.c:set_archive_user_prefix:679-683`.
pub fn set_archive_user_prefix(
    game_state: &mut crate::types::state::GameState,
    prefix: Option<&CStr>,
) {
    game_state.archive_user_prefix = prefix.map(CStr::to_owned);
}

/// Move a user text file into the archive under its next available name.
/// Port of `src/datafile.c:file_archive:688-715`.
pub fn file_archive(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    name: Option<&CStr>,
    suffix: Option<&CStr>,
) {
    use crate::base::file::{file_exists, file_move, StdHost};

    let Some(name) = name else {
        return;
    };
    let prefix = game_state.archive_user_prefix.as_deref().unwrap_or(c"");
    let mut buffer = FormatBuffer::default();
    let mut archive_path = |format_string, suffix| {
        let basename = format(
            &mut buffer,
            Some(format_string),
            &[
                VariadicArg::Text(prefix.to_owned()),
                VariadicArg::Text(name.to_owned()),
                suffix,
            ],
        );
        let mut path = [0; 1024];
        path_build(
            &StdHost,
            &mut path,
            1024,
            Some(&paths.archive),
            Some(basename),
        );
        path
    };
    let target = if let Some(suffix) = suffix {
        Some(archive_path(
            c"%s%s_%s.txt",
            VariadicArg::Text(suffix.to_owned()),
        ))
    } else {
        (1..10000)
            .map(|index| archive_path(c"%s%s_%d.txt", VariadicArg::Signed(index)))
            .find(|path| !file_exists(CStr::from_bytes_until_nul(path).expect("a terminated path")))
    };
    let Some(target) = target else {
        return;
    };
    let basename = format(
        &mut buffer,
        Some(c"%s.txt"),
        &[VariadicArg::Text(name.to_owned())],
    );
    let mut source = [0; 1024];
    path_build(
        &StdHost,
        &mut source,
        1024,
        Some(&paths.user),
        Some(basename),
    );
    file_move(
        CStr::from_bytes_until_nul(&source).expect("a terminated path"),
        CStr::from_bytes_until_nul(&target).expect("a terminated path"),
    );
}

#[cfg(test)]
#[test]
fn data_archive_matches_c_files() {
    use crate::types::state::{GameState, Paths};
    use std::fmt::Write as _;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let user = std::env::temp_dir().join(format!(
        "angband-data-archive-{}-{nonce}",
        std::process::id()
    ));
    let archive = user.join("archive");
    fs::create_dir(&user).unwrap();
    fs::create_dir(&archive).unwrap();
    let paths = Paths {
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        archive: CString::new(archive.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let cases = [
        ("default", None, "record_1.txt", Some("first")),
        ("next", None, "record_2.txt", Some("second")),
        ("prefixed", None, "person-record_1.txt", Some("prefixed")),
        (
            "suffix",
            Some(c"done"),
            "person-record_done.txt",
            Some("custom"),
        ),
        (
            "replace",
            Some(c"done"),
            "person-record_done.txt",
            Some("replacement"),
        ),
        ("skip-directory", None, "record_4.txt", Some("fourth")),
        ("empty-suffix", Some(c""), "record_.txt", Some("empty")),
        (
            "missing-source",
            Some(c"missing"),
            "record_missing.txt",
            None,
        ),
    ];
    let mut actual = String::from("operation\tsource\ttarget\n");
    let mut game = GameState::default();
    let source = user.join("record.txt");
    let read = |file| match fs::read_to_string(file) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "-".to_owned(),
        Err(error) => panic!("read archive fixture: {error}"),
    };
    for (name, suffix, target, payload) in cases {
        match name {
            "prefixed" => set_archive_user_prefix(&mut game, Some(c"person-")),
            "skip-directory" => {
                set_archive_user_prefix(&mut game, None);
                fs::create_dir(archive.join("record_3.txt")).unwrap();
            }
            _ => {}
        }
        if let Some(payload) = payload {
            fs::write(&source, payload).unwrap();
        }
        file_archive(&paths, &mut game, Some(c"record"), suffix);
        writeln!(
            actual,
            "{name}\t{}\t{}",
            read(source.clone()),
            read(archive.join(target))
        )
        .unwrap();
    }
    assert_eq!(
        fs::read_to_string(archive.join("record_1.txt")).unwrap(),
        "first"
    );
    assert_eq!(
        fs::read_to_string(archive.join("record_2.txt")).unwrap(),
        "second"
    );
    assert!(archive.join("record_3.txt").is_dir());
    fs::remove_dir_all(&user).unwrap();

    assert_eq!(
        actual,
        include_str!("../../../parity/tests/fixtures/data-archive.tsv")
    );
}

/// Build the archive path selected by the current user's prefix and seed.
fn randart_archive_path(
    paths: &crate::types::state::Paths,
    game_state: &crate::types::state::GameState,
) -> CString {
    let mut buffer = FormatBuffer::default();
    let prefix = game_state.archive_user_prefix.as_deref().unwrap_or(c"");
    let basename = format(
        &mut buffer,
        Some(c"%srandart_%08lx.txt"),
        &[
            VariadicArg::Text(prefix.to_owned()),
            VariadicArg::Unsigned(u64::from(game_state.seed_randart)),
        ],
    );
    let mut path = [0; 1024];
    path_build(
        &crate::base::file::StdHost,
        &mut path,
        1024,
        Some(&paths.archive),
        Some(basename),
    );
    CStr::from_bytes_until_nul(&path)
        .expect("a terminated path")
        .to_owned()
}

/// Check if an archived randart file for the current seed exists.
/// Port of `src/datafile.c:randart_file_exists:720-730`.
pub fn randart_file_exists(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
) -> bool {
    crate::base::file::file_exists(&randart_archive_path(paths, game_state))
}

/// Move the archived file for the current seed into the user directory.
/// Port of `src/datafile.c:activate_randart_file:735-749`.
pub fn activate_randart_file(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
) {
    let source = randart_archive_path(paths, game_state);
    let mut active = [0; 1024];
    path_build(
        &crate::base::file::StdHost,
        &mut active,
        1024,
        Some(&paths.user),
        Some(c"randart.txt"),
    );
    crate::base::file::file_move(
        &source,
        CStr::from_bytes_until_nul(&active).expect("a terminated path"),
    );
}

/// Move the active randart file back to the seed-specific archive path.
/// Port of `src/datafile.c:deactivate_randart_file:754-759`.
pub fn deactivate_randart_file(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
) {
    let seed = CString::new(format!("{:08x}", game_state.seed_randart)).expect("hexadecimal seed");
    file_archive(paths, game_state, Some(c"randart"), Some(&seed));
}

#[test]
fn randart_file_lifecycle_matches_pinned_c() {
    use crate::types::state::{GameState, Paths};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let user = std::env::temp_dir().join(format!(
        "angband-randart-files-{}-{nonce}",
        std::process::id()
    ));
    let archive_root = user.join("archive");
    fs::create_dir_all(&archive_root).unwrap();
    let paths = Paths {
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        archive: CString::new(archive_root.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let active = user.join("randart.txt");
    let mut state = GameState::default();
    let cases = include_str!("../../../parity/tests/fixtures/randart-file-lifecycle.tsv");
    for row in cases.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, seed, prefix, operation, archive_name, input_archive, input_active, before, after, final_archive, final_active] =
            fields.as_slice()
        else {
            panic!("Invalid case {row}");
        };
        let archive = archive_root.join(archive_name);
        for (file, contents) in [(&archive, *input_archive), (&active, *input_active)] {
            match fs::remove_file(file) {
                Ok(()) => (),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                Err(error) => panic!("{name}: {error}"),
            }
            if contents != "-" {
                fs::write(file, contents).unwrap();
            }
        }
        state.seed_randart = seed.parse().unwrap();
        set_archive_user_prefix(
            &mut state,
            (*prefix != "-")
                .then(|| CString::new(*prefix).unwrap())
                .as_deref(),
        );

        assert_eq!(
            randart_file_exists(&paths, &mut state),
            *before == "1",
            "{name}"
        );
        match *operation {
            "activate" => activate_randart_file(&paths, &mut state),
            "deactivate" => deactivate_randart_file(&paths, &mut state),
            "round-trip" => {
                activate_randart_file(&paths, &mut state);
                assert!(!randart_file_exists(&paths, &mut state));
                assert_eq!(fs::read(&active).unwrap(), input_archive.as_bytes());
                deactivate_randart_file(&paths, &mut state);
            }
            _ => panic!("Invalid operation {operation}"),
        }
        assert_eq!(
            randart_file_exists(&paths, &mut state),
            *after == "1",
            "{name}"
        );
        for (file, contents) in [(&archive, *final_archive), (&active, *final_active)] {
            match fs::read(file) {
                Ok(bytes) => assert_eq!(bytes, contents.as_bytes(), "{name}"),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    assert_eq!(contents, "-", "{name}")
                }
                Err(error) => panic!("{name}: {error}"),
            }
        }
    }
    fs::remove_dir_all(user).unwrap();
}
