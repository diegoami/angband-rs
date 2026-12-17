//! Port of `src/tests/z-bitflag/bitflag.c` at the pin.
//!
//! The C's `if (verbose) { showfail(); printf(...); } return 1;` blocks are `fail!`:
//! the runner prints the failure (with the C's message, less the bit lists it
//! prints) in verbose mode and counts the test as failed. The suite seeds the
//! generator with `Rand_init()` as upstream does, so its random bit patterns differ
//! from run to run; every test checks a property that holds for any of them.

#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::*;
use angband::base::rand::{rand_init, Rng};
use angband::types::misc::Bitflag;
use angband::types::state::VariadicArg;
use common::runner::{suite_main, RunOptions, TestCase, TestFailure, TestResult};
use std::process::ExitCode;

/// `if (verbose) { showfail(); printf(...) } return 1;`
macro_rules! fail {
    ($($arg:tt)*) => {
        return Err(TestFailure::require(line!(), &format!($($arg)*)))
    };
}

/// `if (!(cond)) { <the failure above> }`
macro_rules! chk {
    ($cond:expr, $($arg:tt)*) => {
        if !($cond) {
            fail!($($arg)*);
        }
    };
}

/// The `...` of the `flags_*` functions.
fn va(flags: &[i32]) -> Vec<VariadicArg> {
    flags
        .iter()
        .map(|&f| VariadicArg::Signed(i64::from(f)))
        .collect()
}

fn setup(_options: &RunOptions) -> Result<Rng, String> {
    let mut rng = Rng::default();
    rand_init(&mut rng);
    Ok(rng)
}

fn teardown(_state: &mut Rng) -> Result<(), String> {
    Ok(())
}

/// Turn on n distinct random bits in a bitset and record their FLAG_START-based
/// indices, in ascending order, in p.
fn random_bits(rng: &mut Rng, f: &mut [Bitflag], size: usize, n: usize, p: &mut [i32]) {
    assert!(n as i32 <= flag_max(size) - FLAG_START);
    flag_wipe(f, size);
    for i in 0..n {
        let mut r = rng.randint0(flag_max(size) - FLAG_START - i as i32) + FLAG_START;
        let mut j = 0usize;

        loop {
            if j == i {
                p[i] = r;
                break;
            }
            if r < p[j] {
                let mut k = i as isize - 1;
                while k >= j as isize {
                    p[k as usize + 1] = p[k as usize];
                    k -= 1;
                }
                p[j] = r;
                break;
            }
            r += 1;
            j += 1;
        }
        let _ = flag_on(f, size, r);
    }
}

fn test_has(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f = [0 as Bitflag; 256];
    let n = f.len();

    // Test as single bytes.
    for i in 0..n {
        f[i] = i as u8;
        let result = flag_has(&f[i..], 1, FLAG_END);
        require!(!result);
        for j in 0..8 {
            let result = flag_has(&f[i..], 1, j + FLAG_START);
            let match_ = (result && (i & (1 << j)) != 0) || (!result && (i & (1 << j)) == 0);
            chk!(match_, "mismatch at bit {j} of {i:02x}");
            chk!(
                f[i] as usize == i,
                "corrupted pattern {i:02x} after checking bit {j}"
            );
        }
    }

    // Test as one large set.
    let result = flag_has(&f, n, FLAG_END);
    require!(!result);
    let mut j = 0usize;
    for i in FLAG_START..flag_max(256) {
        let result = flag_has(&f, n, i);
        let bit = 1usize << ((i - FLAG_START) % 8);
        let match_ = (result && (j & bit) != 0) || (!result && (j & bit) == 0);
        chk!(
            match_,
            "mismatch at bit {} (bit {} of chunk {j})",
            i - FLAG_START,
            (i - FLAG_START) % 8
        );
        chk!(
            f[j] as usize == j,
            "corrupted chunk {j} after checking bit {i}"
        );
        if (i - FLAG_START) % 8 == 7 {
            j += 1;
        }
    }

    ok!()
}

fn test_wipe(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f: [Bitflag; 5] = [170, 85, 170, 85, 170];
    let n = f.len() - 2;

    flag_wipe(&mut f[1..], 0);
    eq!(f[0], 170);
    eq!(f[1], 85);
    eq!(f[2], 170);

    flag_wipe(&mut f[1..], n);
    eq!(f[0], 170);
    for i in FLAG_START..flag_max(n) {
        let result = flag_has(&f[1..], n, i);

        chk!(!result, "bit {} is on", i - FLAG_START);
    }
    eq!(f[n + 1], 170);

    ok!()
}

fn test_setall(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f: [Bitflag; 4] = [85, 170, 85, 170];
    let n = f.len() - 2;

    flag_setall(&mut f[1..], 0);
    eq!(f[0], 85);
    eq!(f[1], 170);
    eq!(f[2], 85);

    flag_setall(&mut f[1..], n);
    eq!(f[0], 85);
    for i in FLAG_START..flag_max(n) {
        let result = flag_has(&f[1..], n, i);

        chk!(result, "bit {} is off", i - FLAG_START);
    }
    eq!(f[n + 1], 170);

    ok!()
}

fn test_on(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f: [Bitflag; 6] = [170, 85, 170, 85, 170, 85];
    let n = f.len() - 2;

    flag_wipe(&mut f[1..], n);

    for i in FLAG_START..flag_max(n) {
        let changed = flag_on(&mut f[1..], n, i);

        chk!(changed, "said not changed at bit {}", i - FLAG_START);
        chk!(
            f[0] == 170,
            "leading guard chunk changed when bit {} changed",
            i - FLAG_START
        );
        for j in FLAG_START..i {
            let on = flag_has(&f[1..], n, j);
            chk!(
                on,
                "changing bit {} turned bit {} off",
                i - FLAG_START,
                j - FLAG_START
            );
        }
        let on = flag_has(&f[1..], n, i);
        chk!(on, "changing bit {} left it off", i - FLAG_START);
        for j in i + 1..flag_max(n) {
            let on = flag_has(&f[1..], n, j);
            chk!(
                !on,
                "changing bit {} turned bit {} on",
                i - FLAG_START,
                j - FLAG_START
            );
        }
        chk!(
            f[n + 1] == 85,
            "trailing guard chunk changed when bit {} changed",
            i - FLAG_START
        );
    }

    for i in FLAG_START..flag_max(n) {
        let changed = flag_on(&mut f[1..], n, i);

        chk!(!changed, "said changed at bit {}", i - FLAG_START);
        chk!(
            f[0] == 170,
            "leading guard chunk changed when setting bit {}",
            i - FLAG_START
        );
        for j in FLAG_START..i {
            let on = flag_has(&f[1..], n, j);
            chk!(
                on,
                "setting bit {} turned bit {} off",
                i - FLAG_START,
                j - FLAG_START
            );
        }
        let on = flag_has(&f[1..], n, i);
        chk!(on, "setting bit {} turned it off", i - FLAG_START);
        for j in i + 1..flag_max(n) {
            let on = flag_has(&f[1..], n, j);
            chk!(
                on,
                "setting bit {} turned bit {} off",
                i - FLAG_START,
                j - FLAG_START
            );
        }
        chk!(
            f[n + 1] == 85,
            "trailing guard chunk changed when setting bit {}",
            i - FLAG_START
        );
    }

    ok!()
}

