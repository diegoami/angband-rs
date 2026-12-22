//! The functions of `cave.c` that T4.2 ports, against the oracle's cave vectors
//! (`engine/frontend/vec_cave.c`): every `next_grid` of `vec-cave`, the two
//! feature lookups of its feature cases, the monster slots of its chunk case,
//! `motion_dir` in `vec-distance` and the `scatter` case that needs neither
//! line of sight nor distance in `vec-scatter`.
//!
//! This is a field-level check of what this task fills. The other fields are
//! T4.3's and T4.4's, whose complete producers (`vector_cave*.rs`) compare
//! every value.

mod common;

use angband::base::rand::Rng;
use angband::base::util::Log;
use angband::cave::{
    cave_find_decoy, cave_monster, cave_monster_count, cave_monster_max, cave_new,
    get_feat_code_name, lookup_feat, lookup_feat_code, motion_dir, next_grid, scatter, scatter_ext,
};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::types::misc::Loc;
use angband::types::state::{GameState, Paths};
use angband_parity::json::JsonValue;
use angband_parity::reference::VectorFile;
use common::repository_root;
use std::ffi::CString;
use std::path::Path;

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

struct TestLog;
impl Log for TestLog {}

fn vector(name: &str) -> VectorFile {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("reference/cave")
        .join(format!("vec-{name}.json"));
    let vector = VectorFile::load(&path).unwrap();
    assert_eq!(vector.name, format!("vec-{name}"));
    assert_eq!(
        angband_parity::reference::build_engine_pin(&vector.value).unwrap(),
        PIN
    );
    vector
}

fn cases(vector: &VectorFile) -> &[JsonValue] {
    vector.value.get("cases").unwrap().as_array().unwrap()
}

fn field<'a>(case: &'a JsonValue, name: &str) -> &'a JsonValue {
    case.get(name).unwrap_or_else(|| panic!("no field {name}"))
}

fn number(case: &JsonValue, name: &str) -> i64 {
    match field(case, name) {
        JsonValue::Number(value) => value.parse().unwrap(),
        other => panic!("{name} is not a number: {other:?}"),
    }
}

fn boolean(case: &JsonValue, name: &str) -> bool {
    match field(case, name) {
        JsonValue::Bool(value) => *value,
        other => panic!("{name} is not a boolean: {other:?}"),
    }
}

fn grid(value: &JsonValue) -> Loc {
    let pair = value.as_array().unwrap();
    let coordinate = |value: &JsonValue| match value {
        JsonValue::Number(value) => value.parse().unwrap(),
        other => panic!("a grid coordinate is not a number: {other:?}"),
    };
    Loc {
        x: coordinate(&pair[0]),
        y: coordinate(&pair[1]),
    }
}

fn name_of(case: &JsonValue) -> &str {
    case.get("name").unwrap().as_str().unwrap()
}

fn game_data() -> GameData {
    let root = repository_root();
    let user = std::env::temp_dir().join("angband-parity-cave-chunk-user");
    std::fs::create_dir_all(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, state) = GameData::load(
        &paths,
        GameSeeds {
            flavor: 1,
            randart: 0,
        },
    )
    .expect("data initialization");
    assert_eq!(state.chunks.len(), 0);
    data
}

#[test]
fn next_grid_matches_every_grid_of_the_recorded_cave_vector() {
    let data = game_data();
    let mut state = GameState::default();
    // The fixture's chunk: 27 by 11 (engine/frontend/vec_cave.c:32-37).
    let chunk = cave_new(&data, &mut state, 11, 27).unwrap();
    let chunk = state.chunk(chunk).unwrap();
    assert_eq!((chunk.height, chunk.width), (11, 27));
    let vector = vector("cave");
    let (width, height) = (
        number(vector.value.get("fixture").unwrap(), "width"),
        number(vector.value.get("fixture").unwrap(), "height"),
    );
    assert_eq!(
        (i64::from(chunk.width), i64::from(chunk.height)),
        (width, height)
    );

    let mut squares = 0;
    for case in cases(&vector) {
        let name = name_of(case);
        let Some(rest) = name.strip_prefix("square-") else {
            continue;
        };
        let (x, y): (i32, i32) = rest
            .split_once('-')
            .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))
            .unwrap();
        let at = grid(field(case, "grid"));
        assert_eq!(at, Loc { x, y }, "{name}");
        let expected = field(case, "next_grid").as_array().unwrap();
        assert_eq!(expected.len(), 9, "{name}");
        for (index, expected) in expected.iter().enumerate() {
            assert_eq!(
                next_grid(at, index as i32 + 1),
                grid(expected),
                "{name}: dir {}",
                index + 1
            );
        }
        squares += 1;
    }
    assert_eq!(squares, width * height);
}

