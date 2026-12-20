mod common;

#[path = "common/effect_dump.rs"]
mod effect_dump;

use angband::base::color::Colors;
use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::activation::load_activation;
use angband::data::curse::{load_curse, write_curse_kinds, CurseTable};
use angband::data::datafile::FileParserContext;
use angband::data::object_property::load_object_property;
use angband::data::terrain::load_terrain;
use angband::data::trap::load_trap;
use angband::game::message::messages_init;
use angband::mon::types::Summon;
use angband::obj::types::{
    Activation, Curse, ObjProperty, Object, ObjectKind, OBJ_NOTICE_ASSESSED,
};
use angband::rules::effects::EffectLookupContext;
use angband::types::cave::Feature;
use angband::types::misc::{AngbandConstants, ObjectKindId, RandomValue};
use angband::types::state::{EventBus, Messages};
use angband::types::trap::TrapKind;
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

fn link(table: &'static str, index: Option<impl ToString>) -> JsonValue {
    index.map_or(JsonValue::Null, |index| {
        object([
            ("table", JsonValue::String(table.to_owned())),
            ("index", integer(index)),
        ])
    })
}

fn integer_array<T: ToString + Copy>(values: &[T]) -> JsonValue {
    JsonValue::Array(values.iter().copied().map(integer).collect())
}

fn random(value: RandomValue) -> JsonValue {
    object([
        ("base", integer(value.base)),
        ("dice", integer(value.dice)),
        ("sides", integer(value.sides)),
        ("m_bonus", integer(value.m_bonus)),
    ])
}

