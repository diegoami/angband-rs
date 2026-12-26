mod common;

use std::path::Path;

use angband_parity::json::JsonValue;
use angband_parity::reference::{
    json_lines_bytes, load_artifact, read_bytes, relative_files, DataFile, DataKind, KeyValues,
    ReferenceArtifact, VectorFile,
};
use angband_parity::save::SaveFile;
use angband_parity::transcript::{sha256_hex, TranscriptCase};
use angband_parity::{Check, CheckOutcome, Repository};
use common::repository_root;

fn assert_pinned_compiler(path: &Path, compiler: Option<&str>, pinned_compiler: &str) {
    assert!(
        compiler.is_some_and(|cc| cc.ends_with(pinned_compiler)),
        "{}: expected pinned compiler {pinned_compiler}, found {compiler:?}",
        path.display()
    );
}

#[test]
fn every_committed_artifact_loads_and_structured_values_round_trip() {
    let root = repository_root();
    let gcc_package = include_str!("../../ci/Dockerfile")
        .lines()
        .find_map(|line| line.strip_prefix("ARG GCC_PACKAGE_VERSION="))
        .expect("CI Dockerfile declares the pinned GCC package");
    let (gcc_version, _) = gcc_package
        .split_once('-')
        .expect("GCC package pin includes the upstream version and revision");
    let pinned_compiler = format!("(Ubuntu {gcc_package}) {gcc_version}");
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
                    if base == "parity/reference" {
                        let compiler = value
                            .get("build")
                            .and_then(|build| build.get("cc"))
                            .and_then(JsonValue::as_str);
                        assert_pinned_compiler(&path, compiler, &pinned_compiler);
                    }
                    let encoded = value.to_compact_string();
                    assert_eq!(
                        JsonValue::parse(&encoded).unwrap(),
                        value,
                        "{}",
                        path.display()
                    );
                }
                ReferenceArtifact::JsonLines(records) => {
                    if let Some(header) = records.first().filter(|_| base == "parity/reference") {
                        let build = header.get("build");
                        let is_data_dump = header.get("format").and_then(JsonValue::as_str)
                            == Some("angband-rs/data-dump@1");
                        if build.is_some() || is_data_dump {
                            let compiler = build
                                .and_then(|build| build.get("cc"))
                                .and_then(JsonValue::as_str);
                            assert_pinned_compiler(&path, compiler, &pinned_compiler);
                        }
                    }
                    let encoded = json_lines_bytes(&records);
                    let reparsed = angband_parity::reference::parse_json_lines(
                        std::str::from_utf8(&encoded).unwrap(),
                    )
                    .unwrap();
                    assert_eq!(reparsed, records, "{}", path.display());
                }
                ReferenceArtifact::KeyValues(values) => {
                    if path.file_name().is_some_and(|name| name == "BUILD_ID") {
                        assert_pinned_compiler(&path, values.get("cc"), &pinned_compiler);
                    }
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
    // T2.14 removed the two time/uid-dependent death scores, The same loop
    // visits every remaining file, so neither an omission nor an extra passes.
    // T2.16 adds the 138 files of the eight smoke-trace cases and the suite's two
    // root files; T2.35 adds the post-textui data dump. T3.1 adds three data vectors.
    // T4.1 adds six cave vectors and their capture script. T5.1 adds six
    // object vectors, a spoiler digest vector, and their capture script. T5.31
    // adds the object-info statistical comparison tape. T5.119 adds damage
    // inputs and T5.129 adds the complete query results. T6.1 adds four
    // character and monster vectors, their capture script, and the fixture guide.
    assert_eq!(total, 917, "unexpected reference artifact inventory");
}