fn test_off(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f: [Bitflag; 6] = [85, 170, 85, 170, 85, 170];
    let n = f.len() - 2;

    flag_setall(&mut f[1..], n);

    for i in (FLAG_START..flag_max(n)).rev() {
        let changed = flag_off(&mut f[1..], n, i);

        chk!(changed, "said not changed at bit {}", i - FLAG_START);
        chk!(
            f[n + 1] == 170,
            "trailing guard chunk changed when bit {} changed",
            i - FLAG_START
        );
        for j in (i + 1..flag_max(n)).rev() {
            let on = flag_has(&f[1..], n, j);
            chk!(
                !on,
                "changing bit {} turned bit {} on",
                i - FLAG_START,
                j - FLAG_START
            );
        }
        let on = flag_has(&f[1..], n, i);
        chk!(!on, "changing bit {} left it on", i - FLAG_START);
        for j in (FLAG_START..i).rev() {
            let on = flag_has(&f[1..], n, j);
            chk!(
                on,
                "changing bit {} turned bit {} off",
                i - FLAG_START,
                j - FLAG_START
            );
        }
        chk!(
            f[0] == 85,
            "leading guard chunk changed when bit {} changed",
            i - FLAG_START
        );
    }

    for i in (FLAG_START..flag_max(n)).rev() {
        let changed = flag_off(&mut f[1..], n, i);

        chk!(!changed, "said changed at bit {}", i - FLAG_START);
        chk!(
            f[n + 1] == 170,
            "trailing guard chunk changed when setting bit {}",
            i - FLAG_START
        );
        for j in (i + 1..flag_max(n)).rev() {
            let on = flag_has(&f[1..], n, j);
            chk!(
                !on,
                "setting bit {} turned bit {} on",
                i - FLAG_START,
                j - FLAG_START
            );
        }
        let on = flag_has(&f[1..], n, i);
        chk!(!on, "setting bit {} turned it on", i - FLAG_START);
        for j in (FLAG_START..i).rev() {
            let on = flag_has(&f[1..], n, j);
            chk!(
                !on,
                "setting bit {} turned bit {} on",
                i - FLAG_START,
                j - FLAG_START
            );
        }
        chk!(
            f[0] == 85,
            "leading guard chunk changed when setting bit {}",
            i - FLAG_START
        );
    }

    ok!()
}

fn test_negate(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f: [Bitflag; 5] = [170, 85, 170, 85, 170];
    let n = f.len() - 2;
    let mut p = [0i32; 12];

    flag_negate(&mut f[1..], 0);
    eq!(f[0], 170);
    eq!(f[1], 85);
    eq!(f[2], 170);

    flag_wipe(&mut f[1..], n);
    flag_negate(&mut f[1..], n);
    eq!(f[0], 170);
    for i in FLAG_START..flag_max(n) {
        let on = flag_has(&f[1..], n, i);
        chk!(on, "left bit {} off", i - FLAG_START);
    }
    eq!(f[n + 1], 170);

    flag_negate(&mut f[1..], n);
    eq!(f[0], 170);
    for i in FLAG_START..flag_max(n) {
        let on = flag_has(&f[1..], n, i);
        chk!(!on, "left bit {} on", i - FLAG_START);
    }
    eq!(f[n + 1], 170);

    let count = p.len();
    random_bits(rng, &mut f[1..], n, count, &mut p);
    flag_negate(&mut f[1..], n);
    eq!(f[0], 170);
    for i in FLAG_START..flag_max(n) {
        let mut j = 0;
        let on = flag_has(&f[1..], n, i);
        loop {
            if j == p.len() {
                chk!(
                    on,
                    "bit {} is off; all bits but these should be on: {:?}",
                    i - FLAG_START,
                    p
                );
                break;
            }
            if i == p[j] {
                chk!(
                    !on,
                    "bit {} is on; all bits but these should be on: {:?}",
                    i - FLAG_START,
                    p
                );
                break;
            }
            j += 1;
        }
    }
    eq!(f[n + 1], 170);

    flag_negate(&mut f[1..], n);
    eq!(f[0], 170);
    for i in FLAG_START..flag_max(n) {
        let mut j = 0;
        let on = flag_has(&f[1..], n, i);
        loop {
            if j == p.len() {
                chk!(
                    !on,
                    "bit {} is on; all bits but these should be off: {:?}",
                    i - FLAG_START,
                    p
                );
                break;
            }
            if i == p[j] {
                chk!(
                    on,
                    "bit {} is off; all bits but these should be off: {:?}",
                    i - FLAG_START,
                    p
                );
                break;
            }
            j += 1;
        }
    }
    eq!(f[n + 1], 170);

    ok!()
}

fn test_next(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f = [0 as Bitflag; 4];
    let n = f.len();
    let mut p = [0i32; 8];

    flag_wipe(&mut f, n);
    for i in FLAG_START..=flag_max(n) + 1 {
        let result = flag_next(&f, n, i);
        chk!(
            result == FLAG_END,
            "got {result} rather than FLAG_END ({FLAG_END})"
        );
    }

    flag_setall(&mut f, n);
    for i in FLAG_START..flag_max(n) {
        let result = flag_next(&f, n, i);
        chk!(result == i, "got {result} rather than {i}");
    }
    let result = flag_next(&f, n, flag_max(n));
    eq!(result, FLAG_END);
    let result = flag_next(&f, n, flag_max(n) + 1);
    eq!(result, FLAG_END);

    for i in 1..=p.len() {
        for _j in 0..8 {
            random_bits(rng, &mut f, n, i, &mut p);
            let mut kk = 0usize;
            let mut expected = p[0];
            for k in FLAG_START..flag_max(n) + 2 {
                let result = flag_next(&f, n, k);
                chk!(
                    result == expected,
                    "got {result} rather than {expected} with {i} bits on: {:?}",
                    &p[..i]
                );
                if k == expected {
                    if kk < i - 1 {
                        kk += 1;
                        expected = p[kk];
                    } else {
                        expected = FLAG_END;
                    }
                }
            }

            flag_negate(&mut f, n);
            for k in FLAG_START..flag_max(n) + 2 {
                let mut expected = k;
                let mut kk = 0usize;
                while kk < i - 1 && expected > p[kk] {
                    kk += 1;
                }
                loop {
                    if expected < p[kk] {
                        break;
                    }
                    if expected > p[kk] {
                        assert!(kk == i - 1);
                        if expected >= flag_max(n) {
                            expected = FLAG_END;
                        }
                        break;
                    }
                    if p[kk] == flag_max(n) - 1 {
                        expected = FLAG_END;
                        break;
                    }
                    expected += 1;
                    if kk == i - 1 {
                        break;
                    }
                    kk += 1;
                }
                let result = flag_next(&f, n, k);
                chk!(
                    result == expected,
                    "got {result} rather than {expected} with {i} bits set before negation: {:?}",
                    &p[..i]
                );
            }
        }
    }

    ok!()
}

fn test_count(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f = [0 as Bitflag; 2];
    let n = f.len();
    let mut p = [0i32; 6];

    flag_wipe(&mut f, n);
    let result = flag_count(&f, n);
    eq!(result, 0);

    flag_setall(&mut f, n);
    let result = flag_count(&f, n);
    eq!(result, flag_max(n) - FLAG_START);

    for i in 1..=p.len() {
        for _j in 0..8 {
            random_bits(rng, &mut f, n, i, &mut p);
            let result = flag_count(&f, n);
            chk!(
                result == i as i32,
                "got {result} but expected {i} with these bits on: {:?}",
                &p[..i]
            );
            flag_negate(&mut f, n);
            let result = flag_count(&f, n);
            chk!(
                result == flag_max(n) - FLAG_START - i as i32,
                "got {result} but expected {} with these bits off: {:?}",
                flag_max(n) - FLAG_START - i as i32,
                &p[..i]
            );
        }
    }

    ok!()
}

fn test_is_empty(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f = [0 as Bitflag; 3];
    let n = f.len();
    let mut p = [0i32; 9];

    flag_setall(&mut f, n);
    let result = flag_is_empty(&f, n);
    require!(!result);

    flag_wipe(&mut f, n);
    let result = flag_is_empty(&f, n);
    require!(result);

    for i in FLAG_START..flag_max(n) {
        flag_on(&mut f, n, i);
        let result = flag_is_empty(&f, n);
        chk!(!result, "bit {} is on but flagged as empty", i - FLAG_START);
        flag_off(&mut f, n, i);
    }

    for i in 2..=p.len() {
        for _j in 0..8 {
            random_bits(rng, &mut f, n, i, &mut p);
            let result = flag_is_empty(&f, n);
            chk!(
                !result,
                "these bits are on but flagged as empty: {:?}",
                &p[..i]
            );
            flag_negate(&mut f, n);
            let result = flag_is_empty(&f, n);
            chk!(
                !result,
                "all bits but these are on but flagged as empty: {:?}",
                &p[..i]
            );
        }
    }

    ok!()
}

