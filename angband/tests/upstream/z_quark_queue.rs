//! Port of `src/tests/z-quark/quark.c` and `src/tests/z-queue/qp.c` at the pin.
//!
//! The C builds one runner per suite; this binary runs both, in that order, and exits with
//! the greater of the two exit codes (a setup or teardown failure, as the C runner reports).
//!
//! The C's pointers become handles (`usize`): `data + k` is `HANDLE + 16 * k`, `&qp`, `&i`
//! and `&p` are distinct handles, and `mem_alloc(1)` is a fresh handle. `mem_free` as a
//! `payload_free` is a closure that records the handles it was given; `ptreq` compares the
//! handles. The upstream suite does not check what was freed, and neither does this port.

#![allow(clippy::needless_range_loop)] // the C loops index two arrays by one counter

#[path = "../common/mod.rs"]
mod common;

use angband::base::quark::*;
use angband::base::queue::*;
use angband::base::util::Log;
use common::runner::{no_setup, no_teardown, run_suite, RunOptions, TestCase, TestResult};
use std::ffi::{CStr, CString};
use std::io;
use std::process::ExitCode;

struct NoLog;
impl Log for NoLog {}

fn c(text: &str) -> CString {
    CString::new(text).unwrap()
}

// ---- z-quark/quark.c ----

fn quark_setup(_options: &RunOptions) -> Result<Quarks, String> {
    let mut quarks = Quarks::default();
    quarks_init(&mut quarks);
    Ok(quarks)
}

fn quark_teardown(quarks: &mut Quarks) -> Result<(), String> {
    quarks_free(quarks);
    Ok(())
}

fn test_alloc(quarks: &mut Quarks, _options: &RunOptions) -> TestResult {
    let q1 = quark_add(quarks, &c("0-foo"));
    let q2 = quark_add(quarks, &c("0-bar"));
    let q3 = quark_add(quarks, &c("0-baz"));

    require!(quark_str(quarks, q1).is_some());
    require!(quark_str(quarks, q2).is_some());
    require!(quark_str(quarks, q3).is_some());

    require!(quark_str(quarks, q1) == Some(c("0-foo").as_c_str()));
    require!(quark_str(quarks, q2) == Some(c("0-bar").as_c_str()));
    require!(quark_str(quarks, q3) == Some(c("0-baz").as_c_str()));

    ok!()
}

fn test_dedup(quarks: &mut Quarks, _options: &RunOptions) -> TestResult {
    let q1 = quark_add(quarks, &c("1-foo"));
    let q2 = quark_add(quarks, &c("1-foo"));
    let q3 = quark_add(quarks, &c("1-bar"));

    require!(quark_str(quarks, q1).is_some());
    require!(quark_str(quarks, q2).is_some());
    require!(quark_str(quarks, q3).is_some());

    require!(q1 == q2);
    let address = |q| quark_str(quarks, q).map(CStr::as_ptr);
    require!(address(q1) == address(q2));
    require!(q1 != q3);
    require!(address(q1) != address(q3));

    ok!()
}

// ---- z-queue/qp.c ----

#[derive(Clone, Copy)]
struct IiData {
    priority: i32,
    payload: i32,
}

#[derive(Clone, Copy)]
struct IpData {
    priority: i32,
    payload: usize,
}

/// `data + k` of the C test's array: element handles are 16 bytes apart.
const DATA: usize = 0x1000;
fn data_at(k: usize) -> usize {
    DATA + 16 * k
}

