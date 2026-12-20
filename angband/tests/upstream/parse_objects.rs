#[path = "../common/mod.rs"]
mod common;

mod parse_artifacts;
mod parse_ego_items;
mod parse_object_kinds;

use angband::base::bitflag::flag_has;
use angband::base::color::{Colors, COLOUR_BLUE, COLOUR_GREEN, COLOUR_L_GREEN, COLOUR_L_RED};
use angband::base::util::{Log, TextHooks};
use angband::data::flavor::{init_parse_flavor, FlavorParse};
use angband::data::object_base::{
    finish_parse_object_base, init_parse_object_base, ObjectBaseParse,
};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::list::elements::ELEM_ACID;
use angband::list::kind_flags::{KF_COUNT, KF_EASY_KNOW};
use angband::list::object_flags::{OF_COUNT, OF_PROT_FEAR};
use angband::list::tvals::{TV_CHEST, TV_LIGHT};
use angband::obj::types::{Flavor, ObjectKind, EL_INFO_HATES, KF_SIZE};
use angband::types::misc::OF_SIZE;
use common::runner::{suite_main, RunOptions, TestCase, TestFunction, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;
use std::sync::OnceLock;

struct TestLog;
impl Log for TestLog {}

fn parse<T>(p: &mut Parser<T>, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn colors() -> &'static Colors {
    static COLORS: OnceLock<Colors> = OnceLock::new();
    COLORS.get_or_init(Colors::default)
}

type BaseParser = Parser<ObjectBaseParse<'static>>;

fn setup_base(_: &RunOptions) -> Result<BaseParser, String> {
    init_parse_object_base(colors()).ok_or_else(|| "could not initialize object-base parser".into())
}

fn teardown_base(p: &mut BaseParser) -> Result<(), String> {
    let parser = init_parse_object_base(colors()).expect("object-base parser");
    let rows = finish_parse_object_base(std::mem::replace(p, parser))
        .map_err(|error| format!("object-base finish returned {error}"))?;
    let chest = &rows[TV_CHEST as usize];
    let light = &rows[TV_LIGHT as usize];

    // src/tests/parse/objbase.c:teardown_tests:39-259.
    if chest.tval != TV_CHEST
        || chest.name.as_deref() != Some(c"Chest~")
        || (
            chest.attr,
            chest.break_perc,
            chest.max_stack,
            chest.num_svals,
        ) != (i32::from(COLOUR_GREEN), 8, 20, 0)
        || light.tval != TV_LIGHT
        || light.name.is_some()
        || (
            light.attr,
            light.break_perc,
            light.max_stack,
            light.num_svals,
        ) != (0, 15, 35, 0)
    {
        return Err("finished object-base records differ".into());
    }
    for flag in 1..OF_COUNT as i32 {
        if flag_has(&chest.flags, OF_SIZE, flag) != (flag == OF_PROT_FEAR)
            || flag_has(&light.flags, OF_SIZE, flag)
        {
            return Err(format!("unexpected object flag {flag}"));
        }
    }
    for flag in 1..KF_COUNT as i32 {
        if flag_has(&chest.kind_flags, KF_SIZE, flag) != (flag == KF_EASY_KNOW)
            || flag_has(&light.kind_flags, KF_SIZE, flag)
        {
            return Err(format!("unexpected kind flag {flag}"));
        }
    }
    for (index, (chest, light)) in chest.el_info.iter().zip(&light.el_info).enumerate() {
        let allowed = if index == ELEM_ACID as usize {
            EL_INFO_HATES
        } else {
            0
        };
        if chest.res_level != 0
            || i32::from(chest.flags) & !allowed != 0
            || light.res_level != 0
            || light.flags != 0
        {
            return Err(format!("unexpected element information at {index}"));
        }
    }
    Ok(())
}

fn base_defaults(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"default:break-chance:15") == ParserError::None);
    require!(parse(p, c"default:max-stack:35") == ParserError::None);
    ok!()
}

fn base_defaults_bad(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"default:xyzzy:8") == ParserError::UndefinedDirective);
    ok!()
}

fn base_missing_header(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    for line in [
        c"graphics:Red",
        c"break:3",
        c"max-stack:10",
        c"flags:EASY_KNOW",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

fn base_name_bad(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:xyzzy:Something~") == ParserError::UnrecognisedTval);
    ok!()
}

fn base_name(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:chest:Chest~") == ParserError::None);
    ok!()
}

fn base_graphics(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"graphics:g") == ParserError::None);
    ok!()
}

fn base_break(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"break:8") == ParserError::None);
    ok!()
}

fn base_stack(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"max-stack:20") == ParserError::None);
    ok!()
}

