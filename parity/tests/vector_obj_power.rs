//! Compare static template power and prices with the pinned vec-power capture.

mod common;

use angband::base::bitflag::{flag_next, FLAG_END, FLAG_START};
use angband::base::file::{file_close, file_open, FileMode, FileType, StdHost};
use angband::base::rand::{rand_state_init, Rng};
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::list::tvals::{TV_RING, TV_WAND};
use angband::obj::make::{ego_apply_magic, make_fake_artifact, object_prep};
use angband::obj::power::{object_power, object_value, object_value_real};
use angband::obj::types::{EgoItemId, Object, OF_SIZE};
use angband::player::types::{Player, PlayerClassId};
use angband::types::misc::{Aspect, ObjectKindId};
use angband::types::state::{EventBus, Paths};
use angband_parity::diff::json_difference_ordered_with;
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};
use common::cave_capture::{number, object, text};
use common::{repository_root, TempDir};
use std::ffi::CString;

const FIXTURE_SEED: u32 = 23_063;
const FLAVOR_SEED: u32 = 24_301;
const TEMPLATE_COUNT: usize = 652;
const MADE_COUNT: usize = 1024;

fn numbers(values: impl IntoIterator<Item = i64>) -> JsonValue {
    JsonValue::Array(values.into_iter().map(number).collect())
}

fn property_ids(entries: &[bool], size: u8) -> JsonValue {
    numbers(
        entries
            .iter()
            .take(usize::from(size))
            .enumerate()
            .skip(1)
            .filter(|(_, present)| **present)
            .map(|(index, _)| index as i64),
    )
}

// engine/frontend/vec_obj.c:write_object:173-201.
fn object_snapshot(data: &GameData, obj: &Object) -> JsonValue {
    let kind = obj.kind.expect("materialized object kind");
    let activation = obj
        .activation
        .map_or(0, |id| data.activations.records[id.0 as usize].index);
    let effect = obj.effect.map_or(0, |id| {
        data.object_kinds
            .effects
            .effect(id)
            .expect("kind effect")
            .index
    });
    let flags = std::iter::successors(Some(flag_next(&obj.flags, OF_SIZE, FLAG_START)), |&flag| {
        (flag != FLAG_END).then(|| flag_next(&obj.flags, OF_SIZE, flag + 1))
    })
    .take_while(|&flag| flag != FLAG_END)
    .map(i64::from);
    let curses = obj
        .curses
        .iter()
        .enumerate()
        .take(usize::from(data.constants.curse_max))
        .skip(1)
        .filter(|(_, curse)| curse.power != 0)
        .map(|(index, curse)| {
            numbers([
                index as i64,
                i64::from(curse.power),
                i64::from(curse.timeout),
            ])
        })
        .collect();
    let time = obj.time;
    object(vec![
        ("kind", number(i64::from(kind.0))),
        ("ego", number(obj.ego.map_or(0, |id| i64::from(id.0)))),
        (
            "artifact",
            number(obj.artifact.map_or(0, |id| i64::from(id.0))),
        ),
        ("tval", number(i64::from(obj.tval))),
        ("sval", number(i64::from(obj.sval))),
        ("count", number(i64::from(obj.number))),
        ("pval", number(i64::from(obj.pval))),
        ("weight", number(i64::from(obj.weight))),
        ("dd", number(i64::from(obj.dd))),
        ("ds", number(i64::from(obj.ds))),
        ("ac", number(i64::from(obj.ac))),
        ("to_a", number(i64::from(obj.to_a))),
        ("to_h", number(i64::from(obj.to_h))),
        ("to_d", number(i64::from(obj.to_d))),
        ("timeout", number(i64::from(obj.timeout))),
        ("activation", number(i64::from(activation))),
        ("effect", number(i64::from(effect))),
        (
            "time",
            numbers([time.base, time.dice, time.sides, time.m_bonus].map(i64::from)),
        ),
        ("modifiers", numbers(obj.modifiers.map(i64::from))),
        (
            "elements",
            JsonValue::Array(
                obj.el_info
                    .iter()
                    .map(|el| numbers([i64::from(el.res_level), i64::from(el.flags)]))
                    .collect(),
            ),
        ),
        ("flags", numbers(flags)),
        (
            "brands",
            property_ids(&obj.brands, data.constants.brand_max),
        ),
        ("slays", property_ids(&obj.slays, data.constants.slay_max)),
        ("curses", JsonValue::Array(curses)),
    ])
}

