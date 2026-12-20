#[path = "../common/mod.rs"]
mod common;

use angband::base::util::{Log, TextHooks};
use angband::data::object_property::{
    finish_parse_object_property, init_parse_object_property, ObjectPropertyTable,
};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::list::elements::{ELEM_ACID, ELEM_COLD, ELEM_ELEC, ELEM_FIRE};
use angband::list::object_flags::OF_PROT_FEAR;
use angband::list::object_modifiers::{OBJ_MOD_STEALTH, OBJ_MOD_STR};
use angband::list::tvals::TV_LIGHT;
use angband::obj::types::{
    ObjProperty, ObjPropertyId, OBJ_PROPERTY_FLAG, OBJ_PROPERTY_IGNORE, OBJ_PROPERTY_IMM,
    OBJ_PROPERTY_MOD, OBJ_PROPERTY_RESIST, OBJ_PROPERTY_STAT, OBJ_PROPERTY_VULN, OFID_NORMAL,
    OFID_TIMED, OFID_WIELD, OFT_BAD, OFT_DIG, OFT_LIGHT, OFT_MELEE, OFT_MISC, OFT_PROT, OFT_SUST,
    OFT_THROW, TV_MAX,
};
use angband::types::misc::AngbandConstants;
use common::runner::{suite_main, RunOptions, TestCase, TestFunction, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;

type PropertyParser = Parser<ObjectPropertyTable>;

struct TestLog;
impl Log for TestLog {}

fn parse(p: &mut PropertyParser, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn property(p: &mut PropertyParser) -> &ObjProperty {
    parser_priv(p)
        .unwrap()
        .records
        .last()
        .expect("object property")
}

fn new_parser() -> PropertyParser {
    init_parse_object_property().expect("object property parser initialized")
}

fn record_parser() -> PropertyParser {
    let mut p = new_parser();
    assert_eq!(parse(&mut p, c"name:test"), ParserError::None);
    p
}

// src/tests/parse/objprop.c:test_missing_record_header0:32-63.
fn missing_record_header0(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = new_parser();
    require!(parser_priv(&mut p).unwrap().records.is_empty());
    for line in [
        c"type:flag",
        c"subtype:protection",
        c"id-type:on effect",
        c"code:PROT_FEAR",
        c"power:6",
        c"mult:1",
        c"type-mult:helm:2",
        c"adjective:ugly",
        c"neg-adjective:handsome",
        c"msg:Your {name} glows.",
        c"desc:testing",
        c"bindui:test_ui_0:0",
    ] {
        require!(parse(&mut p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

fn name0(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = record_parser();
    let property = property(&mut p);
    require!(property.name.as_deref() == Some(c"test"));
    require!(property.r#type == 0);
    require!(property.subtype == 0);
    require!(property.id_type == 0);
    require!(property.index == 0);
    require!(property.power == 0);
    require!(property.mult == 0);
    require!(property.type_mult == [1; TV_MAX]);
    require!(property.adjective.is_none());
    require!(property.neg_adj.is_none());
    require!(property.msg.is_none());
    require!(property.desc.is_none());
    ok!()
}

const TYPES: [(&CStr, i32); 7] = [
    (c"type:stat", OBJ_PROPERTY_STAT as i32),
    (c"type:mod", OBJ_PROPERTY_MOD as i32),
    (c"type:flag", OBJ_PROPERTY_FLAG as i32),
    (c"type:ignore", OBJ_PROPERTY_IGNORE as i32),
    (c"type:resistance", OBJ_PROPERTY_RESIST as i32),
    (c"type:vulnerability", OBJ_PROPERTY_VULN as i32),
    (c"type:immunity", OBJ_PROPERTY_IMM as i32),
];

fn type0(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = record_parser();
    for (line, value) in TYPES {
        require!(parse(&mut p, line) == ParserError::None);
        require!(property(&mut p).r#type == value);
    }
    ok!()
}

fn subtype0(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = record_parser();
    require!(parse(&mut p, c"type:flag") == ParserError::None);
    for (line, value) in [
        (c"subtype:sustain", OFT_SUST),
        (c"subtype:protection", OFT_PROT),
        (c"subtype:misc ability", OFT_MISC),
        (c"subtype:light", OFT_LIGHT),
        (c"subtype:melee", OFT_MELEE),
        (c"subtype:bad", OFT_BAD),
        (c"subtype:dig", OFT_DIG),
        (c"subtype:throw", OFT_THROW),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(property(&mut p).subtype == value as i32);
    }
    ok!()
}

fn id_type0(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = record_parser();
    for (line, value) in [
        (c"id-type:on effect", OFID_NORMAL),
        (c"id-type:timed", OFID_TIMED),
        (c"id-type:on wield", OFID_WIELD),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(property(&mut p).id_type == value as i32);
    }
    ok!()
}

fn code0(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = record_parser();
    for ((kind, _), (code, index)) in TYPES.into_iter().zip([
        (c"code:STR", OBJ_MOD_STR),
        (c"code:STEALTH", OBJ_MOD_STEALTH),
        (c"code:PROT_FEAR", OF_PROT_FEAR),
        (c"code:COLD", ELEM_COLD),
        (c"code:FIRE", ELEM_FIRE),
        (c"code:ACID", ELEM_ACID),
        (c"code:ELEC", ELEM_ELEC),
    ]) {
        require!(parse(&mut p, kind) == ParserError::None);
        require!(parse(&mut p, code) == ParserError::None);
        require!(property(&mut p).index == index);
    }
    ok!()
}

fn code_bad0(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = record_parser();
    for (kind, _) in TYPES {
        require!(parse(&mut p, kind) == ParserError::None);
        require!(parse(&mut p, c"code:xyzzy") == ParserError::InvalidObjPropCode);
    }
    ok!()
}

macro_rules! parser_case {
    ($name:ident, $($line:literal => $error:ident),+ $(,)?) => {
        fn $name(_: &mut (), _: &RunOptions) -> TestResult {
            let mut p = record_parser();
            $(require!(parse(&mut p, $line) == ParserError::$error);)+
            ok!()
        }
    };
}

parser_case!(type_bad0, c"type:xyzzy" => InvalidProperty);
parser_case!(subtype_bad0, c"subtype:xyzzy" => InvalidSubtype);
parser_case!(id_type_bad0, c"id-type:xyzzy" => InvalidIdType);
parser_case!(type_mult_bad0, c"type-mult:xyzzy:2" => UnrecognisedTval);
parser_case!(missing_type0, c"name:test2" => None, c"code:ACID" => MissingObjPropType,
    c"bindui:test_ui_0:0" => MissingObjPropType);

macro_rules! numeric_case {
    ($name:ident, $line:literal, $($field:tt)+) => {
        fn $name(_: &mut (), _: &RunOptions) -> TestResult {
            let mut p = record_parser();
            require!(parse(&mut p, $line) == ParserError::None);
            require!(property(&mut p).$($field)+);
            ok!()
        }
    };
}

numeric_case!(power0, c"power:50", power == 50);
numeric_case!(mult0, c"mult:5", mult == 5);
numeric_case!(
    type_mult0,
    c"type-mult:light:3",
    type_mult[TV_LIGHT as usize] == 3
);

macro_rules! replace_case {
    ($name:ident, $field:ident, $first:literal => $old:literal, $second:literal => $new:literal) => {
        fn $name(_: &mut (), _: &RunOptions) -> TestResult {
            let mut p = record_parser();
            require!(parse(&mut p, $first) == ParserError::None);
            require!(property(&mut p).$field.as_deref() == Some($old));
            require!(parse(&mut p, $second) == ParserError::None);
            require!(property(&mut p).$field.as_deref() == Some($new));
            ok!()
        }
    };
}

replace_case!(adjective0, adjective, c"adjective:weak" => c"weak", c"adjective:bland" => c"bland");
replace_case!(neg_adjective0, neg_adj, c"neg-adjective:opulent" => c"opulent", c"neg-adjective:wretched" => c"wretched");
replace_case!(msg0, msg, c"msg:Your {name} glows." => c"Your {name} glows.", c"msg:Your {name} shudders." => c"Your {name} shudders.");
replace_case!(desc0, desc, c"desc:confusion" => c"confusion", c"desc:fear" => c"fear");

fn bindui0(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = record_parser();
    for line in [
        c"type:flag",
        c"code:PROT_FEAR",
        c"bindui:test_ui_0:1",
        c"bindui:test_ui_1:0:5",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let table = parser_priv(&mut p).unwrap();
    require!(table.bindings.len() == 2);
    for (binding, (name, value, is_aux)) in table
        .bindings
        .iter()
        .zip([(c"test_ui_0", None, true), (c"test_ui_1", Some(5), false)])
    {
        require!(binding.name.as_c_str() == name);
        require!(binding.property_type == OBJ_PROPERTY_FLAG as i32);
        require!(binding.property_index == OF_PROT_FEAR);
        require!(binding.value == value);
        require!(binding.is_aux == is_aux);
    }
    ok!()
}

fn finish_preserves_order_and_raw_bytes(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = record_parser();
    for line in [c"name:second\xFF", c"msg:raw\xFE"] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let table = finish_parse_object_property(p, &mut constants).expect("finish object properties");
    require!(constants.property_max == 3);
    require!(table.records[0].name.is_none());
    require!(table.records[0].type_mult == [0; TV_MAX]);
    require!(table.records[1].name.as_deref() == Some(c"test"));
    require!(table.records[1].next.is_none());
    require!(table.records[2].name.as_deref() == Some(c"second\xFF"));
    require!(table.records[2].msg.as_deref() == Some(c"raw\xFE"));
    require!(table.records[2].next == Some(ObjPropertyId(1)));
    ok!()
}

fn main() -> ExitCode {
    let cases: [(&str, TestFunction<()>); 21] = [
        ("missing_record_header0", missing_record_header0),
        ("name0", name0),
        ("type0", type0),
        ("type_bad0", type_bad0),
        ("subtype0", subtype0),
        ("subtype_bad0", subtype_bad0),
        ("id_type0", id_type0),
        ("id_type_bad0", id_type_bad0),
        ("code0", code0),
        ("code_bad0", code_bad0),
        ("power0", power0),
        ("mult0", mult0),
        ("type_mult0", type_mult0),
        ("type_mult_bad0", type_mult_bad0),
        ("adjective0", adjective0),
        ("neg_adjective0", neg_adjective0),
        ("msg0", msg0),
        ("desc0", desc0),
        ("bindui0", bindui0),
        ("missing_type0", missing_type0),
        (
            "finish_preserves_order_and_raw_bytes",
            finish_preserves_order_and_raw_bytes,
        ),
    ];
    suite_main(
        "parse/objprop",
        |_| Ok(()),
        |_| Ok(()),
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}
