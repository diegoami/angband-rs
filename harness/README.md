# harness/

*The deterministic runner for the C oracle. No C or Rust Borg is built or run.
The case file supplies the seed, key stream/script, race/class, stop rules and
option set. Heavy local builds and suites take `/tmp/angband-validation.lock`
(RULES 17); references are built in the pinned CI container (GOALS D4).*

## Build identity

```sh
ci/run.sh harness/build.sh
# or, on an already checked host toolchain:
flock /tmp/angband-validation.lock harness/build.sh
```

This builds `build/oracle/game/angband` and writes `build/oracle/BUILD_ID` with:

- current engine/build-input source hash and dirty state;
- binary hash, engine commit and checkout commit;
- compiler/version, C argument order, platform and libc;
- Release/Debug mode, trace flag and CMake version;
- `c_flags`, the effective `CMAKE_C_FLAGS`: `CFLAGS`, plus `-DANGBAND_TRACE` for a
  traced build, and empty when there are none. Two builds that differ only in
  their flags therefore differ in `BUILD_ID`.

`CC` selects the compiler and `JOBS` its build parallelism. `arg-order.sh`
compiles and runs a real argument-order probe. A non-RTL build is refused unless
`ALLOW_OTHER_GAMES=1` is explicitly supplied; that is not a reference build.
Changing the compiler, flags or build type starts the named build directory over
instead of letting CMake silently retain the old compiler.

Use a distinct name for an instrumented variant:

```sh
ci/run.sh env BUILD_NAME=oracle-trace ANGBAND_TRACE=1 harness/build.sh
ci/run.sh env BUILD_NAME=oracle-trace-debug ANGBAND_TRACE=1 \
  CMAKE_BUILD_TYPE=Debug harness/build.sh
```

`identity.sh source-hash oracle` covers the pristine engine, patches, frontend,
oracle build files, CI Dockerfile and Rust toolchain file. It hashes working-tree
contents, so committing an input neither hides nor changes its content identity.
A suite refuses a missing/stale/mismatched `BUILD_ID` unless
`ALLOW_STALE_BUILD=1` is explicitly recorded.

## One case

```sh
harness/run.sh harness/out/manual/birth path/to/case.case
# or in the image:
ci/run.sh harness/run.sh harness/out/manual/birth path/to/case.case
```

The output directory must not already exist. The case is a regular file and is
never edited; its relative key/build/world paths retain the driver's normal
meaning. Upstream `-d` overrides isolate even the pre-frontend directory creation
under the run output, so parallel children never share the passwd-derived user
path. `ANGBAND_BIN` selects another named build. `RUN_TIMEOUT_SECONDS=N`
adds a finite wall limit (default 0, no wall limit).

The driver writes `keys.log`, `messages.log`, `state.log`, `commands.log` and
`summary.json`. Traced builds also write `trace.log`; Debug traced builds write
`rng.log`. The harness adds `config.txt`, `stdout.log`, `stderr.log`, `run_exit`
and, when available, the binary's `BUILD_ID`. The summary contains no wall time.
A crash, timeout, malformed/missing output or unsuccessful summary is preserved
and returned as a failure; no successful outcome is fabricated.

## A suite

T1.8 owns the committed suites and references. A suite file is UTF-8 text with
blank lines and `#` comments. Every case row has exactly two whitespace-separated
fields:

```text
birth-human-warrior ../cases/birth-human-warrior.case
walk-town          ../cases/walk-town.case
```

`NAME` is unique and uses letters, digits, `_`, `.` or `-`. `CASE` is relative to
the suite file. All stops and options live in that case file.

```sh
flock /tmp/angband-validation.lock harness/suite.sh smoke harness/out/smoke
# The same command in the pinned image:
ci/run.sh harness/suite.sh smoke harness/out/smoke
```

`JOBS` defaults to `nproc`. Each case runs independently through `run.sh`, and a
failed case does not prevent the others from running. The suite uses a fresh
`OUTDIR.partial.<pid>` and replaces `OUTDIR` only at the end. It records:

- `manifest`: suite file/hash, binary and source hashes, relevant `BUILD_ID`,
  timeouts, overrides and binary hash again at the end;
- `CASE/run_exit`: the real child status;
- `timing.txt`: stop/turn/key/status summary of every case;
- `DONE` only if every case succeeded and the binary did not change, otherwise
  `FAILED`.