fn test_is_full(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f = [0 as Bitflag; 2];
    let n = f.len();
    let mut p = [0i32; 6];

    flag_wipe(&mut f, n);
    let result = flag_is_full(&f, n);
    require!(!result);

    flag_setall(&mut f, n);
    let result = flag_is_full(&f, n);
    require!(result);

    for i in FLAG_START..flag_max(n) {
        flag_off(&mut f, n, i);
        let result = flag_is_full(&f, n);
        chk!(!result, "bit {} is off but flagged as full", i - FLAG_START);
        flag_on(&mut f, n, i);
    }

    for i in 2..=p.len() {
        for _j in 0..8 {
            random_bits(rng, &mut f, n, i, &mut p);
            let result = flag_is_full(&f, n);
            chk!(
                !result,
                "all bits but these are off but flagged as full: {:?}",
                &p[..i]
            );
            flag_negate(&mut f, n);
            let result = flag_is_full(&f, n);
            chk!(
                !result,
                "all bits but these are on but flagged as full: {:?}",
                &p[..i]
            );
        }
    }

    ok!()
}

fn test_test(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f = [0 as Bitflag; 3];
    let n = f.len();
    let mut p = [0i32; 3];
    let max = flag_max(n);

    flag_wipe(&mut f, n);
    let result = flags_test(&f, n, &va(&[FLAG_END]));
    require!(!result);
    let result = flags_test_all(&f, n, &va(&[FLAG_END]));
    require!(result);
    let result = flags_test(&f, n, &va(&[FLAG_START + 2, FLAG_END]));
    require!(!result);
    let result = flags_test_all(&f, n, &va(&[FLAG_START + 2, FLAG_END]));
    require!(!result);
    let result = flags_test(&f, n, &va(&[FLAG_START, FLAG_START + 7, max - 1, FLAG_END]));
    require!(!result);
    let result = flags_test_all(&f, n, &va(&[FLAG_START, FLAG_START + 7, max - 1, FLAG_END]));
    require!(!result);

    flag_setall(&mut f, n);
    let result = flags_test(&f, n, &va(&[FLAG_END]));
    require!(!result);
    let result = flags_test_all(&f, n, &va(&[FLAG_END]));
    require!(result);
    let result = flags_test(&f, n, &va(&[FLAG_START + 6, FLAG_END]));
    require!(result);
    let result = flags_test_all(&f, n, &va(&[FLAG_START + 6, FLAG_END]));
    require!(result);
    let result = flags_test(
        &f,
        n,
        &va(&[FLAG_START + 3, FLAG_START + 9, max - 5, max - 2, FLAG_END]),
    );
    require!(result);
    let result = flags_test_all(
        &f,
        n,
        &va(&[FLAG_START + 3, FLAG_START + 9, max - 5, max - 2, FLAG_END]),
    );
    require!(result);

    for _i in 0..8 {
        random_bits(rng, &mut f, n, 2, &mut p);
        let (p0, p1) = (p[0], p[1]);
        let result = flags_test(&f, n, &va(&[p0, p1, FLAG_END]));
        chk!(
            result,
            "bits {p0} and {p1} are on but flags_test() with those bits is false"
        );
        let result = flags_test_all(&f, n, &va(&[p0, p1, FLAG_END]));
        chk!(
            result,
            "bits {p0} and {p1} are on but flags_test_all() with those bits is false"
        );
        require!(result);
        let _ = flag_off(&mut f, n, p1);
        let result = flags_test(&f, n, &va(&[p0, p1, FLAG_END]));
        chk!(
            result,
            "bit {p0} is on and bit {p1} is off but flags_test() with those bits is false"
        );
        let result = flags_test_all(&f, n, &va(&[p0, p1, FLAG_END]));
        chk!(
            !result,
            "bit {p0} is on and bit {p1} is off but flags_test_all() with those bits is true"
        );
        let _ = flag_off(&mut f, n, p0);
        let _ = flag_on(&mut f, n, p1);
        let result = flags_test(&f, n, &va(&[p0, p1, FLAG_END]));
        chk!(
            result,
            "bit {p0} is off and bit {p1} is on but flags_test() with those bits is false"
        );
        let result = flags_test_all(&f, n, &va(&[p0, p1, FLAG_END]));
        chk!(
            !result,
            "bit {p0} is off and bit {p1} is on but flags_test_all() with those bits is true"
        );
        let _ = flag_on(&mut f, n, p0);
        flag_negate(&mut f, n);
        let result = flags_test(&f, n, &va(&[p0, p1, FLAG_END]));
        chk!(
            !result,
            "bits {p0} and {p1} are off but flags_test() with those bits is true"
        );
        let result = flags_test_all(&f, n, &va(&[p0, p1, FLAG_END]));
        chk!(
            !result,
            "bits {p0} and {p1} are off but flags_test_all() with those bits is true"
        );

        random_bits(rng, &mut f, n, 3, &mut p);
        let (p0, p1, p2) = (p[0], p[1], p[2]);
        let result = flags_test(&f, n, &va(&[p0, p1, p2, FLAG_END]));
        chk!(
            result,
            "bits {p0}, {p1}, and {p2} are on but flags_test() with those bits is false"
        );
        let result = flags_test_all(&f, n, &va(&[p0, p1, p2, FLAG_END]));
        chk!(
            result,
            "bits {p0}, {p1}, and {p2} are on but flags_test_all() with those bits is false"
        );
        let _ = flag_off(&mut f, n, p1);
        let result = flags_test(&f, n, &va(&[p0, p1, p2, FLAG_END]));
        chk!(
            result,
            "bits {p0} and {p2} are on and bit {p1} is off but flags_test() with all those bits is false"
        );
        let result = flags_test_all(&f, n, &va(&[p0, p1, p2, FLAG_END]));
        chk!(
            !result,
            "bits {p0} and {p2} are on and bit {p1} is off but flags_test_all() with all those bits is true"
        );
    }

    ok!()
}

fn test_clear(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f: [Bitflag; 4] = [85, 0, 0, 170];
    let n = f.len() - 2;
    let max = flag_max(n);

    flag_setall(&mut f[1..], n);
    let changed = flags_clear(&mut f[1..], n, &va(&[FLAG_END]));
    require!(!changed);
    eq!(f[0], 85);
    for i in FLAG_START..max {
        let on = flag_has(&f[1..], n, i);
        chk!(
            on,
            "flags_clear() with empty list turned off bit {}",
            i - FLAG_START
        );
    }
    eq!(f[n + 1], 170);

    // one pass of the C's repeated pattern: clear the listed flags, expect the
    // reported change, then check the guard chunks and every bit
    macro_rules! clear_and_check {
        ($list:expr, $changed:expr, $off:expr, $what:expr) => {{
            let changed = flags_clear(&mut f[1..], n, &va(&$list));
            require!(changed == $changed);
            eq!(f[0], 85);
            for i in FLAG_START..max {
                let on = flag_has(&f[1..], n, i);
                let expected_off: &[i32] = &$off;
                chk!(
                    on == !expected_off.contains(&i),
                    "flag_clear() with {} left bit {} wrong",
                    $what,
                    i - FLAG_START
                );
            }
            eq!(f[n + 1], 170);
        }};
    }
    clear_and_check!(
        [FLAG_START, max - 1, FLAG_END],
        true,
        [FLAG_START, max - 1],
        "the first and last"
    );
    clear_and_check!(
        [FLAG_START, max - 1, FLAG_END],
        false,
        [FLAG_START, max - 1],
        "the first and last"
    );
    clear_and_check!(
        [FLAG_START + 1, FLAG_END],
        true,
        [FLAG_START, FLAG_START + 1, max - 1],
        "the second"
    );
    clear_and_check!(
        [FLAG_START + 1, FLAG_END],
        false,
        [FLAG_START, FLAG_START + 1, max - 1],
        "the second"
    );
    clear_and_check!(
        [max - 3, FLAG_START, FLAG_END],
        true,
        [FLAG_START, FLAG_START + 1, max - 3, max - 1],
        "the third from last and the first"
    );
    clear_and_check!(
        [max - 3, FLAG_START, FLAG_END],
        false,
        [FLAG_START, FLAG_START + 1, max - 3, max - 1],
        "the third from last and the first"
    );

    ok!()
}