#[test]
fn object_info_samples_cover_every_pinned_statistical_comparison() {
    let suite = include_str!("../../engine/angband/src/tests/object/info.c");
    let pin = include_str!("../../engine/UPSTREAM")
        .lines()
        .find_map(|line| line.strip_prefix("commit="))
        .unwrap();
    let path = repository_root().join("parity/reference/objects/info/object-info.jsonl");
    let ReferenceArtifact::JsonLines(records) = load_artifact(&path).unwrap() else {
        panic!("expected an object-info JSONL tape");
    };
    let (header, cases) = records.split_first().unwrap();
    assert_eq!(
        header.get("format").and_then(JsonValue::as_str),
        Some("angband-rs/object-info-samples@1")
    );
    assert_eq!(
        header.get("suite").and_then(JsonValue::as_str),
        Some("object/info")
    );
    let build = header.get("build").unwrap();
    assert_eq!(
        build.get("engine_upstream").and_then(JsonValue::as_str),
        Some(pin)
    );
    assert_eq!(
        build
            .get("suite_sha256")
            .and_then(JsonValue::as_str)
            .unwrap(),
        sha256_hex(suite.as_bytes())
    );
    assert_eq!(number(header.get("seed").unwrap()), 1);
    assert_eq!(number(header.get("hits_per_sample").unwrap()), 10_000);
    assert_eq!(number(header.get("cases").unwrap()), 142);
    assert_eq!(cases.len(), 142);

    let comparisons = suite.lines().enumerate().filter_map(|(line, text)| {
        text.trim_start()
            .starts_with("check_averages(\"")
            .then_some(line + 1)
    });
    assert!(cases
        .iter()
        .map(|case| number(case.get("line").unwrap()) as usize)
        .eq(comparisons));
    let groups = [
        ("test_melee_weapon_damage_info", 46),
        ("test_launched_weapon_damage_info", 58),
        ("test_thrown_weapon_damage_info", 38),
    ];
    let expected_groups = groups
        .into_iter()
        .flat_map(|(group, count)| std::iter::repeat_n(group, count));
    assert!(cases
        .iter()
        .map(|case| case.get("group").unwrap().as_str().unwrap())
        .eq(expected_groups));
    for case in cases {
        let statistic = |key| {
            let hex = case.get(key).unwrap().as_str().unwrap();
            assert_eq!(hex.len(), 16);
            f64::from_bits(u64::from_str_radix(hex, 16).unwrap())
        };
        let mean = statistic("mean_bits");
        let variance = statistic("variance_bits");
        assert!(mean.is_finite() && mean >= 0.0);
        assert!(variance.is_finite() && variance >= 0.0);
        // The pinned suite's absolute tolerance and five-sigma bound, both
        // applied to the recorded C prediction to validate the tape.
        let prediction = number(case.get("prediction_tenths").unwrap()) as f64;
        let dev = 0.1 * prediction - mean;
        assert!(dev.abs() <= 0.05 || dev * dev <= 5.0 * 5.0 * variance);

        let rng = case.get("rng_after_sample").unwrap();
        assert_eq!(rng.get("quick"), Some(&JsonValue::Bool(false)));
        assert!(u32::try_from(number(rng.get("value").unwrap())).is_ok());
        let words = rng.get("words").and_then(JsonValue::as_array).unwrap();
        assert_eq!(words.len(), 32);
        assert!(number(rng.get("index").unwrap()) < 32);
        assert!(words.iter().all(|word| u32::try_from(number(word)).is_ok()));
    }
}

