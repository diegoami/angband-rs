//! `parity check --vector rng` for the Rust generators (T2.1): the same rotation of
//! calls the oracle's `vec-rng` makes (`engine/frontend/vec_z.c:capture_rng`), run on
//! `angband::base::rand`, written as a candidate vector and compared with
//! `parity/reference/z/rng.json` by the parity crate's own comparator.

mod common;

use angband::base::rand::*;
use angband::types::misc::{Aspect, RandomValue};
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";
const ROTATION: [&str; 16] = [
    "Rand_div(1000)",
    "randint0(100)",
    "randint1(100)",
    "rand_range(-50,50)",
    "rand_spread(20,10)",
    "one_in_(17)",
    "damroll(3,6)",
    "damcalc(3,6,aspect)",
    "m_bonus(20,level)",
    "m_bonus_calc(20,level,aspect)",
    "Rand_normal(100,20)",
    "Rand_sample(50,100,-50,20,30)",
    "random_chance_check(percent/10)",
    "random_chance_scaled(percent/10,1000)",
    "randcalc({2,3,6,4},level,aspect)",
    "randcalc_valid | randcalc_varies<<1",
];
const ASPECT_ORDER: [&str; 5] = ["MINIMISE", "AVERAGE", "MAXIMISE", "EXTREMIFY", "RANDOMISE"];
const ASPECTS: [Aspect; 5] = [
    Aspect::MINIMISE,
    Aspect::AVERAGE,
    Aspect::MAXIMISE,
    Aspect::EXTREMIFY,
    Aspect::RANDOMISE,
];
const SEEDS: [u32; 4] = [0, 1, 305419896, u32::MAX];
const SIMPLE_BOUNDS: [u32; 4] = [1, 2, 17, 1_000_000];

/// FNV-1a over the little-endian bytes of each `u32` (`vec_z.c:hash_u32`).
fn hash_u32(hash: &mut u64, value: u32) {
    for byte in value.to_le_bytes() {
        *hash ^= u64::from(byte);
        *hash = hash.wrapping_mul(1099511628211);
    }
}

const FNV_BASIS: u64 = 14695981039346656037;

fn array(values: &[i32]) -> String {
    let items: Vec<String> = values.iter().map(i32::to_string).collect();
    format!("[{}]", items.join(", "))
}

fn strings(values: &[&str]) -> String {
    let items: Vec<String> = values.iter().map(|value| format!("{value:?}")).collect();
    format!("[{}]", items.join(", "))
}

fn rng_mode(quick: bool, seed: u32) -> String {
    let mut rng = Rng::default();
    rng.rand_quick = quick;
    rng.rand_value = seed;
    rng.state_i = 0;
    rand_state_init(&mut rng, seed);
    let (mut hash, mut first, mut last) = (FNV_BASIS, [0i32; 8], [0i32; 8]);
    for i in 0u32..100_000 {
        let chance = RandomChance {
            numerator: ((i / 16) % 11) as i32,
            denominator: 10,
        };
        let value = RandomValue {
            base: 2,
            dice: 3,
            sides: 6,
            m_bonus: 4,
        };
        let level = ((i / 16) % 140) as i32;
        let aspect = ASPECTS[((i / 16) % 5) as usize];
        let result: i32 = match i % 16 {
            0 => rand_div(&mut rng, 1000) as i32,
            1 => rng.randint0(100),
            2 => rng.randint1(100),
            3 => rand_range(&mut rng, -50, 50),
            4 => rng.rand_spread(20, 10),
            5 => i32::from(rng.one_in_(17)),
            6 => damroll(&mut rng, 3, 6),
            7 => damcalc(&mut rng, 3, 6, aspect),
            8 => i32::from(m_bonus(&mut rng, 20, level)),
            9 => i32::from(m_bonus_calc(&mut rng, 20, level, aspect)),
            10 => i32::from(rand_normal(&mut rng, 100, 20)),
            11 => rand_sample(&mut rng, 50, 100, -50, 20, 30),
            12 => i32::from(random_chance_check(&mut rng, chance)),
            13 => random_chance_scaled(chance, 1000),
            14 => randcalc(&mut rng, value, level, aspect),
            _ => {
                let minimum = randcalc(&mut rng, value, level, Aspect::MINIMISE);
                i32::from(randcalc_valid(&mut rng, value, minimum))
                    | (i32::from(randcalc_varies(&mut rng, value)) << 1)
            }
        };
        if i < 8 {
            first[i as usize] = result;
        }
        if i >= 100_000 - 8 {
            last[(i - (100_000 - 8)) as usize] = result;
        }
        hash_u32(&mut hash, result as u32);
    }
    let mut state_hash = FNV_BASIS;
    for word in rng.state {
        hash_u32(&mut state_hash, word);
    }
    let (kind, generator) = if quick {
        ("quick", "quick")
    } else {
        ("well", "WELL1024a")
    };
    format!(
        r#"{{"name": "{kind}-seed-{seed}", "generator": "{generator}", "seed": {seed}, "draws": 100000, "rotation": {}, "aspect_order": {}, "first": {}, "last": {}, "digest_fnv1a64_le_u32": "{hash:016x}", "Rand_value": {}, "state_i": {}, "STATE_fnv1a64_le_u32": "{state_hash:016x}"}}"#,
        strings(&ROTATION),
        strings(&ASPECT_ORDER),
        array(&first),
        array(&last),
        rng.rand_value,
        rng.state_i,
    )
}

