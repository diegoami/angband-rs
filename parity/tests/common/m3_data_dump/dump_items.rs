use super::dump_format::{effects as serialize_effects, integer, object, random, text};
use angband::data::ego_item::EgoTable;
use angband::obj::types::{
    Artifact, ArtifactUpkeep, EgoItem, ElementInfo, Flavor, ObjectBase, ObjectKind,
};
use angband::rules::effects::EffectStore;
use angband_parity::json::JsonValue;

fn reference(table: &str, kind: &'static str, key: Option<impl ToString>) -> JsonValue {
    super::dump_format::link(table, kind, key)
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

fn elements(values: &[ElementInfo]) -> JsonValue {
    array(values, |element| {
        object([
            ("res_level", integer(element.res_level)),
            ("flags", integer(element.flags)),
        ])
    })
}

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

pub(super) fn base(base: &ObjectBase) -> JsonValue {
    let next = if base.next.is_some() {
        object([
            ("table", JsonValue::String("object_bases".to_owned())),
            ("status", JsonValue::String("freed-parser-link".to_owned())),
        ])
    } else {
        JsonValue::Null
    };
    object([
        ("name", text(base.name.as_deref())),
        ("tval", integer(base.tval)),
        ("next", next),
        ("attr", integer(base.attr)),
        ("flags", array(&base.flags, integer)),
        ("kind_flags", array(&base.kind_flags, integer)),
        ("el_info", elements(&base.el_info)),
        ("break_perc", integer(base.break_perc)),
        ("max_stack", integer(base.max_stack)),
        ("num_svals", integer(base.num_svals)),
    ])
}

pub(super) fn kind(
    kind: &ObjectKind,
    bases: &[ObjectBase],
    effects: &EffectStore,
    flavors: &[Flavor],
) -> JsonValue {
    object([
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
        ("kidx", integer(kind.kidx)),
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
        ("effect", serialize_effects(effects, kind.effect)),
        ("power", integer(kind.power)),
        ("effect_msg", text(kind.effect_msg.as_deref())),
        ("vis_msg", text(kind.vis_msg.as_deref())),
        ("time", random(kind.time)),
        ("charge", random(kind.charge)),
        ("gen_mult_prob", integer(kind.gen_mult_prob)),
        ("stack_size", random(kind.stack_size)),
        (
            "flavor",
            reference(
                "flavors",
                "id",
                kind.flavor.map(|id| flavors[id.0 as usize].fidx),
            ),
        ),
        ("note_aware", integer(kind.note_aware)),
        ("note_unaware", integer(kind.note_unaware)),
        ("aware", JsonValue::Bool(kind.aware)),
        ("tried", JsonValue::Bool(kind.tried)),
        ("ignore", integer(kind.ignore)),
        ("everseen", JsonValue::Bool(kind.everseen)),
    ])
}

pub(super) fn artifact(record: &Artifact) -> JsonValue {
    object([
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
    ])
}

pub(super) fn upkeep(record: &ArtifactUpkeep) -> JsonValue {
    object([
        ("aidx", integer(record.aidx)),
        ("created", JsonValue::Bool(record.created)),
        ("seen", JsonValue::Bool(record.seen)),
        ("everseen", JsonValue::Bool(record.everseen)),
    ])
}

pub(super) fn ego(table: &EgoTable, record: &EgoItem) -> JsonValue {
    object([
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
    ])
}

pub(super) fn flavor(record: &Flavor, records: &[Flavor]) -> JsonValue {
    object([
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
    ])
}
