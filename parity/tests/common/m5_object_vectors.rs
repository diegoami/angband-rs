//! Shared numeric setup and snapshots for the M5 object vectors.

use crate::common::cave_capture::{number, object, text};
use crate::common::{repository_root, TempDir};
use angband::base::bitflag::{flag_next, FLAG_END, FLAG_START};
use angband::base::rand::{rand_state_init, Rng};
use angband::cave::cave_new;
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::list::tvals::TV_CHEST;
use angband::obj::make::make_object;
use angband::obj::power::object_power;
use angband::obj::types::{Object, OF_SIZE};
use angband::player::types::{Player, PlayerClassId};
use angband::types::state::{EventBus, Paths};
use angband_parity::diff::json_difference_ordered_with;
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};
use std::ffi::CString;

pub(super) const FIXTURE_SEED: u32 = 0x5a17;
pub(super) const FLAVOR_SEED: u32 = 0x5eed;
pub(super) const MADE_COUNT: usize = 1_024;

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
pub(super) fn object_snapshot(data: &GameData, obj: &Object) -> JsonValue {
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

pub(super) fn load_fixture(user: &TempDir) -> (GameData, GameState) {
    GameData::load(
        &paths(user),
        GameSeeds {
            flavor: FLAVOR_SEED,
            randart: 0,
        },
    )
    .expect("pinned game data")
}

pub(super) fn fixture_player(data: &GameData, class_name: &str) -> Player {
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
    Player {
        // The vector runs before birth assigns the loaded body's slots.
        r#class: Some(PlayerClassId(class_index as u32)),
        ..Player::default()
    }
}

pub(super) fn fixture_rng() -> Rng {
    let mut rng = Rng::default();
    rng.rand_value = FIXTURE_SEED;
    rand_state_init(&mut rng, FIXTURE_SEED);
    rng.rand_quick = false;
    rng
}

// engine/frontend/vec_obj.c:made_objects:258-289.
pub(super) fn check_made_cases(reference: &VectorFile, offset: usize, with_power: bool) {
    assert_eq!(
        build_engine_pin(&reference.value).unwrap(),
        angband::ENGINE_PIN
    );
    assert_eq!(reference.case_count, offset + MADE_COUNT);
    let fixture = reference.value.get("fixture").expect("vector fixture");
    assert_eq!(
        fixture.get("boundary").and_then(JsonValue::as_str),
        Some("after-init")
    );
    assert_eq!(
        fixture.get("rng_seed"),
        Some(&number(i64::from(FIXTURE_SEED)))
    );
    assert_eq!(
        fixture.get("flavor_seed"),
        Some(&number(i64::from(FLAVOR_SEED)))
    );
    let cases = reference.value.get("cases").unwrap().as_array().unwrap();
    let made = &cases[offset..];
    assert_eq!(made.len(), MADE_COUNT);

    let user = TempDir::new("made-object-vector");
    let (data, mut state) = load_fixture(&user);
    let mut player = fixture_player(
        &data,
        fixture.get("class").and_then(JsonValue::as_str).unwrap(),
    );
    let mut rng = fixture_rng();
    let mut bus = EventBus::default();
    let mut messages = std::mem::take(&mut state.messages);
    let chunk = cave_new(&data, &mut state, 1, 1).expect("fixture chunk");
    let mut index = 0;
    for depth in [0, 10, 35, 75] {
        state.chunk_mut(chunk).unwrap().depth = depth;
        player.depth = depth as i16;
        for quality in 0..4 {
            let good = quality & 1 != 0;
            let great = quality & 2 != 0;
            for attempt in 0..64 {
                let requested_tval = if attempt % 8 == 0 { TV_CHEST } else { 0 };
                let extra_roll = attempt % 2 != 0;
                let mut value = 0;
                let obj = make_object(
                    &data,
                    &player,
                    &mut rng,
                    &mut messages,
                    &mut bus,
                    &mut state,
                    Some(chunk),
                    depth,
                    good,
                    great,
                    extra_roll,
                    Some(&mut value),
                    requested_tval,
                );
                let absolute_index = offset + index;
                if let Some(artifact) = obj.as_ref().and_then(|obj| obj.artifact) {
                    let upkeep = &state.artifact_upkeep[artifact.0 as usize];
                    assert_eq!(upkeep.aidx, artifact.0);
                    assert!(upkeep.created, "created artifact at attempt {index}");
                }
                let mut fields = vec![
                    ("name", text(&format!("case-{absolute_index}"))),
                    ("source", text("made")),
                    ("depth", number(i64::from(depth))),
                    ("attempt", number(i64::from(attempt))),
                    ("good", JsonValue::Bool(good)),
                    ("great", JsonValue::Bool(great)),
                    ("extra_roll", JsonValue::Bool(extra_roll)),
                    ("requested_tval", number(i64::from(requested_tval))),
                    ("value", number(i64::from(value))),
                    (
                        "object",
                        obj.as_ref()
                            .map_or(JsonValue::Null, |obj| object_snapshot(&data, obj)),
                    ),
                ];
                if let Some(obj) = obj.as_ref().filter(|_| with_power) {
                    fields.push((
                        "power",
                        number(i64::from(object_power(&data, &player, obj, false, None))),
                    ));
                }
                fields.push(("rng_index", number(i64::from(rng.state_i))));
                let actual = object(fields);
                let path = format!("$.cases[{absolute_index}]");
                if let Some(difference) =
                    json_difference_ordered_with(&made[index], &actual, &path, &|_| false)
                {
                    panic!(
                        "{} made attempt {index} at depth {depth}, quality {quality}: {difference}",
                        reference.name
                    );
                }
                index += 1;
            }
        }
    }
    assert_eq!(index, made.len());
}
