mod common;

use angband_parity::json::JsonValue;
use angband_parity::reference::{
    json_lines_bytes, load_artifact, read_bytes, relative_files, DataFile, DataKind, KeyValues,
    ReferenceArtifact, VectorFile,
};
use angband_parity::save::SaveFile;
use angband_parity::transcript::TranscriptCase;
use angband_parity::{Check, CheckOutcome, Repository};
use common::repository_root;

#[test]
fn every_committed_artifact_loads_and_structured_values_round_trip() {
    let root = repository_root();
    let mut total = 0;
    for base in ["parity/reference", "harness/reference"] {
        let directory = root.join(base);
        let files = relative_files(&directory).unwrap();
        assert!(!files.is_empty(), "no references beneath {base}");
        for relative in files {
            let path = directory.join(&relative);
            let raw = read_bytes(&path).unwrap();
            let artifact =
                load_artifact(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            match artifact {
                ReferenceArtifact::Json(value) => {
                    let encoded = value.to_compact_string();
                    assert_eq!(
                        JsonValue::parse(&encoded).unwrap(),
                        value,
                        "{}",
                        path.display()
                    );
                }
                ReferenceArtifact::JsonLines(records) => {
                    let encoded = json_lines_bytes(&records);
                    let reparsed = angband_parity::reference::parse_json_lines(
                        std::str::from_utf8(&encoded).unwrap(),
                    )
                    .unwrap();
                    assert_eq!(reparsed, records, "{}", path.display());
                }
                ReferenceArtifact::KeyValues(values) => {
                    let encoded = values.to_bytes();
                    let reparsed =
                        KeyValues::parse(std::str::from_utf8(&encoded).unwrap()).unwrap();
                    assert_eq!(reparsed, values, "{}", path.display());
                }
                ReferenceArtifact::Text(text) => {
                    assert_eq!(text.as_bytes(), raw, "{}", path.display())
                }
                ReferenceArtifact::Binary(bytes) => assert_eq!(bytes, raw, "{}", path.display()),
            }
            total += 1;
        }
    }
    // Exact inventory: 16 parity references plus 735 T1.8 artifacts after
    // T2.14 removed the two time/uid-dependent death scores. The same loop
    // visits every remaining file, so neither an omission nor an extra passes.
    assert_eq!(total, 751, "unexpected reference artifact inventory");
}

#[test]
fn every_z_vector_and_initialized_data_dump_has_its_typed_schema() {
    let root = repository_root().join("parity/reference");
    let expected_vectors = [
        "bitflag",
        "color",
        "dice",
        "expr",
        "form",
        "message",
        "quark",
        "queue",
        "rng",
        "textblock",
        "util",
    ];
    let mut engine_pin = None;
    let mut total_cases = 0;
    for name in expected_vectors {
        let vector = VectorFile::load(&root.join("z").join(format!("{name}.json"))).unwrap();
        assert_eq!(vector.name, format!("vec-{name}"));
        assert!(vector.case_count > 0);
        total_cases += vector.case_count;
        let build = vector.value.get("build").unwrap();
        let pin = build.get("engine_upstream").unwrap().as_str().unwrap();
        assert_eq!(pin.len(), 40);
        if let Some(expected) = &engine_pin {
            assert_eq!(pin, expected);
        } else {
            engine_pin = Some(pin.to_owned());
        }
        let encoded = vector.to_bytes();
        let reparsed = VectorFile::from_value(
            JsonValue::parse(std::str::from_utf8(&encoded).unwrap()).unwrap(),
        )
        .unwrap();
        assert_eq!(reparsed, vector);
    }
    assert_eq!(total_cases, 149);
    for kind in DataKind::ALL {
        let dump = DataFile::load(kind, &root.join("data").join(kind.filename())).unwrap();
        assert!(!dump.records.is_empty());
        if let Some(header) = dump.records.first() {
            if let Some(build) = header.get("build") {
                assert_eq!(
                    build.get("engine_upstream").unwrap().as_str().unwrap(),
                    engine_pin.as_deref().unwrap()
                );
            }
        }
    }
}

#[test]
fn streaming_data_check_compares_all_200609_records() {
    let root = repository_root();
    let repository = Repository::new(&root);
    let outcome = repository
        .check(
            &Check::Data(None),
            Some(&root.join("parity/reference/data")),
        )
        .unwrap();
    match outcome {
        CheckOutcome::Match(summary) => {
            assert_eq!(summary, "data all: 200609 records")
        }
        CheckOutcome::Different(difference) => panic!("unexpected difference: {difference}"),
    }
}

#[test]
fn all_27_saved_games_have_valid_block_structure_and_checksums() {
    let root = repository_root().join("harness/reference");
    let expected_blocks = [
        "description",
        "rng",
        "options",
        "messages",
        "monster memory",
        "object memory",
        "quests",
        "player",
        "ignore",
        "misc",
        "artifacts",
        "player hp",
        "player spells",
        "gear",
        "stores",
        "dungeon",
        "objects",
        "monsters",
        "traps",
        "chunks",
        "history",
    ];
    let mut saves = 0;
    for relative in relative_files(&root).unwrap() {
        if relative
            .parent()
            .and_then(|path| path.file_name())
            .is_none_or(|name| name != "save")
        {
            continue;
        }
        let save = SaveFile::load(&root.join(&relative)).unwrap();
        assert_eq!(save.blocks.len(), 21, "{}", relative.display());
        for (block, expected) in save.blocks.iter().zip(expected_blocks) {
            assert_eq!(block.name, expected, "{}", relative.display());
            assert_eq!(block.version, 1);
        }
        saves += 1;
    }
    assert_eq!(saves, 27);
}

#[test]
fn all_52_reference_cases_have_consistent_logs_options_and_identity() {
    let root = repository_root().join("harness/reference");
    let mut cases = 0;
    for suite in ["upstream", "scenarios", "smoke"] {
        let suite_root = root.join(suite);
        let mut entries = std::fs::read_dir(&suite_root)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            if !entry.file_type().unwrap().is_dir() {
                continue;
            }
            let path = entry.path();
            let case = TranscriptCase::load(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            let manifest = case.reference.as_ref().unwrap();
            assert_eq!(manifest.require("suite").unwrap(), suite);
            assert_eq!(
                manifest.require("engine_upstream").unwrap(),
                case.build.require("engine_upstream").unwrap()
            );
            assert_eq!(
                manifest.require("case").unwrap(),
                entry.file_name().to_str().unwrap().to_owned()
            );
            assert!(case
                .summary
                .value
                .get("game_options")
                .unwrap()
                .as_object()
                .is_some());
            cases += 1;
        }
    }
    assert_eq!(cases, 52);
}
