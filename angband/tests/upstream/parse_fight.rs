#[path = "../common/mod.rs"]
mod common;

use angband::base::color::{Colors, COLOUR_BLUE, COLOUR_L_GREEN, COLOUR_L_RED, COLOUR_UMBER};
use angband::base::dice::{dice_random_value, dice_test_values};
use angband::base::util::{Log, TextHooks};
use angband::data::activation::{cleanup_act, finish_parse_act, init_parse_act, ActivationParse};
use angband::data::brand::{cleanup_brand, finish_parse_brand, init_parse_brand};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::data::projection::{
    cleanup_projection, finish_parse_projection, init_parse_projection, ProjectionParse,
};
use angband::data::slay::{finish_parse_slay, init_parse_slay, SlayParse};
use angband::game::message::messages_init;
use angband::list::effects::{
    EF_BALL, EF_BOLT, EF_CURE, EF_LIGHT_LEVEL, EF_LINE, EF_SPOT, EF_TIMED_INC,
};
use angband::list::elements::{ELEM_ACID, ELEM_COUNT, ELEM_ELEC};
use angband::list::message::{MSG_BR_ELEC, MSG_HIT};
use angband::list::mon_race_flags::{RF_HURT_COLD, RF_HURT_FIRE, RF_IM_COLD, RF_IM_FIRE};
use angband::list::mon_race_flags::{RF_TROLL, RF_UNIQUE};
use angband::list::player_timed::{TMD_BLIND, TMD_OPP_CONF};
use angband::list::projections::{PROJ_ACID, PROJ_COLD, PROJ_ELEC, PROJ_FIRE, PROJ_LIGHT_WEAK};
use angband::mon::types::MonsterBase;
use angband::obj::types::{Activation, ActivationId, Brand, Effect, Slay};
use angband::rules::effects::EffectLookupContext;
use angband::types::misc::{AngbandConstants, RandomValue};
use angband::types::projection::{Projection, ProjectionId};
use angband::types::state::{EventBus, Messages};
use common::runner::{suite_main, RunOptions, TestCase, TestFunction, TestResult};
use std::ffi::{CStr, CString};
use std::process::ExitCode;
use std::sync::OnceLock;

type BrandParser = Parser<Vec<Brand>>;

struct TestLog;
impl Log for TestLog {}

fn setup_brand(_: &RunOptions) -> Result<BrandParser, String> {
    init_parse_brand().ok_or_else(|| "could not initialize brand parser".to_owned())
}

fn teardown_brand(_: &mut BrandParser) -> Result<(), String> {
    Ok(())
}

fn parse<T>(p: &mut Parser<T>, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn current(p: &mut BrandParser) -> &Brand {
    parser_priv(p)
        .and_then(|records| records.last())
        .expect("brand record")
}

// src/tests/parse/brand.c:test_missing_record_header0:31-52.
fn missing_record_header0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).is_none());
    for line in [
        c"name:acid",
        c"verb:dissolve",
        c"multiplier:3",
        c"o-multiplier:25",
        c"power:161",
        c"resist-flag:IM_ACID",
        c"vuln-flag:HURT_FIRE",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/brand.c:test_code0:54-71.
fn code0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"code:FIRE_3") == ParserError::None);
    require!(
        *current(p)
            == Brand {
                code: Some(c"FIRE_3".to_owned()),
                ..Brand::default()
            }
    );
    ok!()
}

// src/tests/parse/brand.c:test_name0:73-87.
fn name0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:fire") == ParserError::None);
    require!(current(p).name.as_deref() == Some(c"fire"));
    require!(parse(p, c"name:flame") == ParserError::None);
    require!(current(p).name.as_deref() == Some(c"flame"));
    ok!()
}

// src/tests/parse/brand.c:test_verb0:89-103.
fn verb0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"verb:burn") == ParserError::None);
    require!(current(p).verb.as_deref() == Some(c"burn"));
    require!(parse(p, c"verb:incinerate") == ParserError::None);
    require!(current(p).verb.as_deref() == Some(c"incinerate"));
    ok!()
}

// src/tests/parse/brand.c:test_multiplier0:105-115.
fn multiplier0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"multiplier:3") == ParserError::None);
    require!(current(p).multiplier == 3);
    ok!()
}

// src/tests/parse/brand.c:test_o_multiplier0:117-127.
fn o_multiplier0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"o-multiplier:25") == ParserError::None);
    require!(current(p).o_multiplier == 25);
    ok!()
}

// src/tests/parse/brand.c:test_resist_flag0:129-139.
fn resist_flag0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"resist-flag:IM_FIRE") == ParserError::None);
    require!(current(p).resist_flag == RF_IM_FIRE);
    ok!()
}

// src/tests/parse/brand.c:test_resist_flag_bad0:141-147.
fn resist_flag_bad0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"resist-flag:XYZZY") == ParserError::InvalidFlag);
    ok!()
}

