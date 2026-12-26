//! Compare the Rust template sweep with the pinned `vec-flags` capture.

mod common;

use angband::base::bitflag::{flag_next, FLAG_END, FLAG_START};
use angband::base::rand::{rand_state_init, Rng};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::obj::make::{ego_apply_magic, make_fake_artifact, object_prep};
use angband::obj::pile::object_copy;
use angband::obj::types::{EgoItemId, Object, OBJ_NOTICE_ASSESSED, OF_SIZE};
use angband::obj::util::{object_flags, object_flags_known};
use angband::types::misc::{Aspect, Bitflag};
use angband::types::state::{EventBus, Paths};
use angband_parity::diff::json_difference_ordered_with;
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile, VECTOR_FORMAT};
use common::cave_capture::{number, object, rust_build, text};
use common::{repository_root, TempDir};
use std::ffi::CString;

// engine/frontend/vec_obj.c:seed_fixture:46-52 and oracle_vec_obj:617-635.
const FIXTURE_SEED: u32 = 23_063;
const FLAVOR_SEED: u32 = 24_301;
const CASE_COUNT: usize = 2_605;

// engine/frontend/vec_obj.c:write_flag_ids:128-139.
fn flag_ids(flags: &[Bitflag; OF_SIZE]) -> JsonValue {
    let mut ids = Vec::new();
    let mut flag = flag_next(flags, OF_SIZE, FLAG_START);
    while flag != FLAG_END {
        ids.push(number(i64::from(flag)));
        flag = flag_next(flags, OF_SIZE, flag + 1);
    }
    JsonValue::Array(ids)
}

// engine/frontend/vec_obj.c:write_indices:141-153.
fn property_ids(entries: &[bool], size: u8) -> JsonValue {
    JsonValue::Array(
        entries
            .iter()
            .take(usize::from(size))
            .enumerate()
            .skip(1)
            .filter(|(_, present)| **present)
            .map(|(index, _)| number(index as i64))
            .collect(),
    )
}

// engine/frontend/vec_obj.c:set_knowledge:316-330.
fn known_record(real: &Object, knowledge: i64) -> Object {
    let mut known = Object::default();
    match knowledge {
        0 => (),
        1 | 2 => {
            known.kind = real.kind;
            known.tval = real.tval;
            known.sval = real.sval;
            known.number = real.number;
        }
        3 => {
            object_copy(&mut known, real);
            known.notice |= OBJ_NOTICE_ASSESSED as Bitflag;
        }
        _ => unreachable!("four fixture knowledge states"),
    }
    known
}

// engine/frontend/vec_obj.c:template_flags:332-362.
fn template_flags(
    cases: &mut Vec<JsonValue>,
    data: &mut GameData,
    source: &str,
    id: usize,
    real: &Object,
) {
    let kind_id = real.kind.expect("a materialized kind");
    let kind_index = kind_id.0 as usize;
    let original_awareness = data.object_kinds.records[kind_index].aware;
    let (brand_max, slay_max) = (data.constants.brand_max, data.constants.slay_max);
    let mut flags = [0; OF_SIZE];
    for knowledge in 0..4 {
        let known = known_record(real, knowledge);
        data.object_kinds.records[kind_index].aware = knowledge >= 2;
        object_flags(Some(real), &mut flags);
        let real_flags = flag_ids(&flags);
        object_flags_known(data, real, Some(&known), &mut flags);
        cases.push(object(vec![
            ("name", text(&format!("case-{}", cases.len()))),
            ("source", text(source)),
            ("id", number(id as i64)),
            ("kind", number(i64::from(kind_id.0))),
            ("knowledge", number(knowledge)),
            ("flags", real_flags),
            ("known_flags", flag_ids(&flags)),
            ("brands", property_ids(&real.brands, brand_max)),
            ("known_brands", property_ids(&known.brands, brand_max)),
            ("slays", property_ids(&real.slays, slay_max)),
            ("known_slays", property_ids(&known.slays, slay_max)),
        ]));
    }
    data.object_kinds.records[kind_index].aware = original_awareness;
}

