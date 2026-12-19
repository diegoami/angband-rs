mod common;

use angband::base::color::Colors;
use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::brand::{finish_parse_brand, init_parse_brand, run_parse_brand};
use angband::data::datafile::FileParserContext;
use angband::data::parser::ParserError;
use angband::data::projection::{
    finish_parse_projection, init_parse_projection, run_parse_projection,
};
use angband::obj::types::Brand;
use angband::types::misc::{AngbandConstants, RandomValue};
use angband::types::projection::Projection;
use angband_parity::json::JsonValue;
use angband_parity::reference::JsonLinesReader;
use common::{repository_root, TempDir};
use std::ffi::{CStr, CString};

#[derive(Default)]
struct TestLog(Vec<CString>);

impl Log for TestLog {
    fn plog_aux(&mut self, text: &CStr) -> bool {
        self.0.push(text.to_owned());
        true
    }
}

fn object(fields: impl IntoIterator<Item = (&'static str, JsonValue)>) -> JsonValue {
    JsonValue::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn integer(value: i32) -> JsonValue {
    JsonValue::Number(value.to_string())
}

fn text(value: Option<&CStr>) -> JsonValue {
    value.map_or(JsonValue::Null, |value| {
        JsonValue::String(value.to_str().expect("UTF-8 in the pinned data").to_owned())
    })
}

fn random(value: RandomValue) -> JsonValue {
    object([
        ("base", integer(value.base)),
        ("dice", integer(value.dice)),
        ("sides", integer(value.sides)),
        ("m_bonus", integer(value.m_bonus)),
    ])
}

// engine/frontend/dump_data.c:dump_brands:1011-1032.
fn brand_fields(brand: &Brand) -> JsonValue {
    assert!(brand.next.is_none());
    object([
        ("code", text(brand.code.as_deref())),
        ("name", text(brand.name.as_deref())),
        ("verb", text(brand.verb.as_deref())),
        ("resist_flag", integer(brand.resist_flag)),
        ("vuln_flag", integer(brand.vuln_flag)),
        ("multiplier", integer(brand.multiplier)),
        ("o_multiplier", integer(brand.o_multiplier)),
        ("power", integer(brand.power)),
        ("next", JsonValue::Null),
    ])
}

// engine/frontend/dump_data.c:dump_projections:1303-1330.
fn projection_fields(projection: &Projection) -> JsonValue {
    // The oracle records the presence of the old parser link.
    let next = if projection.next.is_some() {
        object([
            ("table", text(Some(c"projections"))),
            ("status", text(Some(c"freed-parser-link"))),
        ])
    } else {
        JsonValue::Null
    };
    object([
        ("index", integer(projection.index)),
        ("name", text(projection.name.as_deref())),
        ("type", text(projection.r#type.as_deref())),
        ("desc", text(projection.desc.as_deref())),
        ("player_desc", text(projection.player_desc.as_deref())),
        ("blind_desc", text(projection.blind_desc.as_deref())),
        ("lash_desc", text(projection.lash_desc.as_deref())),
        ("numerator", integer(projection.numerator)),
        ("denominator", random(projection.denominator)),
        ("divisor", integer(projection.divisor)),
        ("damage_cap", integer(projection.damage_cap)),
        ("msgt", integer(projection.msgt)),
        ("obvious", JsonValue::Bool(projection.obvious)),
        ("wake", JsonValue::Bool(projection.wake)),
        ("color", integer(projection.color)),
        ("next", next),
    ])
}

#[test]
fn brands_and_projections_match_the_pinned_initialization_dump() {
    let root = repository_root();
    let user = TempDir::new("brand-projection-user");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    let gamedata = root.join("engine/angband/lib/gamedata");
    let gamedata_dir = CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap();
    let mut constants = AngbandConstants::default();
    let mut log = TestLog::default();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: &gamedata_dir,
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 20,
    };

    let mut brands = init_parse_brand().unwrap();
    assert_eq!(
        run_parse_brand(&mut brands, &mut context).unwrap(),
        ParserError::None
    );
    let brands = finish_parse_brand(brands, &mut constants, context.log).unwrap();
    let colors = Colors::default();
    let mut projections = init_parse_projection(&colors).unwrap();
    assert_eq!(
        run_parse_projection(&mut projections, &mut context).unwrap(),
        ParserError::None
    );
    let projections = finish_parse_projection(projections, &mut constants, context.log).unwrap();
    assert!(log.0.is_empty());
    assert_eq!(usize::from(constants.brand_max), brands.len());
    assert_eq!(usize::from(constants.projection_max), projections.len());

    let mut expected =
        JsonLinesReader::open(&root.join("parity/reference/data/data-after-store-init.jsonl"))
            .unwrap();
    let mut brands_seen = 0;
    let mut projections_seen = 0;
    while let Some(row) = expected.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let (table, actual, seen) = match row.get("table").and_then(JsonValue::as_str) {
            Some("brands") => (
                "brands",
                brand_fields(&brands[brands_seen]),
                &mut brands_seen,
            ),
            Some("projections") => (
                "projections",
                projection_fields(&projections[projections_seen]),
                &mut projections_seen,
            ),
            _ => continue,
        };
        assert_eq!(row.get("index"), Some(&integer(*seen as i32)), "{table}");
        assert_eq!(row.get("fields"), Some(&actual), "{table}[{seen}]");
        *seen += 1;
    }
    assert_eq!(brands_seen, brands.len());
    assert_eq!(projections_seen, projections.len());
}
