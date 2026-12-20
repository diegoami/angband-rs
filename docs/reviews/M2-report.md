# M2 report: the base and the buses

## Verdict and scope

M2 ports `base/` and the two buses of upstream Angband `c14fa18b0c94c29904ce834f243a5d2af1152935`
into `angband/src/base/` and `angband/src/types/`, and carries the 23 findings of the M1 review
(#197–#219) and the tasks M2 itself found on the way. The oracle in `engine/angband/` is unchanged
and the engine pin did not move.

**What is ported, with the C's own checks.** The C files are `z-rand.c` (T2.1), `z-util.c` with
`z-type.c`, `h-basic.h` and the error seam (T2.2), `z-expression.c` (T2.3), `z-dice.c` (T2.4),
`z-bitflag.c` (T2.5), `z-color.c` (T2.6), `z-form.c` (T2.7), `z-quark.c` and `z-queue.c` (T2.8),
`z-textblock.c` (T2.9), `z-file.c` (T2.10), `message.c` (T2.11) and `game-event.c` (T2.12). Of
`z-virt.c` only `string_append` is ported (RULES 26). The generated frame lost **235 stubs**
(2,654 unique signatures remain generated; ported functions stand above the generated block with
their `Port of` citation and are left alone by the generator and the count, T2.38).

**The exit criterion, one by one** (PLAN.md M2):

- *Upstream's z suites and its message suite ported and green.* All pass, 89 cases in 15 suites
  (table below). `z-virt` is only its `string` suite (4/4).
- *Every z vector identical.* All **11 vectors, 197 cases**, are produced from the Rust and
  compared byte for byte with the oracle's committed reference by `parity/tests/vector_*.rs`
  (the parity crate's comparator, `Repository::check` with an `--actual` candidate).
- *Recorded formatter real conversions matched.* After T2.40 `vec-form` records 48 real-conversion
  cases (`%f %F %e %E %g %G`; flags, widths, precisions, ties, a rounding carry, `-0`, `1e22`,
  `DBL_MAX`, the smallest subnormal, infinities, NaN, truncation) taken from the C's own `strnfmt`.
  All 55 cases of `form.json` matched at the M2 gate. The review found a `%#g` carry across
  the fixed-to-exponent threshold that these cases missed. T3.15 (#274) adds those cases to
  the reference and matches glibc's output. This is the only real-number site M2 ports. The burden, the
  statistics generator and the two upstream suites that use reals belong to P10.7, P9.6, P5.3 and
  P5.7 (RULES 26).

Forty tasks are merged below; #42/T2.13 is the exit task and this report. No per-task reviewer was
substituted for the milestone review. The owner chooses the reviewer of the pinned `main` →
`reviewed` PR.

**Who wrote M2.** The record is the commit identity of each task PR: 36 of the 40 merged tasks
were committed as `Claude`/`claude <noreply@anthropic.com>` (the Anthropic Claude family; the
exact model is **unrecorded**, since RULES 4 keeps model trailers out of commits and these
sessions' handover notes name none), and four (T2.0, T2.14, T2.17, T2.19) carry the owner's
identity: the family there is **unrecorded**. This report makes no claim beyond that. `docs/reviews/README.md` keeps the table.

## Gate evidence on the merged implementation

The gate ran at `75b3432` (`origin/main` after T2.40, #270), before this exit bookkeeping, in the
only environment this session has: **gcc 13.3.0, rustc 1.100.0, glibc 2.39 on the host, the same as
CI's pinned image; there is no Docker daemon**, so the container itself was not used (CI runs it on
every PR). The oracle and its `ANGBAND_TRACE=1` Debug twin were built with `harness/build.sh` under
`flock /tmp/angband-validation.lock`.

- **Suites.** `upstream`, `scenarios` and `smoke` each ran twice through `harness/suite.sh`; all six
  runs printed `result=OK`. `harness/diff --suite` of run A against run B and of run A against the
  committed reference exited 0 for all three suites, every difference only the informational
  BUILD_ID/`binary_sha256` provenance. No committed reference changed.
- **Trace.** `ANGBAND_TRACE_FULL=1 … python3 -m unittest discover -s engine/tests -p test_trace.py -v`
  passed **24/24 in 807s with no skip** (all eight case/configuration names, trace-off and two Debug
  trace/RNG runs each; the one-field mutations; the vector-state and option-order tests).
- The whole of `engine/tests/test_*.py` then passed **40 tests in 63s, 2 skipped**: the inapplicable
  empty-patch-series test, and the complete matrix's default-disabled setup (it had just run
  separately, above).
- **Rust.** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo test --workspace` are clean for all nine members: `angband` 96 unit tests plus the
  integration tests (`common_framework` 10, `types_core` 12, `types_obj_mon` 7, `types_player` 5,
  `types_ui` 3, and the upstream suites below); `angband-parity` **74 tests** (31 unit, 12 CLI,
  8 reference-corpus, 23 in the eleven `vector_*.rs`).
- **Scripts.** `scripts/tests` 106/106, `harness/tests` 19/19; `gen-stubs.py --check` clean
  (2,654 unique; 235 ported functions left alone); `count-stubs.py` expected = actual = **2,654**
  with 0 missing, invented, duplicate, malformed or unlinked, and the GCC `-aux-info` cross-check
  (T2.25) over 165 units: 0 problems; `check-types.py`: 31 lists/1,175 entries, 130 C records/1,312
  fields, 270 enum discriminants checked against the compiler, event enum/union OK.
- **Backlog.** `check` (108 tasks, 72 packages, 13 milestones: OK), `cnames` (0 absent or unclaimed),
  `coverage` (0 unclaimed), `pins` (the engine pin is unchanged), `path --milestone M2`
  (**383 functions reachable from 377 entries; 377 claimed; 6 declared not ported; 0 unclaimed**).
  `sync` could not run (it uses `gh issue list`, which is GraphQL and refused to this session): the
  task files' `status` were set from the REST state of each task's issue by the same rule (closed →
  `merged`; this task `in progress`).

**Upstream suites, as ported** (Rust runs of the C tests, each printing `suite finished: n/n`):
`z-bitflag/bitflag` 22, `z-dice/dice` 4, `z-expression/expression` 4, `z-file/filename-index` 3
and `path-normalize` 6, `z-quark/quark` 2, `z-queue/qp` 6, `z-textblock/textblock` 5,
`z-util/guard` 4, `meanvar` 6, `rational` 4 and `util` 6, `z-virt/string` 4,
`message/message` 11, `trivial/trivial` 2, plus the oracle's own expected outputs (4).

**Vectors, Rust against the oracle** (`parity/reference/z/*.json`): `rng` 9, `util` 9, `bitflag` 4,
`dice` 59, `expr` 16, `color` 37, `form` 55, `quark` 1, `queue` 4, `message` 2, `textblock` 1:
**197 cases, all identical**.

**This is parity evidence for the base, not for gameplay.** The `parity check --vector <name>`
command still fails closed ("no Rust producer is wired yet", exit 3), because the binary does not
link the engine; the comparison is `cargo test -p angband-parity --test vector_<name>`, which wires
the Rust producer and the same comparator. See the open questions.

## Tasks and what each verified

Every task PR ran the common CI gates (fmt, workspace clippy/tests, backlog, oracle, parity, scope
and GitGuardian) to green on the exact merged head. The table gives the task's own evidence; the
handover note keeps its counts, the defects found and the limits.

| Task | Issue / PR | What was verified |
| --- | --- | --- |
| T2.0 | #29 / #221 | `refresh-sources.py --update` and `setup.sh --strict` at all ten pins; the engine-pin guard held; scripts tests 14/14 ([handover](../handover/2026-12-16-T2.0-source-refresh.md)). |
| T2.1 | #30 / #253 | `z-rand.c`: `vector_rng` 3/3, all 9 cases of `rng.json` (eight 100,000-draw digests, `STATE`, `Rand_simple`); lib tests with and without `rng-trace` ([handover](../handover/2026-12-17-T2.1-z-rand.md)). |
| T2.2 | #31 / #256 | `z-util`/`z-type`/`h-basic`/`Log`/`TextHooks`: suites `guard`, `meanvar`, `rational`, `util`, `string` 24/24; `vector_util` 9 cases ([handover](../handover/2026-12-17-T2.2-base.md)). |
| T2.3 | #33 / #258 | `z-expression`: suite 4/4, `vector_expr` all 16 cases ([handover](../handover/2026-12-17-T2.3-z-expression.md)). |
| T2.4 | #40 / #264 | `z-dice`: suite 4/4, `vector_dice` all 59 cases (base-0 `strtol` probed against the C) ([handover](../handover/2026-12-17-T2.4-dice.md)). |
| T2.5 | #34 / #260 | `z-bitflag`: suite 22/22, `vector_bitflag` 4 cases; `flag_next` from `FLAG_END` follows the oracle's recording ([handover](../handover/2026-12-17-T2.5-bitflag.md)). |
| T2.6 | #35 / #261 | `z-color`: `vector_color` all 37 cases; a changed digest is rejected ([handover](../handover/2026-12-17-T2.6-z-color.md)). |
| T2.7 | #36 / #263 | `z-form`: 583 conversions against glibc `snprintf` recorded per case; `vector_form` the original 7 cases ([handover](../handover/2026-12-17-T2.7-z-form.md)). |
| T2.8 | #37 / #265 | `z-quark` and `z-queue`: suites 2/2 and 6/6, `vector_quark` and `vector_queue` (1 and 4 cases) ([handover](../handover/2026-12-17-T2.8-z-quark-queue.md)). |
| T2.9 | #41 / #268 | `z-textblock`: suite 5/5, `vector_textblock`; the `text_out` globals became the `TextOut` state ([handover](../handover/2026-12-18-T2.9-textblock.md)). |
| T2.10 | #38 / #266 | `z-file` behind a `Host` trait (owner's decision): `filename-index` 3/3, `path-normalize` 6/6, nine unit tests over a real directory ([handover](../handover/2026-12-17-T2.10-file.md)). |
| T2.11 | #39 / #267 | `message.c`: suite 11/11, `vector_message` both cases (including the 2,048-entry eviction) ([handover](../handover/2026-12-18-T2.11-message.md)). |
| T2.12 | #32 / #259 | `game-event.c`: five tests (66 events, every signal's payload, add/remove order) ([handover](../handover/2026-12-17-T2.12-event-bus.md)). |
| T2.13 | #42 / this exit PR | This report and the gate above. |
| T2.14 | #197 / #222 | M1-F1: `smoke` twice, 8/8 `result=OK`; both death cases replayable ([handover](../handover/2026-12-17-T2.14-death-score-replay.md)). |
| T2.15 | #198 / #229 | M1-F2: replay keymap captured after `textui_init`, twice identical; matches `pref.prf` ([handover](../handover/2026-12-17-T2.15-replay-keymap.md)). |
| T2.16 | #199 / #236 | M1-F3: trace/RNG observation lines committed; 16/16 transcript checks, whole-log hash included ([handover](../handover/2026-12-17-T2.16-trace-references.md)). |
| T2.17 | #200 / #223 | M1-F4: harness diffs normalise build provenance; fresh `smoke` 8/8 ([handover](../handover/2026-12-17-T2.17-build-provenance-diff.md)). |
| T2.18 | #201 / #238 | M1-F5: parity CLI exit codes and comparator edges; 31 unit and 12 CLI tests ([handover](../handover/2026-12-17-T2.18-parity-cli.md)). |
| T2.19 | #202 / #224 | M1-F6: path-graph scanner gaps; scripts tests 20/20 and clean `path` for M2, M3, M4, M7 ([handover](../handover/2026-12-17-T2.19-path-scanner.md)). |
| T2.20 | #203 / #228 | M1-F7: scope checks both sides of a rename; the new tests fail before the fix and pass after ([handover](../handover/2026-12-17-T2.20-rename-scope.md)). |
| T2.21 | #204 / #232 | M1-F8: coverage lane/exclusion accounting; 7 of 12 new tests fail on the old script ([handover](../handover/2026-12-17-T2.21-coverage-accounting.md)). |
| T2.22 | #205 / #227 | M1-F9: C array parameters become slices/arrays safely; count 2,653 clean ([handover](../handover/2026-12-17-T2.22-c-array-params.md)). |
| T2.23 | #206 / #230 | M1-F10: const depth and resolver types preserved ([handover](../handover/2026-12-17-T2.23-const-depth.md)). |
| T2.24 | #207 / #233 | M1-F11: object/effect/player identity types; no stub mentions the dropped ID types ([handover](../handover/2026-12-17-T2.24-identity-types.md)). |
| T2.25 | #208 / #234 | M1-F12: the stub count is cross-checked against GCC `-aux-info`, independent of the generator ([handover](../handover/2026-12-17-T2.25-stub-count-evidence.md)). |
| T2.26 | #209 / #235 | M1-F13: `vec-util` without uninitialised bytes, captured twice identical ([handover](../handover/2026-12-17-T2.26-util-vector-bytes.md)). |
| T2.27 | #210 / #241 | M1-F14: vector replay state and option order per SPEC; `test_trace.py` 23/23 with the full matrix ([handover](../handover/2026-12-17-T2.27-vector-replay.md)). |
| T2.28 | #211 / #237 | M1-F15: one flag-set size formula; `check-types.py` clean ([handover](../handover/2026-12-17-T2.28-flag-set-sizes.md)). |
| T2.29 | #212 / #239 | M1-F16: mutation tests for `check-types.py` ([handover](../handover/2026-12-17-T2.29-check-types-mutations.md)). |
| T2.30 | #213 / #242 | M1-F17: trace mutations across every digest ([handover](../handover/2026-12-17-T2.30-trace-mutations.md)). |
| T2.31 | #214 / #243 | M1-F18: stale and contradictory documentation corrected; the quoted phrases are gone ([handover](../handover/2026-12-17-T2.31-stale-docs.md)). |
| T2.32 | #215 / #244 | M1-F19: author/reviewer model families recorded in the template and `docs/reviews/README.md` ([handover](../handover/2026-12-17-T2.32-model-families.md)). |
| T2.33 | #216 / #231 | M1-F20: C flags in build identity; `harness/tests` 19/19, six identity pairs ([handover](../handover/2026-12-17-T2.33-c-flags-identity.md)). |
| T2.34 | #217 / #247 | M1-F21: the M2 evidence and ownership breakdown; M3 broken into T3.0–T3.12 ([handover](../handover/2026-12-17-T2.34-m2-breakdown.md)). |
| T2.35 | #218 / #246 | M1-F22: the true init boundary separated from the post-birth dump; `test_data_dump.py` 2/2, `test_frontend.py` 9/9 ([handover](../handover/2026-12-17-T2.35-init-boundary.md)). |
| T2.36 | #219 / #269 | M1-F23: X-macro arity test, `CmdCode` (115) and `CmdContext` (5), the oracle's expected outputs, the driver's world-root error ([handover](../handover/2026-12-18-T2.36-smaller-items.md)). |
| T2.37 | #248 / #250 | `Rng`, `Messages`, `EventBus` and `Aspect` defined in their modules; `check-types.py` probes `Aspect` against the compiler ([handover](../handover/2026-12-17-T2.37-state-homes.md)). |
| T2.38 | #249 / #252 | The generator and the count leave ported functions alone; verified broken three ways ([handover](../handover/2026-12-17-T2.38-ported-functions.md)). |
| T2.39 | #254 / #255 | `angband/Cargo.toml` is a shared registry for test targets; `test_scope.py` 7/7 ([handover](../handover/2026-12-17-T2.39-shared-cargo.md)). |
| T2.40 | #245 / #270 | 48 real-conversion cases in `vec-form` and two corrected cases; `form.json` 55 cases twice identical, all match in Rust ([handover](../handover/2026-12-18-T2.40-vec-form-real.md)). |

## Architecture and plan changes forced by the work

- **Hooks and globals became explicit state.** `Log` (the error seam), `TextHooks` (the glibc UTF-8
  defaults), `Host` (the OS seam of `z-file`: users, setuid, `/proc/self`), `TextOut` (the
  `text_out` globals) and the `Rng`/`Messages`/`EventBus` parts live in the types the C file owns,
  with `STATE_HOMES`/`TRAIT_HOMES` in `gen-stubs.py` re-exporting them into `types/state.rs`.
- **C undefined behaviour is a panic, not a guess.** Popping an empty queue, adding a quark before
  `quarks_init`, and out-of-range `dbg` flags are panics in Rust; each is a test.
- **Defining a hand-written type changes generated files.** `Dice`, `AngFile`, `Textblock`, `CmdCode`
  and the rest drop their `Opaque…` marker and rewrite every `state.rs` that uses them, so a task that
  defines one owns those paths. Several tasks needed an `owns` widening the owner approved, and
  `angband/Cargo.toml` became a shared registry (T2.39) after the same conflict recurred.
- **Two `vec-form` cases read undefined values** (T2.40) and were corrected; `vec-rng`'s
  `simple-fixed-time-and-pid` case still depends on `getpid()` (issue #240).
- **PLAN.md's M2 estimate** moves from 57 to 62 lane-days and 12 to 17 waves (below); its M2 state
  becomes *in review*. No M3 work was started.

## What was not checked / open questions

1. **`parity check --vector` has no Rust producer.** The vectors are checked by the integration tests
   that wire the producer; the CLI still fails closed with exit 3. Whoever owns the headless/producer
   binary (M9) or an earlier task should decide whether the CLI links `angband` before M3; no task
   claims it today.
2. **The pinned CI container was not used for this gate** (no Docker daemon in the sessions): the host
   toolchain is the same GCC 13.3.0, rustc 1.100.0 and glibc 2.39, the oracle's recorded references
   were reproduced bit for bit twice, and CI ran the container on every task head.
3. **`z-form`'s real conversions are evidence about glibc 2.39**, which the oracle links; another libc
   would be a divergence to declare, not an expected match.
4. **`vec-rng`'s `simple-fixed-time-and-pid` case depends on `getpid()`** (issue #240, open, its form
   half fixed by T2.40): `Rand_simple` mixes the process id, so a fresh oracle capture differs from the
   committed file wherever the id differs (the Rust producer reproduces the committed value with
   `pid_equivalent` 1, so `vector_rng` matches all 9 cases). The oracle's recording should fix the id
   or drop the dependency; no M2 task owns that capture.
5. **`backlog.py sync`** needs GraphQL and cannot run from these sessions (used REST by hand); the
   script should fall back to `gh api` (a follow-up for the process lane).
6. **`backlog/README.md` says "104 tasks"; the check says 108.** Documentation drift only.
7. **No game state beyond the base exists in Rust.** The data, cave, level, transcript, save and frame
   evidence levels belong to M3–M10; nothing here is a Rust gameplay parity claim.
8. **Opaque markers and the generated stubs are not ownership proofs** (as for M1): implementations
   establish their own borrows.
9. **Review recorded and merged.** MiniMax M3.1 requested changes on the
   reviewed commit `2853a3e4`. The owner merged PR #272 into `reviewed` on
   2026-12-18 at `775349bf`. Review findings were filed in M3 as #273–#280.
   [Review and addendum record](M2-REVIEW-MiniMax-M3.1.md)
10. **Default wide-character printability was outside the M2 vectors.** The M2 `text_iswprint`
    fallback used `utf32_isprint`; the oracle used glibc `iswprint` in `C.UTF-8`. T3.16 (#275)
    records the exact return values across Unicode and uses that classification for the Rust default.

CI's Node.js deprecation annotations were non-failing platform warnings, not test failures or skips.

## Re-estimate from M2

M2's table said 57 lane-days over 12 waves; the actual inventory is **41 tasks, 62 lane-days and
17 waves**: the 12 ports and 23 M1 review findings were planned, and T2.37–T2.40 (state homes, the
generator's ported-function rule, the shared Cargo registry, the real-conversion vector) were found by
the ports themselves and cost one or two lane-days each; the owner-approved `owns` widenings added
review rounds but no tasks. The twelve ports cost about what was planned (19 lane-days nominal; the
formatter, `z-file`'s OS seam and `message.c` took the full two). The M1 revision was right about
callback/state analysis: every port needed it.

Carrying that into M3 (the backlog already holds T3.0–T3.12, 30 lane-days; PLAN.md's table says 34):
**keep 34**, since the data parsers' hook state and the D5 ownership are the same kind of work the
base needed, and expect about one found task in six, as here. M4–M7 keep their M1 revisions.