// engine/frontend/vec_obj.c:unavailable_template:207-210 and template_power:297-308.
fn push_case(
    cases: &mut Vec<JsonValue>,
    data: &GameData,
    player: &Player,
    source: &str,
    id: usize,
    obj: Option<&Object>,
) {
    let mut fields = vec![
        ("name", text(&format!("case-{}", cases.len()))),
        ("source", text(source)),
        ("id", number(id as i64)),
    ];
    if let Some(obj) = obj {
        fields.extend([
            (
                "power",
                number(i64::from(object_power(data, player, obj, false, None))),
            ),
            (
                "value",
                number(i64::from(object_value_real(data, player, obj, 1))),
            ),
            ("object", object_snapshot(data, obj)),
        ]);
    } else {
        fields.push(("available", JsonValue::Bool(false)));
    }
    cases.push(object(fields));
}

fn paths(user: &TempDir) -> Paths {
    let root = repository_root();
    Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    }
}

fn load_fixture(user: &TempDir) -> (GameData, GameState) {
    GameData::load(
        &paths(user),
        GameSeeds {
            flavor: FLAVOR_SEED,
            randart: 0,
        },
    )
    .expect("pinned game data")
}

// engine/frontend/vec_obj.c:templates:212-256 in recorded table order.
fn candidate(class_name: &str) -> Vec<JsonValue> {
    let user = TempDir::new("object-power-vector");
    let (data, mut state) = load_fixture(&user);
    let class_index = data
        .classes
        .records
        .iter()
        .position(|class| {
            class
                .name
                .as_deref()
                .is_some_and(|name| name.to_bytes() == class_name.as_bytes())
        })
        .expect("fixture class");
    let player = Player {
        // The vector runs before birth assigns the loaded body's slots.
        r#class: Some(PlayerClassId(class_index as u32)),
        ..Player::default()
    };
    let mut bus = EventBus::default();
    let mut rng = Rng::default();
    rng.rand_value = FIXTURE_SEED;
    rand_state_init(&mut rng, FIXTURE_SEED);
    rng.rand_quick = false;

    let mut cases = Vec::with_capacity(TEMPLATE_COUNT);
    for id in 1..usize::from(data.constants.k_max) {
        let kind = &data.object_kinds.records[id];
        if kind.name.is_some() {
            let mut obj = Object::default();
            object_prep(&data, &mut rng, &mut obj, kind, 0, Aspect::AVERAGE);
            push_case(&mut cases, &data, &player, "kind", id, Some(&obj));
        }
    }
    let kinds = cases.len();
    let mut unavailable = 0;
    for id in 1..usize::from(data.constants.e_max) {
        let ego = &data.egos.records[id];
        if ego.name.is_none() {
            continue;
        }
        let Some(first) = ego.poss_items else {
            push_case(&mut cases, &data, &player, "ego", id, None);
            unavailable += 1;
            continue;
        };
        let kind = &data.object_kinds.records[data.egos.possible_items[first.0].kidx as usize];
        let mut obj = Object::default();
        object_prep(&data, &mut rng, &mut obj, kind, 0, Aspect::AVERAGE);
        obj.ego = Some(EgoItemId(ego.eidx));
        ego_apply_magic(&data, &mut rng, &mut obj, kind.level);
        push_case(&mut cases, &data, &player, "ego", id, Some(&obj));
    }
    let egos = cases.len() - kinds;
    for id in 1..usize::from(data.constants.a_max) {
        let artifact = &data.artifacts.records[id];
        if artifact.name.is_none() {
            continue;
        }
        let mut obj = Object::default();
        let available = make_fake_artifact(
            &data,
            &mut rng,
            &mut state.messages,
            &mut bus,
            &mut obj,
            artifact,
        );
        unavailable += usize::from(!available);
        push_case(
            &mut cases,
            &data,
            &player,
            "artifact",
            id,
            available.then_some(&obj),
        );
    }
    assert_eq!(
        (kinds, egos, cases.len() - kinds - egos, unavailable),
        (408, 106, 138, 1)
    );
    cases
}