// src/tests/parse/brand.c:test_vuln_flag0:149-159.
fn vuln_flag0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"vuln-flag:HURT_FIRE") == ParserError::None);
    require!(current(p).vuln_flag == RF_HURT_FIRE);
    ok!()
}

// src/tests/parse/brand.c:test_vuln_flag_bad0:161-167.
fn vuln_flag_bad0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"vuln-flag:XYZZY") == ParserError::InvalidFlag);
    ok!()
}

// src/tests/parse/brand.c:test_combined0:169-198.
fn combined0(p: &mut BrandParser, _: &RunOptions) -> TestResult {
    for line in [
        c"code:COLD_2",
        c"name:cold",
        c"verb:chill",
        c"multiplier:2",
        c"o-multiplier:15",
        c"power:109",
        c"resist-flag:IM_COLD",
        c"vuln-flag:HURT_COLD",
    ] {
        require!(parse(p, line) == ParserError::None);
    }
    let brand = current(p);
    require!(brand.code.as_deref() == Some(c"COLD_2"));
    require!(brand.name.as_deref() == Some(c"cold"));
    require!(brand.verb.as_deref() == Some(c"chill"));
    require!(brand.multiplier == 2);
    require!(brand.o_multiplier == 15);
    require!(brand.power == 109);
    require!(brand.resist_flag == RF_IM_COLD);
    require!(brand.vuln_flag == RF_HURT_COLD);
    ok!()
}

fn finish_preserves_bytes_and_table_order(_: &mut BrandParser, _: &RunOptions) -> TestResult {
    let mut p = init_parse_brand().expect("brand parser initialized");
    for line in [
        c"code:FIRST",
        c"name:raw\xFF",
        c"code:SECOND",
        c"verb:raw\xFE",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let mut table =
        finish_parse_brand(p, &mut constants, &mut TestLog).expect("brand finish succeeds");
    require!(constants.brand_max == 3);
    require!(table.len() == 3);
    require!(table[0] == Brand::default());
    require!(table[1].code.as_deref() == Some(c"SECOND"));
    require!(table[1].verb.as_deref() == Some(c"raw\xFE"));
    require!(table[2].code.as_deref() == Some(c"FIRST"));
    require!(table[2].name.as_deref() == Some(c"raw\xFF"));
    require!(table.iter().all(|brand| brand.next.is_none()));
    cleanup_brand(&mut table);
    require!(table.is_empty());
    ok!()
}

fn brand_suite() -> ExitCode {
    let cases: [(&str, TestFunction<BrandParser>); 12] = [
        ("missing_record_header0", missing_record_header0),
        ("code0", code0),
        ("name0", name0),
        ("verb0", verb0),
        ("multiplier0", multiplier0),
        ("o_multiplier0", o_multiplier0),
        ("resist_flag0", resist_flag0),
        ("resist_flag_bad0", resist_flag_bad0),
        ("vuln_flag0", vuln_flag0),
        ("vuln_flag_bad0", vuln_flag_bad0),
        ("combined0", combined0),
        (
            "finish_preserves_bytes_and_table_order",
            finish_preserves_bytes_and_table_order,
        ),
    ];
    suite_main(
        "parse/brand",
        setup_brand,
        teardown_brand,
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}

type ProjectionParser = Parser<ProjectionParse<'static>>;

fn setup_projection(_: &RunOptions) -> Result<ProjectionParser, String> {
    static COLORS: OnceLock<Colors> = OnceLock::new();
    init_parse_projection(COLORS.get_or_init(Colors::default))
        .ok_or_else(|| "could not initialize projection parser".to_owned())
}

fn teardown_projection(_: &mut ProjectionParser) -> Result<(), String> {
    Ok(())
}

fn projection<'p>(p: &'p mut Parser<ProjectionParse<'_>>) -> &'p mut Projection {
    parser_priv(p)
        .expect("projection parser state")
        .records
        .last_mut()
        .expect("projection record")
}

// src/tests/parse/proj.c:test_missing_record_header0:39-74.
fn projection_missing_header(p: &mut ProjectionParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().records.is_empty());
    for line in [
        c"name:acid",
        c"type:element",
        c"desc:acid",
        c"player-desc:acid",
        c"blind-desc:acid",
        c"lash-desc:acid",
        c"numerator:1",
        c"denominator:3",
        c"divisor:3",
        c"damage-cap:1600",
        c"msgt:BR_ACID",
        c"obvious:1",
        c"wake:1",
        c"color:Slate",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/proj.c:test_code0:76-104.
fn projection_code(p: &mut ProjectionParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"code:ACID") == ParserError::None);
    require!(
        *projection(p)
            == Projection {
                index: ELEM_ACID,
                ..Projection::default()
            }
    );
    ok!()
}

macro_rules! projection_text_case {
    ($function:ident, $field:ident, $first:literal => $first_value:literal, $second:literal => $second_value:literal) => {
        fn $function(p: &mut ProjectionParser, _: &RunOptions) -> TestResult {
            require!(parse(p, $first) == ParserError::None);
            require!(projection(p).$field.as_deref() == Some($first_value));
            require!(parse(p, $second) == ParserError::None);
            require!(projection(p).$field.as_deref() == Some($second_value));
            ok!()
        }
    };
}

// src/tests/parse/proj.c:test_name0:106-120.
projection_text_case!(projection_name, name, c"name:acid" => c"acid", c"name:caustic substance" => c"caustic substance");
// src/tests/parse/proj.c:test_type0:122-136.
projection_text_case!(projection_type, r#type, c"type:element" => c"element", c"type:monster" => c"monster");
// src/tests/parse/proj.c:test_desc0:138-152.
projection_text_case!(projection_desc, desc, c"desc:acid" => c"acid", c"desc:caustic substance" => c"caustic substance");
// src/tests/parse/proj.c:test_player_desc0:154-168.
projection_text_case!(projection_player_desc, player_desc, c"player-desc:acidic mist" => c"acidic mist", c"player-desc:acid" => c"acid");
// src/tests/parse/proj.c:test_blind_desc0:170-184.
projection_text_case!(projection_blind_desc, blind_desc, c"blind-desc:something acrid" => c"something acrid", c"blind-desc:acid" => c"acid");
// src/tests/parse/proj.c:test_lash_desc0:186-200.
projection_text_case!(projection_lash_desc, lash_desc, c"lash-desc:oozing slime" => c"oozing slime", c"lash-desc:acid" => c"acid");

macro_rules! projection_value_case {
    ($function:ident, $field:ident, $line:literal, $value:expr) => {
        fn $function(p: &mut ProjectionParser, _: &RunOptions) -> TestResult {
            require!(parse(p, $line) == ParserError::None);
            require!(projection(p).$field == $value);
            ok!()
        }
    };
}

// src/tests/parse/proj.c:test_numerator0:202-212.
projection_value_case!(projection_numerator, numerator, c"numerator:8", 8);
// src/tests/parse/proj.c:test_denominator0:214-227.
projection_value_case!(
    projection_denominator,
    denominator,
    c"denominator:5+2d4",
    RandomValue {
        base: 5,
        dice: 2,
        sides: 4,
        m_bonus: 0
    }
);
// src/tests/parse/proj.c:test_divisor0:229-239.
projection_value_case!(projection_divisor, divisor, c"divisor:12", 12);
// src/tests/parse/proj.c:test_damage_cap0:241-251.
projection_value_case!(projection_damage_cap, damage_cap, c"damage-cap:789", 789);
// src/tests/parse/proj.c:test_msgt0:253-263.
projection_value_case!(projection_msgt, msgt, c"msgt:HIT", MSG_HIT);

// src/tests/parse/proj.c:test_msgt_bad0:265-271.
fn projection_msgt_bad(p: &mut ProjectionParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"msgt:XYZZY") == ParserError::InvalidMessage);
    ok!()
}

