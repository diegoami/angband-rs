mod common;

#[path = "common/effect_dump.rs"]
mod effect_dump;

use angband::base::color::Colors;
use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::brand::{finish_parse_brand, init_parse_brand, run_parse_brand};
use angband::data::class::{load_classes, ClassLookups, ClassTable};
use angband::data::curse::load_curse;
use angband::data::datafile::{run_parser_with_contextual_finish, FileParserContext};
use angband::data::monster_base::{finish_parse_mon_base, init_parse_mon_base, run_parse_mon_base};
use angband::data::object::{load_object_kinds, ItemPropertyLookups, ObjectKindLookups};
use angband::data::object_base::load_object_bases;
use angband::data::pain::{finish_parse_pain, init_parse_pain, run_parse_pain};
use angband::data::realm::{finish_parse_realm, init_parse_realm, run_parse_realm};
use angband::data::shape::load_shape;
use angband::data::slay::load_slay;
use angband::data::summon::load_summons;
use angband::game::message::messages_init;
use angband::player::types::{ClassBook, ClassSpell, PlayerClass};
use angband::rules::effects::{EffectLookupContext, EffectStore};
use angband::types::misc::AngbandConstants;
use angband::types::state::{EventBus, Messages};
use angband_parity::json::JsonValue;
use angband_parity::reference::JsonLinesReader;
use common::{repository_root, TempDir};
use effect_dump::check_effects;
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

