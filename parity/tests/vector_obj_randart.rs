//! Compare complete random-artifact files, numeric rows and descriptions with pinned C.

mod common;
#[allow(dead_code)] // The shared module also drives the made-object vectors.
#[path = "common/m5_object_vectors.rs"]
mod m5_object_vectors;

use angband::base::color::Colors;
use angband::base::file::{file_close, file_open, FileMode, FileType, StdHost};
use angband::base::util::TextHooks;
use angband::obj::make::make_fake_artifact;
use angband::obj::randart::{generate_random_artifacts, write_randart_file};
use angband::obj::tval::tval_find_name;
use angband::obj::types::Object;
use angband::types::state::EventBus;
use angband_parity::diff::json_difference_ordered_with;
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};
use angband_parity::trace::decode_hex;
use angband_parity::transcript::sha256_hex;
use common::cave_capture::{number, object, text};
use common::{repository_root, TempDir};
use m5_object_vectors::{
    fixture_player, fixture_rng, load_fixture, object_snapshot, FIXTURE_SEED, FLAVOR_SEED,
};
use std::ffi::CString;
use std::fs;

// engine/frontend/vec_obj.c:capture_randart:496-530.
#[test]
fn seeded_artifacts_match_every_numeric_row() {
    let path = repository_root().join("parity/reference/objects/vec-randart.json.xz");
    let reference = VectorFile::load(&path).expect("the pinned artifact generation vector");
    assert_eq!(
        build_engine_pin(&reference.value).unwrap(),
        angband::ENGINE_PIN
    );
    assert_eq!(reference.case_count, 278);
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
    let class = fixture
        .get("class")
        .and_then(JsonValue::as_str)
        .expect("fixture class");
    let expected = reference.value.get("cases").unwrap().as_array().unwrap();
    let user = TempDir::new("random-artifact-vector");
    let (mut data, mut state) = load_fixture(&user);
    let templates = data.artifacts.records.clone();
    let player = fixture_player(&data, class);
    let mut rng = fixture_rng();
    let mut bus = EventBus::default();
    let mut index = 0;
    let mut descriptions = include_str!("fixtures/randart-description-bytes.tsv").lines();
    assert_eq!(descriptions.next(), Some("seed\tid\tdescription"));
    // Pinned C after the generated set's final power pass.
    for (seed, quick_checkpoint) in [(1, 3_090_475_512), (FIXTURE_SEED, 1_714_057_919)] {
        data.artifacts.records.clone_from(&templates);
        let complex = (rng.state, rng.state_i);
        generate_random_artifacts(
            &mut data,
            &player,
            &mut rng,
            &mut state.messages,
            &mut bus,
            seed,
        )
        .unwrap_or_else(|| panic!("generation failed for seed {seed}"));

        // Compare both the size and digest of the C writer's complete file.
        assert_eq!(
            expected[index].get("output").and_then(JsonValue::as_str),
            Some("randart.txt")
        );
        assert_eq!(expected[index].get("seed"), Some(&number(i64::from(seed))));
        let path = user.path().join(format!("randart-{seed}.txt"));
        let filename = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
        let mut file = file_open(&mut StdHost, &filename, FileMode::Write, FileType::Text)
            .expect("open randart output");
        write_randart_file(
            &mut file,
            &data,
            &mut state.messages,
            &mut bus,
            &Colors::default(),
            &TextHooks::default(),
            seed,
        )
        .expect("generated artifacts have valid catalogue links");
        assert!(file_close(file), "close randart output for seed {seed}");
        let contents = fs::read(path).expect("read randart output");
        assert_eq!(
            expected[index].get("bytes"),
            Some(&number(contents.len() as i64)),
            "randart file size for seed {seed}"
        );
        let digest = sha256_hex(&contents);
        assert_eq!(
            expected[index].get("sha256").and_then(JsonValue::as_str),
            Some(digest.as_str()),
            "randart file digest for seed {seed}"
        );
        assert!(!rng.rand_quick);
        assert_eq!(rng.rand_value, quick_checkpoint, "seed {seed}");
        assert_eq!((rng.state, rng.state_i), complex);
        index += 1;
        let start = index;
        let mut generated_descriptions = 0;
        for (id, artifact) in data.artifacts.records.iter().enumerate().skip(1) {
            if artifact.name.is_none() {
                continue;
            }
            let row = descriptions
                .next()
                .expect("pinned artifact description row");
            let mut columns = row.split('\t');
            assert_eq!(columns.next().unwrap().parse::<u32>().unwrap(), seed);
            assert_eq!(columns.next().unwrap().parse::<usize>().unwrap(), id);
            let expected_description = columns.next().unwrap();
            assert_eq!(columns.next(), None);
            if artifact.name == templates[id].name {
                assert_eq!(expected_description, "retained");
                assert!(
                    artifact.text == templates[id].text,
                    "retained artifact {id}"
                );
            } else {
                let category = tval_find_name(artifact.tval).expect("generated category");
                let prefix = format!("Random {} of power ", category.to_string_lossy());
                let description = artifact
                    .text
                    .as_deref()
                    .expect("generated artifact description");
                let expected_bytes = decode_hex(
                    expected_description
                        .strip_prefix("hex:")
                        .expect("pinned generated description bytes"),
                )
                .expect("valid hex description");
                assert_eq!(
                    description.to_bytes(),
                    expected_bytes,
                    "description bytes for seed {seed}, artifact {id}"
                );
                let power: i32 = description
                    .to_str()
                    .expect("UTF-8 description")
                    .strip_prefix(&prefix)
                    .expect("description uses the final category")
                    .parse()
                    .expect("description contains numeric power");
                assert!(power > 0);
                assert_eq!(
                    artifact.alloc_max,
                    (power * 3 / 5)
                        .min(127)
                        .max((artifact.alloc_min * 2).min(127)),
                    "description uses the allocation power for seed {seed}, artifact {id}"
                );
                generated_descriptions += 1;
            }
            let mut item = Object::default();
            assert!(
                make_fake_artifact(
                    &data,
                    &mut rng,
                    &mut state.messages,
                    &mut bus,
                    &mut item,
                    artifact
                ),
                "could not materialize artifact {id} for {seed}"
            );
            let actual = object(vec![
                ("name", text(&format!("case-{index}"))),
                ("seed", number(i64::from(seed))),
                ("id", number(id as i64)),
                ("depth", number(i64::from(artifact.level))),
                ("rarity", number(i64::from(artifact.alloc_prob))),
                ("min_depth", number(i64::from(artifact.alloc_min))),
                ("max_depth", number(i64::from(artifact.alloc_max))),
                ("cost", number(i64::from(artifact.cost))),
                ("object", object_snapshot(&data, &item)),
            ]);
            let path = format!("$.cases[{index}]");
            if let Some(diff) =
                json_difference_ordered_with(&expected[index], &actual, &path, &|_| false)
            {
                panic!("seed {seed}, artifact {id}: {diff}");
            }
            index += 1;
        }
        assert_eq!(generated_descriptions, 135, "seed {seed}");
        assert_eq!(index - start, 138);
    }
    assert_eq!(index, expected.len());
    assert_eq!(descriptions.next(), None);
}