fn test_qp_trivial(_state: &mut (), _options: &RunOptions) -> TestResult {
    // `&qp`, the address of the C test's local
    const QP_ADDRESS: usize = 0x2000;

    let mut qp = qp_new(&mut NoLog, 0).unwrap();
    eq!(qp_size(&qp), 0);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    qp_free(Some(qp), None);

    qp = qp_new(&mut NoLog, 4).unwrap();
    eq!(qp_size(&qp), 4);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    qp_push_int(&mut qp, 7, 10);
    eq!(qp_size(&qp), 4);
    eq!(qp_len(&qp), 1);
    require!(!qp_isinvalid(Some(&qp)));
    let mut i = qp_peek_int(&qp);
    eq!(i, 10);
    i = qp_pop_int(&mut qp);
    eq!(i, 10);
    eq!(qp_size(&qp), 4);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    qp_free(Some(qp), None);

    qp = qp_new(&mut NoLog, 5).unwrap();
    eq!(qp_size(&qp), 5);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    qp_push_ptr(&mut qp, -3, QP_ADDRESS);
    eq!(qp_size(&qp), 5);
    eq!(qp_len(&qp), 1);
    require!(!qp_isinvalid(Some(&qp)));
    let mut p = qp_peek_ptr(&qp);
    ptreq!(Some(p), Some(QP_ADDRESS));
    p = qp_pop_ptr(&mut qp);
    ptreq!(Some(p), Some(QP_ADDRESS));
    eq!(qp_size(&qp), 5);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    qp_free(Some(qp), None);

    ok!()
}

fn test_qp_integer(_state: &mut (), _options: &RunOptions) -> TestResult {
    let size = 15;
    let data = [
        (6, -3),
        (3, 15),
        (17, 0),
        (16, -2),
        (0, 8),
        (9, 11),
        (-3, -7),
        (14, 10),
        (20, 1),
        (11, 18),
        (5, 7),
        (-4, 6),
    ]
    .map(|(priority, payload)| IiData { priority, payload });
    let mut sorted = data;
    // qsort(compare_iidata): the priorities are all different
    sorted.sort_by_key(|d| d.priority);
    let mut qp = qp_new(&mut NoLog, size).unwrap();

    eq!(qp_size(&qp), size);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    qp_push_int(&mut qp, data[0].priority, data[0].payload);
    eq!(qp_size(&qp), size);
    eq!(qp_len(&qp), 1);
    let mut payload = qp_peek_int(&qp);
    eq!(payload, data[0].payload);
    require!(!qp_isinvalid(Some(&qp)));
    for i in 1..data.len() {
        qp_push_int(&mut qp, data[i].priority, data[i].payload);
        eq!(qp_size(&qp), size);
        eq!(qp_len(&qp), i + 1);
        require!(!qp_isinvalid(Some(&qp)));
    }
    for i in 0..data.len() {
        payload = qp_peek_int(&qp);
        eq!(payload, sorted[i].payload);
        payload = qp_pop_int(&mut qp);
        eq!(payload, sorted[i].payload);
        eq!(qp_size(&qp), size);
        eq!(qp_len(&qp), (data.len() - i) - 1);
        require!(!qp_isinvalid(Some(&qp)));
    }
    qp_free(Some(qp), None);

    ok!()
}

fn test_qp_pointer(_state: &mut (), _options: &RunOptions) -> TestResult {
    let size = 15;
    let data = [
        (8, 8),
        (19, 3),
        (12, 0),
        (-7, 4),
        (0, 2),
        (15, 9),
        (1, 7),
        (13, 13),
        (9, 1),
        (11, 10),
        (3, 5),
        (16, 11),
        (-12, 6),
        (23, 12),
    ]
    .map(|(priority, k)| IpData {
        priority,
        payload: data_at(k),
    });
    let mut sorted = data;
    sorted.sort_by_key(|d| d.priority);
    let mut qp = qp_new(&mut NoLog, size).unwrap();

    eq!(qp_size(&qp), size);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    qp_push_ptr(&mut qp, data[0].priority, data[0].payload);
    eq!(qp_size(&qp), size);
    eq!(qp_len(&qp), 1);
    let mut payload = qp_peek_ptr(&qp);
    ptreq!(Some(payload), Some(data[0].payload));
    require!(!qp_isinvalid(Some(&qp)));
    for i in 1..data.len() {
        qp_push_ptr(&mut qp, data[i].priority, data[i].payload);
        eq!(qp_size(&qp), size);
        eq!(qp_len(&qp), i + 1);
        require!(!qp_isinvalid(Some(&qp)));
    }
    for i in 0..data.len() {
        payload = qp_peek_ptr(&qp);
        ptreq!(Some(payload), Some(sorted[i].payload));
        payload = qp_pop_ptr(&mut qp);
        ptreq!(Some(payload), Some(sorted[i].payload));
        require!(!qp_isinvalid(Some(&qp)));
        eq!(qp_size(&qp), size);
        eq!(qp_len(&qp), (data.len() - i) - 1);
    }
    qp_free(Some(qp), None);

    ok!()
}