#[test]
fn the_feature_lookups_match_every_feature_case() {
    let data = game_data();
    let mut log = TestLog;
    let vector = vector("cave");
    let mut features = 0;
    for case in cases(&vector) {
        let name = name_of(case);
        let Some(rest) = name.strip_prefix("feature-") else {
            continue;
        };
        let feat: i32 = rest.parse().unwrap();
        assert_eq!(number(case, "feature"), i64::from(feat));
        let code = get_feat_code_name(feat);
        assert_eq!(
            i64::from(lookup_feat_code(code)),
            number(case, "lookup_code"),
            "{name}"
        );
        let feature_name = data.features[feat as usize].name.as_deref();
        assert_eq!(
            i64::from(lookup_feat(&data.features, &mut log, feature_name).unwrap()),
            number(case, "lookup_name"),
            "{name}"
        );
        features += 1;
    }
    assert_eq!(features, angband::list::terrain::FEAT_COUNT);
}

#[test]
fn the_monster_slots_of_the_chunk_case_match() {
    let data = game_data();
    let mut state = GameState::default();
    let c = cave_new(&data, &mut state, 11, 27).unwrap();
    let chunk = state.chunk(c).unwrap();
    let vector = vector("cave");
    let case = cases(&vector)
        .iter()
        .find(|case| name_of(case) == "chunk")
        .unwrap();
    assert_eq!(
        i64::from(cave_monster_count(chunk)),
        number(case, "monster_count")
    );
    assert_eq!(
        i64::from(cave_monster_max(chunk)),
        number(case, "monster_max")
    );
    assert_eq!(
        cave_monster(chunk, 1).is_some(),
        boolean(case, "has_first_monster")
    );
    // The fixture stores the decoy's grid in the chunk (vec_cave.c:225).
    let decoy = grid(field(case, "decoy"));
    assert_eq!(cave_find_decoy(chunk), Loc::default());
    let chunk = state.chunk_mut(c).unwrap();
    chunk.decoy = decoy;
    assert_eq!(cave_find_decoy(chunk), decoy);
}

#[test]
fn motion_dir_matches_every_pair_of_the_distance_vector() {
    let vector = vector("distance");
    let mut pairs = 0;
    for case in cases(&vector) {
        let (from, to) = (grid(field(case, "from")), grid(field(case, "to")));
        assert_eq!(
            i64::from(motion_dir(from, to)),
            number(case, "motion_dir"),
            "{}",
            name_of(case)
        );
        pairs += 1;
    }
    assert_eq!(pairs, 10);
}

#[test]
fn scatter_without_los_or_distance_matches_the_zero_radius_case() {
    let data = game_data();
    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 11, 27).unwrap();
    let chunk = state.chunk(chunk).unwrap();
    let vector = vector("scatter");
    let case = cases(&vector)
        .iter()
        .find(|case| name_of(case) == "zero-radius")
        .unwrap();
    assert!(!boolean(case, "need_los") && !boolean(case, "floors_only"));
    let seed = number(case, "seed") as u32;
    let origin = grid(field(case, "from"));
    let radius = number(case, "radius") as i32;
    let mut rng = Rng::default();
    rng.rand_quick = true;
    rng.rand_value = seed;
    let mut single = Loc { x: -1, y: -1 };
    scatter(&data, &mut rng, chunk, &mut single, origin, radius, false);
    assert_eq!(single, grid(field(case, "scatter")));
    assert_eq!(
        u64::from(rng.rand_value),
        number(case, "after_scatter") as u64
    );

    rng.rand_value = seed;
    let requested = number(case, "requested") as usize;
    let mut places = vec![Loc { x: -1, y: -1 }; requested];
    let count = scatter_ext(
        &data,
        &mut rng,
        chunk,
        &mut places,
        requested as i32,
        origin,
        radius,
        false,
        None,
    );
    let expected = field(case, "scatter_ext").as_array().unwrap();
    assert_eq!(count as usize, expected.len());
    for (found, expected) in places[..count as usize].iter().zip(expected) {
        assert_eq!(*found, grid(expected));
    }
    assert_eq!(
        u64::from(rng.rand_value),
        number(case, "after_scatter_ext") as u64
    );
}
