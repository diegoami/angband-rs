//! Port of `src/tests/z-util/{guard,meanvar,rational,util}.c` and the
//! `string_append` cases of `src/tests/z-virt/string.c` at the pin.
//!
//! One binary runs the five suites in the C's order, each under its own suite
//! name. Of upstream's `z-virt` suite only `string_append` is ported, so only its
//! four cases are here: `z-virt/mem.c` and the `string_make` and `string_free`
//! cases test `mem_alloc`, `string_make` and `string_free`, which ownership
//! replaces (`backlog/not-ported.txt`).

#[path = "../common/mod.rs"]
mod common;

use angband::base::util::*;
use angband::types::misc::MyRational;
use common::runner::{no_setup, no_teardown, run_suite, RunOptions, TestCase, TestResult};
use std::ffi::CString;
use std::process::ExitCode;

const INT_MAX: i32 = i32::MAX;
const INT_MIN: i32 = i32::MIN;
const UINT_MAX: u32 = u32::MAX;

/// The text of a NUL-terminated buffer, as `strcmp` sees it.
fn text(buffer: &[u8]) -> &[u8] {
    &buffer[..buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len())]
}

fn cstring(s: &str) -> CString {
    CString::new(s).unwrap()
}

// ---------------------------------------------------------------------------
// z-util/guard
// ---------------------------------------------------------------------------

fn test_add_guardi(_state: &mut (), _options: &RunOptions) -> TestResult {
    eq!(add_guardi(0, 0), 0);
    eq!(add_guardi(0, 1), 1);
    eq!(add_guardi(1, 0), 1);
    eq!(add_guardi(0, -1), -1);
    eq!(add_guardi(-1, 0), -1);
    eq!(add_guardi(3, 5), 8);
    eq!(add_guardi(5, 3), 8);
    eq!(add_guardi(-4, -7), -11);
    eq!(add_guardi(-7, -4), -11);
    eq!(add_guardi(6, -2), 4);
    eq!(add_guardi(-2, 6), 4);
    eq!(add_guardi(-8, 7), -1);
    eq!(add_guardi(7, -8), -1);
    eq!(add_guardi(INT_MAX, 0), INT_MAX);
    eq!(add_guardi(0, INT_MAX), INT_MAX);
    eq!(add_guardi(INT_MAX, -5), INT_MAX - 5);
    eq!(add_guardi(-5, INT_MAX), INT_MAX - 5);
    eq!(add_guardi(INT_MIN, 0), INT_MIN);
    eq!(add_guardi(0, INT_MIN), INT_MIN);
    eq!(add_guardi(INT_MIN, 7), INT_MIN + 7);
    eq!(add_guardi(7, INT_MIN), INT_MIN + 7);
    // Cases that would overflow.
    eq!(add_guardi(INT_MAX, 1), INT_MAX);
    eq!(add_guardi(1, INT_MAX), INT_MAX);
    eq!(add_guardi(INT_MAX - 3, 5), INT_MAX);
    eq!(add_guardi(5, INT_MAX - 3), INT_MAX);
    eq!(add_guardi(INT_MAX, INT_MAX), INT_MAX);
    eq!(add_guardi(INT_MIN, -1), INT_MIN);
    eq!(add_guardi(-1, INT_MIN), INT_MIN);
    eq!(add_guardi(INT_MIN + 6, -8), INT_MIN);
    eq!(add_guardi(-8, INT_MIN + 6), INT_MIN);
    eq!(add_guardi(INT_MIN, INT_MIN), INT_MIN);
    ok!()
}

fn test_sub_guardi(_state: &mut (), _options: &RunOptions) -> TestResult {
    eq!(sub_guardi(0, 0), 0);
    eq!(sub_guardi(0, 1), -1);
    eq!(sub_guardi(1, 0), 1);
    eq!(sub_guardi(0, -1), 1);
    eq!(sub_guardi(-1, 0), -1);
    eq!(sub_guardi(3, 5), -2);
    eq!(sub_guardi(5, 3), 2);
    eq!(sub_guardi(-4, -7), 3);
    eq!(sub_guardi(-7, -4), -3);
    eq!(sub_guardi(6, -2), 8);
    eq!(sub_guardi(-2, 6), -8);
    eq!(sub_guardi(-8, 7), -15);
    eq!(sub_guardi(7, -8), 15);
    eq!(sub_guardi(9, 9), 0);
    eq!(sub_guardi(-10, -10), 0);
    eq!(sub_guardi(INT_MAX, 0), INT_MAX);
    eq!(sub_guardi(0, INT_MAX - 1), -(INT_MAX - 1));
    eq!(sub_guardi(INT_MAX, 5), INT_MAX - 5);
    eq!(sub_guardi(5, INT_MAX), -(INT_MAX - 5));
    eq!(sub_guardi(INT_MIN, 0), INT_MIN);
    eq!(sub_guardi(0, INT_MIN + 2), -(INT_MIN + 2));
    eq!(sub_guardi(INT_MIN, -7), INT_MIN + 7);
    eq!(sub_guardi(-7, INT_MIN), -(INT_MIN + 7));
    eq!(sub_guardi(INT_MAX, INT_MAX), 0);
    eq!(sub_guardi(INT_MIN, INT_MIN), 0);
    // Cases that would overflow.
    eq!(sub_guardi(INT_MAX, -1), INT_MAX);
    eq!(sub_guardi(INT_MAX - 3, -5), INT_MAX);
    eq!(sub_guardi(INT_MAX, INT_MIN), INT_MAX);
    eq!(sub_guardi(INT_MIN, 3), INT_MIN);
    eq!(sub_guardi(INT_MIN + 6, 8), INT_MIN);
    eq!(sub_guardi(INT_MIN, INT_MAX), INT_MIN);
    ok!()
}

