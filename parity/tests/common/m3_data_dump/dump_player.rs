use super::dump_format::{effects, integer, integer_array, link, object, optional_array, text};
use angband::data::body::BodyTable;
use angband::data::history::HistoryTable;
use angband::data::player_timed::TimedTable;
use angband::data::shape::ShapeTable;
use angband::obj::types::ElementInfo;
use angband::player::types::TimedEffectData;
use angband::player::types::{
    HistoryChart, MagicRealm, PlayerAbility, PlayerBody, PlayerRace, PlayerShape,
};
use angband_parity::json::JsonValue;
use std::collections::BTreeSet;

pub(super) fn element_array(values: &[ElementInfo]) -> JsonValue {
    JsonValue::Array(
        values
            .iter()
            .map(|element| {
                object([
                    ("res_level", integer(element.res_level)),
                    ("flags", integer(element.flags)),
                ])
            })
            .collect(),
    )
}

pub(super) fn race_fields(races: &[PlayerRace], history: &HistoryTable, index: usize) -> JsonValue {
    let race = &races[index];
    let history_id = race.history.map(|id| history.charts[id.0 as usize].idx);
    object([
        (
            "next",
            link(
                "player_races",
                "id",
                race.next.map(|id| races[id.0 as usize].ridx),
            ),
        ),
        ("name", text(race.name.as_deref())),
        ("ridx", integer(race.ridx)),
        ("r_mhp", integer(race.r_mhp)),
        ("r_exp", integer(race.r_exp)),
        ("b_age", integer(race.b_age)),
        ("m_age", integer(race.m_age)),
        ("base_hgt", integer(race.base_hgt)),
        ("mod_hgt", integer(race.mod_hgt)),
        ("base_wgt", integer(race.base_wgt)),
        ("mod_wgt", integer(race.mod_wgt)),
        ("infra", integer(race.infra)),
        ("body", integer(race.body)),
        ("r_adj", integer_array(&race.r_adj)),
        ("r_skills", integer_array(&race.r_skills)),
        ("flags", integer_array(&race.flags)),
        ("pflags", integer_array(&race.pflags)),
        ("history", link("history_charts", "id", history_id)),
        ("el_info", element_array(&race.el_info)),
    ])
}

pub(super) fn property_fields(record: &PlayerAbility) -> JsonValue {
    object([
        (
            "next",
            link("player_properties", "index", record.next.map(|id| id.0)),
        ),
        ("index", integer(record.index)),
        ("type", text(record.r#type.as_deref())),
        ("name", text(record.name.as_deref())),
        ("desc", text(record.desc.as_deref())),
        ("group", integer(record.group)),
        ("value", integer(record.value)),
    ])
}

pub(super) fn shape_fields(table: &ShapeTable, record: &PlayerShape) -> JsonValue {
    let blows = std::iter::successors(record.blows, |id| table.blows[id.0].next)
        .enumerate()
        .map(|(index, id)| {
            let blow = &table.blows[id.0];
            object([
                (
                    "next",
                    blow.next.map_or(JsonValue::Null, |_| integer(index + 1)),
                ),
                ("name", text(blow.name.as_deref())),
            ])
        })
        .collect();
    object([
        (
            "next",
            link(
                "shapes",
                "id",
                record.next.map(|id| table.records[id.0 as usize].sidx),
            ),
        ),
        ("name", text(record.name.as_deref())),
        ("sidx", integer(record.sidx)),
        ("to_a", integer(record.to_a)),
        ("to_h", integer(record.to_h)),
        ("to_d", integer(record.to_d)),
        ("skills", integer_array(&record.skills)),
        ("flags", integer_array(&record.flags)),
        ("pflags", integer_array(&record.pflags)),
        ("modifiers", integer_array(&record.modifiers)),
        ("el_info", element_array(&record.el_info)),
        ("effect", effects(&table.effects, record.effect)),
        ("blows", optional_array(blows)),
        ("num_blows", integer(record.num_blows)),
    ])
}

pub(super) fn timed_fields(table: &TimedTable, record: &TimedEffectData) -> JsonValue {
    let failures = std::iter::successors(record.fail, |id| table.failures[id.0].next)
        .enumerate()
        .map(|(index, id)| {
            let failure = &table.failures[id.0];
            object([
                (
                    "next",
                    failure.next.map_or(JsonValue::Null, |_| integer(index + 1)),
                ),
                ("code", integer(failure.code)),
                ("idx", integer(failure.idx)),
            ])
        })
        .collect();
    let grades = std::iter::successors(record.grade, |id| table.grades[id.0].next)
        .enumerate()
        .map(|(index, id)| {
            let grade = &table.grades[id.0];
            object([
                ("grade", integer(grade.grade)),
                ("color", integer(grade.color)),
                ("max", integer(grade.max)),
                ("name", text(grade.name.as_deref())),
                ("up_msg", text(grade.up_msg.as_deref())),
                ("down_msg", text(grade.down_msg.as_deref())),
                (
                    "next",
                    grade.next.map_or(JsonValue::Null, |_| integer(index + 1)),
                ),
            ])
        })
        .collect();
    object([
        (
            "name",
            record
                .name
                .clone()
                .map_or(JsonValue::Null, JsonValue::String),
        ),
        ("flag_redraw", integer(record.flag_redraw)),
        ("flag_update", integer(record.flag_update)),
        ("desc", text(record.desc.as_deref())),
        ("on_end", text(record.on_end.as_deref())),
        ("on_increase", text(record.on_increase.as_deref())),
        ("on_decrease", text(record.on_decrease.as_deref())),
        ("msgt", integer(record.msgt)),
        ("fail", optional_array(failures)),
        ("grade", optional_array(grades)),
        (
            "on_begin_effect",
            effects(&table.effects, record.on_begin_effect),
        ),
        (
            "on_end_effect",
            effects(&table.effects, record.on_end_effect),
        ),
        ("flags", integer(record.flags)),
        ("lower_bound", integer(record.lower_bound)),
        ("oflag_dup", integer(record.oflag_dup)),
        ("oflag_syn", JsonValue::Bool(record.oflag_syn)),
        ("temp_resist", integer(record.temp_resist)),
        ("temp_brand", integer(record.temp_brand)),
        ("temp_slay", integer(record.temp_slay)),
    ])
}

// engine/frontend/dump_data.c:dump_histories:2661-2697.
pub(super) fn histories(table: &HistoryTable, races: &[PlayerRace]) -> Vec<JsonValue> {
    let mut pending: Vec<_> = races.iter().filter_map(|race| race.history).collect();
    let mut seen = BTreeSet::new();
    let mut charts = Vec::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id.0) {
            continue;
        }
        let chart = &table.charts[id.0 as usize];
        charts.push(chart);
        pending.extend(chart.next);
        let entries = std::iter::successors(chart.entries, |id| table.entries[id.0].next);
        pending.extend(entries.filter_map(|id| table.entries[id.0].succ));
    }
    charts.sort_by_key(|chart| chart.idx);
    charts
        .into_iter()
        .map(|chart| history_fields(table, chart))
        .collect()
}