#[test]
fn object_info_damage_inputs_follow_the_pinned_queries_and_sample_tape() {
    use angband::list::player_timed::TMD_COUNT;
    use angband::obj::types::{ELEM_MAX, OBJ_MOD_MAX};
    use angband::player::types::{SKILL_MAX, STAT_MAX};
    use angband::types::misc::{OF_SIZE, PF_SIZE};

    let directory = repository_root().join("parity/reference/objects/info");
    let ReferenceArtifact::JsonLines(samples) =
        load_artifact(&directory.join("object-info.jsonl")).unwrap()
    else {
        panic!("expected an object-info JSONL tape");
    };
    let ReferenceArtifact::JsonLines(inputs) =
        load_artifact(&directory.join("damage-inputs.jsonl")).unwrap()
    else {
        panic!("expected object-info damage input JSONL");
    };
    let (header, cases) = inputs.split_first().unwrap();
    assert_eq!(
        header.get("format").and_then(JsonValue::as_str),
        Some("angband-rs/object-info-damage-inputs@2")
    );
    for key in ["build", "suite", "cases"] {
        assert_eq!(header.get(key), samples[0].get(key), "{key}");
    }
    assert_eq!(cases.len(), 142);
    assert_eq!(cases.len() + 1, samples.len());

    let limits = header.get("limits").unwrap();
    for (field, expected) in [
        ("timed", TMD_COUNT),
        ("stats", STAT_MAX),
        ("skills", SKILL_MAX),
        ("modifiers", OBJ_MOD_MAX),
        ("elements", ELEM_MAX),
        ("flag_bytes", OF_SIZE),
        ("player_flag_bytes", PF_SIZE),
    ] {
        assert_eq!(
            number(limits.get(field).unwrap()),
            expected as u64,
            "{field}"
        );
    }
    let objects = header.get("objects").and_then(JsonValue::as_array).unwrap();
    let players = header.get("players").and_then(JsonValue::as_array).unwrap();
    assert!(!objects.is_empty() && !players.is_empty());
    assert_numeric_snapshot(header.get("objects").unwrap());
    assert_numeric_snapshot(header.get("players").unwrap());
    for object in objects {
        assert_eq!(
            object.get("flags").unwrap().as_array().unwrap().len(),
            OF_SIZE
        );
        assert_eq!(
            object.get("modifiers").unwrap().as_array().unwrap().len(),
            OBJ_MOD_MAX
        );
        for field in ["brands", "slays"] {
            let selection = object.get(field).unwrap();
            if selection != &JsonValue::Null {
                let max = number(limits.get(field).unwrap());
                let indices = selection.as_array().unwrap();
                assert!(indices.iter().all(|index| number(index) < max));
                assert!(indices
                    .windows(2)
                    .all(|pair| number(&pair[0]) < number(&pair[1])));
            }
        }
    }

    let source = include_str!("../../engine/angband/src/tests/object/info.c");
    let source_lines: Vec<_> = source.lines().collect();
    let queries: Vec<_> = source
        .lines()
        .zip(source.lines().skip(1))
        .enumerate()
        .filter_map(|(index, (line, arguments))| {
            let (query, _) = line
                .trim_start()
                .strip_prefix("has_brand_slay = ")?
                .split_once('(')?;
            if !matches!(query, "obj_known_damage" | "o_obj_known_damage") {
                return None;
            }
            let throw = arguments.ends_with(", true);");
            assert!(throw || arguments.ends_with(", false);"));
            Some((index + 1, query, throw))
        })
        .collect();
    assert_eq!(queries.len(), cases.len());
    let mut copies = 0;
    let mut maxima = 0;
    for (index, ((input, sample), (line, query, throw))) in
        cases.iter().zip(&samples[1..]).zip(queries).enumerate()
    {
        assert_eq!(number(input.get("case").unwrap()), index as u64);
        assert_eq!(input.get("group"), sample.get("group"));
        assert_eq!(input.get("comparison_line"), sample.get("line"));
        assert_eq!(number(input.get("query_line").unwrap()), line as u64);
        assert_eq!(input.get("query").and_then(JsonValue::as_str), Some(query));
        assert_eq!(input.get("throw"), Some(&JsonValue::Bool(throw)));

        let comparison = number(sample.get("line").unwrap()) as usize;
        let assertion = source_lines[comparison - 1..comparison + 3].concat();
        let (_, arguments) = assertion.split_once("\",").unwrap();
        let operand = arguments.split(',').next().unwrap().trim();
        let selection = input.get("selection").unwrap();
        let query_to_comparison = source_lines[line - 1..comparison - 1].join(" ");
        match query_to_comparison.split_once("oi_avg = ") {
            None => assert_damage_slot(selection, operand, limits),
            Some((_, assignment)) => {
                assert_eq!(operand, "oi_avg");
                let expression = assignment.split_once(';').unwrap().0;
                let recorded = selection.get("operands").unwrap().as_array().unwrap();
                if let Some((condition, alternatives)) = expression.split_once('?') {
                    let (left, right) = alternatives.split_once(':').unwrap();
                    let (left, right) = (left.trim(), right.trim());
                    assert_eq!(condition.trim(), format!("({left} > {right})"));
                    assert_eq!(
                        selection.get("kind").and_then(JsonValue::as_str),
                        Some("max")
                    );
                    assert_eq!(recorded.len(), 2);
                    assert_damage_slot(&recorded[0], left, limits);
                    assert_damage_slot(&recorded[1], right, limits);
                    maxima += 1;
                } else {
                    assert_eq!(
                        selection.get("kind").and_then(JsonValue::as_str),
                        Some("copy")
                    );
                    assert_eq!(recorded.len(), 1);
                    assert_damage_slot(&recorded[0], expression.trim(), limits);
                    copies += 1;
                }
            }
        }

        let player = &players[number(input.get("player").unwrap()) as usize];
        assert_eq!(
            player.get("birth_percent_damage"),
            Some(&JsonValue::Bool(query == "o_obj_known_damage"))
        );
        assert!(number(player.get("learned").unwrap()) < objects.len() as u64);
        let equipment = input.get("equipment").unwrap().as_array().unwrap();
        let slot_types = player.get("slot_types").unwrap().as_array().unwrap();
        assert_eq!(equipment.len(), slot_types.len());
        for slot in ["weapon_slot", "shooting_slot"] {
            assert!(number(player.get(slot).unwrap()) < equipment.len() as u64);
        }
        let target = input.get("target").unwrap();
        assert_paired_damage_records(target, objects.len());
        for item in equipment.iter().filter(|item| **item != JsonValue::Null) {
            assert_paired_damage_records(item, objects.len());
        }
        let target_slot = input.get("target_slot").unwrap();
        if target_slot != &JsonValue::Null {
            assert_eq!(target, &equipment[number(target_slot) as usize]);
        }
    }
    assert_eq!((copies, maxima), (4, 20));
}