fn test_qp_pushpop(_state: &mut (), _options: &RunOptions) -> TestResult {
    // `&i`, `&p` and `&qp`, the addresses of the C test's locals
    const I_ADDRESS: usize = 0x3000;
    const P_ADDRESS: usize = 0x3008;
    const QP_ADDRESS: usize = 0x3010;

    let mut qp = qp_new(&mut NoLog, 8).unwrap();

    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    let mut i = qp_pushpop_int(&mut qp, 9, 76);
    eq!(i, 76);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    qp_push_int(&mut qp, -7, 34);
    i = qp_pushpop_int(&mut qp, -9, 20);
    eq!(i, 20);
    eq!(qp_len(&qp), 1);
    require!(!qp_isinvalid(Some(&qp)));
    i = qp_pushpop_int(&mut qp, 11, 13);
    eq!(i, 34);
    eq!(qp_len(&qp), 1);
    require!(!qp_isinvalid(Some(&qp)));
    i = qp_pop_int(&mut qp);
    eq!(i, 13);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));

    let mut p = qp_pushpop_ptr(&mut qp, 13, I_ADDRESS);
    ptreq!(Some(p), Some(I_ADDRESS));
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    qp_push_ptr(&mut qp, 6, P_ADDRESS);
    p = qp_pushpop_ptr(&mut qp, 3, QP_ADDRESS);
    ptreq!(Some(p), Some(QP_ADDRESS));
    eq!(qp_len(&qp), 1);
    require!(!qp_isinvalid(Some(&qp)));
    p = qp_pushpop_ptr(&mut qp, 8, I_ADDRESS);
    ptreq!(Some(p), Some(P_ADDRESS));
    eq!(qp_len(&qp), 1);
    require!(!qp_isinvalid(Some(&qp)));
    p = qp_pop_ptr(&mut qp);
    ptreq!(Some(p), Some(I_ADDRESS));
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));

    qp_free(Some(qp), None);

    ok!()
}

