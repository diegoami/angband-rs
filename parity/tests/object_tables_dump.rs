mod common;

#[path = "common/effect_dump.rs"]
mod effect_dump;

use angband::base::color::Colors;
use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::activation::load_activation;
use angband::data::artifact::{load_artifacts, ArtifactLookups};
use angband::data::brand::{finish_parse_brand, init_parse_brand, run_parse_brand};
use angband::data::curse::load_curse;
use angband::data::datafile::{run_parser_with_contextual_finish, FileParserContext};
use angband::data::ego_item::{load_ego_items, EgoLookups, EgoTable};
use angband::data::flavor::load_flavors;
use angband::data::object::{load_object_kinds, ItemPropertyLookups, ObjectKindLookups};
use angband::data::object_base::load_object_bases;
use angband::data::shape::load_shape;
use angband::data::slay::load_slay;
use angband::game::message::messages_init;
use angband::mon::types::Summon;
use angband::obj::types::{
    Artifact, ArtifactUpkeep, EgoItem, ElementInfo, Flavor, ObjectBase, ObjectKind,
};
use angband::rules::effects::{EffectLookupContext, EffectStore};
use angband::types::misc::{AngbandConstants, RandomValue};
use angband::types::state::{EventBus, Messages};
use angband_parity::json::JsonValue;
use angband_parity::reference::JsonLinesReader;
use common::{repository_root, TempDir};
use effect_dump::check_effects;
use std::collections::BTreeMap;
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