fn test_add_guardi16(_state: &mut (), _options: &RunOptions) -> TestResult {
    eq!(add_guardi16(0, 0), 0);
    eq!(add_guardi16(0, 1), 1);
    eq!(add_guardi16(1, 0), 1);
    eq!(add_guardi16(0, -1), -1);
    eq!(add_guardi16(-1, 0), -1);
    eq!(add_guardi16(3, 5), 8);
    eq!(add_guardi16(5, 3), 8);
    eq!(add_guardi16(-4, -7), -11);
    eq!(add_guardi16(-7, -4), -11);
    eq!(add_guardi16(6, -2), 4);
    eq!(add_guardi16(-2, 6), 4);
    eq!(add_guardi16(-8, 7), -1);
    eq!(add_guardi16(7, -8), -1);
    eq!(add_guardi16(32767, 0), 32767);
    eq!(add_guardi16(0, 32767), 32767);
    eq!(add_guardi16(32767, -5), 32762);
    eq!(add_guardi16(-5, 32767), 32762);
    eq!(add_guardi16(-32768, 0), -32768);
    eq!(add_guardi16(0, -32768), -32768);
    eq!(add_guardi16(-32768, 7), -32761);
    eq!(add_guardi16(7, -32768), -32761);
    // Cases that would overflow.
    eq!(add_guardi16(32767, 1), 32767);
    eq!(add_guardi16(1, 32767), 32767);
    eq!(add_guardi16(32764, 5), 32767);
    eq!(add_guardi16(5, 32764), 32767);
    eq!(add_guardi16(32767, 32767), 32767);
    eq!(add_guardi16(-32768, -1), -32768);
    eq!(add_guardi16(-1, -32768), -32768);
    eq!(add_guardi16(-32762, -8), -32768);
    eq!(add_guardi16(-8, -32762), -32768);
    eq!(add_guardi16(-32768, -32768), -32768);
    ok!()
}

fn test_sub_guardi16(_state: &mut (), _options: &RunOptions) -> TestResult {
    eq!(sub_guardi16(0, 0), 0);
    eq!(sub_guardi16(0, 1), -1);
    eq!(sub_guardi16(1, 0), 1);
    eq!(sub_guardi16(0, -1), 1);
    eq!(sub_guardi16(-1, 0), -1);
    eq!(sub_guardi16(3, 5), -2);
    eq!(sub_guardi16(5, 3), 2);
    eq!(sub_guardi16(-4, -7), 3);
    eq!(sub_guardi16(-7, -4), -3);
    eq!(sub_guardi16(6, -2), 8);
    eq!(sub_guardi16(-2, 6), -8);
    eq!(sub_guardi16(-8, 7), -15);
    eq!(sub_guardi16(7, -8), 15);
    eq!(sub_guardi16(9, 9), 0);
    eq!(sub_guardi16(-10, -10), 0);
    eq!(sub_guardi16(32767, 0), 32767);
    eq!(sub_guardi16(0, 32766), -32766);
    eq!(sub_guardi16(32767, 5), 32762);
    eq!(sub_guardi16(5, 32767), -32762);
    eq!(sub_guardi16(-32768, 0), -32768);
    eq!(sub_guardi16(0, -32766), 32766);
    eq!(sub_guardi16(-32768, -7), -32761);
    eq!(sub_guardi16(-7, -32768), 32761);
    eq!(sub_guardi16(32767, 32767), 0);
    eq!(sub_guardi16(-32768, -32768), 0);
    // Cases that would overflow.
    eq!(sub_guardi16(32767, -1), 32767);
    eq!(sub_guardi16(32764, -5), 32767);
    eq!(sub_guardi16(32767, -32768), 32767);
    eq!(sub_guardi16(-32768, 3), -32768);
    eq!(sub_guardi16(-32762, 8), -32768);
    eq!(sub_guardi16(-32768, 32767), -32768);
    ok!()
}

// ---------------------------------------------------------------------------
// z-util/meanvar
// ---------------------------------------------------------------------------

fn test_mean_trivial(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut f = MyRational::default();

    let m = mean(&[], -10, None);
    eq!(m, 0);
    let m = mean(&[], -10, Some(&mut f));
    eq!(m, 0);
    eq!(f.n, 0);
    eq!(f.d, 1);
    let m = mean(&[], 0, None);
    eq!(m, 0);
    let m = mean(&[], 0, Some(&mut f));
    eq!(m, 0);
    eq!(f.n, 0);
    eq!(f.d, 1);
    ok!()
}