fn test_qp_resize(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut freed: Vec<usize> = Vec::new();

    let mut qp = qp_new(&mut NoLog, 3).unwrap();
    // mem_alloc(1) four times
    let (a, b, c, d) = (0x4000, 0x4010, 0x4020, 0x4030);
    qp_push_ptr(&mut qp, 10, a);
    qp_push_ptr(&mut qp, 8, b);
    qp_push_ptr(&mut qp, 9, c);
    require!(!qp_isinvalid(Some(&qp)));
    eq!(qp_len(&qp), 3);
    let mut p = qp_peek_ptr(&qp);
    ptreq!(Some(p), Some(b));
    let mut failed = qp_resize(&mut qp, 10, Some(&mut |h| freed.push(h)));
    require!(!failed);
    eq!(qp_size(&qp), 10);
    eq!(qp_len(&qp), 3);
    p = qp_peek_ptr(&qp);
    ptreq!(Some(p), Some(b));
    qp_push_ptr(&mut qp, 12, d);
    eq!(qp_len(&qp), 4);
    p = qp_pop_ptr(&mut qp);
    ptreq!(Some(p), Some(b));
    // mem_free(b)
    p = qp_pop_ptr(&mut qp);
    ptreq!(Some(p), Some(c));
    // mem_free(c)
    p = qp_pop_ptr(&mut qp);
    ptreq!(Some(p), Some(a));
    // mem_free(a)
    p = qp_pop_ptr(&mut qp);
    ptreq!(Some(p), Some(d));
    // mem_free(d)
    qp_free(Some(qp), Some(&mut |h| freed.push(h)));

    qp = qp_new(&mut NoLog, 3).unwrap();
    let (a, b, c) = (0x5000, 0x5010, 0x5020);
    qp_push_ptr(&mut qp, 10, a);
    qp_push_ptr(&mut qp, 8, b);
    qp_push_ptr(&mut qp, 9, c);
    require!(!qp_isinvalid(Some(&qp)));
    eq!(qp_len(&qp), 3);
    p = qp_peek_ptr(&qp);
    ptreq!(Some(p), Some(b));
    failed = qp_resize(&mut qp, 1, Some(&mut |h| freed.push(h)));
    require!(!failed);
    require!(!qp_isinvalid(Some(&qp)));
    eq!(qp_size(&qp), 1);
    eq!(qp_len(&qp), 1);
    p = qp_peek_ptr(&qp);
    ptreq!(Some(p), Some(b));
    qp_free(Some(qp), Some(&mut |h| freed.push(h)));

    ok!()
}

fn test_qp_flush(_state: &mut (), _options: &RunOptions) -> TestResult {
    let mut freed: Vec<usize> = Vec::new();
    let mut qp = qp_new(&mut NoLog, 3).unwrap();

    qp_flush(&mut qp, None);
    eq!(qp_size(&qp), 3);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));
    qp_push_int(&mut qp, 7, 21);
    qp_push_int(&mut qp, 5, 32);
    qp_push_int(&mut qp, 10, 19);
    qp_flush(&mut qp, None);
    eq!(qp_size(&qp), 3);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));

    let (a, b, c) = (0x6000, 0x6010, 0x6020);
    qp_push_ptr(&mut qp, 9, a);
    qp_push_ptr(&mut qp, 12, b);
    qp_push_ptr(&mut qp, 4, c);
    qp_flush(&mut qp, Some(&mut |h| freed.push(h)));
    eq!(qp_size(&qp), 3);
    eq!(qp_len(&qp), 0);
    require!(!qp_isinvalid(Some(&qp)));

    qp_free(Some(qp), None);

    ok!()
}

fn main() -> ExitCode {
    let options = || RunOptions::from_environment_and(std::env::args().skip(1));
    let stdout = io::stdout();
    let mut output = stdout.lock();

    let quark_tests = [
        TestCase {
            name: "alloc",
            function: test_alloc,
        },
        TestCase {
            name: "dedup",
            function: test_dedup,
        },
    ];
    let qp_tests = [
        TestCase {
            name: "priority queue trivial",
            function: test_qp_trivial,
        },
        TestCase {
            name: "priority queue integers",
            function: test_qp_integer,
        },
        TestCase {
            name: "priority queue pointers",
            function: test_qp_pointer,
        },
        TestCase {
            name: "priority queue pushpop",
            function: test_qp_pushpop,
        },
        TestCase {
            name: "priority queue resize",
            function: test_qp_resize,
        },
        TestCase {
            name: "priority queue flush",
            function: test_qp_flush,
        },
    ];

    let first = run_suite(
        "z-quark/quark",
        quark_setup,
        quark_teardown,
        &quark_tests,
        options(),
        &mut output,
    );
    let second = run_suite(
        "z-queue/qp",
        no_setup,
        no_teardown,
        &qp_tests,
        options(),
        &mut output,
    );
    match (first, second) {
        (Ok(first), Ok(second)) => ExitCode::from(first.exit_code.max(second.exit_code)),
        (Err(error), _) | (_, Err(error)) => {
            eprintln!("ERROR: output failed: {error}");
            ExitCode::from(1)
        }
    }
}
