#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::{flag_count, flag_has};
use angband::base::color::{Colors, COLOUR_BLUE, COLOUR_L_GREEN, COLOUR_L_PURPLE, COLOUR_RED};
use angband::base::util::{Log, TextHooks};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::data::terrain::{finish_parse_feat, init_parse_feat, TerrainParse};
use angband::list::mon_race_flags::RF_IM_POIS;
use angband::list::terrain::FEAT_FLOOR;
use angband::list::terrain_flags::{TF_DOWNSTAIR, TF_LOS, TF_PERMANENT};
use angband::types::cave::{Feature, TF_SIZE};
use angband::types::misc::{AngbandConstants, FeatureId};
use common::runner::{suite_main, RunOptions, TestCase, TestFunction, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;
use std::sync::OnceLock;

type TerrainParser = Parser<TerrainParse<'static>>;

struct TestLog;
impl Log for TestLog {}

fn setup(_: &RunOptions) -> Result<TerrainParser, String> {
    static COLORS: OnceLock<Colors> = OnceLock::new();
    init_parse_feat(COLORS.get_or_init(Colors::default))
        .ok_or_else(|| "could not initialize terrain parser".to_owned())
}

fn parse(p: &mut TerrainParser, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn current(p: &mut TerrainParser) -> &Feature {
    let state = parser_priv(p).expect("terrain parser state");
    &state.features[state.current.expect("terrain record")]
}

// src/tests/parse/f-info.c:test_missing_header_record0:40-76.
fn missing_header_record0(p: &mut TerrainParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).is_some_and(|state| state.current.is_none()));
    for line in [
        c"name:Test Feature",
        c"graphics: :w",
        c"priority:2",
        c"mimic:GRANITE",
        c"flags:LOS | PASSABLE",
        c"digging:1",
        c"desc:Example",
        c"walk-msg:Example ",
        c"run-msg:Example ",
        c"hurt-msg:Example",
        c"die-msg:Example",
        c"confused-msg:Example",
        c"look-prefix:the entrance to the",
        c"look-in-preposition:at",
        c"resist-flag:IM_FIRE",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

macro_rules! parse_case {
    ($name:ident, $line:literal, $error:ident) => {
        fn $name(p: &mut TerrainParser, _: &RunOptions) -> TestResult {
            require!(parse(p, $line) == ParserError::$error);
            ok!()
        }
    };
}

parse_case!(code_bad0, c"code:XYZZY", OutOfBounds);
parse_case!(name_bad0, c"name:Another Name", RepeatedDirective);
parse_case!(mimic_bad0, c"mimic:XYZZY", OutOfBounds);
parse_case!(flags_bad0, c"flags:XYZZY", InvalidFlag);
parse_case!(resist_flag_bad0, c"resist-flag:XYZZY", InvalidFlag);

// src/tests/parse/f-info.c:test_code0:86-114.
fn code0(p: &mut TerrainParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"code:FLOOR") == ParserError::None);
    let state = parser_priv(p).expect("terrain parser state");
    require!(state.current == Some(FEAT_FLOOR as usize));
    require!(
        state.features[FEAT_FLOOR as usize]
            == Feature {
                fidx: FEAT_FLOOR,
                ..Feature::default()
            }
    );
    ok!()
}

// src/tests/parse/f-info.c:test_name0:116-126.
fn name0(p: &mut TerrainParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:Test Feature") == ParserError::None);
    require!(current(p).name.as_deref() == Some(c"Test Feature"));
    ok!()
}

// src/tests/parse/f-info.c:test_graphics0:136-180.
fn graphics0(p: &mut TerrainParser, _: &RunOptions) -> TestResult {
    for (line, glyph, attr) in [
        (c"graphics:::Light Green", ':', COLOUR_L_GREEN),
        (c"graphics:^:b", '^', COLOUR_BLUE),
        (c"graphics:#:light purple", '#', COLOUR_L_PURPLE),
        (c"graphics:¥:red", '¥', COLOUR_RED),
    ] {
        require!(parse(p, line) == ParserError::None);
        require!(current(p).d_char == glyph as i32);
        require!(i32::from(current(p).d_attr) == attr);
    }
    ok!()
}

macro_rules! field_case {
    ($name:ident, $line:literal, $field:ident, $expected:expr) => {
        fn $name(p: &mut TerrainParser, _: &RunOptions) -> TestResult {
            require!(parse(p, $line) == ParserError::None);
            require!(current(p).$field == $expected);
            ok!()
        }
    };
}

field_case!(
    mimic0,
    c"mimic:FLOOR",
    mimic,
    Some(FeatureId(FEAT_FLOOR as u16))
);
field_case!(priority0, c"priority:2", priority, 2);
field_case!(digging0, c"digging:2", dig, 2);
field_case!(
    resist_flag0,
    c"resist-flag:IM_POIS",
    resist_flag,
    RF_IM_POIS
);