// engine/frontend/vec_obj.c:unavailable_template:207-210.
fn unavailable_template(cases: &mut Vec<JsonValue>, source: &str, id: usize) {
    cases.push(object(vec![
        ("name", text(&format!("case-{}", cases.len()))),
        ("source", text(source)),
        ("id", number(id as i64)),
        ("available", JsonValue::Bool(false)),
    ]));
}

// engine/frontend/vec_obj.c:templates:212-256 and capture_flags:364-367.
fn candidate() -> VectorFile {
    let root = repository_root();
    let user = TempDir::new("object-flags-vector");
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(
        &paths,
        GameSeeds {
            flavor: FLAVOR_SEED,
            randart: 0,
        },
    )
    .expect("pinned game data");
    let mut bus = EventBus::default();
    let mut rng = Rng::default();
    rng.rand_value = FIXTURE_SEED;
    rand_state_init(&mut rng, FIXTURE_SEED);
    rng.rand_quick = false;

    let mut cases = Vec::with_capacity(CASE_COUNT);
    for id in 1..usize::from(data.constants.k_max) {
        let kind = &data.object_kinds.records[id];
        if kind.name.is_some() {
            let mut real = Object::default();
            object_prep(&data, &mut rng, &mut real, kind, 0, Aspect::AVERAGE);
            template_flags(&mut cases, &mut data, "kind", id, &real);
        }
    }
    let kind_cases = cases.len();
    let mut unavailable_egos = 0;
    for id in 1..usize::from(data.constants.e_max) {
        let ego = &data.egos.records[id];
        if ego.name.is_none() {
            continue;
        }
        let Some(first) = ego.poss_items else {
            unavailable_template(&mut cases, "ego", id);
            unavailable_egos += 1;
            continue;
        };
        let kind = &data.object_kinds.records[data.egos.possible_items[first.0].kidx as usize];
        let mut real = Object::default();
        object_prep(&data, &mut rng, &mut real, kind, 0, Aspect::AVERAGE);
        real.ego = Some(EgoItemId(ego.eidx));
        ego_apply_magic(&data, &mut rng, &mut real, kind.level);
        template_flags(&mut cases, &mut data, "ego", id, &real);
    }
    let ego_cases = cases.len() - kind_cases;
    for id in 1..usize::from(data.constants.a_max) {
        let artifact = &data.artifacts.records[id];
        if artifact.name.is_none() {
            continue;
        }
        let mut real = Object::default();
        if make_fake_artifact(
            &data,
            &mut rng,
            &mut state.messages,
            &mut bus,
            &mut real,
            artifact,
        ) {
            template_flags(&mut cases, &mut data, "artifact", id, &real);
        } else {
            unavailable_template(&mut cases, "artifact", id);
        }
    }
    let artifact_cases = cases.len() - kind_cases - ego_cases;
    assert_eq!(
        (kind_cases, ego_cases, artifact_cases, unavailable_egos),
        (1_632, 421, 552, 1)
    );

    VectorFile::from_value(object(vec![
        ("format", text(VECTOR_FORMAT)),
        ("name", text("vec-flags")),
        ("build", rust_build("object-flags-rust")),
        (
            "fixture",
            object(vec![
                ("boundary", text("after-init")),
                // Fixture header only. These template queries don't read a player class.
                ("class", text("Warrior")),
                ("rng_seed", number(i64::from(FIXTURE_SEED))),
                ("flavor_seed", number(i64::from(FLAVOR_SEED))),
            ]),
        ),
        ("cases", JsonValue::Array(cases)),
    ]))
    .expect("the Rust vector conforms to the vector format")
}

#[test]
fn object_flags_match_the_pinned_template_sweep() {
    let path = repository_root().join("parity/reference/objects/vec-flags.json.xz");
    let reference = VectorFile::load(&path).expect("the pinned flags vector");
    let actual = candidate();
    assert_eq!(reference.case_count, CASE_COUNT);
    assert_eq!(actual.case_count, CASE_COUNT);
    assert_eq!(
        build_engine_pin(&reference.value).unwrap(),
        build_engine_pin(&actual.value).unwrap()
    );
    if let Some(difference) =
        json_difference_ordered_with(&reference.value, &actual.value, "$", &|path| {
            path == "$.build"
        })
    {
        panic!("vec-flags: {difference}");
    }
}