fn test_set(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f: [Bitflag; 3] = [170, 85, 170];
    let n = f.len() - 2;
    let max = flag_max(n);

    flag_wipe(&mut f[1..], n);
    let changed = flags_set(&mut f[1..], n, &va(&[FLAG_END]));
    require!(!changed);
    eq!(f[0], 170);
    for i in FLAG_START..max {
        let on = flag_has(&f[1..], n, i);
        chk!(
            !on,
            "flags_set() with empty list turned on bit {}",
            i - FLAG_START
        );
    }
    eq!(f[n + 1], 170);

    macro_rules! set_and_check {
        ($list:expr, $changed:expr, $on:expr, $what:expr) => {{
            let changed = flags_set(&mut f[1..], n, &va(&$list));
            require!(changed == $changed);
            eq!(f[0], 170);
            let expected_on: &[i32] = &$on;
            for i in FLAG_START..max {
                let on = flag_has(&f[1..], n, i);
                chk!(
                    on == expected_on.contains(&i),
                    "flags_set() with {} left bit {} wrong",
                    $what,
                    i - FLAG_START
                );
            }
            eq!(f[n + 1], 170);
        }};
    }
    set_and_check!(
        [max - 4, FLAG_START, FLAG_END],
        true,
        [FLAG_START, max - 4],
        "the fourth from last and the first"
    );
    set_and_check!(
        [max - 4, FLAG_START, FLAG_END],
        false,
        [FLAG_START, max - 4],
        "the fourth from last and the first"
    );
    set_and_check!(
        [FLAG_START + 1, FLAG_START, FLAG_END],
        true,
        [FLAG_START, FLAG_START + 1, max - 4],
        "the first two"
    );
    set_and_check!(
        [FLAG_START + 1, FLAG_START, FLAG_END],
        false,
        [FLAG_START, FLAG_START + 1, max - 4],
        "the first two"
    );

    ok!()
}

fn test_init(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f: [Bitflag; 3] = [85, 170, 85];
    let n = f.len() - 2;
    let max = flag_max(n);

    flag_wipe(&mut f[1..], n);
    flags_init(&mut f[1..], n, &va(&[FLAG_END]));
    eq!(f[0], 85);
    for i in FLAG_START..max {
        let on = flag_has(&f[1..], n, i);
        chk!(
            !on,
            "flags_init() with empty list set bit {}",
            i - FLAG_START
        );
    }
    eq!(f[n + 1], 85);

    for list in [vec![FLAG_START + 1, max - 3], vec![FLAG_START + 7]] {
        let mut args = list.clone();
        args.push(FLAG_END);
        flags_init(&mut f[1..], n, &va(&args));
        eq!(f[0], 85);
        for i in FLAG_START..max {
            let on = flag_has(&f[1..], n, i);
            chk!(
                on == list.contains(&i),
                "flags_init() with {list:?} left bit {} wrong",
                i - FLAG_START
            );
        }
        eq!(f[n + 1], 85);
    }

    ok!()
}

fn test_copy(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f0: [Bitflag; 7] = [170, 85, 170, 85, 170, 85, 170];
    let mut f1 = [0 as Bitflag; 5];
    let n = f0.len() - 2;
    let mut p = [0i32; 8];

    flag_wipe(&mut f1, n);
    flag_copy(&mut f0[1..], &f1, 0);
    eq!(f0[0], 170);
    eq!(f0[1], 85);
    eq!(f0[2], 170);

    flag_copy(&mut f0[1..], &f1, n);
    eq!(f0[0], 170);
    for i in FLAG_START..flag_max(n) {
        let on0 = flag_has(&f0[1..], n, i);
        chk!(!on0, "bit {} is on", i - FLAG_START);
    }
    eq!(f0[n + 1], 170);
    let result = flag_is_empty(&f1, n);
    require!(result);

    flag_setall(&mut f1, n);
    flag_copy(&mut f0[1..], &f1, n);
    eq!(f0[0], 170);
    for i in FLAG_START..flag_max(n) {
        let on0 = flag_has(&f0[1..], n, i);
        chk!(on0, "bit {} is off", i - FLAG_START);
    }
    eq!(f0[n + 1], 170);
    let result = flag_is_full(&f1, n);
    require!(result);

    for _i in 1..p.len() {
        for j in 0..8 {
            random_bits(rng, &mut f1, n, j, &mut p);
            flag_copy(&mut f0[1..], &f1, n);
            eq!(f0[0], 170);
            for k in FLAG_START..flag_max(n) {
                let on0 = flag_has(&f0[1..], n, k);
                let on1 = flag_has(&f1, n, k);
                chk!(
                    on0 == on1,
                    "mismatch at bit {}; source has {j} random bits on: {:?}",
                    k - FLAG_START,
                    &p[..j]
                );
            }
            eq!(f0[n + 1], 170);
        }
    }

    ok!()
}

fn test_is_equal(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f0 = [0 as Bitflag; 5];
    let mut f1 = [0 as Bitflag; 5];
    let n = f0.len();
    let mut p = [0i32; 10];

    flag_wipe(&mut f0, n);
    flag_wipe(&mut f1, n);
    let result = flag_is_equal(&f0, &f1, n);
    require!(result);
    let result = flag_is_equal(&f1, &f0, n);
    require!(result);

    flag_setall(&mut f1, n);
    let result = flag_is_equal(&f0, &f1, n);
    require!(!result);
    let result = flag_is_equal(&f1, &f0, n);
    require!(!result);

    for i in 1..p.len() {
        for _j in 0..8 {
            random_bits(rng, &mut f1, n, i, &mut p);
            flag_copy(&mut f0, &f1, n);
            let result = flag_is_equal(&f0, &f1, n);
            chk!(result, "not equal with {i} bits on: {:?}", &p[..i]);
            require!(result);
            let result = flag_is_equal(&f1, &f0, n);
            chk!(result, "not equal with {i} bits on: {:?}", &p[..i]);

            let k = rng.randint0(i as i32) as usize;
            flag_off(&mut f0, n, p[k]);
            let result = flag_is_equal(&f0, &f1, n);
            chk!(
                !result,
                "equal with mismatch at bit {} and {i} bits on in the second set: {:?}",
                p[k],
                &p[..i]
            );
            let result = flag_is_equal(&f1, &f0, n);
            chk!(
                !result,
                "equal with mismatch at bit {} and {i} bits on in the first set: {:?}",
                p[k],
                &p[..i]
            );

            flag_wipe(&mut f0, n);
            let result = flag_is_equal(&f0, &f1, n);
            chk!(
                !result,
                "equal with set 1 empty and set 2 having {i} bits on: {:?}",
                &p[..i]
            );
            let result = flag_is_equal(&f1, &f0, n);
            chk!(
                !result,
                "equal with set 2 empty and set 1 having {i} bits on: {:?}",
                &p[..i]
            );

            flag_setall(&mut f0, n);
            let result = flag_is_equal(&f0, &f1, n);
            chk!(
                !result,
                "equal with set 1 full and set 2 having {i} bits on: {:?}",
                &p[..i]
            );
            let result = flag_is_equal(&f1, &f0, n);
            chk!(
                !result,
                "equal with set 2 full and set 1 having {i} bits on: {:?}",
                &p[..i]
            );
        }
    }

    ok!()
}