// src/tests/parse/proj.c:test_obvious0:273-291.
fn projection_obvious(p: &mut ProjectionParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"obvious:1") == ParserError::None);
    require!(projection(p).obvious);
    require!(parse(p, c"obvious:0") == ParserError::None);
    require!(!projection(p).obvious);
    projection(p).obvious = true;
    require!(parse(p, c"obvious:2") == ParserError::None);
    require!(!projection(p).obvious);
    ok!()
}

// src/tests/parse/proj.c:test_wake0:293-311.
fn projection_wake(p: &mut ProjectionParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"wake:1") == ParserError::None);
    require!(projection(p).wake);
    require!(parse(p, c"wake:0") == ParserError::None);
    require!(!projection(p).wake);
    projection(p).wake = true;
    require!(parse(p, c"wake:7") == ParserError::None);
    require!(!projection(p).wake);
    ok!()
}

// src/tests/parse/proj.c:test_color0:313-330.
fn projection_color(p: &mut ProjectionParser, _: &RunOptions) -> TestResult {
    for (line, color) in [
        (c"color:u", COLOUR_UMBER),
        (c"color:Light Red", COLOUR_L_RED),
        (c"color:light green", COLOUR_L_GREEN),
    ] {
        require!(parse(p, line) == ParserError::None);
        require!(projection(p).color == i32::from(color));
    }
    ok!()
}