fn history_fields(table: &HistoryTable, chart: &HistoryChart) -> JsonValue {
    let chart_id =
        |id: angband::player::types::HistoryChartId| table.charts[id.0 as usize].idx as usize;
    let entries: Vec<_> = std::iter::successors(chart.entries, |id| table.entries[id.0].next)
        .enumerate()
        .map(|(index, id)| {
            let entry = &table.entries[id.0];
            object([
                (
                    "next",
                    link("history_entries", "index", entry.next.map(|_| index + 1)),
                ),
                (
                    "succ",
                    link("history_charts", "id", entry.succ.map(chart_id)),
                ),
                ("isucc", integer(entry.isucc)),
                ("roll", integer(entry.roll)),
                ("text", text(entry.text.as_deref())),
            ])
        })
        .collect();
    object([
        (
            "next",
            link("history_charts", "id", chart.next.map(chart_id)),
        ),
        ("entries", optional_array(entries)),
        ("idx", integer(chart.idx)),
    ])
}

pub(super) fn body_fields(table: &BodyTable, body: &PlayerBody, index: usize) -> JsonValue {
    let slots: Vec<_> = std::iter::successors(body.slots, |id| table.slots[id.0].next)
        .enumerate()
        .map(|(index, id)| {
            let slot = &table.slots[id.0];
            assert!(slot.obj.is_none());
            object([
                (
                    "next",
                    link("equip_slot", "index", slot.next.map(|_| index + 1)),
                ),
                ("type", integer(slot.r#type)),
                ("name", text(slot.name.as_deref())),
                ("obj", JsonValue::Null),
            ])
        })
        .collect();
    object([
        (
            "next",
            link("bodies", "index", body.next.map(|_| index + 1)),
        ),
        ("name", text(body.name.as_deref())),
        ("count", integer(body.count)),
        ("slots", optional_array(slots)),
    ])
}

pub(super) fn realm_fields(realm: &MagicRealm) -> JsonValue {
    object([
        ("next", link("realms", "index", realm.next.map(|id| id.0))),
        (
            "code",
            realm
                .code
                .clone()
                .map_or(JsonValue::Null, JsonValue::String),
        ),
        ("name", text(realm.name.as_deref())),
        ("stat", integer(realm.stat)),
        ("verb", text(realm.verb.as_deref())),
        ("spell_noun", text(realm.spell_noun.as_deref())),
        ("book_noun", text(realm.book_noun.as_deref())),
    ])
}