// src/tests/parse/f-info.c:test_flags0:212-240.
fn flags0(p: &mut TerrainParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"flags:") == ParserError::None);
    require!(flag_count(&current(p).flags, TF_SIZE) == 0);
    require!(parse(p, c"flags:LOS") == ParserError::None);
    require!(parse(p, c"flags:PERMANENT | DOWNSTAIR") == ParserError::None);
    let flags = &current(p).flags;
    require!(flag_count(flags, TF_SIZE) == 3);
    for flag in [TF_LOS, TF_PERMANENT, TF_DOWNSTAIR] {
        require!(flag_has(flags, TF_SIZE, flag));
    }
    ok!()
}

// src/tests/parse/f-info.c:test_digging_bad0:261-276.
fn digging_bad0(p: &mut TerrainParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"digging:0") == ParserError::OutOfBounds);
    require!(parse(p, c"digging:6") == ParserError::OutOfBounds);
    ok!()
}

macro_rules! append_case {
    ($name:ident, $first:literal, $second:literal, $field:ident, $expected:literal) => {
        fn $name(p: &mut TerrainParser, _: &RunOptions) -> TestResult {
            require!(parse(p, $first) == ParserError::None);
            require!(parse(p, $second) == ParserError::None);
            require!(current(p).$field.as_deref() == Some($expected));
            ok!()
        }
    };
}

// src/tests/parse/f-info.c:test_desc0 and message tests:278-424.
append_case!(
    desc0,
    c"desc:Example.",
    c"desc:  Continued.",
    desc,
    c"Example.  Continued."
);
append_case!(
    walk_msg0,
    c"walk-msg:It looks dangerous.",
    c"walk-msg:  Really enter? ",
    walk_msg,
    c"It looks dangerous.  Really enter? "
);
append_case!(
    run_msg0,
    c"run-msg:It blocks your path.",
    c"run-msg:  Really enter? ",
    run_msg,
    c"It blocks your path.  Really enter? "
);
append_case!(
    hurt_msg0,
    c"hurt-msg:Ow!",
    c"hurt-msg:  That hurt!",
    hurt_msg,
    c"Ow!  That hurt!"
);
append_case!(
    die_msg0,
    c"die-msg:dissolving",
    c"die-msg: in a pool of acid",
    die_msg,
    c"dissolving in a pool of acid"
);
append_case!(
    confused_msg0,
    c"confused-msg:slams into a wall",
    c"confused-msg: and stumbles",
    confused_msg,
    c"slams into a wall and stumbles"
);
append_case!(
    look_prefix0,
    c"look-prefix:the entrance ",
    c"look-prefix:to the",
    look_prefix,
    c"the entrance to the"
);
append_case!(
    look_in_preposition0,
    c"look-in-preposition:at the ",
    c"look-in-preposition:brink of",
    look_in_preposition,
    c"at the brink of"
);

fn finish_orders_shops_and_preserves_bytes(
    _: &mut TerrainParser,
    options: &RunOptions,
) -> TestResult {
    let mut p = setup(options).expect("terrain parser");
    for line in [
        c"code:GRANITE",
        c"flags:SHOP",
        c"code:FLOOR",
        c"flags:SHOP",
        c"look-prefix:raw\xFF",
        c"look-in-preposition:at ",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let features = finish_parse_feat(p, &mut constants).expect("finish terrain parser");
    require!(constants.store_max == 2);
    let floor = &features[FEAT_FLOOR as usize];
    require!(floor.shopnum == 1);
    require!(floor.look_prefix.as_deref() == Some(c"raw\xFF "));
    require!(floor.look_in_preposition.as_deref() == Some(c"at "));
    require!(
        features
            .iter()
            .filter(|feature| feature.shopnum == 2)
            .count()
            == 1
    );
    ok!()
}

fn main() -> ExitCode {
    let cases: [(&str, TestFunction<TerrainParser>); 23] = [
        ("missing_header_record0", missing_header_record0),
        ("code_bad0", code_bad0),
        ("code0", code0),
        ("name0", name0),
        ("name_bad0", name_bad0),
        ("graphics0", graphics0),
        ("mimic0", mimic0),
        ("mimic_bad0", mimic_bad0),
        ("priority0", priority0),
        ("flags0", flags0),
        ("flags_bad0", flags_bad0),
        ("digging0", digging0),
        ("digging_bad0", digging_bad0),
        ("desc0", desc0),
        ("walk_msg0", walk_msg0),
        ("run_msg0", run_msg0),
        ("hurt_msg0", hurt_msg0),
        ("die_msg0", die_msg0),
        ("confused_msg0", confused_msg0),
        ("look_prefix0", look_prefix0),
        ("look_in_preposition0", look_in_preposition0),
        ("resist_flag0", resist_flag0),
        ("resist_flag_bad0", resist_flag_bad0),
    ];
    let mut cases = cases
        .map(|(name, function)| TestCase { name, function })
        .to_vec();
    cases.push(TestCase {
        name: "finish_orders_shops_and_preserves_bytes",
        function: finish_orders_shops_and_preserves_bytes,
    });
    suite_main("parse/f-info", setup, |_| Ok(()), &cases)
}