// src/tests/parse/proj.c:test_combined0:332-380.
fn projection_combined(p: &mut ProjectionParser, _: &RunOptions) -> TestResult {
    for line in [
        c"code:ELEC",
        c"name:lightning",
        c"type:element",
        c"desc:electricity",
        c"player-desc:crackling sparks",
        c"blind-desc:something crackling",
        c"lash-desc:Saint Elmo's fire",
        c"numerator:3",
        c"denominator:10",
        c"divisor:4",
        c"damage-cap:1200",
        c"msgt:BR_ELEC",
        c"obvious:1",
        c"wake:1",
        c"color:Blue",
    ] {
        require!(parse(p, line) == ParserError::None);
    }
    require!(
        *projection(p)
            == Projection {
                index: ELEM_ELEC,
                name: Some(c"lightning".to_owned()),
                r#type: Some(c"element".to_owned()),
                desc: Some(c"electricity".to_owned()),
                player_desc: Some(c"crackling sparks".to_owned()),
                blind_desc: Some(c"something crackling".to_owned()),
                lash_desc: Some(c"Saint Elmo's fire".to_owned()),
                numerator: 3,
                denominator: RandomValue {
                    base: 10,
                    ..RandomValue::default()
                },
                divisor: 4,
                damage_cap: 1200,
                msgt: MSG_BR_ELEC,
                obvious: true,
                wake: true,
                color: i32::from(COLOUR_BLUE),
                next: Some(ProjectionId(ELEM_ACID as u32)),
            }
    );
    ok!()
}

// src/tests/parse/proj.c:test_code_mismatch0:382-388.
fn projection_code_mismatch(p: &mut ProjectionParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"code:POIS") == ParserError::ElementNameMismatch);
    ok!()
}

fn projection_finish_bytes_and_colors(_: &mut ProjectionParser, _: &RunOptions) -> TestResult {
    let mut colors = Colors::default();
    colors.color_table[usize::from(COLOUR_UMBER)].name = "Custom Umber".to_owned();
    let mut p = init_parse_projection(&colors).expect("projection parser initialized");
    macro_rules! read_element {
        ($name:ident) => {
            let code = CString::new(concat!("code:", stringify!($name))).unwrap();
            require!(parse(&mut p, &code) == ParserError::None);
            require!(parse(&mut p, c"type:element") == ParserError::None);
        };
    }
    angband::list_elements_entries!(read_element);
    require!(parse(&mut p, c"name:raw\xFF") == ParserError::None);
    require!(parse(&mut p, c"color:custom umber") == ParserError::None);
    let mut constants = AngbandConstants::default();
    let mut table = finish_parse_projection(p, &mut constants, &mut TestLog)
        .expect("projection finish succeeds");
    require!(usize::from(constants.projection_max) == ELEM_COUNT);
    require!(table.len() == ELEM_COUNT);
    require!(table
        .iter()
        .enumerate()
        .all(|(index, record)| record.index == index as i32));
    let last = table.last().unwrap();
    require!(last.name.as_deref() == Some(c"raw\xFF"));
    require!(last.color == i32::from(COLOUR_UMBER));
    cleanup_projection(&mut table);
    require!(table.is_empty());
    ok!()
}

fn projection_suite() -> ExitCode {
    let cases: [(&str, TestFunction<ProjectionParser>); 20] = [
        ("missing_record_header0", projection_missing_header),
        ("code0", projection_code),
        ("name0", projection_name),
        ("type0", projection_type),
        ("desc0", projection_desc),
        ("player_desc0", projection_player_desc),
        ("blind_desc0", projection_blind_desc),
        ("lash_desc0", projection_lash_desc),
        ("numerator0", projection_numerator),
        ("denominator0", projection_denominator),
        ("divisor0", projection_divisor),
        ("damage_cap0", projection_damage_cap),
        ("msgt0", projection_msgt),
        ("msgt_bad0", projection_msgt_bad),
        ("obvious0", projection_obvious),
        ("wake0", projection_wake),
        ("color0", projection_color),
        ("combined0", projection_combined),
        ("code_mismatch0", projection_code_mismatch),
        (
            "finish_bytes_and_colors",
            projection_finish_bytes_and_colors,
        ),
    ];
    suite_main(
        "parse/proj",
        setup_projection,
        teardown_projection,
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}

struct ActivationFixture {
    messages: Messages,
    events: EventBus,
}

impl ActivationFixture {
    fn parser(&mut self) -> Parser<ActivationParse<'_>> {
        init_parse_act(EffectLookupContext {
            shapes: &[],
            summons: &[],
            messages: &mut self.messages,
            event_bus: &mut self.events,
        })
        .expect("activation parser initialized")
    }

    fn record_parser(&mut self) -> Parser<ActivationParse<'_>> {
        let mut p = self.parser();
        assert_eq!(parse(&mut p, c"name:EXAMPLE"), ParserError::None);
        p
    }
}

fn setup_activation(_: &RunOptions) -> Result<ActivationFixture, String> {
    let mut messages = Messages::default();
    messages_init(&mut messages);
    Ok(ActivationFixture {
        messages,
        events: EventBus::default(),
    })
}

fn teardown_activation(_: &mut ActivationFixture) -> Result<(), String> {
    Ok(())
}