#[test]
fn object_info_damage_results_cover_each_query_and_output_slot() {
    let directory = repository_root().join("parity/reference/objects/info");
    let ReferenceArtifact::JsonLines(inputs) =
        load_artifact(&directory.join("damage-inputs.jsonl")).unwrap()
    else {
        panic!("expected object-info damage input JSONL");
    };
    let ReferenceArtifact::JsonLines(results) =
        load_artifact(&directory.join("damage-results.jsonl")).unwrap()
    else {
        panic!("expected object-info damage result JSONL");
    };
    let (header, results) = results.split_first().unwrap();
    let (input_header, inputs) = inputs.split_first().unwrap();
    assert_eq!(
        header.get("format").and_then(JsonValue::as_str),
        Some("angband-rs/object-info-damage-results@1")
    );
    for key in ["build", "suite", "cases"] {
        assert_eq!(header.get(key), input_header.get(key), "{key}");
    }
    assert_eq!((results.len(), inputs.len()), (142, 142));
    let limits = header.get("limits").unwrap();
    let input_limits = input_header.get("limits").unwrap();
    for field in ["brands", "slays"] {
        assert_eq!(limits.get(field), input_limits.get(field), "{field}");
    }
    let mut slot_coverage = [[0; 2]; 2];
    let mut off_weapon_counts = [0; 2];
    for (case, (input, result)) in inputs.iter().zip(results).enumerate() {
        for key in [
            "case",
            "group",
            "query_line",
            "query",
            "throw",
            "comparison_line",
        ] {
            assert_eq!(result.get(key), input.get(key), "case {case} {key}");
        }
        let is_written = |value: &JsonValue| match value {
            JsonValue::Null => false,
            JsonValue::Number(text) => {
                assert!(text.parse::<i32>().is_ok_and(|value| value != i32::MIN));
                true
            }
            _ => panic!("expected an integer or null damage slot in case {case}"),
        };
        let mut present = false;
        for (field, coverage) in ["brands", "slays"].into_iter().zip(&mut slot_coverage) {
            let slots = result.get(field).and_then(JsonValue::as_array).unwrap();
            assert_eq!(
                slots.len() as u64,
                number(limits.get(field).unwrap()),
                "{field}"
            );
            assert_eq!(slots[0], JsonValue::Null, "case {case} {field}[0]");
            for slot in &slots[1..] {
                let written = is_written(slot);
                present |= written;
                coverage[usize::from(written)] += 1;
            }
        }
        assert_eq!(
            result.get("present"),
            Some(&JsonValue::Bool(present)),
            "case {case}"
        );
        let normal_written = is_written(result.get("normal").unwrap());
        match result.get("off_weapon").unwrap() {
            JsonValue::Bool(off_weapon) => {
                assert!(normal_written, "case {case}");
                off_weapon_counts[usize::from(*off_weapon)] += 1;
            }
            JsonValue::Null => assert!(!normal_written && !present, "case {case}"),
            _ => panic!("expected the off-weapon flag or null in case {case}"),
        }
    }
    assert!(slot_coverage.into_iter().flatten().all(|count| count > 0));
    assert!(off_weapon_counts.into_iter().all(|count| count > 0));
}

fn assert_damage_slot(record: &JsonValue, operand: &str, limits: &JsonValue) {
    let (kind, limit) = if operand.starts_with("ts->oi_brands[") {
        ("brand", Some("brands"))
    } else if operand.starts_with("ts->oi_slays[") {
        ("slay", Some("slays"))
    } else {
        assert_eq!(operand, "oi_avg");
        ("normal", None)
    };
    assert_eq!(record.get("kind").and_then(JsonValue::as_str), Some(kind));
    let index = record.get("index").unwrap();
    if let Some(limit) = limit {
        assert!((1..number(limits.get(limit).unwrap())).contains(&number(index)));
    } else {
        assert_eq!(index, &JsonValue::Null);
    }
}

fn assert_paired_damage_records(pair: &JsonValue, count: usize) {
    let pair = pair.as_array().unwrap();
    assert_eq!(pair.len(), 2);
    assert!(pair.iter().all(|record| number(record) < count as u64));
}

fn assert_numeric_snapshot(value: &JsonValue) {
    match value {
        JsonValue::Null | JsonValue::Bool(_) => (),
        JsonValue::Number(text) => {
            assert!(
                text.parse::<i64>().is_ok(),
                "non-integer snapshot value {text}"
            );
        }
        JsonValue::String(_) => panic!("numeric snapshots must contain numeric values only"),
        JsonValue::Array(items) => items.iter().for_each(assert_numeric_snapshot),
        JsonValue::Object(fields) => fields
            .iter()
            .for_each(|(_, field)| assert_numeric_snapshot(field)),
    }
}

