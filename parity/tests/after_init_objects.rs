//! Check the second startup boundary and the captured object seed cases.

mod common;
#[allow(dead_code)] // The standalone data-dump suite also canonicalizes JSON fields.
#[path = "common/m3_data_dump/mod.rs"]
mod data_dump;
#[allow(dead_code)] // The shared module also drives the made-object vectors.
#[path = "common/m5_object_vectors.rs"]
mod object_vectors;

use angband::base::util::Log;
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::list::options::OPT_BIRTH_RANDARTS;
use angband::obj::knowledge::{max_runes, rune_name, rune_note, rune_set_note, rune_variety};
use angband::obj::make::make_fake_artifact;
use angband::obj::randart::generate_random_artifacts;
use angband::obj::tval::tval_sval_count;
use angband::obj::types::Object;
use angband::obj::util::flavor_init;
use angband::types::state::{EventBus, Paths, Rng};
use angband_parity::diff::{json_difference_ordered_with, json_difference_with, Difference};
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, DataFile, DataKind, VectorFile};
use common::cave_capture::{number, object, text};
use common::{repository_root, TempDir};
use object_vectors::{fixture_player, fixture_rng, object_snapshot, FIXTURE_SEED, FLAVOR_SEED};
use std::ffi::CString;

const LOADED_OBJECT_TABLES: &[&str] = &[
    "object_bases",
    "slays",
    "brands",
    "curses",
    "objects",
    "activations",
    "egos",
    "artifacts",
    "artifact_upkeeps",
    "object_properties",
    "chest_traps",
    "flavors",
    "object_kind_singletons",
];
const ARTIFACT_VECTOR_ROWS: usize = 278;

struct QuietLog;
impl Log for QuietLog {}