fn test_mean_simple(_state: &mut (), _options: &RunOptions) -> TestResult {
    let case1 = [5];
    let case2 = [0, 0, 0, 0];
    let case3 = [-3, 4, -7];
    let case4 = [4, -7, 5, -1, 3];
    let case5 = [2, 3, 2, 2, 2, 3];
    let case6 = [-1, 0, 1, -1];
    let case7 = [-4, -5, -6, -4, -5];
    let mut f = MyRational::default();

    let m = mean(&case1, case1.len() as i32, None);
    eq!(m, 5);
    let m = mean(&case1, case1.len() as i32, Some(&mut f));
    eq!(m, 5);
    eq!(f.n, 0);
    eq!(f.d, 1);
    let m = mean(&case2, case2.len() as i32, None);
    eq!(m, 0);
    let m = mean(&case2, case2.len() as i32, Some(&mut f));
    eq!(m, 0);
    eq!(f.n, 0);
    eq!(f.d, 1);
    let m = mean(&case3, case3.len() as i32, None);
    eq!(m, -2);
    let m = mean(&case3, case3.len() as i32, Some(&mut f));
    eq!(m, -2);
    eq!(f.n, 0);
    eq!(f.d, 1);
    let m = mean(&case4, case4.len() as i32, None);
    eq!(m, 1);
    let m = mean(&case4, case4.len() as i32, Some(&mut f));
    eq!(m, 0);
    eq!(f.n, 4);
    eq!(f.d, 5);
    let m = mean(&case5, case5.len() as i32, None);
    eq!(m, 2);
    let m = mean(&case5, case5.len() as i32, Some(&mut f));
    eq!(m, 2);
    eq!(f.n, 1);
    eq!(f.d, 3);
    let m = mean(&case6, case6.len() as i32, None);
    eq!(m, 0);
    let m = mean(&case6, case6.len() as i32, Some(&mut f));
    eq!(m, -1);
    eq!(f.n, 3);
    eq!(f.d, 4);
    let m = mean(&case7, case7.len() as i32, None);
    eq!(m, -5);
    let m = mean(&case7, case7.len() as i32, Some(&mut f));
    eq!(m, -5);
    eq!(f.n, 1);
    eq!(f.d, 5);
    ok!()
}

fn test_mean_overflow(_state: &mut (), _options: &RunOptions) -> TestResult {
    // Try combinations that would trigger overflow with naive implementations.
    let case1 = [INT_MIN, INT_MIN, INT_MIN];
    let case2 = [INT_MAX, INT_MAX, INT_MAX, INT_MAX];
    let case3 = [INT_MAX, INT_MAX, INT_MAX, INT_MIN, INT_MIN, INT_MIN];
    let mut f = MyRational::default();

    let m = mean(&case1, case1.len() as i32, None);
    eq!(m, INT_MIN);
    let m = mean(&case1, case1.len() as i32, Some(&mut f));
    eq!(m, INT_MIN);
    eq!(f.n, 0);
    eq!(f.d, 1);
    let m = mean(&case2, case2.len() as i32, None);
    eq!(m, INT_MAX);
    let m = mean(&case2, case2.len() as i32, Some(&mut f));
    eq!(m, INT_MAX);
    eq!(f.n, 0);
    eq!(f.d, 1);
    // `INT_MIN + INT_MAX` is -1, which is negative and odd.
    let sum = INT_MIN + INT_MAX;
    let m = mean(&case3, case3.len() as i32, None);
    if sum < 0 {
        eq!(m, sum / 2 + (if sum % 2 != 0 { -1 } else { 0 }));
    } else {
        eq!(m, sum / 2 + (if sum % 2 != 0 { 1 } else { 0 }));
    }
    let m = mean(&case3, case3.len() as i32, Some(&mut f));
    if sum < 0 {
        if sum % 2 != 0 {
            eq!(m, sum / 2 - 1);
            eq!(f.n, 1);
            eq!(f.d, 2);
        } else {
            eq!(m, sum / 2);
            eq!(f.n, 0);
            eq!(f.d, 1);
        }
    } else {
        eq!(m, sum / 2);
        if sum % 2 != 0 {
            eq!(f.n, 1);
            eq!(f.d, 2);
        } else {
            eq!(f.n, 0);
            eq!(f.d, 1);
        }
    }
    ok!()
}

fn test_variance_trivial(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut f = MyRational::default();

    for size in [-8, 0, 1] {
        for (unbiased, of_mean) in [(false, false), (true, false), (false, true), (true, true)] {
            let v = variance(&[], size, unbiased, of_mean, None);
            eq!(v, 0);
        }
        for (unbiased, of_mean) in [(false, false), (true, false), (false, true), (true, true)] {
            let v = variance(&[], size, unbiased, of_mean, Some(&mut f));
            eq!(v, 0);
            eq!(f.n, 0);
            eq!(f.d, 1);
        }
    }
    ok!()
}

/// One case of `test_variance_simple`: for the four (unbiased, of_mean)
/// combinations in the C's order, the value without a fraction, then the value
/// and the fraction with one.
struct VarianceCase {
    nums: &'static [i32],
    plain: [i32; 4],
    with_frac: [(i32, u32, u32); 4],
}

