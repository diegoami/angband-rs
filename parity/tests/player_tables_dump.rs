mod common;

use angband::base::color::Colors;
use angband::base::dice::Dice;
use angband::base::expression::{
    expression_add_operations_cstr, expression_new, expression_set_named_base_value,
    expression_test_copy,
};
use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::body::{finish_parse_body, init_parse_body, run_parse_body, BodyTable};
use angband::data::brand::{finish_parse_brand, init_parse_brand, run_parse_brand};
use angband::data::datafile::FileParserContext;
use angband::data::hints::{finish_parse_hints, init_parse_hints, run_parse_hints};
use angband::data::history::{load_history, HistoryTable};
use angband::data::init::{cleanup_game_constants, init_game_constants};
use angband::data::monster_base::{finish_parse_mon_base, init_parse_mon_base, run_parse_mon_base};
use angband::data::p_race::load_p_race;
use angband::data::pain::{finish_parse_pain, init_parse_pain, run_parse_pain};
use angband::data::parser::ParserError;
use angband::data::player_property::load_player_property;
use angband::data::player_timed::{load_player_timed, TimedTable};
use angband::data::projection::{
    finish_parse_projection, init_parse_projection, run_parse_projection,
};
use angband::data::realm::{finish_parse_realm, init_parse_realm, run_parse_realm};
use angband::data::shape::{load_shape, ShapeTable};
use angband::data::slay::load_slay;
use angband::data::world::load_world;
use angband::obj::types::ElementInfo;
use angband::player::types::{
    HistoryChart, MagicRealm, PlayerAbility, PlayerBody, PlayerRace, PlayerShape, TimedEffectData,
};
use angband::rules::effects::{effect_value_base_by_name, EffectLookupContext, EffectStore};
use angband::types::misc::{AngbandConstants, EffectId};
use angband::types::state::{EventBus, Messages};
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

fn link(table: &'static str, key: &'static str, identity: Option<impl ToString>) -> JsonValue {
    identity.map_or(JsonValue::Null, |id| {
        object([
            ("table", JsonValue::String(table.to_owned())),
            (key, integer(id)),
        ])
    })
}

fn optional_array(values: Vec<JsonValue>) -> JsonValue {
    if values.is_empty() {
        JsonValue::Null
    } else {
        JsonValue::Array(values)
    }
}

fn integer_array<T: ToString + Copy>(values: &[T]) -> JsonValue {
    JsonValue::Array(values.iter().copied().map(integer).collect())
}