fn paths(user: &TempDir) -> Paths {
    Paths {
        gamedata: CString::new(
            repository_root()
                .join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    }
}

fn after_init() -> DataFile {
    let kind = DataKind::AfterInit;
    let path = repository_root()
        .join("parity/reference/data")
        .join(kind.filename());
    let reference = DataFile::load(kind, &path).expect("the pinned after-init dump");
    assert_eq!(
        build_engine_pin(&reference.records[0]).unwrap(),
        angband::ENGINE_PIN
    );
    reference
}

fn is_record(row: &JsonValue, kind: &str) -> bool {
    row.get("record").and_then(JsonValue::as_str) == Some(kind)
}

fn table_name(row: &JsonValue) -> &str {
    row.get("table")
        .and_then(JsonValue::as_str)
        .unwrap_or_default()
}

fn compare_loaded_object_tables(reference: &DataFile, data: &GameData, state: &GameState) {
    let selected = |row: &JsonValue| LOADED_OBJECT_TABLES.contains(&table_name(row));
    let expected: Vec<_> = reference
        .records
        .iter()
        .filter(|row| selected(row))
        .collect();
    let actual: Vec<_> = data_dump::tables(data, state)
        .into_iter()
        .filter(selected)
        .collect();
    assert_eq!(expected.len(), 1_440 + LOADED_OBJECT_TABLES.len());
    assert_eq!(actual.len(), expected.len());
    assert!(actual
        .iter()
        .filter(|row| is_record(row, "table"))
        .map(table_name)
        .eq(LOADED_OBJECT_TABLES.iter().copied()));
    for (expected, actual) in expected.into_iter().zip(&actual) {
        let table = table_name(actual);
        let path = actual.get("index").map_or_else(
            || format!("{table}.summary"),
            |index| format!("{table}[{}]", index.to_compact_string()),
        );
        if let Some(diff) = json_difference_with(expected, actual, &path, &|_| false) {
            panic!("after-init object table differs at {}", diff.field);
        }
    }
}

// The full allocation, currency, and ignore comparisons run in the focused
// after_init_* targets. Check the entire M3 deferred object inventory here.
fn compare_m5_summaries(reference: &DataFile, data: &GameData, state: &GameState) {
    let weights = &state.kind_allocations;
    let tables = [
        ("runes", max_runes(state) as usize),
        ("alloc_ego_table", state.ego_allocations.len()),
        ("money_type", tval_sval_count(data, Some(c"gold")) as usize),
        (
            "obj_alloc",
            weights.iter().map(|row| row.normal.cumulative.len()).sum(),
        ),
        (
            "obj_alloc_great",
            weights.iter().map(|row| row.good.cumulative.len()).sum(),
        ),
        (
            "obj_total_tval",
            weights.iter().map(|row| row.normal.tval_totals.len()).sum(),
        ),
        (
            "obj_total_tval_great",
            weights.iter().map(|row| row.good.tval_totals.len()).sum(),
        ),
        (
            "ego_ignore",
            state.ignore_policy.ego_ignores.as_flattened().len(),
        ),
        ("ignore_level", state.ignore_policy.quality_levels.len()),
    ];
    let expected: Vec<_> = reference
        .records
        .iter()
        .filter(|row| {
            is_record(row, "table") && tables.iter().any(|&(name, _)| name == table_name(row))
        })
        .collect();
    assert_eq!(expected.len(), tables.len());
    assert_eq!(
        tables.iter().map(|&(_, count)| count).sum::<usize>(),
        93_453
    );
    for (row, (name, count)) in expected.into_iter().zip(tables) {
        assert_eq!(table_name(row), name, "after-init table order");
        assert_eq!(
            row.get("count"),
            Some(&number(count as i64)),
            "after-init {name} row count"
        );
    }
}

// engine/frontend/dump_data.c:dump_runes:2946-2961. The capture's `index`
// is the catalog ordinal. Its representative property index lives on Rune.
fn rune_difference(reference: &DataFile, state: &GameState) -> Option<Difference> {
    let rows: Vec<_> = reference
        .records
        .iter()
        .filter(|row| table_name(row) == "runes" && is_record(row, "entry"))
        .collect();
    assert_eq!(max_runes(state), 99);
    assert_eq!(rows.len(), 99);
    rows.into_iter().enumerate().find_map(|(index, expected)| {
        let name = rune_name(state, index).expect("a loaded rune name");
        let actual = object(vec![
            ("record", text("entry")),
            ("table", text("runes")),
            ("index", number(index as i64)),
            (
                "fields",
                object(vec![
                    ("variety", number(rune_variety(state, index) as i64)),
                    ("index", number(index as i64)),
                    ("note", number(rune_note(state, index) as i64)),
                    (
                        "name",
                        text(name.to_str().expect("UTF-8 in the pinned data")),
                    ),
                ]),
            ),
        ]);
        json_difference_ordered_with(expected, &actual, &format!("runes[{index}]"), &|_| false).map(
            |mut diff| {
                diff.context = "after-init".to_owned();
                diff
            },
        )
    })
}

fn compare_runes(reference: &DataFile, state: &GameState) {
    if let Some(diff) = rune_difference(reference, state) {
        panic!("after-init rune table differs at {}", diff.field);
    }
}

#[test]
fn loaded_object_tables_match_and_report_a_changed_rune_field() {
    let user = TempDir::new("after-init-objects");
    let paths = paths(&user);
    let reference = after_init();
    for flavor in [1, 17, 314_159] {
        let (data, mut state) =
            GameData::load(&paths, GameSeeds { flavor, randart: 0 }).expect("pinned data");
        assert_eq!((state.seed_flavor, state.seed_randart), (flavor, 0));
        compare_loaded_object_tables(&reference, &data, &state);
        compare_m5_summaries(&reference, &data, &state);
        compare_runes(&reference, &state);

        rune_set_note(&mut state, 4, Some(c"test inscription"));
        let note = rune_note(&state, 4);
        assert_ne!(note, 0);
        assert_eq!(
            rune_difference(&reference, &state),
            Some(Difference::new(
                "after-init",
                "runes[4].fields.note",
                "0",
                note.to_string(),
            ))
        );
    }
}

fn mix(hash: u64, value: u32) -> u64 {
    (hash ^ u64::from(value)).wrapping_mul(0x100000001b3)
}

// Use the numeric checksums emitted by fixtures/object_flavors.c. The
// color and title descriptors are read through loaded records in memory.
fn flavor_fingerprints(data: &GameData) -> (usize, u64, usize, u64) {
    let (mut kinds, mut flavors) = (0xcbf29ce484222325, 0xcbf29ce484222325);
    let mut assigned = 0;
    for kind in &data.object_kinds.records {
        let flavor = kind
            .flavor
            .map(|id| data.flavors.records[id.0 as usize].fidx);
        assigned += usize::from(flavor.is_some());
        for value in [kind.kidx, flavor.unwrap_or(u32::MAX), u32::from(kind.aware)] {
            kinds = mix(kinds, value);
        }
    }
    let listed = std::iter::successors(data.flavors.head, |id| {
        data.flavors.records[id.0 as usize].next
    })
    .take(data.flavors.records.len() + 1)
    .inspect(|id| {
        let flavor = &data.flavors.records[id.0 as usize];
        for value in [flavor.fidx, u32::from(flavor.tval), u32::from(flavor.sval)] {
            flavors = mix(flavors, value);
        }
        if let Some(text) = &flavor.text {
            for &byte in text.as_bytes() {
                flavors = mix(flavors, u32::from(byte));
            }
        }
        flavors = mix(flavors, 0);
    })
    .count();
    (assigned, kinds, listed, flavors)
}

fn compare_seeded_artifact_rows(
    rows: &mut &[JsonValue],
    data: &GameData,
    state: &mut GameState,
    rng: &mut Rng,
    bus: &mut EventBus,
) {
    let seed = state.seed_randart;
    let first_case = ARTIFACT_VECTOR_ROWS - rows.len() + 1;
    let (file_record, remaining) = rows.split_first().expect("randart file metadata row");
    assert_eq!(
        file_record.get("output").and_then(JsonValue::as_str),
        Some("randart.txt")
    );
    assert_eq!(file_record.get("seed"), Some(&number(i64::from(seed))));
    let (numeric, remaining) = remaining.split_at(138);
    *rows = remaining;

    let named = data
        .artifacts
        .records
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, artifact)| artifact.name.is_some());
    assert_eq!(named.clone().count(), numeric.len());
    for (offset, ((id, artifact), expected)) in named.zip(numeric).enumerate() {
        let mut item = Object::default();
        assert!(
            make_fake_artifact(data, rng, &mut state.messages, bus, &mut item, artifact),
            "could not materialize artifact {id} for {seed}"
        );
        let actual = object(vec![
            ("name", text(&format!("case-{}", first_case + offset))),
            ("seed", number(i64::from(seed))),
            ("id", number(id as i64)),
            ("depth", number(i64::from(artifact.level))),
            ("rarity", number(i64::from(artifact.alloc_prob))),
            ("min_depth", number(i64::from(artifact.alloc_min))),
            ("max_depth", number(i64::from(artifact.alloc_max))),
            ("cost", number(i64::from(artifact.cost))),
            ("object", object_snapshot(data, &item)),
        ]);
        let path = format!("artifact seed {seed}, row {id}");
        if let Some(diff) = json_difference_ordered_with(expected, &actual, &path, &|_| false) {
            panic!("{diff}");
        }
    }
}