#[test]
fn character_captures_keep_ordered_numeric_evidence() {
    const SEEDS: [u64; 5] = [1, 17, 101, 314_159, 0x5a17];
    let root = repository_root().join("parity/reference/character");
    for (name, count) in [
        ("vec-state", 495),
        ("vec-monmake", 40),
        ("vec-monutil", 32),
        ("vec-mondesc", 20),
    ] {
        let vector = VectorFile::load(&root.join(format!("{name}.json.xz")))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(vector.name, name);
        assert_eq!(vector.case_count, count, "{name}");
        let cases = vector.value.get("cases").unwrap().as_array().unwrap();
        for (index, case) in cases.iter().enumerate() {
            assert_eq!(
                case.get("name").unwrap().as_str().unwrap(),
                format!("case-{index}"),
                "{name}"
            );
            let JsonValue::Object(fields) = case else {
                panic!("{name}: case {index} is not an object");
            };
            for (_, value) in fields.iter().filter(|(key, _)| key != "name") {
                assert_numeric_snapshot(value);
            }
        }

        match name {
            "vec-state" => {
                let profile = |case: &JsonValue| {
                    (
                        number(case.get("race_id").unwrap()),
                        number(case.get("class_id").unwrap()),
                    )
                };
                let profiles: Vec<_> = cases[..99].iter().map(profile).collect();
                let mut sorted = profiles.clone();
                sorted.sort_unstable();
                let expected: Vec<_> = (0..11)
                    .flat_map(|race| (0..9).map(move |class| (race, class)))
                    .collect();
                assert_eq!(sorted, expected);
                let (groups, remainder) = cases.as_chunks::<99>();
                assert!(remainder.is_empty());
                for (seed, group) in SEEDS.into_iter().zip(groups) {
                    assert!(group.iter().map(profile).eq(profiles.iter().copied()));
                    for case in group {
                        assert_eq!(number(case.get("seed").unwrap()), seed);
                        let states = case.get("states").unwrap().as_array().unwrap();
                        assert!(states
                            .iter()
                            .map(|state| {
                                (
                                    number(state.get("level").unwrap()),
                                    number(state.get("weight").unwrap()),
                                )
                            })
                            .eq([(1, 0), (5, 120)]));
                        assert_character_rng(case.get("rng_after_generation").unwrap());
                    }
                }
            }
            "vec-monmake" => {
                let requested = SEEDS.into_iter().flat_map(|seed| {
                    [0, 5, 20, 45].into_iter().flat_map(move |depth| {
                        [false, true]
                            .into_iter()
                            .map(move |sleep| (seed, depth, sleep))
                    })
                });
                let mut group_seen = false;
                for (case, (seed, depth, sleep)) in cases.iter().zip(requested) {
                    assert_eq!(number(case.get("seed").unwrap()), seed);
                    assert_eq!(number(case.get("depth").unwrap()), depth);
                    assert_eq!(case.get("sleep_requested"), Some(&JsonValue::Bool(sleep)));
                    let members = case.get("members").unwrap().as_array().unwrap();
                    assert_eq!(
                        case.get("placed"),
                        Some(&JsonValue::Bool(!members.is_empty()))
                    );
                    group_seen |= members.len() > 1;
                    for (slot, member) in members.iter().enumerate() {
                        assert_eq!(number(member.get("slot").unwrap()), slot as u64 + 1);
                        assert!(number(member.get("health").unwrap()) > 0);
                        if !sleep {
                            assert_eq!(number(member.get("sleep").unwrap()), 0);
                        }
                    }
                    assert_character_rng(case.get("rng").unwrap());
                }
                assert!(group_seen);
            }
            "vec-monutil" => {
                for (index, case) in cases.iter().enumerate() {
                    assert_eq!(number(case.get("input_mask").unwrap()), index as u64);
                    let predicates = case.get("predicates").unwrap().as_array().unwrap();
                    assert_eq!(predicates.len(), 8);
                    assert!(predicates.iter().all(|value| number(value) <= 1));
                }
            }
            "vec-mondesc" => {
                let (groups, remainder) = cases.as_chunks::<10>();
                assert!(remainder.is_empty());
                for (group, visible) in groups.iter().zip([false, true]) {
                    for case in group {
                        assert_eq!(case.get("visible"), Some(&JsonValue::Bool(visible)));
                        assert_eq!(
                            case.get("includes_fixture_lore"),
                            Some(&JsonValue::Bool(true))
                        );
                        assert!(number(case.get("description_bytes").unwrap()) > 0);
                    }
                    assert_eq!(
                        group[0].get("includes_fixture_name"),
                        Some(&JsonValue::Bool(visible))
                    );
                }
            }
            _ => unreachable!(),
        }
    }
}

fn assert_character_rng(value: &JsonValue) {
    assert_eq!(value.get("quick"), Some(&JsonValue::Bool(false)));
    assert!(number(value.get("index").unwrap()) < 32);
    let words = value.get("state").unwrap().as_array().unwrap();
    assert_eq!(words.len(), 32);
    assert!(words.iter().all(|word| u32::try_from(number(word)).is_ok()));
}

#[test]
fn object_captures_keep_the_complete_case_inventory() {
    let root = repository_root().join("parity/reference");
    for (name, count) in [
        ("vec-make", 1_024),
        ("vec-objdesc", 101_701),
        ("vec-flags", 2_605),
        ("vec-power", 1_676),
        ("vec-randart", 278),
        ("vec-curse", 756),
    ] {
        let vector = VectorFile::load(&root.join("objects").join(format!("{name}.json.xz")))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(vector.name, name);
        assert_eq!(vector.case_count, count, "{name}");
        let cases = vector.value.get("cases").unwrap().as_array().unwrap();
        let mut digests = 0;
        for (index, case) in cases.iter().enumerate() {
            assert_eq!(
                case.get("name").unwrap().as_str().unwrap(),
                format!("case-{index}"),
                "{name}"
            );
            if case.get("bytes").is_some() {
                assert_object_digest(case);
                digests += 1;
            } else if name == "vec-objdesc" {
                assert_eq!(case.get("available"), Some(&JsonValue::Bool(false)));
            }
        }
        match name {
            "vec-objdesc" => assert_eq!(digests, 101_700),
            "vec-randart" => assert_eq!(digests, 2),
            _ => assert_eq!(digests, 0),
        }
    }

    let spoilers = VectorFile::load(&root.join("spoilers/vec-spoilers.json")).unwrap();
    assert_eq!(spoilers.name, "vec-spoilers");
    let cases = spoilers.value.get("cases").unwrap().as_array().unwrap();
    let actual = cases.iter().map(|case| {
        assert_object_digest(case);
        case.get("output").unwrap().as_str().unwrap()
    });
    assert!(actual.eq([
        "objects.txt",
        "artifacts.txt",
        "egos.txt",
        "flavors.prf",
        "terrain.prf"
    ]));
}

