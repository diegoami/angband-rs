//! Compare complete original artifact power logs with pinned C.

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

#[test]
fn original_power_logs_match_pinned_c_without_changing_generation() {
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
        let contents = fs::read(path).expect("read baseline log");
        assert_eq!(
            contents.iter().filter(|&&byte| byte == b'\n').count(),
            lines.parse::<usize>().unwrap(),
            "lines for seed {seed}"
        );
        assert_eq!(
            contents.len(),
            bytes.parse::<usize>().unwrap(),
            "size for seed {seed}"
        );
        assert_eq!(sha256_hex(&contents), *digest, "digest for seed {seed}");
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
    assert_eq!(rows.next(), None);
}