fn element_array(values: &[ElementInfo]) -> JsonValue {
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

fn json_number(value: &JsonValue) -> i32 {
    let JsonValue::Number(value) = value else {
        panic!("expected a number, got {value:?}")
    };
    value.parse().unwrap()
}

fn check_dice(actual: Option<&Dice>, expected: &JsonValue) {
    let Some(actual) = actual else {
        assert_eq!(expected, &JsonValue::Null);
        return;
    };
    for (field, value) in [
        ("b", integer(actual.b)),
        ("x", integer(actual.x)),
        ("y", integer(actual.y)),
        ("m", integer(actual.m)),
        ("ex_b", JsonValue::Bool(actual.ex_b)),
        ("ex_x", JsonValue::Bool(actual.ex_x)),
        ("ex_y", JsonValue::Bool(actual.ex_y)),
        ("ex_m", JsonValue::Bool(actual.ex_m)),
    ] {
        assert_eq!(expected.get(field), Some(&value), "dice {field}");
    }
    let expected_expressions = expected.get("expressions").unwrap();
    let Some(actual_expressions) = &actual.expressions else {
        assert_eq!(expected_expressions, &JsonValue::Null);
        return;
    };
    let expected_expressions = expected_expressions.as_array().unwrap();
    assert_eq!(actual_expressions.len(), expected_expressions.len());
    for (actual, expected) in actual_expressions.iter().zip(expected_expressions) {
        assert_eq!(expected.get("name"), Some(&text(actual.name.as_deref())));
        let expected = expected.get("expression").unwrap();
        let Some(actual) = &actual.expression else {
            assert_eq!(expected, &JsonValue::Null);
            continue;
        };
        let mut fixture = expression_new();
        if let Some(base) = expected.get("base_value").and_then(JsonValue::as_str) {
            let base = CString::new(base).unwrap();
            let name = effect_value_base_by_name(Some(&base));
            assert!(name.is_some(), "unknown expression base {base:?}");
            expression_set_named_base_value(&mut fixture, name);
        }
        if let Some(operations) = expected.get("operations").and_then(JsonValue::as_array) {
            assert_eq!(
                expected.get("operation_count"),
                Some(&integer(operations.len()))
            );
            assert_eq!(
                expected.get("operations_size"),
                Some(&integer(operations.len().div_ceil(5) * 5))
            );
            for op in operations {
                let operand = json_number(op.get("operand").unwrap());
                let tokens = match json_number(op.get("operator").unwrap()) {
                    1 => format!("+ {operand}"),
                    2 => format!("- {operand}"),
                    3 => format!("* {operand}"),
                    4 => format!("/ {operand}"),
                    5 => "n".to_owned(),
                    code => panic!("unknown expression operator {code}"),
                };
                let tokens = CString::new(tokens).unwrap();
                assert_eq!(
                    expression_add_operations_cstr(Some(&mut fixture), Some(&tokens)),
                    1
                );
            }
        }
        assert!(expression_test_copy(Some(actual), Some(&fixture)));
    }
}

// engine/frontend/dump_data.c:value_effect_list:630-668.
fn check_effects(store: &EffectStore, head: Option<EffectId>, expected: &JsonValue) {
    if head.is_none() {
        assert_eq!(expected, &JsonValue::Null);
        return;
    }
    let expected = expected.as_array().unwrap();
    let mut id = head;
    for (index, expected) in expected.iter().enumerate() {
        let effect = store.effect(id.expect("effect link")).unwrap();
        for (field, value) in [
            (
                "next",
                effect.next.map_or(JsonValue::Null, |_| integer(index + 1)),
            ),
            ("index", integer(effect.index)),
            ("y", integer(effect.y)),
            ("x", integer(effect.x)),
            ("subtype", integer(effect.subtype)),
            ("radius", integer(effect.radius)),
            ("other", integer(effect.other)),
            ("msg", text(effect.msg.as_deref())),
        ] {
            assert_eq!(expected.get(field), Some(&value), "effect {index} {field}");
        }
        check_dice(
            effect.dice.map(|id| store.dice(id).expect("dice link")),
            expected.get("dice").unwrap(),
        );
        id = effect.next;
    }
    assert!(id.is_none());
}

fn race_fields(races: &[PlayerRace], history: &HistoryTable, index: usize) -> JsonValue {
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

fn property_fields(record: &PlayerAbility) -> JsonValue {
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

fn shape_fields(table: &ShapeTable, record: &PlayerShape, expected: &JsonValue) -> JsonValue {
    let effects = expected.get("effect").unwrap();
    check_effects(&table.effects, record.effect, effects);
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
        ("effect", effects.clone()),
        ("blows", optional_array(blows)),
        ("num_blows", integer(record.num_blows)),
    ])
}

fn timed_fields(table: &TimedTable, record: &TimedEffectData, expected: &JsonValue) -> JsonValue {
    let begin = expected.get("on_begin_effect").unwrap();
    check_effects(&table.effects, record.on_begin_effect, begin);
    let end = expected.get("on_end_effect").unwrap();
    check_effects(&table.effects, record.on_end_effect, end);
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
        ("on_begin_effect", begin.clone()),
        ("on_end_effect", end.clone()),
        ("flags", integer(record.flags)),
        ("lower_bound", integer(record.lower_bound)),
        ("oflag_dup", integer(record.oflag_dup)),
        ("oflag_syn", JsonValue::Bool(record.oflag_syn)),
        ("temp_resist", integer(record.temp_resist)),
        ("temp_brand", integer(record.temp_brand)),
        ("temp_slay", integer(record.temp_slay)),
    ])
}