fn assert_object_digest(case: &JsonValue) {
    assert!(number(case.get("bytes").unwrap()) > 0);
    let digest = case.get("sha256").unwrap().as_str().unwrap();
    assert_eq!(digest.len(), 64);
    assert!(digest
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)));
}

#[test]
fn made_object_power_replays_the_same_attempts_as_make() {
    let root = repository_root().join("parity/reference/objects");
    let make = VectorFile::load(&root.join("vec-make.json.xz")).unwrap();
    let power = VectorFile::load(&root.join("vec-power.json.xz")).unwrap();
    let attempts = make.value.get("cases").unwrap().as_array().unwrap();
    let made_power = power
        .value
        .get("cases")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case.get("source").and_then(JsonValue::as_str) == Some("made"));
    let mut matched = 0;
    for (attempt, sample) in attempts.iter().zip(made_power.clone()) {
        let attempt_fields = attempt.as_object().unwrap();
        let sample_fields = sample.as_object().unwrap();
        assert!(attempt_fields
            .iter()
            .filter(|(key, _)| key != "name")
            .eq(sample_fields
                .iter()
                .filter(|(key, _)| key != "name" && key != "power")));
        assert_eq!(
            sample.get("power").is_some(),
            sample.get("object") != Some(&JsonValue::Null)
        );
        matched += 1;
    }
    assert_eq!(matched, attempts.len());
    assert_eq!(matched, made_power.count());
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
    assert_eq!(total_cases, 210);
    for kind in DataKind::ALL.into_iter().chain([DataKind::AfterTextuiInit]) {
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
fn streaming_data_check_compares_all_the_checked_dumps_record_for_record() {
    let root = repository_root();
    let repository = Repository::new(&root);
    let reference = root.join("parity/reference/data");
    // A candidate holds BUILD_ID and the four dumps `--data` compares, no more: the
    // reference directory also holds the post-textui dump, which no check selects yet.
    let temp = common::TempDir::new("data-all");
    let mut files = vec!["BUILD_ID"];
    files.extend(DataKind::ALL.iter().map(|kind| kind.filename()));
    for file in &files {
        std::fs::copy(reference.join(file), temp.path().join(file)).unwrap();
    }
    let outcome = repository
        .check(&Check::Data(None), Some(temp.path()))
        .unwrap();
    match outcome {
        CheckOutcome::Match(summary) => {
            assert_eq!(summary, "data all: 200563 records")
        }
        CheckOutcome::Different(difference) => panic!("unexpected difference: {difference}"),
    }
    // and the whole reference directory, with its fifth dump, is not that candidate
    match repository
        .check(&Check::Data(None), Some(&reference))
        .unwrap()
    {
        CheckOutcome::Different(difference) => {
            assert!(
                difference
                    .to_string()
                    .contains("data-after-textui-init.jsonl"),
                "{difference}"
            );
        }
        CheckOutcome::Match(summary) => panic!("accepted an extra dump: {summary}"),
    }
}

#[test]
fn every_recorded_saved_game_has_valid_block_structure_and_checksums() {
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
    // 27 recorded by T1.8, plus the eight of `smoke-trace` (T2.16).
    assert_eq!(saves, 35);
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

fn number(value: &JsonValue) -> u64 {
    match value {
        JsonValue::Number(text) => text.parse().unwrap(),
        other => panic!("not a number: {other:?}"),
    }
}

fn field<'a>(record: &'a JsonValue, name: &str) -> &'a JsonValue {
    record.get("fields").unwrap().get(name).unwrap()
}

fn table_entries<'a>(records: &'a [JsonValue], table: &str) -> Vec<&'a JsonValue> {
    records
        .iter()
        .filter(|record| {
            record.get("record").and_then(JsonValue::as_str) == Some("entry")
                && record.get("table").and_then(JsonValue::as_str) == Some(table)
        })
        .collect()
}