fn test_is_inter(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f0 = [0 as Bitflag; 3];
    let mut f1 = [0 as Bitflag; 3];
    let n = f0.len();
    let mut p = [0i32; 5];

    flag_wipe(&mut f0, n);
    flag_wipe(&mut f1, n);
    let result = flag_is_inter(&f0, &f1, 0);
    require!(!result);
    let result = flag_is_inter(&f0, &f1, n);
    require!(!result);

    flag_setall(&mut f0, n);
    let result = flag_is_inter(&f0, &f1, 0);
    require!(!result);
    let result = flag_is_inter(&f0, &f1, n);
    require!(!result);
    let result = flag_is_inter(&f1, &f0, n);
    require!(!result);

    flag_setall(&mut f1, n);
    let result = flag_is_inter(&f0, &f1, 0);
    require!(!result);
    let result = flag_is_inter(&f0, &f1, n);
    require!(result);
    let result = flag_is_inter(&f1, &f0, n);
    require!(result);

    for i in 1..p.len() {
        for _j in 0..8 {
            random_bits(rng, &mut f0, n, i, &mut p);
            flag_wipe(&mut f1, n);
            let result = flag_is_inter(&f0, &f1, n);
            chk!(
                !result,
                "intersection between empty set and set with {i} bits on: {:?}",
                &p[..i]
            );
            let result = flag_is_inter(&f1, &f0, n);
            chk!(
                !result,
                "intersection between empty set and set with {i} bits on: {:?}",
                &p[..i]
            );

            flag_setall(&mut f1, n);
            let result = flag_is_inter(&f0, &f1, n);
            chk!(
                result,
                "no intersection between full set and set with {i} bits on: {:?}",
                &p[..i]
            );
            let result = flag_is_inter(&f1, &f0, n);
            chk!(
                result,
                "no intersection between full set and set with {i} bits on: {:?}",
                &p[..i]
            );

            flag_copy(&mut f1, &f0, n);
            flag_negate(&mut f1, n);
            let result = flag_is_inter(&f0, &f1, n);
            chk!(
                !result,
                "intersection set with {i} bits set and its negation: {:?}",
                &p[..i]
            );
            let result = flag_is_inter(&f1, &f0, n);
            chk!(
                !result,
                "intersection set with {i} bits set and its negation: {:?}",
                &p[..i]
            );

            flag_copy(&mut f1, &f0, n);
            let k = rng.randint0(i as i32) as usize;
            let _ = flag_off(&mut f1, n, p[k]);
            let result = flag_is_inter(&f0, &f1, n);
            if i == 1 && result {
                fail!(
                    "intersection between empty set and set with {i} bits on: {:?}",
                    &p[..i]
                );
            } else if i != 1 && !result {
                fail!("no intersection between sets with mismatch at bit {} and {i} bits on in the first set: {:?}", p[k], &p[..i]);
            }
            let result = flag_is_inter(&f1, &f0, n);
            if i == 1 && result {
                fail!(
                    "intersection between empty set and set with {i} bits on: {:?}",
                    &p[..i]
                );
            } else if i != 1 && !result {
                fail!("no intersection between sets with mismatch at bit {} and {i} bits on in the second set: {:?}", p[k], &p[..i]);
            }
        }
    }

    ok!()
}

fn test_is_subset(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f0 = [0 as Bitflag; 4];
    let mut f1 = [0 as Bitflag; 4];
    let n = f0.len();
    let mut p = [0i32; 7];

    // With an empty set as the second set, flag_is_subset() returns true.
    flag_wipe(&mut f0, n);
    flag_wipe(&mut f1, n);
    let result = flag_is_subset(&f0, &f1, n);
    require!(result);
    let result = flag_is_subset(&f1, &f0, n);
    require!(result);

    flag_setall(&mut f0, n);
    let result = flag_is_subset(&f0, &f1, n);
    require!(result);
    let result = flag_is_subset(&f1, &f0, n);
    require!(!result);

    flag_setall(&mut f1, n);
    let result = flag_is_subset(&f0, &f1, n);
    require!(result);
    let result = flag_is_subset(&f1, &f0, n);
    require!(result);

    let i = FLAG_START + rng.randint0(flag_max(n) - FLAG_START);
    let _ = flag_off(&mut f1, n, i);
    let result = flag_is_subset(&f0, &f1, n);
    require!(result);
    let result = flag_is_subset(&f1, &f0, n);
    require!(!result);

    flags_init(&mut f0, n, &va(&[FLAG_START, FLAG_START + 2, FLAG_END]));
    flags_init(&mut f1, n, &va(&[FLAG_START + 1, FLAG_START + 3, FLAG_END]));
    let result = flag_is_subset(&f0, &f1, n);
    require!(!result);
    let result = flag_is_subset(&f1, &f0, n);
    require!(!result);

    for i in 3..p.len() {
        random_bits(rng, &mut f0, n, i, &mut p);
        flag_wipe(&mut f1, n);
        let result = flag_is_subset(&f0, &f1, n);
        chk!(
            result,
            "empty set is not a subset of a set with {i} bits on: {:?}",
            &p[..i]
        );
        let result = flag_is_subset(&f1, &f0, n);
        chk!(
            !result,
            "set with {i} bits on is subset of the empty set: {:?}",
            &p[..i]
        );

        flag_setall(&mut f1, n);
        let result = flag_is_subset(&f0, &f1, n);
        chk!(
            !result,
            "set with all bits on is subset of set with {i} bits on: {:?}",
            &p[..i]
        );
        let result = flag_is_subset(&f1, &f0, n);
        chk!(
            result,
            "set with {i} bits on is not a subset of set with all bits on: {:?}",
            &p[..i]
        );
        require!(result);

        flag_copy(&mut f1, &f0, n);
        let j = rng.randint0(i as i32) as usize;
        let _ = flag_off(&mut f1, n, p[j]);
        let result = flag_is_subset(&f0, &f1, n);
        chk!(result, "set which only differs in having {} bit off is not a subset of set with {i} bits on: {:?}", p[j], &p[..i]);
        let result = flag_is_subset(&f1, &f0, n);
        chk!(
            !result,
            "set which has one more bit ({}) on is a subset of a set with {i} bits on: {:?}",
            p[j],
            &p[..i]
        );

        let j0 = j;
        let j = rng.randint0(i as i32) as usize;
        let _ = flag_off(&mut f1, n, p[j]);
        let result = flag_is_subset(&f0, &f1, n);
        chk!(
            result,
            "set which only differs in having two bits ({} and {}) off is not a subset of set with {i} bits on: {:?}",
            p[j0],
            p[j],
            &p[..i]
        );
        let result = flag_is_subset(&f1, &f0, n);
        chk!(
            !result,
            "set which has two more bits ({} and {}) on is a subset of a set with {i} bits on: {:?}",
            p[j0],
            p[j],
            &p[..i]
        );
    }

    ok!()
}