fn activation<'p>(p: &'p mut Parser<ActivationParse<'_>>) -> &'p Activation {
    parser_priv(p)
        .expect("activation parser state")
        .table
        .records
        .last()
        .expect("activation record")
}

fn activation_tail<'p>(p: &'p mut Parser<ActivationParse<'_>>) -> &'p Effect {
    let table = &parser_priv(p).expect("activation parser state").table;
    let mut id = table.records.last().unwrap().effect.unwrap();
    loop {
        let effect = table.effects.effect(id).unwrap();
        let Some(next) = effect.next else {
            return effect;
        };
        id = next;
    }
}

// src/tests/parse/objact.c:test_name0:60-77.
fn activation_name(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(
        *activation(&mut p)
            == Activation {
                name: Some(c"EXAMPLE".to_owned()),
                ..Activation::default()
            }
    );
    ok!()
}

// src/tests/parse/objact.c:test_aim0:79-98.
fn activation_aim(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"aim:1") == ParserError::None);
    require!(activation(&mut p).aim);
    require!(parse(&mut p, c"aim:0") == ParserError::None);
    require!(!activation(&mut p).aim);
    require!(parse(&mut p, c"aim:10") == ParserError::None);
    require!(activation(&mut p).aim);
    require!(parse(&mut p, c"aim:0") == ParserError::None);
    require!(!activation(&mut p).aim);
    ok!()
}

// src/tests/parse/objact.c:test_level0:100-110.
fn activation_level(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"level:23") == ParserError::None);
    require!(activation(&mut p).level == 23);
    ok!()
}

// src/tests/parse/objact.c:test_power0:112-122.
fn activation_power(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"power:105") == ParserError::None);
    require!(activation(&mut p).power == 105);
    ok!()
}

// src/tests/parse/objact.c:test_effect0:124-193.
fn activation_effect(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for (line, index, subtype, radius, other) in [
        (c"effect:LIGHT_LEVEL", EF_LIGHT_LEVEL, 0, 0, 0),
        (c"effect:CURE:BLIND", EF_CURE, TMD_BLIND, 0, 0),
        (c"effect:BALL:COLD:3", EF_BALL, PROJ_COLD, 3, 0),
        (
            c"effect:SPOT:LIGHT_WEAK:2:10",
            EF_SPOT,
            PROJ_LIGHT_WEAK,
            2,
            10,
        ),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(
            *activation_tail(&mut p)
                == Effect {
                    index: index as u16,
                    subtype,
                    radius,
                    other,
                    ..Effect::default()
                }
        );
    }
    ok!()
}

// src/tests/parse/objact.c:test_effect_bad0:195-205.
fn activation_effect_bad(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:XYZZY") == ParserError::InvalidEffect);
    require!(parse(&mut p, c"effect:CURE:XYZZY") == ParserError::InvalidValue);
    ok!()
}

// src/tests/parse/objact.c:test_dice0:207-229.
fn activation_dice(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:BOLT_OR_BEAM:FIRE") == ParserError::None);
    for (line, base, count, sides) in [(c"dice:10+2d12", 10, 2, 12), (c"dice:8+3d6", 8, 3, 6)] {
        require!(parse(&mut p, line) == ParserError::None);
        let id = activation_tail(&mut p).dice.expect("effect dice");
        let dice = parser_priv(&mut p).unwrap().table.effects.dice(id).unwrap();
        require!(dice_test_values(dice, base, count, sides, 0));
    }
    ok!()
}

// src/tests/parse/objact.c:test_dice_bad0:231-240.
fn activation_dice_bad(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:TIMED_INC:OPP_COLD") == ParserError::None);
    require!(parse(&mut p, c"dice:2+1d4+1d6") == ParserError::InvalidDice);
    ok!()
}