/// T2.15 (M1 review finding F2): a replayed key goes through the keymap, so the
/// keymap is a replay input and the data dump captures it. T2.35 (F22): it is loaded by
/// `textui_init()`, so it is in the dump taken after that, not at the end of
/// `init_angband`.
#[test]
fn replay_keymap_is_captured_after_textui_init_and_matches_pref_prf() {
    let root = repository_root();
    let data = root.join("parity/reference/data");
    let pref = std::fs::read_to_string(root.join("engine/angband/lib/customize/pref.prf")).unwrap();

    // textui_init() has not run at either boundary of init_angband: nothing is loaded.
    for (kind, file) in [
        (DataKind::AfterStoreInit, "data-after-store-init.jsonl"),
        (DataKind::AfterInit, "data-after-init.jsonl"),
    ] {
        let before = DataFile::load(kind, &data.join(file)).unwrap();
        let state = &table_entries(&before.records, "keymap_state")[0];
        assert_eq!(
            field(state, "initialized"),
            &JsonValue::Bool(false),
            "{file}"
        );
        assert_eq!(
            number(field(state, "n_orig")) + number(field(state, "n_rogue")),
            0,
            "{file}"
        );
        assert!(
            table_entries(&before.records, "keymaps").is_empty(),
            "{file}"
        );
    }

    let after = DataFile::load(
        DataKind::AfterTextuiInit,
        &data.join("data-after-textui-init.jsonl"),
    )
    .unwrap();
    let lines = |mode: &str| {
        pref.lines()
            .filter(|line| line.starts_with(&format!("keymap-input:{mode}:")))
            .count() as u64
    };
    let state = &table_entries(&after.records, "keymap_state")[0];
    assert_eq!(field(state, "initialized"), &JsonValue::Bool(true));
    assert_eq!(number(field(state, "probe_codes")), 0x10000);
    assert_eq!(number(field(state, "probe_mods")), 0x20);
    // Completeness, checked outside the C: every keymap-input line of pref.prf
    // (259, no two of them for one trigger) is one probed entry, per mode.
    assert_eq!(number(field(state, "n_orig")), lines("0"));
    assert_eq!(number(field(state, "n_rogue")), lines("1"));
    let entries = table_entries(&after.records, "keymaps");
    assert_eq!(entries.len() as u64, lines("0") + lines("1"));
    assert_eq!(entries.len(), 259);

    let mut previous = None;
    for (index, entry) in entries.iter().enumerate() {
        assert_eq!(number(entry.get("index").unwrap()), index as u64);
        let key = (
            number(field(entry, "mode")),
            number(field(entry, "trigger_code")),
            number(field(entry, "trigger_mods")),
        );
        assert!(
            previous < Some(key),
            "keymaps are ordered by mode, code, mods"
        );
        previous = Some(key);
        let actions = field(entry, "actions").as_array().unwrap();
        assert!(!actions.is_empty());
        assert_eq!(number(field(entry, "n_actions")), actions.len() as u64);
        for action in actions {
            assert_eq!(number(action.get("type").unwrap()), 1, "EVT_KBRD");
        }
    }
}

/// The first key of `smoke-warrior-1` is `3`. The keymap maps it to `;3`, `;` is
/// Walk, and the reference's next observation is one step to the south-east
/// ten game turns later: the recorded key still means the same walk.
#[test]
fn the_recorded_first_key_still_means_a_walk_through_the_captured_keymap() {
    let root = repository_root();
    let after = DataFile::load(
        DataKind::AfterTextuiInit,
        &root.join("parity/reference/data/data-after-textui-init.jsonl"),
    )
    .unwrap();
    let case = root.join("harness/reference/smoke/smoke-warrior-1");
    let keys = String::from_utf8(read_bytes(&case.join("keys.log.xz")).unwrap()).unwrap();
    let first: Vec<&str> = keys.lines().next().unwrap().split(' ').collect();
    // keys.log: <game turn> <type> <code, hex> <mods>
    assert_eq!(first[1], "1", "EVT_KBRD");
    let code = u64::from_str_radix(first[2], 16).unwrap();
    let mods: u64 = first[3].parse().unwrap();
    assert_eq!((code, mods), (u64::from(b'3'), 0));

    let entries = table_entries(&after.records, "keymaps");
    let entry = entries
        .iter()
        .find(|entry| {
            number(field(entry, "mode")) == 0
                && number(field(entry, "trigger_code")) == code
                && number(field(entry, "trigger_mods")) == mods
        })
        .expect("the original keyset maps the recorded key");
    assert_eq!(field(entry, "action_text").as_str(), Some(";3"));
    let actions: Vec<(u64, u64)> = field(entry, "actions")
        .as_array()
        .unwrap()
        .iter()
        .map(|action| {
            (
                number(action.get("code").unwrap()),
                number(action.get("mods").unwrap()),
            )
        })
        .collect();
    assert_eq!(actions, vec![(u64::from(b';'), 0), (u64::from(b'3'), 0)]);

    // state.log: <game turn> <x>,<y> ...; ddgrid[3] is (+1, +1) and a walk at
    // normal speed takes ten game turns.
    let state = String::from_utf8(read_bytes(&case.join("state.log.xz")).unwrap()).unwrap();
    let mut lines = state.lines();
    let parse = |line: &str| {
        let mut fields = line.split(' ');
        let turn: i64 = fields.next().unwrap().parse().unwrap();
        let (x, y) = fields.next().unwrap().split_once(',').unwrap();
        (turn, x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap())
    };
    let (turn0, x0, y0) = parse(lines.next().unwrap());
    let (turn1, x1, y1) = parse(lines.next().unwrap());
    assert_eq!((turn1 - turn0, x1 - x0, y1 - y0), (10, 1, 1));
}

const SMOKE_CASES: [&str; 8] = [
    "smoke-mage-2",
    "smoke-mage-overexert-4",
    "smoke-priest-3",
    "smoke-warrior-1",
    "defaults-smoke-mage-2",
    "defaults-smoke-mage-overexert-4",
    "defaults-smoke-priest-3",
    "defaults-smoke-warrior-1",
];

