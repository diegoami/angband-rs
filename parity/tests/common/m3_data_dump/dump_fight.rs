use super::dump_format::{effects, integer, integer_array, object, random, text};
use angband::data::activation::ActivationTable;
use angband::data::curse::CurseTable;
use angband::data::trap::TrapTable;
use angband::obj::types::{Activation, Curse, ObjProperty, Object, OBJ_NOTICE_ASSESSED};
use angband::types::cave::Feature;
use angband::types::trap::TrapKind;
use angband_parity::json::JsonValue;

fn link(table: &str, index: Option<impl ToString>) -> JsonValue {
    super::dump_format::link(table, "index", index)
}

pub(super) fn feature(features: &[Feature], record: &Feature) -> JsonValue {
    object([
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
    ])
}

pub(super) fn trap(table: &TrapTable, record: &TrapKind) -> JsonValue {
    object([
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
        ("effect", effects(&table.effects, record.effect)),
        ("effect_xtra", effects(&table.effects, record.effect_xtra)),
        ("flags", integer_array(&record.flags)),
        ("save_flags", integer_array(&record.save_flags)),
    ])
}

pub(super) fn property(record: &ObjProperty) -> JsonValue {
    let next = if record.next.is_some() {
        object([
            ("table", JsonValue::String("object_properties".to_owned())),
            ("status", JsonValue::String("freed-parser-link".to_owned())),
        ])
    } else {
        JsonValue::Null
    };
    object([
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
    ])
}

pub(super) fn activation(table: &ActivationTable, record: &Activation) -> JsonValue {
    object([
        ("next", link("activations", record.next.map(|next| next.0))),
        ("name", text(record.name.as_deref())),
        ("index", integer(record.index)),
        ("aim", JsonValue::Bool(record.aim)),
        ("level", integer(record.level)),
        ("power", integer(record.power)),
        ("effect", effects(&table.effects, record.effect)),
        ("message", text(record.message.as_deref())),
        ("desc", text(record.desc.as_deref())),
    ])
}

pub(super) fn curse_object(table: &CurseTable, record: &Object) -> JsonValue {
    assert!(record.brands.is_empty() && record.slays.is_empty() && record.curses.is_empty());
    let objects = &table.objects;
    let known = &objects[record.known.expect("known curse object").0 as usize];
    assert_eq!(
        known.notice & OBJ_NOTICE_ASSESSED as u8,
        OBJ_NOTICE_ASSESSED as u8
    );
    assert_eq!((known.kind, known.sval), (record.kind, record.sval));
    object([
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
        ("effect", effects(&table.effects, record.effect)),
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
    ])
}

pub(super) fn curse(table: &CurseTable, record: &Curse) -> JsonValue {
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
    object([
        ("next", link("curses", record.next.map(|next| next.0))),
        ("name", text(record.name.as_deref())),
        ("poss", poss),
        (
            "obj",
            record.obj.map_or(JsonValue::Null, |id| {
                curse_object(table, &table.objects[id.0 as usize])
            }),
        ),
        ("conflict", text(record.conflict.as_deref())),
        ("conflict_flags", integer_array(&record.conflict_flags)),
        ("desc", text(record.desc.as_deref())),
    ])
}