// src/tests/parse/objact.c:test_missing_record_header0:33-58.
fn activation_missing_header(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.parser();
    for line in [
        c"aim:0",
        c"level:23",
        c"power:102",
        c"effect:DAMAGE",
        c"effect-yx:10:20",
        c"dice:3+$Nd4",
        c"expr:N:PLAYER_LEVEL:/ 8",
        c"msg:example message",
        c"desc:example description",
    ] {
        require!(parse(&mut p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/objact.c:test_expr0:242-253.
fn activation_expr(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:BREATH:COLD:0:30") == ParserError::None);
    require!(parse(&mut p, c"dice:10d$S") == ParserError::None);
    require!(parse(&mut p, c"expr:S:PLAYER_HP:+ 99 / 100") == ParserError::None);
    ok!()
}

// src/tests/parse/objact.c:test_expr_bad0:255-270.
fn activation_expr_bad(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:TIMED_INC:OPP_FIRE") == ParserError::None);
    require!(parse(&mut p, c"dice:$B+d$S") == ParserError::None);
    require!(parse(&mut p, c"expr:B:PLAYER_LEVEL:^ 2") == ParserError::BadExpressionString);
    require!(parse(&mut p, c"expr:N:PLAYER_LEVEL:/ 5 + 1") == ParserError::UnboundExpression);
    ok!()
}

fn activation_expr_bytes(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:BREATH:COLD:0:30") == ParserError::None);
    require!(parse(&mut p, c"dice:10d$S") == ParserError::None);
    require!(parse(&mut p, c"expr:S:UNKNOWN_BASE:+ 5\xFF") == ParserError::None);
    let dice_id = activation_tail(&mut p).dice.expect("effect dice");
    let dice = parser_priv(&mut p)
        .unwrap()
        .table
        .effects
        .dice(dice_id)
        .unwrap();
    let mut value = RandomValue::default();
    dice_random_value(dice, Some(&mut value));
    require!(value.sides == 5);
    ok!()
}

// src/tests/parse/objact.c:test_missing_effect0:400-432.
fn activation_missing_effect(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(activation(&mut p).effect.is_none());
    for line in [
        c"effect-yx:15:23",
        c"dice:d$S",
        c"expr:S:PLAYER_LEVEL:/ 10 + 4",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(activation(&mut p).effect.is_none());
    }
    ok!()
}

// src/tests/parse/objact.c:test_missing_dice0:434-459.
fn activation_missing_dice(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:TIMED_INC:OPP_CONF") == ParserError::None);
    require!(parse(&mut p, c"expr:B:PLAYER_LEVEL:* 2") == ParserError::None);
    let effect = activation_tail(&mut p);
    require!(i32::from(effect.index) == EF_TIMED_INC);
    require!(effect.subtype == TMD_OPP_CONF);
    require!(effect.dice.is_none());
    ok!()
}

// src/tests/parse/objact.c:test_msg0:272-289.
fn activation_msg(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"msg:first message") == ParserError::None);
    require!(activation(&mut p).message.as_deref() == Some(c"first message"));
    require!(parse(&mut p, c"msg: and second") == ParserError::None);
    require!(activation(&mut p).message.as_deref() == Some(c"first message and second"));
    ok!()
}

// src/tests/parse/objact.c:test_desc0:291-307.
fn activation_desc(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"desc:first description") == ParserError::None);
    require!(activation(&mut p).desc.as_deref() == Some(c"first description"));
    require!(parse(&mut p, c"desc: with more detail") == ParserError::None);
    require!(activation(&mut p).desc.as_deref() == Some(c"first description with more detail"));
    ok!()
}