/// T2.16 (M1 review finding F3): the transcript level has a committed corpus.
/// Every case of `smoke-trace` carries its observation lines and the start of
/// its RNG log, whose integrity and identity with `smoke` are checked here.
#[test]
fn smoke_trace_references_carry_the_observation_lines_and_match_the_smoke_games() {
    let root = repository_root();
    let suite = root.join("harness/reference/smoke-trace");
    let smoke = root.join("harness/reference/smoke");

    let suite_file = std::fs::read(root.join("harness/suites/smoke-trace")).unwrap();
    let rows: Vec<String> = String::from_utf8(suite_file.clone())
        .unwrap()
        .lines()
        .filter_map(|line| line.split('#').next().unwrap().split_whitespace().next())
        .map(str::to_owned)
        .collect();
    assert_eq!(rows, SMOKE_CASES);
    let root_reference = KeyValues::load(&suite.join("REFERENCE")).unwrap();
    assert_eq!(root_reference.require("suite").unwrap(), "smoke-trace");
    assert_eq!(
        root_reference.require("suite_sha256").unwrap(),
        sha256_hex(&suite_file)
    );
    assert_eq!(root_reference.require("recorded_twice").unwrap(), "true");
    assert_eq!(root_reference.require("angband_trace").unwrap(), "1");
    assert_eq!(root_reference.require("build_type").unwrap(), "Debug");
    let pin = KeyValues::load(&root.join("engine/UPSTREAM")).unwrap();
    assert_eq!(
        root_reference.require("engine_upstream").unwrap(),
        pin.require("commit").unwrap()
    );
    // the other suites' case files are the very files the suite file names
    let same_suite = std::fs::read_to_string(root.join("harness/suites/smoke")).unwrap();
    for name in SMOKE_CASES {
        assert!(
            same_suite.contains(&format!("{name} cases/smoke/{name}.case")),
            "{name}"
        );
    }

    for name in SMOKE_CASES {
        let case_root = suite.join(name);
        let case = TranscriptCase::load(&case_root).unwrap_or_else(|e| panic!("{name}: {e}"));
        let reference = case.reference.as_ref().unwrap();
        assert_eq!(reference.require("suite").unwrap(), "smoke-trace");
        assert_eq!(reference.require("case").unwrap(), name);
        assert_eq!(case.build.require("angband_trace").unwrap(), "1", "{name}");
        assert_eq!(case.build.require("build_type").unwrap(), "Debug", "{name}");
        assert_eq!(
            case.summary.value.get("trace"),
            Some(&JsonValue::Bool(true)),
            "{name}"
        );

        // every recorded log is the one REFERENCE hashes
        for log in ["keys", "messages", "state", "commands", "trace"] {
            let bytes = &case.files[&format!("{log}.log")];
            assert_eq!(
                reference.require(&format!("{log}_log_sha256")).unwrap(),
                sha256_hex(bytes),
                "{name} {log}.log"
            );
        }
        let trace = String::from_utf8(case.files["trace.log"].clone()).unwrap();
        let observations = angband_parity::trace::parse_observations(&trace).unwrap();
        assert_eq!(
            reference.require("trace_lines").unwrap(),
            observations.len().to_string(),
            "{name}"
        );
        assert!(!observations.is_empty());

        // the prefix and what it is a prefix of
        let prefix = case.rng_prefix.as_ref().unwrap();
        assert_eq!(
            reference.require("rng_prefix_sha256").unwrap(),
            sha256_hex(&case.files["rng.log"]),
            "{name}"
        );
        assert!(prefix.prefix_draws == 100_000 || prefix.prefix_draws == prefix.total_draws);
        assert!(prefix.total_draws >= 40_000, "{name}");

        // the trace build plays the same game as the smoke reference
        let plain = TranscriptCase::load(&smoke.join(name)).unwrap();
        for log in ["keys.log", "messages.log", "state.log", "commands.log"] {
            assert_eq!(case.files[log], plain.files[log], "{name} {log}");
        }
        for (key, smoke_key) in [
            ("smoke_keys_sha256", "keys_log_sha256"),
            ("smoke_state_sha256", "state_log_sha256"),
            ("smoke_messages_sha256", "messages_log_sha256"),
        ] {
            assert_eq!(
                reference.require(key).unwrap(),
                plain
                    .reference
                    .as_ref()
                    .unwrap()
                    .require(smoke_key)
                    .unwrap(),
                "{name} {key}"
            );
        }
        for field in [
            "seed",
            "calendar",
            "stop_reason",
            "game_turns",
            "keys",
            "player_turns",
            "player_energy",
            "race",
            "class",
            "clevel",
            "depth",
            "hp",
            "dead",
            "game_rng",
            "options",
            "game_options",
        ] {
            assert_eq!(
                case.summary.value.get(field),
                plain.summary.value.get(field),
                "{name} summary {field}"
            );
        }
        assert_eq!(
            reference.require("case_sha256").unwrap(),
            plain
                .reference
                .as_ref()
                .unwrap()
                .require("case_sha256")
                .unwrap()
        );
    }
}