fn test_variance_simple(_state: &mut (), _options: &RunOptions) -> TestResult {
    const COMBINATIONS: [(bool, bool); 4] =
        [(false, false), (true, false), (false, true), (true, true)];
    let cases = [
        VarianceCase {
            nums: &[3, 4],
            plain: [0, 1, 0, 0],
            with_frac: [(0, 1, 4), (0, 1, 2), (0, 1, 8), (0, 1, 4)],
        },
        // The C's second and third calls with a fraction are both
        // (unbiased, !of_mean); the results are all zero, so the table is the
        // same for the third combination.
        VarianceCase {
            nums: &[0, 0, 0, 0],
            plain: [0, 0, 0, 0],
            with_frac: [(0, 0, 1), (0, 0, 1), (0, 0, 1), (0, 0, 1)],
        },
        VarianceCase {
            nums: &[-3, 4, -7],
            plain: [21, 31, 7, 10],
            with_frac: [(20, 2, 3), (31, 0, 1), (6, 8, 9), (10, 1, 3)],
        },
        VarianceCase {
            nums: &[4, -7, 5, -1, 3],
            plain: [19, 24, 4, 5],
            with_frac: [(19, 9, 25), (24, 1, 5), (3, 109, 125), (4, 21, 25)],
        },
        VarianceCase {
            nums: &[2, 3, 2, 2, 2, 3],
            plain: [0, 0, 0, 0],
            with_frac: [(0, 2, 9), (0, 4, 15), (0, 1, 27), (0, 2, 45)],
        },
        VarianceCase {
            nums: &[-1, 0, 1, -1],
            plain: [1, 1, 0, 0],
            with_frac: [(0, 11, 16), (0, 11, 12), (0, 11, 64), (0, 11, 48)],
        },
        VarianceCase {
            nums: &[-4, -5, -6, -4, -5],
            plain: [1, 1, 0, 0],
            with_frac: [(0, 14, 25), (0, 7, 10), (0, 14, 125), (0, 7, 50)],
        },
    ];
    let mut f = MyRational::default();

    for case in &cases {
        let size = case.nums.len() as i32;
        for (k, &(unbiased, of_mean)) in COMBINATIONS.iter().enumerate() {
            let v = variance(case.nums, size, unbiased, of_mean, None);
            eq!(v, case.plain[k]);
        }
        for (k, &(unbiased, of_mean)) in COMBINATIONS.iter().enumerate() {
            let v = variance(case.nums, size, unbiased, of_mean, Some(&mut f));
            let (value, n, d) = case.with_frac[k];
            eq!(v, value);
            eq!(f.n, n);
            eq!(f.d, d);
        }
    }
    ok!()
}

fn test_variance_overflow(_state: &mut (), _options: &RunOptions) -> TestResult {
    const COMBINATIONS: [(bool, bool); 4] =
        [(false, false), (true, false), (false, true), (true, true)];
    let case1 = [INT_MIN, INT_MIN, INT_MIN];
    let case2 = [INT_MAX, INT_MAX, INT_MAX, INT_MAX];
    let case3 = [INT_MIN, INT_MAX, INT_MIN, INT_MAX, INT_MIN, INT_MAX];
    let half = 1i32 << ((i32::BITS / 2) - 1);
    let case4 = [half, -half, half, -half, half, -half];
    let mut f = MyRational::default();

    for (case, expected) in [(&case1[..], 0), (&case2[..], 0)] {
        for &(unbiased, of_mean) in &COMBINATIONS {
            let v = variance(case, case.len() as i32, unbiased, of_mean, None);
            eq!(v, expected);
        }
        for &(unbiased, of_mean) in &COMBINATIONS {
            let v = variance(case, case.len() as i32, unbiased, of_mean, Some(&mut f));
            eq!(v, expected);
            eq!(f.n, 0);
            eq!(f.d, 1);
        }
    }
    for &(unbiased, of_mean) in &COMBINATIONS {
        let v = variance(&case3, case3.len() as i32, unbiased, of_mean, None);
        eq!(v, INT_MAX);
    }
    for &(unbiased, of_mean) in &COMBINATIONS {
        let v = variance(&case3, case3.len() as i32, unbiased, of_mean, Some(&mut f));
        eq!(v, INT_MAX);
        eq!(f.n, 0);
        eq!(f.d, 1);
    }
    let n4 = case4.len() as i32;
    let vexp_ff = case4[0] * case4[0];
    let fexp_ff = my_rational_construct(0, 1);
    let vexp_tf = ((case4[0] * case4[0]) / (n4 - 1)) * n4
        + (((case4[0] * case4[0]) % (n4 - 1)) * n4) / (n4 - 1);
    let fexp_tf = my_rational_construct(
        ((((case4[0] * case4[0]) % (n4 - 1)) * n4) % (n4 - 1)) as u32,
        (n4 - 1) as u32,
    );
    let vexp_ft = vexp_ff / n4;
    let mut fpart = my_rational_construct(1, n4 as u32);
    let mut fexp_ft = my_rational_product(&fexp_ff, &fpart);
    fpart = my_rational_construct((vexp_ff % n4) as u32, n4 as u32);
    fexp_ft = my_rational_sum(&fexp_ft, &fpart);
    let vexp_tt = vexp_tf / n4;
    fpart = my_rational_construct(1, n4 as u32);
    let mut fexp_tt = my_rational_product(&fexp_tf, &fpart);
    fpart = my_rational_construct((vexp_tf % n4) as u32, n4 as u32);
    fexp_tt = my_rational_sum(&fexp_tt, &fpart);
    let rounded = |f: MyRational| i32::from(f.n >= f.d.div_ceil(2));
    let v = variance(&case4, n4, false, false, None);
    eq!(v, vexp_ff + rounded(fexp_ff));
    let v = variance(&case4, n4, true, false, None);
    eq!(v, vexp_tf + rounded(fexp_tf));
    let v = variance(&case4, n4, false, true, None);
    eq!(v, vexp_ft + rounded(fexp_ft));
    let v = variance(&case4, n4, true, true, None);
    eq!(v, vexp_tt + rounded(fexp_tt));
    let v = variance(&case4, n4, false, false, Some(&mut f));
    eq!(v, vexp_ff);
    eq!(f.n, fexp_ff.n);
    eq!(f.d, fexp_ff.d);
    let v = variance(&case4, n4, true, false, Some(&mut f));
    eq!(v, vexp_tf);
    eq!(f.n, fexp_tf.n);
    eq!(f.d, fexp_tf.d);
    let v = variance(&case4, n4, false, true, Some(&mut f));
    eq!(v, vexp_ft);
    eq!(f.n, fexp_ft.n);
    eq!(f.d, fexp_ft.d);
    let v = variance(&case4, n4, true, true, Some(&mut f));
    eq!(v, vexp_tt);
    eq!(f.n, fexp_tt.n);
    eq!(f.d, fexp_tt.d);
    ok!()
}