#[test]
fn template_properties_power_and_price_match_the_pinned_vector() {
    let path = repository_root().join("parity/reference/objects/vec-power.json.xz");
    let reference = VectorFile::load(&path).expect("the pinned power vector");
    assert_eq!(
        build_engine_pin(&reference.value).unwrap(),
        angband::ENGINE_PIN
    );
    assert_eq!(reference.case_count, TEMPLATE_COUNT + MADE_COUNT);
    let fixture = reference.value.get("fixture").unwrap();
    assert_eq!(
        fixture.get("rng_seed"),
        Some(&number(i64::from(FIXTURE_SEED)))
    );
    assert_eq!(
        fixture.get("flavor_seed"),
        Some(&number(i64::from(FLAVOR_SEED)))
    );
    let cases = reference.value.get("cases").unwrap().as_array().unwrap();
    let (templates, made) = cases.split_at(TEMPLATE_COUNT);
    assert!(made
        .iter()
        .all(|case| case.get("source").and_then(JsonValue::as_str) == Some("made")));
    let actual = candidate(fixture.get("class").and_then(JsonValue::as_str).unwrap());
    assert_eq!(actual.len(), templates.len());
    if let Some(difference) = json_difference_ordered_with(
        &JsonValue::Array(templates.to_vec()),
        &JsonValue::Array(actual),
        "$.cases",
        &|_| false,
    ) {
        panic!("vec-power static templates: {difference}");
    }
}

#[test]
fn value_uses_known_properties_and_rounded_charges_and_power_can_log() {
    let user = TempDir::new("object-power-valuation");
    let (mut data, _) = load_fixture(&user);
    let body_id = data.bodies.head.expect("initialized body table");
    let player = Player {
        body: data.bodies.bodies[body_id.0].clone(),
        ..Player::default()
    };
    let ring = data
        .object_kinds
        .records
        .iter_mut()
        .find(|kind| kind.tval == TV_RING)
        .unwrap();
    ring.aware = false;
    let known = Object {
        kind: Some(ObjectKindId(ring.kidx)),
        number: 1,
        tval: TV_RING as u8,
        sval: ring.sval as u8,
        to_d: 5,
        ..Object::default()
    };
    let mut actual = Object::default();
    angband::obj::pile::object_copy(&mut actual, &known);
    actual.to_d = 25;
    let known_price = object_value_real(&data, &player, &known, 2);
    assert_ne!(known_price, object_value_real(&data, &player, &actual, 2));
    assert_eq!(
        object_value(&data, &player, &actual, Some(&known), 2),
        known_price
    );
    assert_eq!(object_value(&data, &player, &actual, None, 2), 90);

    let wand = data
        .object_kinds
        .records
        .iter_mut()
        .find(|kind| kind.tval == TV_WAND && kind.cost > 0)
        .unwrap();
    wand.aware = true;
    let cost = wand.cost;
    let charged = Object {
        kind: Some(ObjectKindId(wand.kidx)),
        number: 3,
        tval: TV_WAND as u8,
        sval: wand.sval as u8,
        pval: 4,
        ..Object::default()
    };
    assert_eq!(
        object_value(&data, &player, &charged, None, 2),
        cost * 2 + cost * 3 / 20
    );

    let log_path = user.path().join("power.log");
    let name = CString::new(log_path.as_os_str().as_encoded_bytes()).unwrap();
    let mut log = file_open(&mut StdHost, &name, FileMode::Write, FileType::Text).unwrap();
    let observed = object_power(&data, &player, &known, true, Some(&mut log));
    assert_eq!(observed, object_power(&data, &player, &known, false, None));
    assert!(file_close(log));
    let diagnostics = std::fs::read_to_string(log_path).unwrap();
    assert!(diagnostics.contains("power from to_dam"));
    assert!(diagnostics.contains(&format!("FINAL POWER IS {observed}\n")));
}