#[test]
fn seeded_flavors_and_random_artifacts_use_loaded_object_state() {
    let user = TempDir::new("after-init-object-seeds");
    let paths = paths(&user);
    let reference = after_init();
    let capture =
        VectorFile::load(&repository_root().join("parity/reference/objects/vec-randart.json.xz"))
            .unwrap();
    assert_eq!(
        build_engine_pin(&capture.value).unwrap(),
        angband::ENGINE_PIN
    );
    assert_eq!(capture.case_count, ARTIFACT_VECTOR_ROWS);
    let mut rows = capture.value.get("cases").unwrap().as_array().unwrap();
    let class = capture
        .value
        .get("fixture")
        .and_then(|fixture| fixture.get("class"))
        .and_then(JsonValue::as_str)
        .expect("fixture class");
    let mut rng = fixture_rng();
    let fixed_one = (229, 0xba36d833df42388e, 302, 0xb248cc2cd422dfb8);
    let randomized_one = (229, 0xcb7ebc4b8d958f8b, 302, 0x958ba77d18751a2a);
    let cases = [
        (
            FLAVOR_SEED,
            0,
            (229, 0x57578cfe72915f29, 302, 0x3a6bab0e75d9f1e6),
            894_404_518,
        ),
        (1, 0, fixed_one, 3_938_869_097),
        (1, 1, randomized_one, 3_938_869_097),
        (1, FIXTURE_SEED, randomized_one, 3_938_869_097),
    ];
    for (flavor, randart, expected_flavors, quick_checkpoint) in cases {
        let (mut data, mut state) =
            GameData::load(&paths, GameSeeds { flavor, randart }).expect("pinned data");
        assert_eq!((state.seed_flavor, state.seed_randart), (flavor, randart));
        let mut player = fixture_player(&data, class);
        player.opts.opt[OPT_BIRTH_RANDARTS as usize] = randart != 0;
        let mut bus = EventBus::default();
        let complex = (rng.state, rng.state_i);
        if randart != 0 {
            generate_random_artifacts(
                &mut data,
                &player,
                &mut rng,
                &mut state.messages,
                &mut bus,
                state.seed_randart,
            )
            .unwrap_or_else(|| panic!("generation failed for seed {randart}"));
        }

        // The birth path generates artifacts before assigning flavors. Use
        // its calls directly on the loaded fixture without running birth.
        state.turn = 1;
        flavor_init(
            &paths,
            &mut data,
            &player,
            &mut rng,
            &mut state,
            &mut QuietLog,
        );
        assert_eq!(
            flavor_fingerprints(&data),
            expected_flavors,
            "flavor {flavor}, randart {randart}"
        );
        assert_eq!(
            rng.rand_value, quick_checkpoint,
            "flavor {flavor}, randart {randart}"
        );
        assert!(!rng.rand_quick);
        assert_eq!((rng.state, rng.state_i), complex);
        compare_m5_summaries(&reference, &data, &state);
        compare_runes(&reference, &state);
        if randart != 0 {
            compare_seeded_artifact_rows(&mut rows, &data, &mut state, &mut rng, &mut bus);
        }
    }
    assert!(rows.is_empty());
}