// ---------------------------------------------------------------------------
// z-util/rational
// ---------------------------------------------------------------------------

fn test_rational_construct(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut result = my_rational_construct(0, 1);

    eq!(result.n, 0);
    eq!(result.d, 1);
    result = my_rational_construct(1, 1);
    eq!(result.n, 1);
    eq!(result.d, 1);
    result = my_rational_construct(105, 441);
    eq!(result.n, 5);
    eq!(result.d, 21);
    ok!()
}

fn test_rational_to_uint(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut remainder = 0u32;

    let mut arg = my_rational_construct(0, 1);
    let mut result = my_rational_to_uint(&arg, 0, None);
    eq!(result, 0);
    result = my_rational_to_uint(&arg, 0, Some(&mut remainder));
    eq!(result, 0);
    eq!(remainder, 0);
    result = my_rational_to_uint(&arg, 1, None);
    eq!(result, 0);
    result = my_rational_to_uint(&arg, 1, Some(&mut remainder));
    eq!(result, 0);
    eq!(remainder, 0);
    result = my_rational_to_uint(&arg, 100, None);
    eq!(result, 0);
    result = my_rational_to_uint(&arg, 100, Some(&mut remainder));
    eq!(result, 0);
    eq!(remainder, 0);

    arg = my_rational_construct(9, 5);
    result = my_rational_to_uint(&arg, 1, None);
    eq!(result, 1);
    result = my_rational_to_uint(&arg, 1, Some(&mut remainder));
    eq!(result, 1);
    eq!(remainder, 4);
    result = my_rational_to_uint(&arg, 4, None);
    eq!(result, 7);
    result = my_rational_to_uint(&arg, 4, Some(&mut remainder));
    eq!(result, 7);
    eq!(remainder, 1);
    result = my_rational_to_uint(&arg, 17, None);
    eq!(result, 30);
    result = my_rational_to_uint(&arg, 17, Some(&mut remainder));
    eq!(result, 30);
    eq!(remainder, 3);

    arg = my_rational_construct(UINT_MAX - 5, 8);
    result = my_rational_to_uint(&arg, 15, None);
    eq!(result, UINT_MAX);
    result = my_rational_to_uint(&arg, 15, Some(&mut remainder));
    eq!(result, UINT_MAX);
    eq!(remainder, 0);
    arg = my_rational_construct(UINT_MAX - 7, UINT_MAX - 6);
    result = my_rational_to_uint(&arg, 24, None);
    eq!(result, 23);
    result = my_rational_to_uint(&arg, 24, Some(&mut remainder));
    eq!(result, 23);
    eq!(remainder, UINT_MAX - 30);
    arg = my_rational_construct(UINT_MAX, UINT_MAX - 1);
    result = my_rational_to_uint(&arg, UINT_MAX, None);
    eq!(result, UINT_MAX);
    result = my_rational_to_uint(&arg, UINT_MAX, Some(&mut remainder));
    eq!(result, UINT_MAX);
    eq!(remainder, 0);
    arg = my_rational_construct(3, 8);
    result = my_rational_to_uint(&arg, UINT_MAX, None);
    eq!(result, 3u32 * (1u32 << (u32::BITS - 3)) - 1u32);
    result = my_rational_to_uint(&arg, UINT_MAX, Some(&mut remainder));
    eq!(result, 3u32 * (1u32 << (u32::BITS - 3)) - 1u32);
    eq!(remainder, 5);

    ok!()
}

