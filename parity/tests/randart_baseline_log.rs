//! Compare artifact power, frequency, and design diagnostics with pinned C.

mod common;
#[allow(dead_code)] // The shared module also drives the made-object vectors.
#[path = "common/m5_object_vectors.rs"]
mod m5_object_vectors;

use angband::base::file::{file_close, file_open, FileMode, FileType, StdHost};
use angband::obj::randart::{generate_random_artifacts, generate_random_artifacts_with_log};
use angband::types::state::{EventBus, Messages};
use angband_parity::transcript::sha256_hex;
use common::TempDir;
use m5_object_vectors::{fixture_player, fixture_rng, load_fixture, FIXTURE_SEED};
use std::ffi::CString;
use std::fs;

const BASE_EVALUATION: &str = "********** Evaluating for base item power ********\n";
const POWER_EVALUATIONS: [&str; 3] = [
    BASE_EVALUATION,
    "********** Evaluating result of supercharge ********\n",
    "********** Evaluating artifact attempt ********\n",
];

fn is_earlier_design_diagnostic(line: &str) -> bool {
    [
        DESIGN_HEADER,
        "Artifact ",
        "--- Too powerful!  Rolling back.\n",
        "Creating ",
        "Assigned basic stats, ",
        "Power too high!\n",
        "Warning! Couldn't get appropriate power level on base item.\n",
        "--- Supercharge is too powerful! Rolling back.\n",
        "Warning!  Couldn't get appropriate power level on artifact.\n",
        "New depths are min ",
        "Power-based alloc_prob is ",
        "<<<<<<<<<<<<<<<<<<<<<<<<<< ARTIFACT COMPLETED\n",
        "Number of tries for artifact ",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

fn select_intermediate_power(section: &str) -> (String, String, usize) {
    let headers: Vec<_> = section
        .match_indices("********** Evaluating ")
        .map(|(start, _)| start)
        .filter(|&start| {
            POWER_EVALUATIONS
                .iter()
                .any(|header| section[start..].starts_with(header))
        })
        .collect();
    let mut earlier = String::new();
    let mut selected = String::new();
    let mut cursor = 0;
    for (index, &start) in headers.iter().enumerate() {
        let before = &section[cursor..start];
        earlier.push_str(before);
        selected.extend(
            before
                .split_inclusive('\n')
                .filter(|line| is_earlier_design_diagnostic(line)),
        );

        let next = headers.get(index + 1).copied().unwrap_or(section.len());
        let evaluation = &section[start..next];
        // Curse subevaluations may report their own totals before the outer total.
        let total = evaluation
            .rfind("\nFINAL POWER IS ")
            .expect("power evaluation total")
            + 1;
        let mut end = total
            + evaluation[total..]
                .find('\n')
                .expect("terminated power total")
            + 1;
        if evaluation.starts_with(BASE_EVALUATION) {
            let summary = evaluation[end..]
                .strip_prefix("Base item power ")
                .expect("the base score follows its evaluation");
            end +=
                "Base item power ".len() + summary.find('\n').expect("terminated base score") + 1;
        }
        selected.push_str(&evaluation[..end]);
        cursor = start + end;
    }
    let after = &section[cursor..];
    earlier.push_str(after);
    selected.extend(
        after
            .split_inclusive('\n')
            .filter(|line| is_earlier_design_diagnostic(line)),
    );
    (earlier, selected, headers.len())
}

const FREQUENCY_HEADER: &str = "\n****** BEGINNING GENERATION OF FREQUENCIES\n\n";
const POWER_HEADER: &str = "********** Evaluating for original power ********\n";
const DESIGN_HEADER: &str = ">>>>>>>>>>>>>>>>>>>>>>>>>> CREATING NEW ARTIFACT\n";

fn is_supercharge_diagnostic(line: &str) -> bool {
    line.starts_with("Supercharging ") || line == "Adding aggravation\n"
}

fn is_curse_summary_diagnostic(line: &str) -> bool {
    line == "Make it bad:\n" || (line.starts_with("   ") && line.ends_with(" curses applied\n"))
}

fn is_property_mutation_diagnostic(line: &str) -> bool {
    [
        "Adding ability: ",
        "Adding resistance to ",
        "Adding immunity to ",
        "Decreasing ",
        "Increasing ",
        "Adding brand: ",
        "Adding slay: ",
        "Failed to add to-hit, value ",
        "Failed to add to-dam, value ",
        "Failed to add to-AC, value ",
        "Adding activation effect ",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

fn assert_log_section(section: &str, expected: [&str; 3], phase: &str, seed: u32) {
    let [lines, bytes, digest] = expected;
    let earlier_design;
    let section = if phase.starts_with("design diagnostics") {
        earlier_design = section
            .split_inclusive('\n')
            .filter(|line| {
                !is_supercharge_diagnostic(line)
                    && !is_curse_summary_diagnostic(line)
                    && !is_property_mutation_diagnostic(line)
            })
            .collect::<String>();
        &earlier_design
    } else {
        section
    };
    assert_eq!(
        section.lines().count(),
        lines.parse::<usize>().unwrap(),
        "{phase} line count for seed {seed}"
    );
    assert_eq!(
        section.len(),
        bytes.parse::<usize>().unwrap(),
        "{phase} byte count for seed {seed}"
    );
    assert_eq!(
        sha256_hex(section.as_bytes()),
        digest,
        "{phase} digest for seed {seed}"
    );
}

#[test]
fn power_and_frequency_logs_match_pinned_c_without_changing_generation() {
    let mut intermediate_rows = include_str!("fixtures/randart-intermediate-power-log.tsv").lines();
    assert_eq!(
        intermediate_rows.next(),
        Some("seed\tevaluations\tlines\tbytes\tsha256")
    );
    let user = TempDir::new("randart-baseline-log");
    let (mut data, state) = load_fixture(&user);
    let templates = data.artifacts.records.clone();
    let player = fixture_player(&data, "Warrior");
    let mut rng = fixture_rng();
    let mut messages = Messages::default();
    let mut bus = EventBus::default();
    let mut rows = include_str!("fixtures/randart-baseline-log.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("seed\tlines\tbytes\tsha256\tquick_checkpoint")
    );

    let mut ability_rows = include_str!("fixtures/randart-ability-log.tsv").lines();
    assert_eq!(ability_rows.next(), Some("seed\tlines\tbytes\tsha256"));

    let mut frequency_rows = include_str!("fixtures/randart-frequency-log.tsv").lines();
    assert_eq!(
        frequency_rows.next(),
        Some("seed\tphase\tlines\tbytes\tsha256")
    );
    let mut supercharge_rows = include_str!("fixtures/randart-supercharge-log.tsv").lines();
    assert_eq!(supercharge_rows.next(), Some("seed\tlines\tbytes\tsha256"));
    let mut generated_power_rows = include_str!("fixtures/randart-generated-power-log.tsv").lines();
    assert_eq!(
        generated_power_rows.next(),
        Some("seed\tlines\tbytes\tsha256")
    );
    let mut design_rows = include_str!("fixtures/randart-design-boundaries.tsv").lines();
    assert_eq!(design_rows.next(), Some("seed\tlines\tbytes\tsha256"));
    let mut base_prep_rows = include_str!("fixtures/randart-base-prep-log.tsv").lines();
    assert_eq!(base_prep_rows.next(), Some("seed\tlines\tbytes\tsha256"));

    for seed in [1, FIXTURE_SEED] {
        let row: Vec<_> = rows
            .next()
            .expect("pinned baseline case")
            .split('\t')
            .collect();
        let [row_seed, lines, bytes, digest, quick_checkpoint] = row.as_slice() else {
            panic!("invalid baseline row for seed {seed}");
        };
        assert_eq!(row_seed.parse::<u32>().unwrap(), seed);
        let path = user.path().join(format!("randart-{seed}.log"));
        let filename = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
        let mut file = file_open(&mut StdHost, &filename, FileMode::Write, FileType::Text)
            .expect("open baseline log");

        data.artifacts.records.clone_from(&templates);
        let mut quiet_rng = rng.clone();
        generate_random_artifacts_with_log(
            &mut data,
            &player,
            &mut rng,
            &mut messages,
            &mut bus,
            seed,
            Some((&state, &mut file)),
        )
        .expect("generate artifacts with a baseline log");
        assert!(file_close(file), "close baseline log for seed {seed}");
        let logged_text = fs::read_to_string(path).expect("read randart log");
        let (ability_lines, other_lines): (Vec<_>, Vec<_>) =
            logged_text.split_inclusive('\n').partition(|line| {
                line.starts_with("Cumulative frequency of ability ")
                    || line.starts_with("Ability chosen was number: ")
            });
        let ability_log = ability_lines.concat();
        let contents = other_lines.concat();
        let ability_row = ability_rows
            .next()
            .expect("pinned ability diagnostics case")
            .split('\t')
            .collect::<Vec<_>>();
        let [ability_seed, ability_lines, ability_bytes, ability_digest] = ability_row.as_slice()
        else {
            panic!("invalid ability diagnostics row for seed {seed}");
        };
        assert_eq!(ability_seed.parse::<u32>().unwrap(), seed);
        assert_log_section(
            &ability_log,
            [ability_lines, ability_bytes, ability_digest],
            "cumulative ability tables and selections",
            seed,
        );
        let starts = contents
            .match_indices(FREQUENCY_HEADER)
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let [original_frequency, generated_frequency] = starts.as_slice() else {
            panic!("expected two frequency analyses for seed {seed}");
        };
        let generated_power = contents[*original_frequency..*generated_frequency]
            .find(POWER_HEADER)
            .expect("generated power pass before its frequency analysis")
            + *original_frequency;
        let design_start = contents[*original_frequency..generated_power]
            .find(DESIGN_HEADER)
            .expect("design diagnostics before generated power")
            + *original_frequency;
        assert_log_section(
            &contents[..*original_frequency],
            [lines, bytes, digest],
            "baseline power",
            seed,
        );
        let power_row = generated_power_rows
            .next()
            .expect("pinned generated power case")
            .split('\t')
            .collect::<Vec<_>>();
        let [power_seed, power_lines, power_bytes, power_digest] = power_row.as_slice() else {
            panic!("invalid generated power row for seed {seed}");
        };
        assert_eq!(power_seed.parse::<u32>().unwrap(), seed);
        assert_log_section(
            &contents[generated_power..*generated_frequency],
            [power_lines, power_bytes, power_digest],
            "generated power",
            seed,
        );

        let supercharge = contents[design_start..generated_power]
            .split_inclusive('\n')
            .filter(|line| is_supercharge_diagnostic(line))
            .collect::<String>();
        let supercharge_row = supercharge_rows
            .next()
            .expect("pinned supercharge case")
            .split('\t')
            .collect::<Vec<_>>();
        let [super_seed, super_lines, super_bytes, super_digest] = supercharge_row.as_slice()
        else {
            panic!("invalid supercharge row for seed {seed}");
        };
        assert_eq!(super_seed.parse::<u32>().unwrap(), seed);
        assert_log_section(
            &supercharge,
            [super_lines, super_bytes, super_digest],
            "supercharge diagnostics",
            seed,
        );

        let design_row = design_rows
            .next()
            .expect("pinned design diagnostics case")
            .split('\t')
            .collect::<Vec<_>>();
        let [design_seed, design_lines, design_bytes, design_digest] = design_row.as_slice() else {
            panic!("invalid design diagnostics row for seed {seed}");
        };
        assert_eq!(design_seed.parse::<u32>().unwrap(), seed);
        let (base_prep, intermediate_power, evaluation_count) =
            select_intermediate_power(&contents[design_start..generated_power]);
        let intermediate_row = intermediate_rows
            .next()
            .expect("pinned intermediate power case")
            .split('\t')
            .collect::<Vec<_>>();
        let [power_seed, evaluations, lines, bytes, digest] = intermediate_row.as_slice() else {
            panic!("invalid intermediate power row for seed {seed}");
        };
        assert_eq!(power_seed.parse::<u32>().unwrap(), seed);
        assert_eq!(
            evaluation_count,
            evaluations.parse::<usize>().unwrap(),
            "seed {seed}"
        );
        assert_log_section(
            &intermediate_power,
            [lines, bytes, digest],
            "intermediate power diagnostics",
            seed,
        );
        let base_prep = base_prep.as_str();
        let design = base_prep
            .split_inclusive('\n')
            .filter(|line| {
                !line.starts_with("Creating ") && !line.starts_with("Assigned basic stats, ")
            })
            .collect::<String>();
        assert_log_section(
            &design,
            [design_lines, design_bytes, design_digest],
            "design diagnostics",
            seed,
        );
        let base_prep_row = base_prep_rows
            .next()
            .expect("pinned base preparation case")
            .split('\t')
            .collect::<Vec<_>>();
        let [base_seed, base_lines, base_bytes, base_digest] = base_prep_row.as_slice() else {
            panic!("invalid base preparation row for seed {seed}");
        };
        assert_eq!(base_seed.parse::<u32>().unwrap(), seed);
        assert_log_section(
            base_prep,
            [base_lines, base_bytes, base_digest],
            "design diagnostics with base preparation",
            seed,
        );

        for (phase, section) in [
            ("original", &contents[*original_frequency..design_start]),
            ("generated", &contents[*generated_frequency..]),
        ] {
            let row = frequency_rows.next().expect("pinned frequency case");
            let columns = row.split('\t').collect::<Vec<_>>();
            let [row_seed, row_phase, lines, bytes, digest] = columns.as_slice() else {
                panic!("invalid frequency row for seed {seed}, phase {phase}");
            };
            assert_eq!(row_seed.parse::<u32>().unwrap(), seed);
            assert_eq!(*row_phase, phase);
            assert_log_section(
                section,
                [lines, bytes, digest],
                &format!("{phase} frequency"),
                seed,
            );
        }
        assert!(!rng.rand_quick, "resume the complex RNG for seed {seed}");
        assert_eq!(
            rng.rand_value,
            quick_checkpoint.parse::<u32>().unwrap(),
            "quick RNG for seed {seed}"
        );
        assert_eq!(
            (rng.state, rng.state_i),
            (quiet_rng.state, quiet_rng.state_i)
        );

        let logged = data.artifacts.records.clone();
        data.artifacts.records.clone_from(&templates);
        generate_random_artifacts(
            &mut data,
            &player,
            &mut quiet_rng,
            &mut messages,
            &mut bus,
            seed,
        )
        .expect("generate artifacts without a log");
        assert_eq!(data.artifacts.records, logged, "artifacts for seed {seed}");
        assert_eq!(rng, quiet_rng, "RNG state for seed {seed}");
    }
    assert_eq!(ability_rows.next(), None);
    assert_eq!(rows.next(), None);
    assert_eq!(frequency_rows.next(), None);
    assert_eq!(generated_power_rows.next(), None);
    assert_eq!(supercharge_rows.next(), None);
    assert_eq!(design_rows.next(), None);
    assert_eq!(base_prep_rows.next(), None);
    assert_eq!(intermediate_rows.next(), None);
}