fn fields_match(expected: &JsonValue, actual: impl IntoIterator<Item = (&'static str, JsonValue)>) {
    for (name, value) in actual {
        assert_eq!(expected.get(name), Some(&value), "field {name}");
    }
}

// engine/frontend/dump_data.c:dump_feature_records:1334-1362.
fn check_feature(features: &[Feature], record: &Feature, expected: &JsonValue) {
    fields_match(
        expected,
        [
            ("name", text(record.name.as_deref())),
            ("desc", text(record.desc.as_deref())),
            ("fidx", integer(record.fidx)),
            (
                "mimic",
                link(
                    "features",
                    record.mimic.map(|id| features[id.0 as usize].fidx),
                ),
            ),
            ("priority", integer(record.priority)),
            ("shopnum", integer(record.shopnum)),
            ("dig", integer(record.dig)),
            ("flags", integer_array(&record.flags)),
            ("d_attr", integer(record.d_attr)),
            ("d_char", integer(record.d_char as u32)),
            ("walk_msg", text(record.walk_msg.as_deref())),
            ("run_msg", text(record.run_msg.as_deref())),
            ("hurt_msg", text(record.hurt_msg.as_deref())),
            ("die_msg", text(record.die_msg.as_deref())),
            ("confused_msg", text(record.confused_msg.as_deref())),
            ("look_prefix", text(record.look_prefix.as_deref())),
            (
                "look_in_preposition",
                text(record.look_in_preposition.as_deref()),
            ),
            ("resist_flag", integer(record.resist_flag)),
        ],
    );
}

// engine/frontend/dump_data.c:dump_traps:1364-1395.
fn check_trap(record: &TrapKind, expected: &JsonValue) {
    fields_match(
        expected,
        [
            ("name", text(record.name.as_deref())),
            ("text", text(record.text.as_deref())),
            ("desc", text(record.desc.as_deref())),
            ("msg", text(record.msg.as_deref())),
            ("msg_good", text(record.msg_good.as_deref())),
            ("msg_bad", text(record.msg_bad.as_deref())),
            ("msg_xtra", text(record.msg_xtra.as_deref())),
            ("next", link("traps", record.next.map(|next| next.0))),
            ("tidx", integer(record.tidx)),
            ("d_attr", integer(record.d_attr)),
            ("d_char", integer(record.d_char as u32)),
            ("rarity", integer(record.rarity)),
            ("min_depth", integer(record.min_depth)),
            ("max_num", integer(record.max_num)),
            ("power", random(record.power)),
            ("flags", integer_array(&record.flags)),
            ("save_flags", integer_array(&record.save_flags)),
        ],
    );
}

// engine/frontend/dump_data.c:dump_object_properties:1397-1420.
fn check_property(record: &ObjProperty, expected: &JsonValue) {
    let next = if record.next.is_some() {
        object([
            ("table", JsonValue::String("object_properties".to_owned())),
            ("status", JsonValue::String("freed-parser-link".to_owned())),
        ])
    } else {
        JsonValue::Null
    };
    fields_match(
        expected,
        [
            ("next", next),
            ("type", integer(record.r#type)),
            ("subtype", integer(record.subtype)),
            ("id_type", integer(record.id_type)),
            ("index", integer(record.index)),
            ("power", integer(record.power)),
            ("mult", integer(record.mult)),
            ("type_mult", integer_array(&record.type_mult)),
            ("name", text(record.name.as_deref())),
            ("adjective", text(record.adjective.as_deref())),
            ("neg_adj", text(record.neg_adj.as_deref())),
            ("msg", text(record.msg.as_deref())),
            ("desc", text(record.desc.as_deref())),
        ],
    );
}

// engine/frontend/dump_data.c:dump_activations:1118-1139.
fn check_activation(record: &Activation, expected: &JsonValue) {
    fields_match(
        expected,
        [
            ("next", link("activations", record.next.map(|next| next.0))),
            ("name", text(record.name.as_deref())),
            ("index", integer(record.index)),
            ("aim", JsonValue::Bool(record.aim)),
            ("level", integer(record.level)),
            ("power", integer(record.power)),
            ("message", text(record.message.as_deref())),
            ("desc", text(record.desc.as_deref())),
        ],
    );
}

// engine/frontend/dump_data.c:value_object:895-960.
fn check_curse_object(table: &CurseTable, record: &Object, expected: &JsonValue) {
    assert!(record.brands.is_empty() && record.slays.is_empty() && record.curses.is_empty());
    let objects = &table.objects;
    let known = &objects[record.known.expect("known curse object").0 as usize];
    assert_eq!(
        known.notice & OBJ_NOTICE_ASSESSED as u8,
        OBJ_NOTICE_ASSESSED as u8
    );
    assert_eq!((known.kind, known.sval), (record.kind, record.sval));
    fields_match(
        expected,
        [
            ("kind", link("objects", record.kind.map(|id| id.0))),
            ("ego", link("egos", record.ego.map(|id| id.0))),
            (
                "artifact",
                link("artifacts", record.artifact.map(|id| id.0)),
            ),
            (
                "prev",
                link("object", record.prev.map(|id| objects[id.0 as usize].oidx)),
            ),
            (
                "next",
                link("object", record.next.map(|id| objects[id.0 as usize].oidx)),
            ),
            ("known", link("object", Some(known.oidx))),
            ("oidx", integer(record.oidx)),
            (
                "grid",
                object([("x", integer(record.grid.x)), ("y", integer(record.grid.y))]),
            ),
            ("tval", integer(record.tval)),
            ("sval", integer(record.sval)),
            ("pval", integer(record.pval)),
            ("weight", integer(record.weight)),
            ("dd", integer(record.dd)),
            ("ds", integer(record.ds)),
            ("ac", integer(record.ac)),
            ("to_a", integer(record.to_a)),
            ("to_h", integer(record.to_h)),
            ("to_d", integer(record.to_d)),
            ("flags", integer_array(&record.flags)),
            ("modifiers", integer_array(&record.modifiers)),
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
            ("brands", JsonValue::Null),
            ("slays", JsonValue::Null),
            ("curses", JsonValue::Null),
            ("effect_msg", text(record.effect_msg.as_deref())),
            (
                "activation",
                link("activations", record.activation.map(|id| id.0)),
            ),
            ("time", random(record.time)),
            ("timeout", integer(record.timeout)),
            ("number", integer(record.number)),
            ("notice", integer(record.notice)),
            ("held_m_idx", integer(record.held_m_idx)),
            ("mimicking_m_idx", integer(record.mimicking_m_idx)),
            ("origin", integer(record.origin)),
            ("origin_depth", integer(record.origin_depth)),
            (
                "origin_race",
                link("monsters", record.origin_race.map(|id| id.0)),
            ),
            ("note", integer(record.note)),
        ],
    );
    check_effects(
        &table.effects,
        record.effect,
        expected.get("effect").unwrap(),
    );
}

// engine/frontend/dump_data.c:dump_curses:1034-1055.
fn check_curse(table: &CurseTable, record: &Curse, expected: &JsonValue) {
    let poss = if record.poss.is_empty() {
        JsonValue::Null
    } else {
        JsonValue::Array(
            record
                .poss
                .iter()
                .map(|&value| JsonValue::Bool(value))
                .collect(),
        )
    };
    fields_match(
        expected,
        [
            ("next", link("curses", record.next.map(|next| next.0))),
            ("name", text(record.name.as_deref())),
            ("poss", poss),
            ("conflict", text(record.conflict.as_deref())),
            ("conflict_flags", integer_array(&record.conflict_flags)),
            ("desc", text(record.desc.as_deref())),
        ],
    );
    let expected_object = expected.get("obj").unwrap();
    if let Some(id) = record.obj {
        check_curse_object(table, &table.objects[id.0 as usize], expected_object);
    } else {
        assert_eq!(expected_object, &JsonValue::Null);
    }
}

#[test]
fn fight_tables_match_the_pinned_initialization_dump() {
    let root = repository_root();
    let user = TempDir::new("fight-tables-user");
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
    let mut reference =
        JsonLinesReader::open(&root.join("parity/reference/data/data-after-init.jsonl")).unwrap();
    let mut rows = Vec::new();
    let mut summons = Vec::new();
    let mut curse_kind = None;
    while let Some(row) = reference.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let fields = row.get("fields").unwrap();
        match row.get("table").and_then(JsonValue::as_str) {
            Some("summons") => {
                assert_eq!(row.get("index"), Some(&integer(summons.len())));
                summons.push(Summon {
                    name: fields
                        .get("name")
                        .and_then(JsonValue::as_str)
                        .map(|name| CString::new(name).unwrap()),
                    ..Summon::default()
                });
            }
            Some("objects")
                if fields.get("name").and_then(JsonValue::as_str) == Some("<curse object>") =>
            {
                curse_kind = Some(ObjectKind {
                    name: Some(c"<curse object>".to_owned()),
                    kidx: number(fields.get("kidx").unwrap()) as u32,
                    tval: number(fields.get("tval").unwrap()),
                    sval: number(fields.get("sval").unwrap()),
                    ..ObjectKind::default()
                });
            }
            Some("features" | "traps" | "curses" | "activations" | "object_properties") => {
                rows.push(row)
            }
            _ => {}
        }
    }

    let colors = Colors::default();
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();
    let features = load_terrain(&colors, &mut constants, &mut context).unwrap();
    let mut curses = load_curse(
        EffectLookupContext {
            shapes: &[],
            summons: &summons,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut constants,
        &mut context,
    )
    .unwrap();
    let activations = load_activation(
        EffectLookupContext {
            shapes: &[],
            summons: &summons,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut constants,
        &mut context,
    )
    .unwrap();
    let curse_kind = curse_kind.expect("curse object kind from the C dump");
    let kind_id = ObjectKindId(curse_kind.kidx);
    write_curse_kinds(&mut curses, &[curse_kind], Some(kind_id));
    let properties = load_object_property(&mut constants, &mut context).unwrap();
    let traps = load_trap(
        &colors,
        EffectLookupContext {
            shapes: &[],
            summons: &summons,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut constants,
        &mut context,
    )
    .unwrap();

    let mut counts = [0; 5];
    for row in rows {
        let index = number(row.get("index").unwrap()) as usize;
        let expected = row.get("fields").unwrap();
        let count = match row.get("table").and_then(JsonValue::as_str).unwrap() {
            "features" => {
                check_feature(&features, &features[index], expected);
                &mut counts[0]
            }
            "traps" => {
                let trap = &traps.records[index];
                check_trap(trap, expected);
                check_effects(&traps.effects, trap.effect, expected.get("effect").unwrap());
                check_effects(
                    &traps.effects,
                    trap.effect_xtra,
                    expected.get("effect_xtra").unwrap(),
                );
                &mut counts[1]
            }
            "curses" => {
                check_curse(&curses, &curses.records[index], expected);
                &mut counts[2]
            }
            "activations" => {
                let activation = &activations.records[index];
                check_activation(activation, expected);
                check_effects(
                    &activations.effects,
                    activation.effect,
                    expected.get("effect").unwrap(),
                );
                &mut counts[3]
            }
            "object_properties" => {
                check_property(&properties.records[index], expected);
                &mut counts[4]
            }
            table => panic!("unexpected table {table}"),
        };
        assert_eq!(*count, index);
        *count += 1;
    }
    assert_eq!(
        counts,
        [
            features.len(),
            usize::from(constants.trap_max),
            curses.records.len(),
            activations.records.len(),
            properties.records.len(),
        ]
    );
    assert_eq!(counts, [25, 40, 28, 164, 80]);
    assert!(log.0.is_empty(), "{:?}", log.0);
}