fn test_rational_product(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut arg1 = my_rational_construct(0, 5);
    let mut arg2 = my_rational_construct(1, 1);
    let mut result = my_rational_product(&arg1, &arg2);
    eq!(result.n, 0);
    result = my_rational_product(&arg2, &arg1);
    eq!(result.n, 0);

    arg1 = my_rational_construct(1, 9);
    arg2 = my_rational_construct(2, 7);
    result = my_rational_product(&arg1, &arg2);
    eq!(result.n, 2);
    eq!(result.d, 63);
    result = my_rational_product(&arg2, &arg1);
    eq!(result.n, 2);
    eq!(result.d, 63);

    arg1 = my_rational_construct(39, 64);
    arg2 = my_rational_construct(7, 13);
    result = my_rational_product(&arg1, &arg2);
    eq!(result.n, 21);
    eq!(result.d, 64);
    result = my_rational_product(&arg2, &arg1);
    eq!(result.n, 21);
    eq!(result.d, 64);

    arg1 = my_rational_construct(5, 4);
    arg2 = my_rational_construct(6, 35);
    result = my_rational_product(&arg1, &arg2);
    eq!(result.n, 3);
    eq!(result.d, 14);
    result = my_rational_product(&arg2, &arg1);
    eq!(result.n, 3);
    eq!(result.d, 14);

    arg1 = my_rational_construct(UINT_MAX - 1, UINT_MAX);
    arg2 = my_rational_construct(UINT_MAX - 1, UINT_MAX - 2);
    result = my_rational_product(&arg1, &arg2);
    eq!(result.n, 1);
    eq!(result.d, 1);
    result = my_rational_product(&arg2, &arg1);
    eq!(result.n, 1);
    eq!(result.d, 1);

    arg1 = my_rational_construct(1, UINT_MAX);
    arg2 = my_rational_construct(1, UINT_MAX - 1);
    result = my_rational_product(&arg1, &arg2);
    eq!(result.n, 0);
    eq!(result.d, 1);

    arg1 = my_rational_construct(UINT_MAX, 3);
    arg2 = my_rational_construct(UINT_MAX - 1, 7);
    result = my_rational_product(&arg1, &arg2);
    eq!(result.n, UINT_MAX);
    eq!(result.d, 1);

    ok!()
}

fn test_rational_sum(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut arg1 = my_rational_construct(0, 7);
    let mut arg2 = my_rational_construct(1, 1);
    let mut result = my_rational_sum(&arg1, &arg2);
    eq!(result.n, 1);
    eq!(result.d, 1);
    result = my_rational_sum(&arg2, &arg1);
    eq!(result.n, 1);
    eq!(result.d, 1);

    arg1 = my_rational_construct(9, 17);
    arg2 = my_rational_construct(3, 5);
    result = my_rational_sum(&arg1, &arg2);
    eq!(result.n, 96);
    eq!(result.d, 85);
    result = my_rational_sum(&arg2, &arg1);
    eq!(result.n, 96);
    eq!(result.d, 85);

    arg1 = my_rational_construct(3, 8);
    arg2 = my_rational_construct(5, 4);
    result = my_rational_sum(&arg1, &arg2);
    eq!(result.n, 13);
    eq!(result.d, 8);
    result = my_rational_sum(&arg2, &arg1);
    eq!(result.n, 13);
    eq!(result.d, 8);

    arg1 = my_rational_construct(3, 14);
    arg2 = my_rational_construct(7, 30);
    result = my_rational_sum(&arg1, &arg2);
    eq!(result.n, 47);
    eq!(result.d, 105);
    result = my_rational_sum(&arg2, &arg1);
    eq!(result.n, 47);
    eq!(result.d, 105);

    arg1 = my_rational_construct(UINT_MAX - 1, UINT_MAX);
    arg2 = my_rational_construct(UINT_MAX - 2, UINT_MAX);
    result = my_rational_sum(&arg1, &arg2);
    eq!(result.n, UINT_MAX - 2);
    eq!(result.d, UINT_MAX / 2);

    arg1 = my_rational_construct(1, UINT_MAX);
    arg2 = my_rational_construct(1, UINT_MAX - 1);
    result = my_rational_sum(&arg1, &arg2);
    eq!(result.n, 2);
    eq!(result.d, UINT_MAX);

    arg1 = my_rational_construct(UINT_MAX - 1, 1);
    arg2 = my_rational_construct(17, 8);
    result = my_rational_sum(&arg1, &arg2);
    eq!(result.n, UINT_MAX);
    eq!(result.d, 1);

    ok!()
}

// ---------------------------------------------------------------------------
// z-util/util
// ---------------------------------------------------------------------------

fn test_alloc(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut buffer = [0u8; 64];

    // Check it functions at all
    my_strcpy(&mut buffer, c"1234567890", 64);
    utf8_clipto(&mut buffer, 5);
    require!(text(&buffer) == b"12345");

    // Extremely low input
    my_strcpy(&mut buffer, c"Test", 64);
    utf8_clipto(&mut buffer, 0);
    require!(buffer[0] == 0);

    // Overly high input
    my_strcpy(&mut buffer, c"Test", 64);
    utf8_clipto(&mut buffer, 10);
    require!(text(&buffer) == b"Test");

    // Non-ASCII clipping
    my_strcpy(&mut buffer, c"Lómin", 64);
    utf8_clipto(&mut buffer, 2);
    require!(text(&buffer) == "Ló".as_bytes());

    my_strcpy(&mut buffer, c"åéïø", 64);
    utf8_clipto(&mut buffer, 3);
    require!(text(&buffer) == "åéï".as_bytes());

    ok!()
}