// src/tests/parse/objact.c:test_combined0:309-398.
fn activation_combined(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for line in [
        c"aim:1",
        c"level:5",
        c"power:4",
        c"effect:LINE:LIGHT_WEAK",
        c"effect:BOLT:FIRE",
        c"dice:1d10",
        c"effect:BOLT:COLD",
        c"dice:1d8",
        c"effect:BOLT:ACID",
        c"dice:1d6",
        c"effect:BOLT:ELEC",
        c"dice:1d4",
        c"msg:combined message",
        c"desc:combined description",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let table = &parser_priv(&mut p).unwrap().table;
    let record = table.records.last().unwrap();
    require!(record.name.as_deref() == Some(c"EXAMPLE"));
    require!(record.aim && (record.level, record.power) == (5, 4));
    require!(record.message.as_deref() == Some(c"combined message"));
    require!(record.desc.as_deref() == Some(c"combined description"));
    let mut next = record.effect;
    for (index, subtype, sides) in [
        (EF_LINE, PROJ_LIGHT_WEAK, None),
        (EF_BOLT, PROJ_FIRE, Some(10)),
        (EF_BOLT, PROJ_COLD, Some(8)),
        (EF_BOLT, PROJ_ACID, Some(6)),
        (EF_BOLT, PROJ_ELEC, Some(4)),
    ] {
        let effect = table.effects.effect(next.expect("effect link")).unwrap();
        require!(i32::from(effect.index) == index && effect.subtype == subtype);
        require!((effect.y, effect.x, effect.radius, effect.other) == (0, 0, 0, 0));
        if let Some(sides) = sides {
            let dice = table
                .effects
                .dice(effect.dice.expect("effect dice"))
                .unwrap();
            require!(dice_test_values(dice, 0, 1, sides, 0));
        } else {
            require!(effect.dice.is_none());
        }
        next = effect.next;
    }
    require!(next.is_none());
    ok!()
}

fn activation_finish_bytes(fixture: &mut ActivationFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.parser();
    for line in [
        c"name:first\xFF",
        c"level:-3",
        c"power:4294967295",
        c"msg:one\xFE",
        c"msg:two",
        c"desc:description\xFF",
        c"effect:LIGHT_LEVEL",
        c"effect-yx:3:4",
        c"name:second",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let mut table = finish_parse_act(p, &mut constants).expect("activation finish succeeds");
    require!(constants.act_max == 3 && table.records.len() == 3);
    require!(table.records[0] == Activation::default());
    require!(table.records[1].name.as_deref() == Some(c"second"));
    require!(table.records[1].next == Some(ActivationId(2)));
    let first = &table.records[2];
    require!(first.index == 2 && first.next.is_none());
    require!(first.name.as_deref() == Some(c"first\xFF"));
    require!((first.level, first.power) == (-3, -1));
    require!(first.message.as_deref() == Some(c"one\xFEtwo"));
    require!(first.desc.as_deref() == Some(c"description\xFF"));
    let id = first.effect.expect("effect link");
    let effect = table.effects.effect(id).unwrap();
    require!((effect.y, effect.x) == (3, 4));
    cleanup_act(&mut table);
    require!(table.records.is_empty() && table.effects.effect(id).is_none());
    ok!()
}

fn activation_suite() -> ExitCode {
    let cases: [(&str, TestFunction<ActivationFixture>); 18] = [
        ("missing_record_header0", activation_missing_header),
        ("name0", activation_name),
        ("aim0", activation_aim),
        ("level0", activation_level),
        ("power0", activation_power),
        ("effect0", activation_effect),
        ("effect_bad0", activation_effect_bad),
        ("dice0", activation_dice),
        ("dice_bad0", activation_dice_bad),
        ("expr0", activation_expr),
        ("expr_bad0", activation_expr_bad),
        ("msg0", activation_msg),
        ("desc0", activation_desc),
        ("combined0", activation_combined),
        ("missing_effect0", activation_missing_effect),
        ("missing_dice0", activation_missing_dice),
        (
            "expression_preserves_operand_suffix_bytes",
            activation_expr_bytes,
        ),
        (
            "finish_preserves_bytes_and_table_order",
            activation_finish_bytes,
        ),
    ];
    suite_main(
        "parse/objact",
        setup_activation,
        teardown_activation,
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}

type SlayParser = Parser<SlayParse<'static>>;

fn setup_slay(_: &RunOptions) -> Result<SlayParser, String> {
    static BASES: OnceLock<[MonsterBase; 2]> = OnceLock::new();
    let bases = BASES.get_or_init(|| {
        [
            MonsterBase {
                name: Some(c"first-base".to_owned()),
                ..MonsterBase::default()
            },
            MonsterBase {
                name: Some(c"second-base".to_owned()),
                ..MonsterBase::default()
            },
        ]
    });
    init_parse_slay(bases).ok_or_else(|| "could not initialize slay parser".to_owned())
}

fn teardown_slay(_: &mut SlayParser) -> Result<(), String> {
    Ok(())
}

fn slay(p: &mut SlayParser) -> &Slay {
    parser_priv(p).unwrap().records.last().unwrap()
}

// src/tests/parse/slay.c:test_missing_record_header0:45-69.
fn slay_missing_header(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().records.is_empty());
    for line in [
        c"name:example",
        c"race-flag:EVIL",
        c"base:first-base",
        c"multiplier:5",
        c"o-multiplier:35",
        c"power:120",
        c"melee-verb:first",
        c"range-verb:second",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/slay.c:test_code0:71-89.
fn slay_code(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"code:EXAMPLE\xFF") == ParserError::None);
    require!(
        *slay(p)
            == Slay {
                code: Some(c"EXAMPLE\xFF".to_owned()),
                ..Slay::default()
            }
    );
    ok!()
}

// src/tests/parse/slay.c:test_race_flag0:107-117, test_multiplier0:119-129,
// test_o_multiplier0:131-141, and test_power0:143-153.
macro_rules! slay_number {
    ($name:literal,$line:literal,$field:ident,$value:expr) => {
        TestCase {
            name: $name,
            function: |p, _| {
                require!(parse(p, $line) == ParserError::None);
                require!(slay(p).$field == $value);
                ok!()
            },
        }
    };
}

// src/tests/parse/slay.c:test_name0:91-105, test_melee_verb0:155-169,
// and test_range_verb0:171-185.
macro_rules! slay_text {
    ($name:literal,$field:ident,$first_line:literal,$first:literal,$second_line:literal,$second:literal) => {
        TestCase {
            name: $name,
            function: |p, _| {
                require!(parse(p, $first_line) == ParserError::None);
                require!(slay(p).$field.as_deref() == Some($first));
                require!(parse(p, $second_line) == ParserError::None);
                require!(slay(p).$field.as_deref() == Some($second));
                ok!()
            },
        }
    };
}

// src/tests/parse/slay.c:test_combined0:187-219.
fn slay_combined(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    for line in [
        c"code:COMBINED",
        c"name:example",
        c"race-flag:TROLL",
        c"multiplier:3",
        c"o-multiplier:25",
        c"power:101",
        c"melee-verb:first",
        c"range-verb:second",
    ] {
        require!(parse(p, line) == ParserError::None);
    }
    let record = slay(p);
    require!(record.code.as_deref() == Some(c"COMBINED"));
    require!(record.name.as_deref() == Some(c"example"));
    require!(record.race_flag == RF_TROLL && record.base.is_none());
    require!((record.multiplier, record.o_multiplier, record.power) == (3, 25, 101));
    require!(record.melee_verb.as_deref() == Some(c"first"));
    require!(record.range_verb.as_deref() == Some(c"second"));
    ok!()
}

// src/tests/parse/slay.c:test_base0:221-237.
fn slay_base(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"code:FIRST_BASE") == ParserError::None);
    require!(parse(p, c"base:first-base") == ParserError::None);
    require!(slay(p).base.as_deref() == Some(c"first-base"));
    ok!()
}

