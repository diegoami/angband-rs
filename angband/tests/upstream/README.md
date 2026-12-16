# Porting upstream's tests

The source is the pinned C tree `engine/angband/src/tests/`, not a remembered
assertion or a test rewritten around Rust's strengths. The C's setup, assertion
order, expected values and teardown stay in that order. A deliberately failing
assertion must be reported; no case becomes `#[ignore]` to obtain a green suite.

## Names and registration

A C file `src/tests/<suite>/<name>.c` becomes
`angband/tests/upstream/<suite>_<name>.rs`. Register it explicitly in
`angband/Cargo.toml`:

```toml
[[test]]
name = "upstream_<suite>_<name>"
path = "tests/upstream/<suite>_<name>.rs"
```

The first example is `trivial/trivial.c` → `trivial_trivial.rs`. Explicit targets
avoid relying on Cargo discovering arbitrary nested files. Shared support lives in
`angband/tests/common/`; fixtures use the dummy records ported from
`unit-test-data.h`/`unit-test-types.h`, not live game tables.

Run both sides in the pinned toolchain:

```sh
scripts/run-upstream-tests.sh
```

That host-side script takes `/tmp/angband-validation.lock`, then uses `ci/run.sh`
to build and run the complete Borg-free oracle `alltests` target and
`cargo test -p angband`. CI's oracle job invokes the same target through its
running container. Both results are printed, every reported passed/total pair is
checked, and either a failing total or a build/runner failure makes the script fail.

## The two real-number suites

RULES 26 deliberately retains upstream's two test-side uses of `double`:

- `object/alloc.c`: the G-test which upstream itself calls non-deterministic;
- `object/info.c`: damage averages.

When those suites are ported, keep their fixed seed, formulas, sample counts and
thresholds exactly. They are declared statistical checks, not byte-level parity
or permission to introduce real-number computation into the engine. A failure is
reported and investigated, never dropped or relaxed. The oracle `alltests` target
already runs both C suites beside every other upstream test.
