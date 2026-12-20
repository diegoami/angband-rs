mod common;

use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::datafile::FileParserContext;
use angband::data::monster_base::{finish_parse_mon_base, init_parse_mon_base, run_parse_mon_base};
use angband::data::pain::{finish_parse_pain, init_parse_pain, run_parse_pain};
use angband::data::parser::ParserError;
use angband::mon::types::{MonsterBase, MonsterPain};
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

fn integer(value: impl ToString) -> JsonValue {
    JsonValue::Number(value.to_string())
}

fn text(value: Option<&CStr>) -> JsonValue {
    value.map_or(JsonValue::Null, |value| {
        JsonValue::String(value.to_str().expect("UTF-8 in the pinned data").to_owned())
    })
}

fn object(fields: impl IntoIterator<Item = (&'static str, JsonValue)>) -> JsonValue {
    JsonValue::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn link(table: &'static str, index: Option<u32>) -> JsonValue {
    index.map_or(JsonValue::Null, |index| {
        object([
            ("table", JsonValue::String(table.to_owned())),
            ("index", integer(index)),
        ])
    })
}

// engine/frontend/dump_data.c:dump_pain_messages:1659-1673.
fn pain_fields(record: &MonsterPain) -> JsonValue {
    object([
        (
            "messages",
            JsonValue::Array(
                record
                    .messages
                    .iter()
                    .map(|message| text(message.as_deref()))
                    .collect(),
            ),
        ),
        ("pain_idx", integer(record.pain_idx)),
        (
            "next",
            link("pain_messages", record.next.map(|next| u32::from(next.0))),
        ),
    ])
}

// engine/frontend/dump_data.c:dump_monster_bases:1685-1703.
fn base_fields(record: &MonsterBase) -> JsonValue {
    object([
        (
            "next",
            link("monster_bases", record.next.map(|next| next.0)),
        ),
        ("name", text(record.name.as_deref())),
        ("text", text(record.text.as_deref())),
        (
            "flags",
            JsonValue::Array(record.flags.iter().map(integer).collect()),
        ),
        ("d_char", integer(record.d_char as u32)),
        (
            "pain",
            link("pain_messages", record.pain.map(|pain| u32::from(pain.0))),
        ),
    ])
}

#[test]
fn monster_bases_and_pain_match_the_pinned_initialization_dump() {
    let root = repository_root();
    let user = TempDir::new("monster-base-user");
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
    let pain = finish_parse_pain(pain, &mut constants).unwrap();
    let mut bases = init_parse_mon_base(&constants).unwrap();
    assert_eq!(
        run_parse_mon_base(&mut bases, &mut context).unwrap(),
        ParserError::None
    );
    let bases = finish_parse_mon_base(bases).unwrap();
    assert!(log.0.is_empty());
    assert_eq!(usize::from(constants.mp_max), pain.len());

    let mut expected =
        JsonLinesReader::open(&root.join("parity/reference/data/data-after-init.jsonl")).unwrap();
    let (mut pain_count, mut base_count) = (0, 0);
    while let Some(row) = expected.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let (actual, index) = match row.get("table").and_then(JsonValue::as_str) {
            Some("pain_messages") => (pain_fields(&pain[pain_count]), &mut pain_count),
            Some("monster_bases") => (base_fields(&bases[base_count]), &mut base_count),
            _ => continue,
        };
        assert_eq!(row.get("index"), Some(&integer(*index)));
        assert_eq!(
            row.get("fields"),
            Some(&actual),
            "table {:?}, index {index}",
            row.get("table")
        );
        *index += 1;
    }
    assert_eq!((pain_count, base_count), (pain.len(), bases.len()));
    assert_eq!((pain_count, base_count), (13, 56));
}