fn test_union(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f0: [Bitflag; 4] = [85, 170, 85, 170];
    let mut f1: [Bitflag; 4] = [85, 170, 85, 170];
    let mut f2: [Bitflag; 4] = [85, 170, 0, 0];
    let n = f0.len() - 2;
    let mut p = [0i32; 6];

    flag_wipe(&mut f0[1..], n);
    flag_setall(&mut f1[1..], n);
    let changed = flag_union(&mut f1[1..], &f0[1..], n);
    require!(!changed);
    eq!(f1[0], 85);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 170);
    eq!(f0[0], 85);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 170);

    let changed = flag_union(&mut f0[1..], &f1[1..], 0);
    require!(!changed);
    eq!(f0[0], 85);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 170);
    eq!(f1[0], 85);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 170);

    let changed = flag_union(&mut f0[1..], &f1[1..], n);
    require!(changed);
    eq!(f0[0], 85);
    let result = flag_is_full(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 170);
    eq!(f1[0], 85);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 170);

    for i in 1..=p.len() {
        random_bits(rng, &mut f2, n, i, &mut p);
        let bits = &p[..i];

        flag_wipe(&mut f0[1..], n);
        flag_copy(&mut f1[1..], &f2, n);
        let changed = flag_union(&mut f1[1..], &f0[1..], n);
        chk!(
            !changed,
            "union with empty set changes set with {i} bits on: {bits:?}"
        );
        chk!(
            f1[0] == 85,
            "union with empty set corrupted leading guard chunk of set with {i} bits on: {bits:?}"
        );
        let result = flag_is_equal(&f1[1..], &f2, n);
        chk!(
            result,
            "union with empty set changed set with {i} bits on: {bits:?}"
        );
        chk!(
            f1[n + 1] == 170,
            "union with empty set corrupted trailing guard chunk of set with {i} bits on: {bits:?}"
        );
        chk!(f0[0] == 85, "union corrupted leading guard chunk of source set; destination set had {i} bits on: {bits:?}");
        let result = flag_is_empty(&f0[1..], n);
        chk!(
            result,
            "union changed source set; destination set had {i} bits on: {bits:?}"
        );
        chk!(f0[n + 1] == 170, "union corrupted trailing guard chunk of source set; destination set had {i} bits on: {bits:?}");

        let changed = flag_union(&mut f0[1..], &f1[1..], n);
        chk!(
            changed,
            "empty set not changed by union with set which has {i} bits on: {bits:?}"
        );
        chk!(f0[0] == 85, "union corrupted leading guard chunk of destination; source set had {i} bits on: {bits:?}");
        let result = flag_is_equal(&f0[1..], &f2, n);
        chk!(
            result,
            "union of empty set with a set which has {i} bits on is not equal to the set: {bits:?}"
        );
        chk!(f0[n + 1] == 170, "union corrupted trailing guard chunk of destination; source set had {i} bits on: {bits:?}");
        chk!(
            f1[0] == 85,
            "union corrupted leading guard chunk of source set with {i} bits on: {bits:?}"
        );
        let result = flag_is_equal(&f1[1..], &f2, n);
        chk!(
            result,
            "union changed source set with {i} bits on: {bits:?}"
        );
        chk!(
            f1[n + 1] == 170,
            "union corrupted trailing guard chunk of source set with {i} bits on: {bits:?}"
        );

        flag_copy(&mut f0[1..], &f2, n);
        flag_copy(&mut f1[1..], &f2, n);
        flag_negate(&mut f1[1..], n);
        let changed = flag_union(&mut f0[1..], &f1[1..], n);
        chk!(
            changed,
            "union of set with {i} bits on and its negation did not change the set: {bits:?}"
        );
        chk!(f0[0] == 85, "union corrupted leading guard chunk of destination; source set was negation of set with {i} bits on: {bits:?}");
        let result = flag_is_full(&f0[1..], n);
        chk!(
            result,
            "union of set with {i} bits on with its negation is not full: {bits:?}"
        );
        chk!(f0[n + 1] == 170, "union corrupted trailing guard chunk of destination; source set was negation of set with {i} bits on: {bits:?}");
        chk!(f1[0] == 85, "union corrupted leading guard chunk of source set which is negation of set with {i} bits on: {bits:?}");
        flag_negate(&mut f1[1..], n);
        let result = flag_is_equal(&f1[1..], &f2, n);
        chk!(
            result,
            "union changed source set; source set was negation of a set with {i} bits on: {bits:?}"
        );
        chk!(f1[n + 1] == 170, "union corrupted trailing guard chunk of source set which is negation of set with {i} bits on: {bits:?}");

        flag_copy(&mut f0[1..], &f2, n);
        flag_negate(&mut f0[1..], n);
        flag_copy(&mut f1[1..], &f2, n);
        let changed = flag_union(&mut f0[1..], &f1[1..], n);
        chk!(
            changed,
            "union of set with {i} bits on and its negation did not change the negation: {bits:?}"
        );
        chk!(f0[0] == 85, "union corrupted leading guard chunk of destination; source set had {i} bits on: {bits:?}");
        let result = flag_is_full(&f0[1..], n);
        chk!(
            result,
            "union of set with {i} bits on with its negation is not full: {bits:?}"
        );
        chk!(f0[n + 1] == 170, "union corrupted trailing guard chunk of destination; source set had {i} bits on: {bits:?}");
        chk!(
            f1[0] == 85,
            "union corrupted leading guard chunk of source set has {i} bits on: {bits:?}"
        );
        let result = flag_is_equal(&f1[1..], &f2, n);
        chk!(
            result,
            "union changed source set; source had {i} bits on: {bits:?}"
        );
        chk!(
            f1[n + 1] == 170,
            "union corrupted trailing guard chunk of source set has {i} bits on: {bits:?}"
        );
    }

    flags_init(&mut f2, n, &va(&[FLAG_START + 1, FLAG_START + 9, FLAG_END]));
    flag_copy(&mut f0[1..], &f2, n);
    flags_init(
        &mut f1[1..],
        n,
        &va(&[FLAG_START, FLAG_START + 9, FLAG_END]),
    );
    let changed = flag_union(&mut f0[1..], &f1[1..], n);
    require!(changed);
    let result = flag_is_subset(&f0[1..], &f2, n);
    require!(result);
    let result = flag_is_subset(&f0[1..], &f1[1..], n);
    require!(result);
    eq!(f0[0], 85);
    for i in FLAG_START..flag_max(n) {
        let result = flag_has(&f0[1..], n, i);
        if i == FLAG_START || i == FLAG_START + 1 || i == FLAG_START + 9 {
            chk!(result, "bit {} is off", i - FLAG_START);
        } else {
            chk!(!result, "bit {} is on", i - FLAG_START);
        }
    }
    eq!(f0[n + 1], 170);
    eq!(f1[0], 85);
    for i in FLAG_START..flag_max(n) {
        let result = flag_has(&f1[1..], n, i);
        if i == FLAG_START || i == FLAG_START + 9 {
            chk!(result, "bit {} is off", i - FLAG_START);
        } else {
            chk!(!result, "bit {} is on", i - FLAG_START);
        }
    }
    eq!(f1[n + 1], 170);

    flag_copy(&mut f0[1..], &f2, n);
    let changed = flag_union(&mut f1[1..], &f0[1..], n);
    require!(changed);
    let result = flag_is_subset(&f1[1..], &f2, n);
    require!(result);
    let result = flag_is_subset(&f1[1..], &f0[1..], n);
    require!(result);
    eq!(f1[0], 85);
    for i in FLAG_START..flag_max(n) {
        let result = flag_has(&f1[1..], n, i);
        if i == FLAG_START || i == FLAG_START + 1 || i == FLAG_START + 9 {
            chk!(result, "bit {} is off", i - FLAG_START);
        } else {
            chk!(!result, "bit {} is on", i - FLAG_START);
        }
    }
    eq!(f1[n + 1], 170);
    eq!(f0[0], 85);
    for i in FLAG_START..flag_max(n) {
        let result = flag_has(&f0[1..], n, i);
        if i == FLAG_START + 1 || i == FLAG_START + 9 {
            chk!(result, "bit {} is off", i - FLAG_START);
        } else {
            chk!(!result, "bit {} is on", i - FLAG_START);
        }
    }
    eq!(f0[n + 1], 170);

    ok!()
}