/// `"$¢€𐍈𐑙"` with its terminator: dollar sign (U+0024; 1 byte as UTF-8), cent
/// sign (U+00A2; 2 bytes as UTF-8)), euro sign (U+20AC; 3 bytes as UTF-8),
/// gothic letter hwair (U+10348; 4 bytes as UTF-8), and Shavian letter hung
/// (U+10459; 4 bytes as UTF-8).
fn five_code_points() -> Vec<u8> {
    let mut buffer = "$¢€𐍈𐑙".as_bytes().to_vec();
    buffer.push(0);
    buffer
}

fn test_utf8_fskip(_state: &mut (), _options: &RunOptions) -> TestResult {
    let buffer = five_code_points();
    let offsets = [0usize, 1, 3, 6, 10, 14];

    require!(utf8_fskip(&buffer, 0, 1, None) == Some(offsets[1]));
    require!(utf8_fskip(&buffer, 0, 3, None) == Some(offsets[3]));
    // Check case when advancing lands at terminating null.
    require!(utf8_fskip(&buffer, 0, 5, None) == Some(offsets[5]));
    // Check case where advancing would go past terminating null.
    require!(utf8_fskip(&buffer, 0, 6, None).is_none());
    // Advancing zero should do nothing if already at the start of a character.
    require!(utf8_fskip(&buffer, offsets[3], 0, None) == Some(offsets[3]));
    // Advancing zero should go to the next character if in the middle of a
    // character.
    require!(utf8_fskip(&buffer, offsets[3] + 1, 0, None) == Some(offsets[4]));
    // Check cases where limit is imposed on advance:  limit has no effect,
    // advance ends on the limit, and advance tries to go past limit.
    require!(utf8_fskip(&buffer, 0, 1, Some(offsets[3])) == Some(offsets[1]));
    require!(utf8_fskip(&buffer, 0, 3, Some(offsets[3])) == Some(offsets[3]));
    require!(utf8_fskip(&buffer, 0, 4, Some(offsets[3])).is_none());

    ok!()
}

fn test_utf8_rskip(_state: &mut (), _options: &RunOptions) -> TestResult {
    let buffer = five_code_points();
    let offsets = [0usize, 1, 3, 6, 10, 14];

    require!(utf8_rskip(&buffer, offsets[4], 1, 0) == Some(offsets[3]));
    require!(utf8_rskip(&buffer, offsets[4], 3, 0) == Some(offsets[1]));
    // Check case where backtracking ends at the limit.
    require!(utf8_rskip(&buffer, offsets[4], 4, 0) == Some(0));
    // Check case where backtracking would go past the limit.
    require!(utf8_rskip(&buffer, offsets[4], 5, 0).is_none());
    // Backtracking zero should do nothing if already at the start of a
    // character.
    require!(utf8_rskip(&buffer, offsets[4], 0, 0) == Some(offsets[4]));
    // Backtracking zero should get to the start of the character if in the
    // middle of that character.
    require!(utf8_rskip(&buffer, offsets[4] + 2, 0, 0) == Some(offsets[4]));

    ok!()
}

fn test_utf32_to_utf8(_state: &mut (), _options: &RunOptions) -> TestResult {
    let expected = "$¢€𐍈𐑙".as_bytes();
    let input: [u32; 5] = [0x0024, 0x00a2, 0x20ac, 0x10348, 0x10459];
    let mut bad_in = [0u32; 5];
    let mut out = [0u8; 32];
    let n_in = input.len();
    let n_out = out.len();

    out.fill(b'a');
    let mut n_cnvt = 99usize;
    let mut n_written = utf32_to_utf8(&mut out, n_out, &input, n_in, Some(&mut n_cnvt));
    require!(
        n_written == expected.len()
            && out[n_written] == 0
            && text(&out) == expected
            && n_cnvt == n_in
    );
    if n_written < n_out - 1 {
        require!(out[n_written + 1] == b'a');
    }

    // Check handling when the number of conversions isn't requested.
    out.fill(b'a');
    n_written = utf32_to_utf8(&mut out, n_out, &input, n_in, None);
    require!(n_written == expected.len() && out[n_written] == 0 && text(&out) == expected);
    if n_written < n_out - 1 {
        require!(out[n_written + 1] == b'a');
    }

    // Check that output limit prevents overflow.
    out.fill(b'a');
    n_cnvt = 99;
    n_written = utf32_to_utf8(&mut out, 4, &input, n_in, Some(&mut n_cnvt));
    require!(
        n_written == 3
            && out[3] == 0
            && expected[0] == out[0]
            && expected[1] == out[1]
            && expected[2] == out[2]
            && out[4] == b'a'
            && n_cnvt == 2
    );

    // Check degenerate cases where the output buffer has zero or one bytes.
    out.fill(b'a');
    n_cnvt = 99;
    n_written = utf32_to_utf8(&mut out, 1, &input, n_in, Some(&mut n_cnvt));
    require!(n_written == 0 && out[0] == 0 && out[1] == b'a' && n_cnvt == 0);
    out.fill(b'a');
    n_cnvt = 99;
    n_written = utf32_to_utf8(&mut out, 0, &input, n_in, Some(&mut n_cnvt));
    require!(n_written == 0 && n_cnvt == 0 && out[0] == b'a');

    // Check handling of invalid code points.
    for invalid in [0xd800u32, 0xda12, 0xdfff, 0x110000] {
        bad_in[0] = invalid;
        out.fill(b'a');
        n_cnvt = 99;
        n_written = utf32_to_utf8(&mut out, n_out, &bad_in, 1, Some(&mut n_cnvt));
        require!(n_written == 0 && out[0] == 0 && out[1] == b'a' && n_cnvt == 0);
    }

    // This is a combined test for the case or prematurely terminated input and
    // of code points just before or after the invalid ones.
    bad_in[0] = 0xd799;
    bad_in[1] = 0xe000;
    bad_in[2] = 0x10ffff;
    bad_in[3] = 0;
    bad_in[4] = input[0];
    out.fill(b'a');
    n_cnvt = 99;
    n_written = utf32_to_utf8(&mut out, n_out, &bad_in, 5, Some(&mut n_cnvt));
    require!(n_written == 10 && out[10] == 0 && out[11] == b'a' && n_cnvt == 3);

    ok!()
}

