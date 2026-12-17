//! `parity check --vector queue` for the Rust queue and priority queue (T2.8): the same cases the oracle's
//! `vec-queue` records (`engine/frontend/vec_z.c:capture_queue`), run on `angband::base::queue`,
//! written as a candidate vector and compared with `parity/reference/z/queue.json` by the
//! parity crate's own comparator.

mod common;

use angband::base::queue::*;
use angband::base::util::Log;
use angband_parity::{Check, CheckOutcome, Repository};
use common::{repository_root, TempDir};

const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

fn numbers<T: ToString>(values: &[T]) -> String {
    let items: Vec<String> = values.iter().map(T::to_string).collect();
    format!("[{}]", items.join(", "))
}

struct NoLog;
impl Log for NoLog {}

fn case(name: &str, results: &[i32]) -> String {
    format!(r#"{{"name": "{name}", "results": {}}}"#, numbers(results))
}

fn candidate() -> String {
    let mut cases = Vec::new();
    let log = &mut NoLog;

    let mut results = Vec::new();
    let mut q = q_new(log, 3).unwrap();
    q_push_int(&mut q, 10);
    q_push_int(&mut q, 20);
    results.push(q_len(&q) as i32);
    results.push(q_pop_int(&mut q));
    q_push_int(&mut q, 30);
    q_push_int(&mut q, 40);
    while q_len(&q) > 0 {
        results.push(q_pop_int(&mut q));
    }
    q_free(q);
    cases.push(case("circular-wrap", &results));

    let mut results = Vec::new();
    let mut q = q_new(log, 3).unwrap();
    q_push_int(&mut q, 10);
    q_push_int(&mut q, 20);
    results.push(q_pop_int(&mut q));
    results.push(i32::from(q_resize(&mut q, 6)));
    for item in [30, 40, 50, 60] {
        q_push_int(&mut q, item);
    }
    results.push(q_size(&q) as i32);
    while q_len(&q) > 0 {
        results.push(q_pop_int(&mut q));
    }
    q_free(q);
    cases.push(case("resize-without-wrap", &results));

    // The upstream defect, as recorded: a wrapped queue only grown keeps its head and tail.
    let mut results = Vec::new();
    let mut q = q_new(log, 3).unwrap();
    q_push_int(&mut q, 10);
    q_push_int(&mut q, 20);
    results.push(q_pop_int(&mut q));
    q_push_int(&mut q, 30);
    q_push_int(&mut q, 40);
    results.push(q_len(&q) as i32);
    results.push(i32::from(q_resize(&mut q, 6)));
    results.push(q_len(&q) as i32);
    results.push(q_size(&q) as i32);
    q_free(q);
    cases.push(case("wrapped-resize-current-c", &results));

    let priorities = [6, 3, 17, 16, 0, 9, -3, 14, 20, 11, 5, -4];
    let payloads = [-3, 15, 0, -2, 8, 11, -7, 10, 1, 18, 7, 6];
    let mut qp = qp_new(log, 3).unwrap();
    let mut output = vec![qp_size(&qp) as i32];
    output.push(i32::from(qp_resize(&mut qp, 20, None)));
    for (&priority, &payload) in priorities.iter().zip(&payloads) {
        qp_push_int(&mut qp, priority, payload);
    }
    output.push(qp_len(&qp) as i32);
    output.push(qp_peek_int(&qp));
    output.push(qp_pushpop_int(&mut qp, 100, 777));
    while qp_len(&qp) > 0 {
        output.push(qp_pop_int(&mut qp));
    }
    output.push(i32::from(qp_isinvalid(Some(&qp))));
    qp_free(Some(qp), None);
    cases.push(format!(
        r#"{{"name": "priority-order-pushpop-and-resize", "priorities": {}, "payloads": {}, "results": {}}}"#,
        numbers(&priorities),
        numbers(&payloads),
        numbers(&output),
    ));

    let keys = [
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
    for key in keys {
        build.push_str(&format!(r#", "{key}": "n/a: the Rust producer""#));
    }
    build.push_str(&format!(r#", "engine_upstream": "{PIN}""#));
    format!(
        r#"{{"format": "angband-rs/vector@1", "name": "vec-queue", "build": {{{build}}}, "cases": [{}]}}"#,
        cases.join(",\n")
    )
}

fn check(text: &str) -> CheckOutcome {
    let directory = TempDir::new("vector-queue");
    let path = directory.path().join("queue.json");
    std::fs::write(&path, text).unwrap();
    Repository::new(repository_root())
        .check(&Check::Vector("queue".to_owned()), Some(&path))
        .unwrap()
}

#[test]
fn the_rust_queue_reproduces_every_case_of_the_recorded_queue_vector() {
    match check(&candidate()) {
        CheckOutcome::Match(message) => assert!(message.contains("4 cases"), "{message}"),
        CheckOutcome::Different(difference) => panic!("{difference:?}"),
    }
}

#[test]
fn a_changed_result_is_caught_by_the_comparator() {
    let text = candidate().replacen("[10, 3, 0, 6, 6]", "[10, 3, 0, 6, 7]", 1);
    assert!(matches!(check(&text), CheckOutcome::Different(_)));
}