fn test_inter(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f0: [Bitflag; 8] = [170, 85, 170, 85, 170, 85, 170, 85];
    let mut f1: [Bitflag; 8] = [170, 85, 170, 85, 170, 85, 170, 85];
    let n = f0.len() - 2;
    let mut p = [0i32; 12];
    let max = flag_max(n);

    flag_wipe(&mut f0[1..], n);
    flag_wipe(&mut f1[1..], n);
    let changed = flag_inter(&mut f0[1..], &f1[1..], 0);
    require!(!changed);
    eq!(f0[0], 170);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);
    eq!(f1[0], 170);
    let result = flag_is_empty(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);

    let changed = flag_inter(&mut f0[1..], &f1[1..], n);
    require!(!changed);
    eq!(f0[0], 170);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);
    eq!(f1[0], 170);
    let result = flag_is_empty(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);

    flag_setall(&mut f1[1..], n);
    let changed = flag_inter(&mut f0[1..], &f1[1..], 0);
    require!(!changed);
    eq!(f0[0], 170);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);
    eq!(f1[0], 170);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);

    let changed = flag_inter(&mut f0[1..], &f1[1..], n);
    require!(!changed);
    eq!(f0[0], 170);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);
    eq!(f1[0], 170);
    let result = flag_is_full(&f1[1..], n);
    require!(result);

    let changed = flag_inter(&mut f1[1..], &f0[1..], 0);
    require!(!changed);
    eq!(f1[0], 170);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);
    eq!(f0[0], 170);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);

    let changed = flag_inter(&mut f1[1..], &f0[1..], n);
    require!(changed);
    eq!(f1[0], 170);
    let result = flag_is_empty(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);
    eq!(f0[0], 170);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);

    flags_init(
        &mut f0[1..],
        n,
        &va(&[FLAG_START + 4, FLAG_START + 10, max - 7, max - 1, FLAG_END]),
    );
    flags_init(
        &mut f1[1..],
        n,
        &va(&[FLAG_START + 10, max - 7, max - 2, FLAG_END]),
    );
    let changed = flag_inter(&mut f0[1..], &f1[1..], n);
    require!(changed);
    let result = flag_is_subset(&f1[1..], &f0[1..], n);
    require!(result);
    eq!(f0[0], 170);
    eq!(f1[0], 170);
    for i in FLAG_START..max {
        let result = flag_has(&f0[1..], n, i);
        if i == FLAG_START + 10 || i == max - 7 {
            chk!(result, "bit {} is off", i - FLAG_START);
        } else {
            chk!(!result, "bit {} is on", i - FLAG_START);
        }
        let result = flag_has(&f1[1..], n, i);
        if i == FLAG_START + 10 || i == max - 7 || i == max - 2 {
            chk!(result, "bit {} is off", i - FLAG_START);
        } else {
            chk!(!result, "bit {} is on", i - FLAG_START);
        }
    }
    eq!(f0[n + 1], 85);
    eq!(f1[n + 1], 85);

    for i in 1..p.len() {
        for _j in 0..8 {
            random_bits(rng, &mut f1[1..], n, i, &mut p);
            let bits = &p[..i];
            flag_wipe(&mut f0[1..], n);
            let changed = flag_inter(&mut f0[1..], &f1[1..], n);
            chk!(
                !changed,
                "empty set changed when intersected with set that has {i} bits on: {bits:?}"
            );
            chk!(f0[0] == 170, "intersection corrupted destination's leading guard chunk; source set had {i} bits on: {bits:?}");
            let result = flag_is_empty(&f0[1..], n);
            chk!(result, "empty set no longer empty after intersection with set that has {i} bits on: {bits:?}");
            chk!(f0[n + 1] == 85, "intersection corrupted destination's trailing guard chunk; source set had {i} bits on: {bits:?}");

            flag_setall(&mut f0[1..], n);
            let changed = flag_inter(&mut f0[1..], &f1[1..], n);
            chk!(
                changed,
                "full set did not change when intersected with set that has {i} bits on: {bits:?}"
            );
            chk!(f0[0] == 170, "intersection corrupted destination's leading guard chunk; source set had {i} bits on: {bits:?}");
            let result = flag_is_equal(&f0[1..], &f1[1..], n);
            chk!(result, "full set intersected with a set that has {i} bits on is not equal to that set: {bits:?}");
            chk!(f0[n + 1] == 85, "intersection corrupted destination's trailing guard chunk; source set had {i} bits on: {bits:?}");
        }
    }

    ok!()
}

fn test_diff(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f0: [Bitflag; 5] = [85, 170, 85, 170, 85];
    let mut f1: [Bitflag; 5] = [85, 170, 85, 170, 85];
    let mut f2 = [0 as Bitflag; 3];
    let n = f0.len() - 2;
    let mut p = [0i32; 7];
    let max = flag_max(n);

    flag_wipe(&mut f0[1..], n);
    flag_wipe(&mut f1[1..], n);
    let changed = flag_diff(&mut f0[1..], &f1[1..], 0);
    require!(!changed);
    eq!(f0[0], 85);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);
    eq!(f1[0], 85);
    let result = flag_is_empty(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);

    let changed = flag_diff(&mut f0[1..], &f1[1..], n);
    require!(!changed);
    eq!(f0[0], 85);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);
    eq!(f1[0], 85);
    let result = flag_is_empty(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);

    flag_setall(&mut f1[1..], n);
    let changed = flag_diff(&mut f0[1..], &f1[1..], 0);
    require!(!changed);
    eq!(f0[0], 85);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);
    eq!(f1[0], 85);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);

    let changed = flag_diff(&mut f0[1..], &f1[1..], n);
    require!(!changed);
    eq!(f0[0], 85);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);
    eq!(f1[0], 85);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);

    let changed = flag_diff(&mut f1[1..], &f0[1..], 0);
    require!(!changed);
    eq!(f1[0], 85);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);
    eq!(f0[0], 85);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);

    let changed = flag_diff(&mut f1[1..], &f0[1..], n);
    require!(!changed);
    eq!(f1[0], 85);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);
    eq!(f0[0], 85);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);

    flag_setall(&mut f0[1..], n);
    let changed = flag_diff(&mut f0[1..], &f1[1..], 0);
    require!(!changed);
    eq!(f0[0], 85);
    let result = flag_is_full(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);
    eq!(f1[0], 85);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);

    let changed = flag_diff(&mut f0[1..], &f1[1..], n);
    require!(changed);
    eq!(f0[0], 85);
    let result = flag_is_empty(&f0[1..], n);
    require!(result);
    eq!(f0[n + 1], 85);
    eq!(f1[0], 85);
    let result = flag_is_full(&f1[1..], n);
    require!(result);
    eq!(f1[n + 1], 85);

    flags_init(
        &mut f0[1..],
        n,
        &va(&[
            FLAG_START + 1,
            FLAG_START + 5,
            FLAG_START + 6,
            max - 4,
            max - 1,
            FLAG_END,
        ]),
    );
    flags_init(&mut f1[1..], n, &va(&[FLAG_START + 5, max - 1, FLAG_END]));
    let changed = flag_diff(&mut f0[1..], &f1[1..], n);
    require!(changed);
    eq!(f0[0], 85);
    for i in FLAG_START..max {
        let result = flag_has(&f0[1..], n, i);
        if i == FLAG_START + 1 || i == FLAG_START + 6 || i == max - 4 {
            chk!(result, "bit {} is off", i - FLAG_START);
        } else {
            chk!(!result, "bit {} is on", i - FLAG_START);
        }
    }
    eq!(f0[n + 1], 85);

    for i in 2..p.len() {
        for _j in 0..8 {
            random_bits(rng, &mut f2, n, i, &mut p);
            let bits = &p[..i];
            flag_copy(&mut f1[1..], &f2, n);
            flag_wipe(&mut f0[1..], n);
            let changed = flag_diff(&mut f0[1..], &f1[1..], n);
            chk!(
                !changed,
                "flag_diff() changed empty set when other set had {i} bits on: {bits:?}"
            );
            chk!(f0[0] == 85, "flag_diff() corrupted leading guard chunk of destination; other set had {i} bits on: {bits:?}");
            let result = flag_is_empty(&f0[1..], n);
            chk!(
                result,
                "flag_diff() changed empty destination set; other set had {i} bits on: {bits:?}"
            );
            chk!(f0[n + 1] == 85, "flag_diff() corrupted trailing guard chunk of destination; other set had {i} bits on: {bits:?}");
            chk!(f1[0] == 85, "flag_diff() corrupted leading guard chunk of other set which had had {i} bits on: {bits:?}");
            let result = flag_is_equal(&f1[1..], &f2, n);
            chk!(
                result,
                "flag_diff() changed other set with {i} bits set: {bits:?}"
            );
            chk!(f1[n + 1] == 85, "flag_diff() corrupted trailing guard chunk of other set which had had {i} bits on: {bits:?}");

            flag_setall(&mut f0[1..], n);
            let changed = flag_diff(&mut f0[1..], &f1[1..], n);
            chk!(
                changed,
                "flag_diff() did not change full set when other set had {i} bits on: {bits:?}"
            );
            flag_negate(&mut f0[1..], n);
            chk!(f0[0] == 85, "flag_diff() corrupted leading guard chunk of destination; other set had {i} bits on: {bits:?}");
            let result = flag_is_equal(&f0[1..], &f1[1..], n);
            chk!(result, "flag_diff() between full set and a set with {i} bits on did not yield the negation: {bits:?}");
            chk!(f0[n + 1] == 85, "flag_diff() corrupted trailing guard chunk of destination; other set had {i} bits on: {bits:?}");
            chk!(f1[0] == 85, "flag_diff() corrupted leading guard chunk of other set which had had {i} bits on: {bits:?}");
            let result = flag_is_equal(&f1[1..], &f2, n);
            chk!(
                result,
                "flag_diff() changed other set with {i} bits set: {bits:?}"
            );
            chk!(f1[n + 1] == 85, "flag_diff() corrupted trailing guard chunk of other set which had had {i} bits on: {bits:?}");

            flag_copy(&mut f0[1..], &f2, n);
            let k = rng.randint0(i as i32) as usize;
            flag_off(&mut f1[1..], n, p[k]);
            let changed = flag_diff(&mut f0[1..], &f1[1..], n);
            chk!(changed, "flag_diff() did not change set with one more bit on ({}) than the other set: {bits:?}", p[k]);
            chk!(f0[0] == 85, "flag_diff() corrupted leading guard chunk of destination; other set had {i} bits on: {bits:?}");
            let result = flag_has(&f0[1..], n, p[k]);
            chk!(result, "flag_diff() using set with one more bit on ({}) than the other set did not leave it on: {bits:?}", p[k]);
            let result = flag_off(&mut f0[1..], n, p[k]);
            chk!(result, "could not turn bit {} off when it was on", p[k]);
            let result = flag_is_empty(&f0[1..], n);
            chk!(result, "flag_diff() using set with one more bit on ({}) than the other set left other bits on: {bits:?}", p[k]);
            chk!(f0[n + 1] == 85, "flag_diff() corrupted trailing guard chunk of destination; other set had {i} bits on: {bits:?}");
            chk!(f1[0] == 85, "flag_diff() corrupted leading guard chunk of other set which had had {i} bits on: {bits:?}");
            let result = flag_on(&mut f1[1..], n, p[k]);
            chk!(
                result,
                "could not turn bit {} on when it should be off",
                p[k]
            );
            let result = flag_is_equal(&f1[1..], &f2, n);
            chk!(
                result,
                "flag_diff() changed other set with {i} bits set: {bits:?}"
            );
            chk!(f1[n + 1] == 85, "flag_diff() corrupted trailing guard chunk of other set which had had {i} bits on: {bits:?}");
        }
    }

    ok!()
}