fn simple_case() -> String {
    let mut rng = Rng::default();
    let (mut hash, mut first, mut last) = (FNV_BASIS, [0i32; 8], [0i32; 8]);
    for i in 0usize..1000 {
        let bound = SIMPLE_BOUNDS[i % SIMPLE_BOUNDS.len()];
        // the oracle's capture fixes time 0 and process id 1 (09-rng-trace.patch)
        let result = rand_simple_with(&mut rng, bound, 0, 1);
        if i < 8 {
            first[i] = result as i32;
        }
        if i >= 992 {
            last[i - 992] = result as i32;
        }
        hash_u32(&mut hash, bound);
        hash_u32(&mut hash, result);
    }
    let bounds: Vec<i32> = SIMPLE_BOUNDS.iter().map(|&bound| bound as i32).collect();
    format!(
        r#"{{"name": "simple-fixed-time-and-pid", "draws": 1000, "time_equivalent": 0, "pid_equivalent": 1, "bounds": {}, "first": {}, "last": {}, "digest_fnv1a64_le_bound_result": "{hash:016x}"}}"#,
        array(&bounds),
        array(&first),
        array(&last),
    )
}

/// The candidate vector: the oracle's cases, produced by the Rust generators.
fn candidate() -> String {
    let build_keys = [
        "build_name",
        "git_rev",
        "inputs_dirty",
        "source_sha256",
        "binary",
        "binary_sha256",
        "platform",
        "libc",
        "cc",
        "arg_order",
        "allow_other_games",
        "build_type",
        "angband_trace",
        "cmake",
    ];
    let mut build = String::from(r#""impl": "rust""#);
    for key in build_keys {
        build.push_str(&format!(r#", "{key}": "n/a: the Rust producer""#));
    }
    build.push_str(&format!(r#", "engine_upstream": "{PIN}""#));
    let mut cases = Vec::new();
    for quick in [true, false] {
        for seed in SEEDS {
            cases.push(rng_mode(quick, seed));
        }
    }
    cases.push(simple_case());
    format!(
        r#"{{"format": "angband-rs/vector@1", "name": "vec-rng", "build": {{{build}}}, "cases": [{}]}}"#,
        cases.join(",\n")
    )
}

fn repository() -> Repository {
    Repository::new(repository_root())
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-rng");
    let path = directory.path().join("rng.json");
    std::fs::write(&path, text).unwrap();
    repository()
        .check(&Check::Vector("rng".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_generators_reproduce_every_case_of_the_recorded_rng_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("9 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_generator_is_caught_by_the_comparator() {
    // one wrong constant in the candidate's digest of the first WELL case
    let text = candidate().replacen("6a1f3c7235477628", "6a1f3c7235477629", 1);
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}

#[test]
fn an_rng_restored_from_its_saved_fields_continues_the_same_stream() {
    // the fields the savefile writes (P9.7): STATE, state_i and the quick generator's value
    let mut original = Rng::default();
    original.rand_quick = false;
    rand_state_init(&mut original, 305419896);
    for _ in 0..1234 {
        rand_div(&mut original, 1000);
    }
    let mut restored = Rng::default();
    restored.rand_quick = original.rand_quick;
    restored.rand_value = original.rand_value;
    restored.state = original.state;
    restored.state_i = original.state_i;
    for _ in 0..5000 {
        assert_eq!(rand_div(&mut original, 977), rand_div(&mut restored, 977));
    }
    assert_eq!(original.state, restored.state);
    assert_eq!(original.state_i, restored.state_i);
}