// src/tests/parse/slay.c:test_base_bad0:239-272.
fn slay_bad_base(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    for (line, result) in [
        (c"code:UNKNOWN", ParserError::None),
        (c"base:unknown", ParserError::InvalidMonsterBase),
        (c"code:KNOWN", ParserError::None),
        (c"base:first-base", ParserError::None),
        (c"race-flag:UNIQUE", ParserError::InvalidSlay),
        (c"code:DUPLICATE", ParserError::None),
        (c"base:first-base", ParserError::None),
        (c"base:second-base", ParserError::InvalidSlay),
    ] {
        require!(parse(p, line) == result);
    }
    ok!()
}

// src/tests/parse/slay.c:test_race_flag_bad0:274-308.
fn slay_bad_flag(p: &mut SlayParser, _: &RunOptions) -> TestResult {
    for (line, result) in [
        (c"code:UNKNOWN", ParserError::None),
        (c"race-flag:XYZZY", ParserError::InvalidFlag),
        (c"code:BASE", ParserError::None),
        (c"base:first-base", ParserError::None),
        (c"race-flag:ANIMAL", ParserError::InvalidSlay),
        (c"code:FLAG", ParserError::None),
        (c"race-flag:ORC", ParserError::None),
        (c"race-flag:ANIMAL", ParserError::InvalidSlay),
    ] {
        require!(parse(p, line) == result);
    }
    ok!()
}

fn slay_finish(_: &mut SlayParser, options: &RunOptions) -> TestResult {
    let mut p = setup_slay(options).unwrap();
    for line in [c"code:one\xFF", c"power:4294967295", c"code:two"] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let table = finish_parse_slay(p, &mut constants, &mut TestLog).unwrap();
    require!(constants.slay_max == 3 && table.len() == 3);
    require!(table[0] == Slay::default());
    require!(table[1].code.as_deref() == Some(c"two"));
    require!(table[2].code.as_deref() == Some(c"one\xFF") && table[2].power == -1);
    require!(table.iter().all(|record| record.next.is_none()));

    let mut p = setup_slay(options).unwrap();
    for _ in 0..255 {
        require!(parse(&mut p, c"code:example") == ParserError::None);
    }
    require!(
        finish_parse_slay(p, &mut constants, &mut TestLog)
            == Err(ParserError::TooManyEntries as i32)
    );
    require!(constants.slay_max == 255);
    ok!()
}

fn slay_suite() -> ExitCode {
    suite_main(
        "parse/slay",
        setup_slay,
        teardown_slay,
        &[
            TestCase {
                name: "missing_record_header0",
                function: slay_missing_header,
            },
            TestCase {
                name: "code0",
                function: slay_code,
            },
            slay_text!(
                "name0",
                name,
                c"name:first",
                c"first",
                c"name:second",
                c"second"
            ),
            slay_number!("race_flag0", c"race-flag:UNIQUE", race_flag, RF_UNIQUE),
            slay_number!("multiplier0", c"multiplier:5", multiplier, 5),
            slay_number!("o_multiplier0", c"o-multiplier:35", o_multiplier, 35),
            slay_number!("power0", c"power:115", power, 115),
            slay_text!(
                "melee_verb0",
                melee_verb,
                c"melee-verb:first",
                c"first",
                c"melee-verb:second",
                c"second"
            ),
            slay_text!(
                "range_verb0",
                range_verb,
                c"range-verb:first",
                c"first",
                c"range-verb:second",
                c"second"
            ),
            TestCase {
                name: "combined0",
                function: slay_combined,
            },
            TestCase {
                name: "base0",
                function: slay_base,
            },
            TestCase {
                name: "base_bad0",
                function: slay_bad_base,
            },
            TestCase {
                name: "race_flag_bad0",
                function: slay_bad_flag,
            },
            TestCase {
                name: "finish_order_and_limit",
                function: slay_finish,
            },
        ],
    )
}

fn main() -> ExitCode {
    let brand = brand_suite();
    let projection = projection_suite();
    let activation = activation_suite();
    let slays = slay_suite();
    if [brand, projection, activation, slays]
        .into_iter()
        .all(|status| status == ExitCode::SUCCESS)
    {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