fn test_mask(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let mut f: [Bitflag; 4] = [170, 85, 170, 85];
    let n = f.len() - 2;
    let max = flag_max(n);

    flag_wipe(&mut f[1..], n);
    let changed = flags_mask(&mut f[1..], n, &va(&[FLAG_END]));
    require!(!changed);
    eq!(f[0], 170);
    let result = flag_is_empty(&f[1..], n);
    require!(result);
    eq!(f[n + 1], 85);

    let changed = flags_mask(
        &mut f[1..],
        n,
        &va(&[FLAG_START + 3, FLAG_START + 7, max - 2, FLAG_END]),
    );
    require!(!changed);
    eq!(f[0], 170);
    let result = flag_is_empty(&f[1..], n);
    require!(result);
    eq!(f[n + 1], 85);

    flag_setall(&mut f[1..], n);
    let changed = flags_mask(&mut f[1..], n, &va(&[FLAG_END]));
    require!(changed);
    eq!(f[0], 170);
    let result = flag_is_empty(&f[1..], n);
    require!(result);
    eq!(f[n + 1], 85);

    flag_setall(&mut f[1..], n);
    let changed = flags_mask(
        &mut f[1..],
        n,
        &va(&[FLAG_START + 3, FLAG_START + 7, max - 2, FLAG_END]),
    );
    require!(changed);
    eq!(f[0], 170);
    let result = flag_has(&f[1..], n, FLAG_START + 3);
    require!(result);
    let result = flag_has(&f[1..], n, FLAG_START + 7);
    require!(result);
    let result = flag_has(&f[1..], n, max - 2);
    require!(result);
    let changed = flags_clear(
        &mut f[1..],
        n,
        &va(&[FLAG_START + 3, FLAG_START + 7, max - 2, FLAG_END]),
    );
    require!(changed);
    let result = flag_is_empty(&f[1..], n);
    require!(result);
    eq!(f[n + 1], 85);

    flags_init(
        &mut f[1..],
        n,
        &va(&[FLAG_START + 2, FLAG_START + 6, max - 4, max - 1, FLAG_END]),
    );
    let changed = flags_mask(&mut f[1..], n, &va(&[FLAG_START + 6, max - 1, FLAG_END]));
    require!(changed);
    eq!(f[0], 170);
    let result = flag_has(&f[1..], n, FLAG_START + 6);
    require!(result);
    let result = flag_has(&f[1..], n, max - 1);
    require!(result);
    let changed = flags_clear(&mut f[1..], n, &va(&[FLAG_START + 6, max - 1, FLAG_END]));
    require!(changed);
    let result = flag_is_empty(&f[1..], n);
    require!(result);
    eq!(f[n + 1], 85);

    ok!()
}

fn main() -> ExitCode {
    let tests = [
        TestCase {
            name: "flag_has",
            function: test_has,
        },
        TestCase {
            name: "flag_wipe",
            function: test_wipe,
        },
        TestCase {
            name: "flag_setall",
            function: test_setall,
        },
        TestCase {
            name: "flag_on",
            function: test_on,
        },
        TestCase {
            name: "flag_off",
            function: test_off,
        },
        TestCase {
            name: "flag_negate",
            function: test_negate,
        },
        TestCase {
            name: "flag_next",
            function: test_next,
        },
        TestCase {
            name: "flag_count",
            function: test_count,
        },
        TestCase {
            name: "flag_is_empty",
            function: test_is_empty,
        },
        TestCase {
            name: "flag_is_full",
            function: test_is_full,
        },
        TestCase {
            name: "flags_test and flags_test_all",
            function: test_test,
        },
        TestCase {
            name: "flags_clear",
            function: test_clear,
        },
        TestCase {
            name: "flags_set",
            function: test_set,
        },
        TestCase {
            name: "flags_init",
            function: test_init,
        },
        TestCase {
            name: "flag_copy",
            function: test_copy,
        },
        TestCase {
            name: "flag_is_equal",
            function: test_is_equal,
        },
        TestCase {
            name: "flag_is_inter",
            function: test_is_inter,
        },
        TestCase {
            name: "flag_is_subset",
            function: test_is_subset,
        },
        TestCase {
            name: "flag_union",
            function: test_union,
        },
        TestCase {
            name: "flag_inter",
            function: test_inter,
        },
        TestCase {
            name: "flag_diff",
            function: test_diff,
        },
        TestCase {
            name: "flags_mask",
            function: test_mask,
        },
    ];
    suite_main("z-bitflag/bitflag", setup, teardown, &tests)
}