Interrupted partial directories have no `DONE`. Existing outputs are never mixed
with a later pass.

## Comparing runs

```sh
harness/diff harness/out/smoke-a harness/out/smoke-b
harness/diff --suite smoke harness/out/smoke harness/reference/smoke
```

The two operands can be individual run directories or suite directories. With
`--suite`, the committed suite supplies the required case set; missing and extra
cases fail. Without it, the union of both sides is compared. Plain and `.xz`
logs are accepted. Success is silent.

Every case requires keys, messages, whole state, commands and summary. Trace and
RNG logs are compared whenever either side supplies them. Summary fields are
compared exactly except for legacy `wall_seconds` and the output-local
`trace_dir` path. Key/state counts and
per-observation turns are checked against the summary and each other.

The first difference is localized:

- keys/state/messages: log, line and both game turns, with context;
- `trace.log`: observation point, turn, depth, each differing player/level/
  monsters/objects/RNG digest, and the actual pending-message encoding;
- `rng.log`: sequence, changed bound/result and the C call site, with context.

A manifest-bearing suite output must have `DONE`, no `FAILED`, no binary change,
and no stale-build/other-game override. A directory with `REFERENCE` is a
reference and needs no `DONE`; its engine pin must agree when both sides name
one. `--allow-unverified` explicitly turns manifest verification failures into
warnings, but never hides a content difference.

The synthetic comparator checks are:

```sh
python3 -m unittest discover -s harness/tests -p 'test_*.py' -v
```

They cover identical plain/compressed runs, whole-state comparison before an
unchanged final line, digest/draw reporting, missing/extra cases, incomplete or
overridden outputs, and engine-pin mismatch.

## References

`harness/out/` is ignored. `harness/reference/` is the committed exception:
T1.8 records every reference case twice in the pinned container, preserves its
build identity and option-set provenance, and never overwrites a reference merely
to make a difference pass (RULES 12, 18).

Committed suites use `harness/suites/<name>` and cases beneath
`harness/suites/cases/<name>/`: five `upstream` cases, 39 `scenarios` cases (19
births cover all 11 races/all 9 classes, plus 20 actions), and eight `smoke`
replays. There is no `full` gate at this pin. Constructed maps live in
`harness/worlds/`.

Each reference case includes its summary, compressed keys/messages/state/commands,
and every auxiliary output (player/level dumps, stdout/stderr, run status and an
isolated save where produced). Its `REFERENCE` names the case and option hashes,
all log hashes, auxiliary hashes, and the oracle build identity. Smoke cases also
name the original pinned source case and source keys/state/messages/options/
final-RNG hashes. Keys/state/options/final RNG match; the source message hash and
relation are retained because the source also includes Borg notes and this oracle
runs no Borg. The integrity tests verify this boundary without needing the other
repository later:

```sh
python3 -m unittest discover -s harness/tests -p 'test_*.py' -v
```

The comparator checks auxiliary outputs as well as the principal logs. `BUILD_ID`
and `config.txt` are compared as key/value records. Only generated `git_rev`,
`source_sha256` and `binary_sha256` values are informational (the last is the
only normalized `config.txt` field); differences are reported without failing
the replay. Engine pin, compiler, platform, libc, build type, trace flag,
argument order, every other build field, case hash and extra arguments remain
strict, `c_flags` included; a `BUILD_ID` without `c_flags` (recorded before T2.33,
by builds with no extra flags) is read as `c_flags=`. Malformed records and
missing identity fields fail. A fresh build can
therefore be compared without editing a committed reference. Scenario checks
read the committed evidence itself: exact birth identities, state transitions,
messages, depth/gold/HP changes, map/look invariants and the savefile. Ctrl-S plus
the driver's declared quit is covered; ordinary Ctrl-X process shutdown is not
thereby claimed.

| File | Role |
| --- | --- |
| `build.sh` | Build the oracle and write `BUILD_ID` |
| `run.sh` | Run one case into a fresh directory |
| `suite.sh` | Run every suite case with a manifest and completion marker |
| `identity.sh` | List/hash/check the oracle's current build inputs |
| `arg-order.sh` | Measure the C compiler's argument evaluation order |
| `diff` | Compare complete runs and localize transcript/RNG differences |
| `tests/` | Synthetic checks of the comparator contract |