fn number(value: &JsonValue) -> i32 {
    let JsonValue::Number(value) = value else {
        panic!("expected numeric dump field, got {value:?}");
    };
    value.parse().unwrap()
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

fn reference(table: &str, key: &'static str, value: Option<impl ToString>) -> JsonValue {
    value.map_or(JsonValue::Null, |value| {
        object([
            ("table", JsonValue::String(table.to_owned())),
            (key, integer(value)),
        ])
    })
}

fn integer_array<T: Copy + ToString>(values: &[T]) -> JsonValue {
    JsonValue::Array(values.iter().copied().map(integer).collect())
}

fn check(expected: &JsonValue, fields: impl IntoIterator<Item = (&'static str, JsonValue)>) {
    for (field, actual) in fields {
        assert_eq!(expected.get(field), Some(&actual), "field {field}");
    }
}

// engine/frontend/dump_data.c:value_class_spells:2477-2507.
fn check_spell(effects: &EffectStore, spell: &ClassSpell, expected: &JsonValue) {
    check(
        expected,
        [
            ("name", text(spell.name.as_deref())),
            ("text", text(spell.text.as_deref())),
            (
                "realm",
                reference("realms", "index", spell.realm.map(|id| id.0)),
            ),
            ("sidx", integer(spell.sidx)),
            ("bidx", integer(spell.bidx)),
            ("slevel", integer(spell.slevel)),
            ("smana", integer(spell.smana)),
            ("sfail", integer(spell.sfail)),
            ("sexp", integer(spell.sexp)),
        ],
    );
    check_effects(effects, spell.effect, expected.get("effect").unwrap());
}

// engine/frontend/dump_data.c:value_class_books:2509-2537.
fn check_book(effects: &EffectStore, book: &ClassBook, expected: &JsonValue) {
    check(
        expected,
        [
            ("tval", integer(book.tval)),
            ("sval", integer(book.sval)),
            ("dungeon", JsonValue::Bool(book.dungeon)),
            ("num_spells", integer(book.num_spells)),
            (
                "realm",
                reference("realms", "index", book.realm.map(|id| id.0)),
            ),
        ],
    );
    let spells = expected.get("spells").unwrap();
    if book.spells.is_empty() {
        assert_eq!(spells, &JsonValue::Null);
    } else {
        let spells = spells.as_array().unwrap();
        assert_eq!(book.spells.len(), spells.len());
        for (actual, expected) in book.spells.iter().zip(spells) {
            check_spell(effects, actual, expected);
        }
    }
}

// engine/frontend/dump_data.c:value_start_items:2449-2475.
fn starting_items(table: &ClassTable, class: &PlayerClass) -> JsonValue {
    let mut items = Vec::new();
    let mut next = class.start_items;
    while let Some(link) = next {
        let item = &table.start_items[link.0];
        items.push(object([
            ("tval", integer(item.tval)),
            ("sval", integer(item.sval)),
            ("min", integer(item.min)),
            ("max", integer(item.max)),
            (
                "eopts",
                if item.eopts.is_empty() {
                    JsonValue::Null
                } else {
                    integer_array(&item.eopts)
                },
            ),
            (
                "next",
                reference("start_item", "index", item.next.map(|_| items.len() + 1)),
            ),
        ]));
        next = item.next;
    }
    if items.is_empty() {
        JsonValue::Null
    } else {
        JsonValue::Array(items)
    }
}

// engine/frontend/dump_data.c:dump_player_classes:2548-2586.
fn check_class(table: &ClassTable, class: &PlayerClass, expected: &JsonValue) {
    check(
        expected,
        [
            (
                "next",
                reference(
                    "player_classes",
                    "id",
                    class.next.map(|id| table.records[id.0 as usize].cidx),
                ),
            ),
            ("name", text(class.name.as_deref())),
            ("cidx", integer(class.cidx)),
            (
                "title",
                JsonValue::Array(
                    class
                        .title
                        .iter()
                        .map(|title| text(title.as_deref()))
                        .collect(),
                ),
            ),
            ("c_adj", integer_array(&class.c_adj)),
            ("c_skills", integer_array(&class.c_skills)),
            ("x_skills", integer_array(&class.x_skills)),
            ("c_mhp", integer(class.c_mhp)),
            ("c_exp", integer(class.c_exp)),
            ("flags", integer_array(&class.flags)),
            ("pflags", integer_array(&class.pflags)),
            ("max_attacks", integer(class.max_attacks)),
            ("min_weight", integer(class.min_weight)),
            ("att_multiply", integer(class.att_multiply)),
            ("start_items", starting_items(table, class)),
        ],
    );
    let magic = expected.get("magic").unwrap();
    let record = &class.magic;
    check(
        magic,
        [
            ("spell_first", integer(record.spell_first)),
            ("spell_weight", integer(record.spell_weight)),
            ("num_books", integer(record.num_books)),
            ("total_spells", integer(record.total_spells)),
        ],
    );
    let books = magic.get("books").unwrap();
    if record.books.is_empty() {
        assert_eq!(books, &JsonValue::Null);
    } else {
        let books = books.as_array().unwrap();
        assert_eq!(record.books.len(), books.len());
        for (actual, expected) in record.books.iter().zip(books) {
            check_book(&table.effects, actual, expected);
        }
    }
}

#[test]
fn class_table_matches_the_pinned_after_store_dump() {
    let root = repository_root();
    let user = TempDir::new("class-table-user");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    let gamedata = root.join("engine/angband/lib/gamedata");
    let gamedata_dir = CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap();
    let mut log = TestLog::default();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: &gamedata_dir,
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 20,
    };
    let source = std::fs::read(gamedata.join("object.txt")).unwrap();
    let object_count = source
        .split(|&byte| byte == b'\n')
        .filter(|line| line.starts_with(b"name:"))
        .count()
        + 1;
    let mut oracle =
        JsonLinesReader::open(&root.join("parity/reference/data/data-after-store-init.jsonl"))
            .unwrap();
    let mut expected = Vec::new();
    let mut expected_kinds = Vec::new();
    let mut ordinary_kind_max = 0;
    while let Some(row) = oracle.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let index = number(row.get("index").unwrap()) as usize;
        let fields = row.get("fields").unwrap();
        match row.get("table").and_then(JsonValue::as_str).unwrap() {
            "z_info" => {
                ordinary_kind_max = number(fields.get("ordinary_kind_max").unwrap()) as usize
            }
            "objects" if (object_count..ordinary_kind_max).contains(&index) => {
                expected_kinds.push(fields.clone());
            }
            "player_classes" => {
                assert_eq!(index, expected.len());
                expected.push(fields.clone());
            }
            _ => {}
        }
    }

    let colors = Colors::default();
    let mut bases = load_object_bases(&colors, &mut context).unwrap();
    let mut constants = AngbandConstants::default();
    let slays = load_slay(&[], &mut constants, &mut context).unwrap();
    let brands = run_parser_with_contextual_finish(
        c"brands",
        init_parse_brand,
        run_parse_brand,
        &mut context,
        |p, context| finish_parse_brand(p, &mut constants, context.log),
    )
    .unwrap();
    run_parser_with_contextual_finish(
        c"pain",
        init_parse_pain,
        run_parse_pain,
        &mut context,
        |p, _| finish_parse_pain(p, &mut constants),
    )
    .unwrap();
    let monster_bases = run_parser_with_contextual_finish(
        c"monster bases",
        || init_parse_mon_base(&constants),
        run_parse_mon_base,
        &mut context,
        |p, _| finish_parse_mon_base(p),
    )
    .unwrap();
    let summons = load_summons(&monster_bases, &mut context).unwrap();
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();
    let curses = load_curse(
        EffectLookupContext {
            shapes: &[],
            summons: &summons.records,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut constants,
        &mut context,
    )
    .unwrap();
    let shapes = load_shape(
        EffectLookupContext {
            shapes: &[],
            summons: &summons.records,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut constants,
        &mut context,
    )
    .unwrap();
    let mut kinds = load_object_kinds(
        ObjectKindLookups {
            object_bases: &mut bases,
            colors: &colors,
            properties: ItemPropertyLookups {
                brands: &brands,
                slays: &slays,
                curses: &curses.records,
            },
        },
        EffectLookupContext {
            shapes: &shapes.records,
            summons: &summons.records,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut constants,
        &mut context,
    )
    .unwrap()
    .records;
    assert_eq!(kinds.len(), object_count);
    let realms = run_parser_with_contextual_finish(
        c"magic realms",
        init_parse_realm,
        run_parse_realm,
        &mut context,
        |p, _| finish_parse_realm(p),
    )
    .unwrap();
    let classes = load_classes(
        ClassLookups {
            constants: &mut constants,
            object_bases: &mut bases,
            object_kinds: &mut kinds,
            realms: &realms,
            colors: &colors,
        },
        EffectLookupContext {
            shapes: &shapes.records,
            summons: &summons.records,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut context,
    )
    .unwrap();
    assert_eq!(classes.records.len(), expected.len());
    for (actual, expected) in classes.records.iter().zip(&expected) {
        check_class(&classes, actual, expected);
    }
    assert_eq!(kinds.len(), ordinary_kind_max);
    assert_eq!(usize::from(constants.k_max), kinds.len());
    assert_eq!(usize::from(constants.ordinary_kind_max), kinds.len());
    assert_eq!(kinds.len() - object_count, expected_kinds.len());
    for (record, expected) in kinds[object_count..].iter().zip(&expected_kinds) {
        check(
            expected,
            [
                ("name", text(record.name.as_deref())),
                ("kidx", integer(record.kidx)),
                (
                    "base",
                    reference("object_bases", "index", record.base.map(|id| id.0)),
                ),
                ("tval", integer(record.tval)),
                ("sval", integer(record.sval)),
                ("dd", integer(record.dd)),
                ("ds", integer(record.ds)),
                ("weight", integer(record.weight)),
                ("cost", integer(record.cost)),
                ("kind_flags", integer_array(&record.kind_flags)),
                (
                    "el_info",
                    JsonValue::Array(
                        record
                            .el_info
                            .iter()
                            .map(|element| {
                                object([
                                    ("res_level", integer(element.res_level)),
                                    ("flags", integer(element.flags)),
                                ])
                            })
                            .collect(),
                    ),
                ),
                ("d_char", integer(record.d_char)),
                ("d_attr", integer(record.d_attr)),
                ("alloc_prob", integer(record.alloc_prob)),
                ("alloc_min", integer(record.alloc_min)),
                ("alloc_max", integer(record.alloc_max)),
                ("level", integer(record.level)),
            ],
        );
    }
    assert!(log.0.is_empty(), "{:?}", log.0);
}