fn test_hex_str_to_int(_state: &mut (), _options: &RunOptions) -> TestResult {
    require!(hex_str_to_int(c"1Ba0") == 0x1ba0);
    require!(hex_str_to_int(c"5z2") == -1);
    ok!()
}

fn test_strunescape(_state: &mut (), _options: &RunOptions) -> TestResult {
    // The buffers are the C's `char x[] = "..."`: the string and its terminator,
    // plus one spare byte for the C's one-byte-longer invalid `\x` case.
    fn unescaped(input: &[u8]) -> Vec<u8> {
        let mut buffer = input.to_vec();
        buffer.extend_from_slice(&[0, 0]);
        strunescape(&mut buffer);
        text(&buffer).to_vec()
    }
    require!(unescaped(b"\\x") == b"\\x");
    require!(unescaped(b"\\xa") == b"\\xa");
    require!(unescaped(b"\\xaD") == b"\xaD");
    require!(unescaped(b"\\\\test\\z\\xa0\\n4\\xFd") == b"\\test\\z\xa0\n4\xfd");
    ok!()
}

// ---------------------------------------------------------------------------
// z-virt/string: the string_append cases
// ---------------------------------------------------------------------------

fn test_string_append(_state: &mut (), _options: &RunOptions) -> TestResult {
    let s1 = cstring("foo");
    let s3 = string_append(Some(s1), Some(c"bar"));

    require!(s3.is_some());
    require!(s3.as_deref() == Some(c"foobar"));
    ok!()
}

fn test_string_append_null0(_state: &mut (), _options: &RunOptions) -> TestResult {
    let r = string_append(None, Some(c"foo"));
    require!(r.is_some());
    require!(r.as_deref() == Some(c"foo"));
    ok!()
}

fn test_string_append_null1(_state: &mut (), _options: &RunOptions) -> TestResult {
    let s = cstring("bar");
    let r = string_append(Some(s), None);
    require!(r.is_some());
    require!(r.as_deref() == Some(c"bar"));
    ok!()
}

fn test_string_append_null2(_state: &mut (), _options: &RunOptions) -> TestResult {
    let r = string_append(None, None);
    require!(r.is_none());
    ok!()
}

macro_rules! cases {
    ($(($name:literal, $function:ident)),* $(,)?) => {
        [$(TestCase { name: $name, function: $function }),*]
    };
}

fn main() -> ExitCode {
    let options = RunOptions::from_environment_and(std::env::args().skip(1));
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    let mut exit_code = 0u8;

    let guard = cases![
        ("add_guardi", test_add_guardi),
        ("sub_guardi", test_sub_guardi),
        ("add_guardi16", test_add_guardi16),
        ("sub_guardi16", test_sub_guardi16),
    ];
    let meanvar = cases![
        ("mean trivial", test_mean_trivial),
        ("mean simple", test_mean_simple),
        ("mean overflow", test_mean_overflow),
        ("variance trivial", test_variance_trivial),
        ("variance simple", test_variance_simple),
        ("variance overflow", test_variance_overflow),
    ];
    let rational = cases![
        ("rational_construct", test_rational_construct),
        ("rational_to_uint", test_rational_to_uint),
        ("rational_product", test_rational_product),
        ("rational_sum", test_rational_sum),
    ];
    let util = cases![
        ("utf8_clipto", test_alloc),
        ("utf8_fskip", test_utf8_fskip),
        ("utf8_rskip", test_utf8_rskip),
        ("utf32_to_utf8", test_utf32_to_utf8),
        ("hex_str_to_int", test_hex_str_to_int),
        ("strunescape", test_strunescape),
    ];
    let string = cases![
        ("append", test_string_append),
        ("append-null0", test_string_append_null0),
        ("append-null1", test_string_append_null1),
        ("append-null2", test_string_append_null2),
    ];

    macro_rules! run {
        ($name:literal, $tests:expr) => {
            match run_suite($name, no_setup, no_teardown, &$tests, options, &mut output) {
                Ok(report) => exit_code |= report.exit_code,
                Err(error) => {
                    eprintln!("ERROR: {} output failed: {error}", $name);
                    exit_code |= 1;
                }
            }
        };
    }
    run!("z-util/guard", guard);
    run!("z-util/meanvar", meanvar);
    run!("z-util/rational", rational);
    run!("z-util/util", util);
    run!("z-virt/string", string);

    ExitCode::from(exit_code)
}
