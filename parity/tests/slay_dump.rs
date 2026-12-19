mod common;

use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::datafile::FileParserContext;
use angband::data::monster_base::{finish_parse_mon_base, init_parse_mon_base, run_parse_mon_base};
use angband::data::pain::{finish_parse_pain, init_parse_pain, run_parse_pain};
use angband::data::parser::ParserError;
use angband::data::slay::{finish_parse_slay, init_parse_slay, run_parse_slay};
use angband::obj::types::Slay;
use angband::types::misc::AngbandConstants;
use angband_parity::json::JsonValue;
use angband_parity::reference::JsonLinesReader;
use common::{repository_root, TempDir};
use std::ffi::{CStr, CString};

#[derive(Default)]
struct TestLog(Vec<CString>);

impl Log for TestLog {
    fn plog_aux(&mut self, message: &CStr) -> bool {
        self.0.push(message.to_owned());
        true
    }
}

fn integer(value: i32) -> JsonValue {
    JsonValue::Number(value.to_string())
}

fn text(value: Option<&CStr>) -> JsonValue {
    value.map_or(JsonValue::Null, |value| {
        JsonValue::String(value.to_str().expect("UTF-8 in the pinned data").to_owned())
    })
}

// engine/frontend/dump_data.c:dump_slays:987-1009.
fn fields(slay: &Slay) -> JsonValue {
    assert!(slay.next.is_none());
    JsonValue::Object(
        [
            ("code", text(slay.code.as_deref())),
            ("name", text(slay.name.as_deref())),
            ("base", text(slay.base.as_deref())),
            ("melee_verb", text(slay.melee_verb.as_deref())),
            ("range_verb", text(slay.range_verb.as_deref())),
            ("race_flag", integer(slay.race_flag)),
            ("multiplier", integer(slay.multiplier)),
            ("o_multiplier", integer(slay.o_multiplier)),
            ("power", integer(slay.power)),
            ("next", JsonValue::Null),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect(),
    )
}

#[test]
fn slays_match_the_pinned_initialization_dump() {
    let root = repository_root();
    let user = TempDir::new("slay-user");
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
    let mut pain = init_parse_pain().unwrap();
    assert_eq!(
        run_parse_pain(&mut pain, &mut context).unwrap(),
        ParserError::None
    );
    let _pain = finish_parse_pain(pain, &mut constants).unwrap();
    let mut bases = init_parse_mon_base(&constants).unwrap();
    assert_eq!(
        run_parse_mon_base(&mut bases, &mut context).unwrap(),
        ParserError::None
    );
    let bases = finish_parse_mon_base(bases).unwrap();
    let mut slays = init_parse_slay(&bases).unwrap();
    assert_eq!(
        run_parse_slay(&mut slays, &mut context).unwrap(),
        ParserError::None
    );
    let slays = finish_parse_slay(slays, &mut constants, context.log).unwrap();
    assert!(log.0.is_empty());
    assert_eq!(usize::from(constants.slay_max), slays.len());
    let mut expected =
        JsonLinesReader::open(&root.join("parity/reference/data/data-after-init.jsonl")).unwrap();
    let mut seen = 0;
    while let Some(row) = expected.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry")
            || row.get("table").and_then(JsonValue::as_str) != Some("slays")
        {
            continue;
        }
        assert_eq!(row.get("index"), Some(&integer(seen as i32)));
        assert_eq!(
            row.get("fields"),
            Some(&fields(&slays[seen])),
            "slay {seen}"
        );
        seen += 1;
    }
    assert_eq!(seen, slays.len());
    assert_eq!(seen, 12);
}