fn number(value: &JsonValue) -> usize {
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

fn array<T: Copy>(values: &[T], serialize: impl Fn(T) -> JsonValue) -> JsonValue {
    JsonValue::Array(values.iter().copied().map(serialize).collect())
}

fn optional_array<T: Copy>(values: &[T], serialize: impl Fn(T) -> JsonValue) -> JsonValue {
    if values.is_empty() {
        JsonValue::Null
    } else {
        array(values, serialize)
    }
}

fn random(value: RandomValue) -> JsonValue {
    object([
        ("base", integer(value.base)),
        ("dice", integer(value.dice)),
        ("sides", integer(value.sides)),
        ("m_bonus", integer(value.m_bonus)),
    ])
}

fn elements(values: &[ElementInfo]) -> JsonValue {
    array(values, |element| {
        object([
            ("res_level", integer(element.res_level)),
            ("flags", integer(element.flags)),
        ])
    })
}

fn check_fields(
    table: &str,
    index: usize,
    expected: &JsonValue,
    actual: impl IntoIterator<Item = (&'static str, JsonValue)>,
) {
    for (field, value) in actual {
        assert_eq!(
            expected.get(field),
            Some(&value),
            "{table}[{index}].{field}"
        );
    }
}

// engine/frontend/dump_data.c:dump_object_bases:964-985.
fn check_base(index: usize, base: &ObjectBase, class_kinds: usize, expected: &JsonValue) {
    let next = if base.next.is_some() {
        object([
            ("table", JsonValue::String("object_bases".to_owned())),
            ("status", JsonValue::String("freed-parser-link".to_owned())),
        ])
    } else {
        JsonValue::Null
    };
    check_fields(
        "object_bases",
        index,
        expected,
        [
            ("name", text(base.name.as_deref())),
            ("tval", integer(base.tval)),
            ("next", next),
            ("attr", integer(base.attr)),
            ("flags", array(&base.flags, integer)),
            ("kind_flags", array(&base.kind_flags, integer)),
            ("el_info", elements(&base.el_info)),
            ("break_perc", integer(base.break_perc)),
            ("max_stack", integer(base.max_stack)),
            ("num_svals", integer(base.num_svals + class_kinds as i32)),
        ],
    );
}

// engine/frontend/dump_data.c:dump_object_kinds:1055-1116.
fn check_kind(
    index: usize,
    kind: &ObjectKind,
    kind_index_offset: usize,
    bases: &[ObjectBase],
    effects: &EffectStore,
    expected: &JsonValue,
) {
    let kidx = kind.kidx as usize + kind_index_offset;
    check_fields(
        "objects",
        index,
        expected,
        [
            ("name", text(kind.name.as_deref())),
            ("text", text(kind.text.as_deref())),
            (
                "base",
                reference(
                    "object_bases",
                    "index",
                    kind.base.map(|id| bases[id.0 as usize].tval),
                ),
            ),
            (
                "next",
                reference("objects", "index", kind.next.map(|id| id.0)),
            ),
            ("kidx", integer(kidx)),
            ("tval", integer(kind.tval)),
            ("sval", integer(kind.sval)),
            ("pval", random(kind.pval)),
            ("to_h", random(kind.to_h)),
            ("to_d", random(kind.to_d)),
            ("to_a", random(kind.to_a)),
            ("ac", integer(kind.ac)),
            ("dd", integer(kind.dd)),
            ("ds", integer(kind.ds)),
            ("weight", integer(kind.weight)),
            ("cost", integer(kind.cost)),
            ("flags", array(&kind.flags, integer)),
            ("kind_flags", array(&kind.kind_flags, integer)),
            ("modifiers", array(&kind.modifiers, random)),
            ("el_info", elements(&kind.el_info)),
            ("brands", optional_array(&kind.brands, JsonValue::Bool)),
            ("slays", optional_array(&kind.slays, JsonValue::Bool)),
            ("curses", optional_array(&kind.curses, integer)),
            ("d_attr", integer(kind.d_attr)),
            ("d_char", integer(kind.d_char)),
            ("alloc_prob", integer(kind.alloc_prob)),
            ("alloc_min", integer(kind.alloc_min)),
            ("alloc_max", integer(kind.alloc_max)),
            ("level", integer(kind.level)),
            (
                "activation",
                reference("activations", "index", kind.activation.map(|id| id.0)),
            ),
            ("power", integer(kind.power)),
            ("effect_msg", text(kind.effect_msg.as_deref())),
            ("vis_msg", text(kind.vis_msg.as_deref())),
            ("time", random(kind.time)),
            ("charge", random(kind.charge)),
            ("gen_mult_prob", integer(kind.gen_mult_prob)),
            ("stack_size", random(kind.stack_size)),
            ("flavor", JsonValue::Null),
            ("note_aware", integer(kind.note_aware)),
            ("note_unaware", integer(kind.note_unaware)),
            ("aware", JsonValue::Bool(kind.aware)),
            ("tried", JsonValue::Bool(kind.tried)),
            ("ignore", integer(kind.ignore)),
            ("everseen", JsonValue::Bool(kind.everseen)),
        ],
    );
    assert!(kind.flavor.is_none());
    check_effects(effects, kind.effect, expected.get("effect").unwrap());
}

// engine/frontend/dump_data.c:dump_artifacts:1141-1187.
fn check_artifact(index: usize, record: &Artifact, expected: &JsonValue) {
    check_fields(
        "artifacts",
        index,
        expected,
        [
            ("name", text(record.name.as_deref())),
            ("text", text(record.text.as_deref())),
            ("aidx", integer(record.aidx)),
            (
                "next",
                reference("artifacts", "index", record.next.map(|id| id.0)),
            ),
            ("tval", integer(record.tval)),
            ("sval", integer(record.sval)),
            ("to_h", integer(record.to_h)),
            ("to_d", integer(record.to_d)),
            ("to_a", integer(record.to_a)),
            ("ac", integer(record.ac)),
            ("dd", integer(record.dd)),
            ("ds", integer(record.ds)),
            ("weight", integer(record.weight)),
            ("cost", integer(record.cost)),
            ("flags", array(&record.flags, integer)),
            ("modifiers", array(&record.modifiers, integer)),
            ("el_info", elements(&record.el_info)),
            ("brands", optional_array(&record.brands, JsonValue::Bool)),
            ("slays", optional_array(&record.slays, JsonValue::Bool)),
            ("curses", optional_array(&record.curses, integer)),
            ("level", integer(record.level)),
            ("alloc_prob", integer(record.alloc_prob)),
            ("alloc_min", integer(record.alloc_min)),
            ("alloc_max", integer(record.alloc_max)),
            (
                "activation",
                reference("activations", "index", record.activation.map(|id| id.0)),
            ),
            ("alt_msg", text(record.alt_msg.as_deref())),
            ("time", random(record.time)),
        ],
    );
}

fn check_upkeep(index: usize, record: &ArtifactUpkeep, expected: &JsonValue) {
    check_fields(
        "artifact_upkeeps",
        index,
        expected,
        [
            ("aidx", integer(record.aidx)),
            ("created", JsonValue::Bool(record.created)),
            ("seen", JsonValue::Bool(record.seen)),
            ("everseen", JsonValue::Bool(record.everseen)),
        ],
    );
}

// engine/frontend/dump_data.c:value_poss_items:1189-1209.
fn possible_items(table: &EgoTable, ego: &EgoItem) -> JsonValue {
    let mut next = ego.poss_items;
    let mut items = Vec::new();
    while let Some(id) = next {
        let item = &table.possible_items[id.0];
        items.push(object([
            ("kidx", integer(item.kidx)),
            (
                "next",
                item.next
                    .map_or(JsonValue::Null, |_| integer(items.len() + 1)),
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

// engine/frontend/dump_data.c:dump_egos:1211-1252.
fn check_ego(index: usize, table: &EgoTable, record: &EgoItem, expected: &JsonValue) {
    check_fields(
        "egos",
        index,
        expected,
        [
            (
                "next",
                reference("egos", "index", record.next.map(|id| id.0)),
            ),
            ("name", text(record.name.as_deref())),
            ("text", text(record.text.as_deref())),
            ("eidx", integer(record.eidx)),
            ("cost", integer(record.cost)),
            ("flags", array(&record.flags, integer)),
            ("flags_off", array(&record.flags_off, integer)),
            ("kind_flags", array(&record.kind_flags, integer)),
            ("modifiers", array(&record.modifiers, random)),
            ("min_modifiers", array(&record.min_modifiers, integer)),
            ("el_info", elements(&record.el_info)),
            ("brands", optional_array(&record.brands, JsonValue::Bool)),
            ("slays", optional_array(&record.slays, JsonValue::Bool)),
            ("curses", optional_array(&record.curses, integer)),
            ("rating", integer(record.rating)),
            ("alloc_prob", integer(record.alloc_prob)),
            ("alloc_min", integer(record.alloc_min)),
            ("alloc_max", integer(record.alloc_max)),
            ("poss_items", possible_items(table, record)),
            ("to_h", random(record.to_h)),
            ("to_d", random(record.to_d)),
            ("to_a", random(record.to_a)),
            ("min_to_h", integer(record.min_to_h)),
            ("min_to_d", integer(record.min_to_d)),
            ("min_to_a", integer(record.min_to_a)),
            (
                "activation",
                reference("activations", "index", record.activation.map(|id| id.0)),
            ),
            ("time", random(record.time)),
            ("everseen", JsonValue::Bool(record.everseen)),
        ],
    );
}

// engine/frontend/dump_data.c:dump_flavor_records:1254-1274.
fn check_flavor(index: usize, record: &Flavor, records: &[Flavor], expected: &JsonValue) {
    check_fields(
        "flavors",
        index,
        expected,
        [
            ("text", text(record.text.as_deref())),
            (
                "next",
                reference(
                    "flavors",
                    "id",
                    record.next.map(|id| records[id.0 as usize].fidx),
                ),
            ),
            ("fidx", integer(record.fidx)),
            ("tval", integer(record.tval)),
            ("sval", integer(record.sval)),
            ("d_attr", integer(record.d_attr)),
            ("d_char", integer(record.d_char as u32)),
        ],
    );
}

#[test]
fn object_readers_match_the_pinned_after_store_dump() {
    let root = repository_root();
    let user = TempDir::new("object-tables-user");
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
    let mut expected =
        JsonLinesReader::open(&root.join("parity/reference/data/data-after-store-init.jsonl"))
            .unwrap();
    let mut tables: BTreeMap<String, Vec<JsonValue>> = BTreeMap::new();
    let mut summons = Vec::new();
    while let Some(record) = expected.next_value().unwrap() {
        if record.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let name = record.get("table").and_then(JsonValue::as_str).unwrap();
        let index = number(record.get("index").unwrap());
        let fields = record.get("fields").unwrap();
        match name {
            "summons" => {
                assert_eq!(index, summons.len());
                summons.push(Summon {
                    name: fields
                        .get("name")
                        .and_then(JsonValue::as_str)
                        .map(|name| CString::new(name).unwrap()),
                    ..Summon::default()
                });
            }
            "z_info" | "object_bases" | "objects" | "egos" | "artifacts" | "artifact_upkeeps"
            | "flavors" => {
                let table = tables.entry(name.to_owned()).or_default();
                assert_eq!(index, table.len());
                table.push(fields.clone());
            }
            _ => {}
        }
    }
    let colors = Colors::default();
    let mut constants = AngbandConstants::default();
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();
    let mut bases = load_object_bases(&colors, &mut context).unwrap();
    // Slays precede monster bases in init.c's parser table.
    let slays = load_slay(&[], &mut constants, &mut context).unwrap();
    let brands = run_parser_with_contextual_finish(
        c"brands",
        init_parse_brand,
        run_parse_brand,
        &mut context,
        |p, context| finish_parse_brand(p, &mut constants, context.log),
    )
    .unwrap();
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
    let shapes = load_shape(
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
    let properties = ItemPropertyLookups {
        brands: &brands,
        slays: &slays,
        curses: &curses.records,
    };
    let mut kinds = load_object_kinds(
        ObjectKindLookups {
            object_bases: &mut bases,
            colors: &colors,
            properties,
        },
        EffectLookupContext {
            shapes: &shapes.records,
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
            shapes: &shapes.records,
            summons: &summons,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut constants,
        &mut context,
    )
    .unwrap();
    let egos = load_ego_items(
        EgoLookups {
            object_kinds: &kinds.records,
            activations: &activations.records,
            properties,
        },
        &mut constants,
        &mut context,
    )
    .unwrap();
    let source = std::fs::read(gamedata.join("object.txt")).unwrap();
    let ordinary = source
        .split(|&byte| byte == b'\n')
        .filter(|line| line.starts_with(b"name:"))
        .count()
        + 1;
    assert_eq!(usize::from(constants.ordinary_kind_max), ordinary);

    let artifacts = load_artifacts(
        ArtifactLookups {
            constants: &mut constants,
            object_bases: &mut bases,
            object_kinds: &mut kinds.records,
            activations: &activations.records,
            brands: &brands,
            slays: &slays,
            curses: &mut curses,
            colors: &colors,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut context,
    )
    .unwrap();
    let flavors = load_flavors(&kinds.records, &colors, &mut context).unwrap();

    let expected_constants = &tables["z_info"][0];
    let expected_ordinary = number(expected_constants.get("ordinary_kind_max").unwrap());
    let expected_kinds = &tables["objects"];
    assert_eq!(
        number(expected_constants.get("k_max").unwrap()),
        expected_kinds.len()
    );
    // The class parser appends book kinds after object.txt's sentinel, before artifacts.
    // T3.42/T3.11 exercise those generated records with the class reader in the load sequence.
    let class_count = expected_ordinary - ordinary;
    assert_eq!(usize::from(constants.k_max), kinds.records.len());
    assert_eq!(kinds.records.len() + class_count, expected_kinds.len());
    let mut books_per_base = vec![0; bases.len()];
    for book in &expected_kinds[ordinary..expected_ordinary] {
        books_per_base[number(book.get("tval").unwrap())] += 1;
    }
    assert_eq!(bases.len(), tables["object_bases"].len());
    for (index, base) in bases.iter().enumerate() {
        check_base(
            index,
            base,
            books_per_base[index],
            &tables["object_bases"][index],
        );
    }
    for (index, kind) in kinds.records.iter().enumerate() {
        let offset = if index < ordinary { 0 } else { class_count };
        check_kind(
            index,
            kind,
            offset,
            &bases,
            &kinds.effects,
            &expected_kinds[index + offset],
        );
    }
    for (name, len) in [
        ("egos", egos.records.len()),
        ("artifacts", artifacts.records.len()),
        ("artifact_upkeeps", artifacts.upkeep.len()),
        ("flavors", flavors.records.len()),
    ] {
        assert_eq!(len, tables[name].len(), "{name}");
    }
    assert_eq!(usize::from(constants.e_max), egos.records.len());
    assert_eq!(usize::from(constants.a_max), artifacts.records.len());
    for (index, ego) in egos.records.iter().enumerate() {
        check_ego(index, &egos, ego, &tables["egos"][index]);
    }
    for (index, artifact) in artifacts.records.iter().enumerate() {
        check_artifact(index, artifact, &tables["artifacts"][index]);
        check_upkeep(
            index,
            &artifacts.upkeep[index],
            &tables["artifact_upkeeps"][index],
        );
    }
    let mut next = flavors.head;
    for (index, expected) in tables["flavors"].iter().enumerate() {
        let flavor = &flavors.records[next.expect("flavor link").0 as usize];
        check_flavor(index, flavor, &flavors.records, expected);
        next = flavor.next;
    }
    assert!(next.is_none());
    assert!(log.0.is_empty(), "{:?}", log.0);
}