fn base_flags(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"flags:EASY_KNOW | PROT_FEAR | HATES_ACID") == ParserError::None);
    ok!()
}

fn base_flags_bad(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"flags:XYZZY") == ParserError::InvalidFlag);
    ok!()
}

fn base_default_passthrough(p: &mut BaseParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:light") == ParserError::None);
    ok!()
}

fn base_suite() -> ExitCode {
    // src/tests/parse/objbase.c:tests:375-388.
    let cases: [(&str, TestFunction<BaseParser>); 11] = [
        ("default0", base_defaults),
        ("default_bad0", base_defaults_bad),
        ("missing_record_header0", base_missing_header),
        ("name_bad0", base_name_bad),
        ("name0", base_name),
        ("graphics0", base_graphics),
        ("break0", base_break),
        ("stack0", base_stack),
        ("flags0", base_flags),
        ("flags_bad0", base_flags_bad),
        ("default_passthrough0", base_default_passthrough),
    ];
    suite_main(
        "parse/objbase",
        setup_base,
        teardown_base,
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}

type FlavorParser = Parser<FlavorParse<'static>>;

fn setup_flavor(_: &RunOptions) -> Result<FlavorParser, String> {
    static KINDS: OnceLock<[ObjectKind; 5]> = OnceLock::new();
    let kinds = KINDS.get_or_init(|| {
        let mut kinds = std::array::from_fn(|_| ObjectKind::default());
        for (index, name) in [
            c"Test Light 1",
            c"Test Light 2",
            c"Test Art. Light 1",
            c"Test Art. Light 2",
        ]
        .into_iter()
        .enumerate()
        {
            let kidx = index + 1;
            kinds[kidx] = ObjectKind {
                name: Some(name.to_owned()),
                kidx: kidx as u32,
                tval: TV_LIGHT,
                sval: kidx as i32,
                ..ObjectKind::default()
            };
        }
        kinds
    });
    init_parse_flavor(kinds, colors()).ok_or_else(|| "could not initialize flavor parser".into())
}

fn current_flavor(p: &mut FlavorParser) -> &Flavor {
    parser_priv(p)
        .unwrap()
        .table
        .records
        .last()
        .expect("flavor record")
}

// src/tests/parse/flavor.c:test_kind0:55-60.
fn flavor_kind(p: &mut FlavorParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"kind:light:&") == ParserError::None);
    ok!()
}

fn check_flavor(
    flavor: &Flavor,
    index: u32,
    sval: u8,
    attr: u8,
    text: Option<&CStr>,
) -> TestResult {
    require!(flavor.fidx == index);
    require!(i32::from(flavor.tval) == TV_LIGHT && flavor.sval == sval);
    require!(flavor.d_char == '&' as i32 && flavor.d_attr == attr);
    require!(flavor.text.as_deref() == text);
    ok!()
}

// src/tests/parse/flavor.c:test_flavor0:62-88.
fn flavor_random(p: &mut FlavorParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"flavor:2:blue:Fishy") == ParserError::None);
    check_flavor(current_flavor(p), 2, 0, COLOUR_BLUE, Some(c"Fishy"))?;
    require!(parse(p, c"flavor:3:G") == ParserError::None);
    check_flavor(current_flavor(p), 3, 0, COLOUR_L_GREEN, None)
}

// src/tests/parse/flavor.c:test_fixed0:90-116.
fn flavor_fixed(p: &mut FlavorParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"fixed:4:Test Art. Light 1:Light Red:Smelly") == ParserError::None);
    check_flavor(current_flavor(p), 4, 3, COLOUR_L_RED, Some(c"Smelly"))?;
    require!(parse(p, c"fixed:5:Test Art. Light 2:g") == ParserError::None);
    check_flavor(current_flavor(p), 5, 4, COLOUR_GREEN, None)
}

// src/tests/parse/flavor.c:test_kind_bad0:118-124.
fn flavor_kind_bad(p: &mut FlavorParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"kind:xyzzy:'") == ParserError::UnrecognisedTval);
    ok!()
}

fn flavor_suite() -> ExitCode {
    let cases: [(&str, TestFunction<FlavorParser>); 4] = [
        ("kind0", flavor_kind),
        ("flavor0", flavor_random),
        ("fixed0", flavor_fixed),
        ("kind_bad0", flavor_kind_bad),
    ];
    suite_main(
        "parse/flavor",
        setup_flavor,
        |_| Ok(()),
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}

fn main() -> ExitCode {
    if [
        base_suite(),
        flavor_suite(),
        parse_object_kinds::suite(),
        parse_ego_items::suite(),
        parse_artifacts::suite(),
    ]
    .into_iter()
    .all(|code| code == ExitCode::SUCCESS)
    {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
