//! Statistical check from `src/tests/object/alloc.c` at the pin.
//! RULES 26 retains its normalized G-statistic and thresholds. The Rust case
//! starts the simple RNG at the fixed pin-derived seed `0xc14fa18b`.

#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::{flag_has, flag_on};
use angband::base::rand::Rng;
use angband::list::kind_flags::KF_GOOD;
use angband::list::tvals::{TV_CHEST, TV_LIGHT, TV_POTION, TV_WAND};
use angband::obj::make::{cleanup_kind_allocations, get_obj_num, init_kind_allocations};
use angband::obj::types::{ObjectKind, KF_SIZE};
use angband::types::misc::AngbandConstants;
use angband::types::state::{GameData, GameState};
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::process::ExitCode;

struct Fixture {
    data: GameData,
    state: GameState,
    rng: Rng,
    histogram: Vec<i32>,
    expected: Vec<f64>,
}

// src/tests/object/alloc.c:setup_tests:20-68.
fn setup(_: &RunOptions) -> Result<Fixture, String> {
    let mut data = GameData {
        constants: AngbandConstants {
            k_max: 5,
            max_obj_depth: 2,
            great_obj: 20,
            ..AngbandConstants::default()
        },
        ..GameData::default()
    };
    for (index, (min, max, weight, tval, good)) in [
        (0, 1, 80, TV_LIGHT, false),
        (0, 6, 40, TV_POTION, false),
        (0, 6, 20, TV_WAND, false),
        (0, 6, 10, TV_POTION, true),
        (1, 6, 5, TV_WAND, true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut kind = ObjectKind {
            kidx: index as u32,
            tval,
            alloc_min: min,
            alloc_max: max,
            alloc_prob: weight,
            ..ObjectKind::default()
        };
        if good {
            flag_on(&mut kind.kind_flags, KF_SIZE, KF_GOOD);
        }
        data.object_kinds.records.push(kind);
    }
    let mut fixture = Fixture {
        histogram: vec![0; usize::from(data.constants.k_max)],
        expected: vec![0.0; usize::from(data.constants.k_max)],
        data,
        state: GameState::default(),
        rng: Rng::default(),
    };
    fixture.rng.rand_value = 0xc14f_a18b;
    init_kind_allocations(&fixture.data, &mut fixture.state);
    Ok(fixture)
}

// src/tests/object/alloc.c:teardown_tests:71-82.
fn teardown(fixture: &mut Fixture) -> Result<(), String> {
    cleanup_kind_allocations(&mut fixture.state);
    Ok(())
}

// src/tests/object/alloc.c:compute_gtest_statistic:94-117.
fn compute_gtest_statistic(observed: &[i32], expected: &[f64], total: i32) -> f64 {
    let mut result = 0.0;
    for (&observed, &expected) in observed.iter().zip(expected) {
        if observed == 0 {
            continue;
        }
        if expected == 0.0 {
            return 1e30;
        }
        let probability = f64::from(observed) / f64::from(total);
        result += probability * (probability / expected).ln();
    }
    2.0 * result
}

// src/tests/object/alloc.c:satisfies_chisq_criteria:125-135.
fn satisfies_chisq_criteria(value: f64, degrees_of_freedom: usize) -> bool {
    let thresholds = [10.82757, 13.81551, 16.26624, 18.46683, 20.51501];
    degrees_of_freedom > 0
        && degrees_of_freedom <= thresholds.len()
        && value < thresholds[degrees_of_freedom - 1]
}

// src/tests/object/alloc.c:compute_obj_num_expected:152-206.
fn compute_obj_num_expected(
    data: &GameData,
    level: i32,
    good: bool,
    tval: i32,
    expected: &mut [f64],
) -> usize {
    let max_depth = i32::from(data.constants.max_obj_depth);
    let boost_probability = 1.0 / f64::from(data.constants.great_obj);
    let kinds = &data.object_kinds.records;
    expected.fill(0.0);

    // Accumulate the boosted probabilities first, preserving the C operation order.
    for divisor in (0..=max_depth).rev() {
        let (multiplier, boosted_level) = if divisor == 0 {
            (1.0 - boost_probability, level)
        } else {
            (
                boost_probability / f64::from(max_depth),
                (1 + level * max_depth / divisor).min(max_depth),
            )
        };
        let eligible = |kind: &ObjectKind| {
            (!good || flag_has(&kind.kind_flags, KF_SIZE, KF_GOOD))
                && (tval == 0 || kind.tval == tval)
                && (kind.alloc_min..=kind.alloc_max).contains(&boosted_level)
        };
        let total: i32 = kinds
            .iter()
            .filter(|kind| eligible(kind))
            .map(|kind| kind.alloc_prob)
            .sum();
        if total == 0 {
            continue;
        }
        for (kind, probability) in kinds.iter().zip(&mut *expected) {
            if eligible(kind) {
                *probability += multiplier * f64::from(kind.alloc_prob) / f64::from(total);
            }
        }
    }
    expected
        .iter()
        .filter(|&&probability| probability > 0.0)
        .count()
}

// src/tests/object/alloc.c:test_get_obj_num_basic:217-304.
fn test_get_obj_num_basic(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let Fixture {
        data,
        state,
        rng,
        histogram,
        expected,
    } = fixture;
    let cases = [
        (0, 0, false),
        (1, 0, false),
        (2, 0, false),
        (1, 0, true),
        (0, TV_POTION, false),
        (1, TV_POTION, false),
        (2, TV_POTION, false),
        (1, TV_POTION, true),
    ];
    null!(get_obj_num(data, rng, state, 1, false, TV_CHEST));
    let kinds = &data.object_kinds.records;
    let trials = kinds.iter().map(|kind| kind.alloc_prob).sum::<i32>() * 30;
    for (level, tval, good) in cases {
        histogram.fill(0);
        for _ in 0..trials {
            let kind_id = get_obj_num(data, rng, state, level, good, tval);
            notnull!(kind_id);
            let index = kind_id.unwrap().0 as usize;
            require!(index < kinds.len());
            let kind = &kinds[index];
            require!(level >= kind.alloc_min);
            if good {
                require!(flag_has(&kind.kind_flags, KF_SIZE, KF_GOOD));
            }
            if tval != 0 {
                eq!(kind.tval, tval);
            }
            histogram[index] += 1;
        }
        let nonzero = compute_obj_num_expected(data, level, good, tval, expected);
        require!(nonzero >= 1);
        if nonzero == 1 {
            require!(histogram.iter().copied().max().unwrap_or(0) == trials);
        } else {
            let statistic = compute_gtest_statistic(histogram, expected, trials);
            require!(satisfies_chisq_criteria(statistic, nonzero - 1));
        }
    }
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "object/alloc",
        setup,
        teardown,
        &[TestCase {
            name: "get_obj_num_basic",
            function: test_get_obj_num_basic,
        }],
    )
}