#[test]
fn player_readers_match_the_pinned_initialization_dump() {
    let root = repository_root();
    let user = TempDir::new("player-readers-user");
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
    let mut events = EventBus::default();
    let mut constants = init_game_constants(&mut events, &mut context).unwrap();
    let colors = Colors::default();
    let mut projections = init_parse_projection(&colors).unwrap();
    assert_eq!(
        run_parse_projection(&mut projections, &mut context).unwrap(),
        ParserError::None
    );
    let projections = finish_parse_projection(projections, &mut constants, context.log).unwrap();
    let mut brands = init_parse_brand().unwrap();
    assert_eq!(
        run_parse_brand(&mut brands, &mut context).unwrap(),
        ParserError::None
    );
    let brands = finish_parse_brand(brands, &mut constants, context.log).unwrap();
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
    let slays = load_slay(&bases, &mut constants, &mut context).unwrap();
    let history = load_history(&mut context).unwrap();
    let races = load_p_race(&history, &mut context).unwrap();
    let properties = load_player_property(&projections, &mut context).unwrap();
    let mut messages = Messages::default();
    let shapes = load_shape(
        EffectLookupContext {
            shapes: &[],
            summons: &[],
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut constants,
        &mut context,
    )
    .unwrap();
    let timed = load_player_timed(
        &brands,
        &slays,
        constants.food_value,
        &colors,
        EffectLookupContext {
            shapes: &shapes.records,
            summons: &[],
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut context,
    )
    .unwrap();
    assert!(log.0.is_empty());
    let food = [
        (c"PY_FOOD_MAX", timed.food.max),
        (c"PY_FOOD_FULL", timed.food.full),
        (c"PY_FOOD_HUNGRY", timed.food.hungry),
        (c"PY_FOOD_WEAK", timed.food.weak),
        (c"PY_FOOD_FAINT", timed.food.faint),
        (c"PY_FOOD_STARVE", timed.food.starve),
    ];
    let mut reader =
        JsonLinesReader::open(&root.join("parity/reference/data/data-after-init.jsonl")).unwrap();
    let (mut race_count, mut property_count, mut shape_count, mut timed_count, mut food_count) =
        (0, 0, 0, 0, 0);
    while let Some(row) = reader.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let expected = row.get("fields").unwrap();
        let (actual, count) = match row.get("table").and_then(JsonValue::as_str) {
            Some("player_races") => (race_fields(&races, &history, race_count), &mut race_count),
            Some("player_properties") => (
                property_fields(&properties.records[property_count]),
                &mut property_count,
            ),
            Some("shapes") => (
                shape_fields(&shapes, &shapes.records[shape_count], expected),
                &mut shape_count,
            ),
            Some("timed_effects") => (
                timed_fields(&timed, &timed.records[timed_count], expected),
                &mut timed_count,
            ),
            Some("player_food_constants") => {
                let (name, value) = food[food_count];
                (
                    object([("name", text(Some(name))), ("value", integer(value))]),
                    &mut food_count,
                )
            }
            _ => continue,
        };
        assert_eq!(row.get("index"), Some(&integer(*count)));
        let actual = actual.as_object().unwrap();
        assert_eq!(actual.len(), expected.as_object().unwrap().len());
        for (field, actual) in actual {
            assert_eq!(
                expected.get(field),
                Some(actual),
                "table {:?}, index {count}, field {field}",
                row.get("table")
            );
        }
        *count += 1;
    }
    assert_eq!(
        (
            race_count,
            property_count,
            shape_count,
            timed_count,
            food_count
        ),
        (
            races.len(),
            properties.records.len(),
            shapes.records.len(),
            timed.records.len(),
            food.len()
        )
    );
    assert_eq!(
        (
            race_count,
            property_count,
            shape_count,
            timed_count,
            food_count
        ),
        (11, 116, 9, 53, 6)
    );
    cleanup_game_constants(constants);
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
fn body_fields(table: &BodyTable, body: &PlayerBody, index: usize) -> JsonValue {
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
fn realm_fields(realm: &MagicRealm) -> JsonValue {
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

// Compare the values supplied by constants.txt. Later readers fill other z_info fields.
fn check_constants(constants: &AngbandConstants, expected: &JsonValue) {
    macro_rules! fields {
        ($($field:ident),* $(,)?) => {
            $(assert_eq!(expected.get(stringify!($field)), Some(&integer(constants.$field)), stringify!($field));)*
        };
    }
    fields!(
        level_monster_max,
        alloc_monster_chance,
        level_monster_min,
        town_monsters_day,
        town_monsters_night,
        repro_monster_max,
        ood_monster_chance,
        ood_monster_amount,
        monster_group_max,
        monster_group_dist,
        glyph_hardness,
        repro_monster_rate,
        life_drain_percent,
        flee_range,
        turn_range,
        level_room_max,
        level_door_max,
        wall_pierce_max,
        tunn_grid_max,
        room_item_av,
        both_item_av,
        both_gold_av,
        level_pit_max,
        max_depth,
        day_length,
        dungeon_hgt,
        dungeon_wid,
        town_hgt,
        town_wid,
        feeling_total,
        feeling_need,
        stair_skip,
        move_energy,
        pack_size,
        quiver_size,
        quiver_slot_size,
        thrown_quiver_mult,
        floor_size,
        store_inven_max,
        store_turns,
        store_shuffle,
        store_magic_level,
        max_obj_depth,
        great_obj,
        great_ego,
        fuel_torch,
        fuel_lamp,
        default_lamp,
        max_sight,
        max_range,
        start_gold,
        food_value,
        lore_cast_threshold,
        m_crit_debuff_toh,
        m_crit_chance_weight_scl,
        m_crit_chance_toh_scl,
        m_crit_chance_level_scl,
        m_crit_chance_toh_skill_scl,
        m_crit_chance_offset,
        m_crit_chance_range,
        m_crit_power_weight_scl,
        m_crit_power_random,
        r_crit_debuff_toh,
        r_crit_chance_weight_scl,
        r_crit_chance_toh_scl,
        r_crit_chance_level_scl,
        r_crit_chance_launched_toh_skill_scl,
        r_crit_chance_thrown_toh_skill_scl,
        r_crit_chance_offset,
        r_crit_chance_range,
        r_crit_power_weight_scl,
        r_crit_power_random,
        o_m_crit_debuff_toh,
        o_m_crit_power_toh_scl_num,
        o_m_crit_power_toh_scl_den,
        o_m_crit_chance_power_scl_num,
        o_m_crit_chance_power_scl_den,
        o_m_crit_chance_add_den,
        o_r_crit_debuff_toh,
        o_r_crit_power_launched_toh_scl_num,
        o_r_crit_power_launched_toh_scl_den,
        o_r_crit_power_thrown_toh_scl_num,
        o_r_crit_power_thrown_toh_scl_den,
        o_r_crit_chance_power_scl_num,
        o_r_crit_chance_power_scl_den,
        o_r_crit_chance_add_den,
    );
    for (field, head) in [
        ("m_crit_level_head", constants.m_crit_level_head.as_deref()),
        ("r_crit_level_head", constants.r_crit_level_head.as_deref()),
    ] {
        let values = std::iter::successors(head, |record| record.next.as_deref())
            .enumerate()
            .map(|(index, level)| {
                object([
                    (
                        "next",
                        level
                            .next
                            .as_ref()
                            .map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("cutoff", integer(level.cutoff)),
                    ("mult", integer(level.mult)),
                    ("add", integer(level.add)),
                    ("msgt", integer(level.msgt)),
                ])
            })
            .collect();
        assert_eq!(
            expected.get(field),
            Some(&optional_array(values)),
            "{field}"
        );
    }
    for (field, head) in [
        (
            "o_m_crit_level_head",
            constants.o_m_crit_level_head.as_deref(),
        ),
        (
            "o_r_crit_level_head",
            constants.o_r_crit_level_head.as_deref(),
        ),
    ] {
        let values = std::iter::successors(head, |record| record.next.as_deref())
            .enumerate()
            .map(|(index, level)| {
                object([
                    (
                        "next",
                        level
                            .next
                            .as_ref()
                            .map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("chance", integer(level.chance)),
                    ("added_dice", integer(level.added_dice)),
                    ("msgt", integer(level.msgt)),
                ])
            })
            .collect();
        assert_eq!(
            expected.get(field),
            Some(&optional_array(values)),
            "{field}"
        );
    }
}

#[test]
fn basic_readers_match_the_pinned_initialization_dump() {
    let root = repository_root();
    let user = TempDir::new("basic-readers-user");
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
    let mut constants = init_game_constants(&mut EventBus::default(), &mut context).unwrap();
    let history = load_history(&mut context).unwrap();
    let world = load_world(&mut context).unwrap();
    let mut bodies = init_parse_body().unwrap();
    assert_eq!(
        run_parse_body(&mut bodies, &mut context).unwrap(),
        ParserError::None
    );
    let bodies = finish_parse_body(bodies, &mut constants).unwrap();
    let mut realms = init_parse_realm().unwrap();
    assert_eq!(
        run_parse_realm(&mut realms, &mut context).unwrap(),
        ParserError::None
    );
    let realms = finish_parse_realm(realms).unwrap();
    let mut hints = init_parse_hints().unwrap();
    assert_eq!(
        run_parse_hints(&mut hints, &mut context).unwrap(),
        ParserError::None
    );
    let hints = finish_parse_hints(hints).unwrap();
    let mut next_hint = hints.as_deref();
    let mut next_body = bodies.head;
    let mut reader =
        JsonLinesReader::open(&root.join("parity/reference/data/data-after-init.jsonl")).unwrap();
    let (mut charts, mut body_count, mut realm_count, mut hint_count, mut world_count) =
        (0, 0, 0, 0, 0);
    let mut constants_seen = false;
    while let Some(row) = reader.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let expected = row.get("fields").unwrap();
        let actual = match row.get("table").and_then(JsonValue::as_str) {
            Some("z_info") => {
                check_constants(&constants, expected);
                assert_eq!(
                    expected.get("equip_slots_max"),
                    Some(&integer(constants.equip_slots_max))
                );
                constants_seen = true;
                continue;
            }
            Some("world") => {
                let level = &world[world_count];
                world_count += 1;
                object([
                    ("depth", integer(level.depth)),
                    ("name", text(Some(&level.name))),
                    ("up", text(level.up.as_deref())),
                    ("down", text(level.down.as_deref())),
                    (
                        "next",
                        link(
                            "world",
                            "index",
                            (world_count < world.len()).then_some(world_count),
                        ),
                    ),
                ])
            }
            Some("history_charts") => {
                let chart = history
                    .charts
                    .iter()
                    .find(|c| Some(&integer(c.idx)) == expected.get("idx"))
                    .expect("history chart identity");
                charts += 1;
                history_fields(&history, chart)
            }
            Some("bodies") => {
                let body = &bodies.bodies[next_body.expect("body link").0];
                let fields = body_fields(&bodies, body, body_count);
                body_count += 1;
                next_body = body.next;
                fields
            }
            Some("realms") => {
                let fields = realm_fields(&realms[realm_count]);
                realm_count += 1;
                fields
            }
            Some("hints") => {
                let hint = next_hint.expect("hint link");
                hint_count += 1;
                let fields = object([
                    ("hint", text(hint.hint.as_deref())),
                    (
                        "next",
                        link("hints", "index", hint.next.as_ref().map(|_| hint_count)),
                    ),
                ]);
                next_hint = hint.next.as_deref();
                fields
            }
            _ => continue,
        };
        let fields = actual.as_object().unwrap();
        assert_eq!(fields.len(), expected.as_object().unwrap().len());
        for (field, value) in fields {
            assert_eq!(
                expected.get(field),
                Some(value),
                "table {:?}, index {:?}, field {field}",
                row.get("table"),
                row.get("index")
            );
        }
    }
    assert!(constants_seen && next_body.is_none() && next_hint.is_none());
    assert_eq!(
        (charts, body_count, realm_count, hint_count, world_count),
        (44, 1, 4, 99, 128)
    );
    assert_eq!(
        (charts, body_count, realm_count, world_count),
        (
            history.charts.len(),
            bodies.bodies.len(),
            realms.len(),
            world.len()
        )
    );
    cleanup_game_constants(constants);
    assert!(log.0.is_empty());
}
