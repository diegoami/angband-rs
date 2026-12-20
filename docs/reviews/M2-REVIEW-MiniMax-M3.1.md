<!-- Original review: https://github.com/diegoami/angband-rs/pull/272#issuecomment-7848719451 -->

# Review: milestone M2, "the base and the buses"

**Reviewer:** MiniMax M3.1 (`MiniMax-M3.1-Flash`), an AI model of the MiniMax family, reviewing in a sandboxed Linux container with the repository's pinned `rustc 1.100.0` (`rust-toolchain.toml`), `gcc 12.2.0` and `glibc 2.39`. The milestone was written mostly by the Anthropic Claude family, so this is a different-family reviewer in the sense of RULES 6.
**Posted through:** the connected GitHub app (the connector's `add_issue_comment`), not `gh` (not installed here), as a conversation comment on this PR — not a review body.
**Pinned commit reviewed:** `2853a3e4d300528ef91ba8e08aceb2dce92acd09`.
**Head at review time:** `refs/pull/272/head` = `2853a3e4d300528ef91ba8e08aceb2dce92acd09` — **identical to the pin**, so every finding below covers the pin.
**Repository state:** `git status --short` is empty; `HEAD` is the pin. Nothing in the repository was edited (all mutation and differential work was done on copies under `/workspace/scratch`).

---

## Verdict: request changes

The porting itself is in good shape and the milestone is honest about what it is: parity evidence for the base, not a gameplay claim. I found no divergence in the RNG, in the two buses, in `%p`, or in the bulk of `z-util`/`z-dice`/`z-bitflag`/`z-textblock`/`z-file`/`z-expression`/`z-queue`/`z-quark`/`z-color`.

Three things do not hold, and they are what I ask to be fixed before M3 starts:

1. **the ported upstream suites cannot fail the build** — "89 cases in 15 suites green" is not protected by any gate;
2. **the formatter's real conversions are not fully confirmed** — `%#g` diverges from the C (glibc) in the carry case, and the committed vector cannot see it;
3. **`text_iswprint`'s default is not the C's `iswprint`** on 2,876 code points, and that difference is recorded nowhere although `docs/DIVERGENCES.md` says "None recorded yet" and "a difference that is not here is a bug".

Findings are ranked below. Each says whether I reproduced it.

---

## F1 (major) — the ported upstream suites cannot fail `cargo test`, and no CI step checks their totals

* **Rust:** `angband/Cargo.toml:28-68` (every upstream target declares `harness = false`), `angband/tests/common/runner.rs:228-241` (the `Err(failure)` arm counts the failure but **never** sets `report.exit_code`), `angband/tests/common/runner.rs:269` (`ExitCode::from(report.exit_code)`).
* **C:** `engine/angband/src/tests/unit-test.c:60-72` — upstream's runner also returns 0 after printing `N/N passed`, so the port is *faithful*; that is exactly why the gap is invisible.
* **CI:** `.github/workflows/ci.yml:44-46` — the `rust` job runs `cargo fmt`, `cargo clippy`, `cargo test --workspace`. The checker that parses the suites' totals (`scripts/run-upstream-tests.sh:55-63`, `^(\S+) finished: (\d+)/(\d+) passed$`) exists but is **not referenced by any workflow or CI script** (`grep -rn 'run-upstream-tests' .github/ ci/` → no match).
* **Why it matters:** the headline is true at this commit (I re-ran all 15 suites: 89/89), but a regression inside a ported suite leaves CI green. The parity vectors do not cover everything the suites do — `grep string_append angband/` finds only the definition and `tests/upstream/z_util.rs`.
* **Reproduced: yes** (on a copy; the repository was not touched). Mutating `string_append` so it drops the last byte gives
  ```
  z-util/guard finished: 4/4 passed
  ...
  z-virt/string finished: 3/4 passed      <-- a failing case
  exit of 'cargo test -p angband --test upstream_z_util': 0
  ```
  and `cargo test --workspace --no-fail-fast` on the same tree also exits 0. A second, independent mutant (clipping one code point early in `utf8_clipto`) gives `z-util/util finished: 5/6 passed`, exit 0.
* **Suggested fix (small):** make `suite_main` return a non-zero exit code when `passed != total`, or wire the totals check that `scripts/run-upstream-tests.sh` already does into CI's `rust` job.

## F2 (major) — `%#g` diverges from the C in the carry case; the formatter's real conversions are not fully confirmed

* **Rust:** `angband/src/base/form.rs:320-345` — the `%g` branch of `format_real`. The style is chosen from the exponent of the *rounded* value (`:326-333`), the e-style is `exponent_digits(magnitude, p - 1, upper, spec.alt)` (`:331`), and the `#` flag only appends a bare point in the f-style (`:335`).
* **C:** `engine/angband/src/z-form.c:410-419` — `case 'g': case 'G':` hands the argument to `snprintf(tmp, sizeof(tmp), aux, arg)`, i.e. glibc 2.39's `%g`.
* **Concrete divergences** (C side = the pin's own `z-form.c` compiled against the pin's `z-util.c`/`z-virt.c`; Rust side = `angband::base::form::strnfmt`):

  | format | value | C (glibc 2.39) | Rust |
  | --- | --- | --- | --- |
  | `%#.3g` | 999.9 | `1.e+03` | `1.00e+03` |
  | `%#.3g` | 999.5 | `1.e+03` | `1.00e+03` |
  | `%#.3g` | 999.95 | `1.e+03` | `1.00e+03` |
  | `%#.2g` | 99.95 | `1.e+02` | `1.0e+02` |

  glibc drops the mantissa's trailing zeros when the rounding carries across a power of ten (the decimal point that `#` demands stays); the Rust keeps them.
* **The evidence is blind to it:** the reference's only `#g` case is `g-alternate` = `%#g` of 1.5 → `1.50000` (`parity/reference/z/form.json`), no carry. A differential over 8,000 doubles × 17 real formats (**136,000 comparisons**) between the pin's `z-form.c` and the Rust found exactly this class and nothing else — so the port is otherwise faithful on the real-number path, including `%f`, `%e`, `%g`, `%#g`, `%G`, infinities, NaN, `-0` and the subnormals.
* **Consequence for the claim:** `docs/reviews/M2-report.md:21-23` ("the formatter's real conversions confirmed … 48 real-conversion cases") overstates the evidence. The class is narrow and no current game text uses `%g`, but the statement as written is not true of the C's behaviour.
* **Reproduced: yes**, first-hand (C probe against the pin's own `z-form.c`, Rust probe in a copy of the tree).

## F3 (major) — `text_iswprint`'s default is not the C's `iswprint`, and the difference is recorded nowhere

* **Rust:** `angband/src/base/util.rs:1049-1055` (`text_iswprint` falls back to `utf32_isprint`), documented at `angband/src/base/util.rs:898-906`.
* **C:** `engine/angband/src/z-util.c:865-868` — `return (text_iswprint_hook) ? (*text_iswprint_hook)(wc) : iswprint(wc);`. No Linux frontend installs the hook (only `engine/angband/src/main-gcu.c:612`, `main-ibm.c:1601`, `main-cocoa.m:5870`), so on the oracle the C's `text_iswprint` **is** glibc's `iswprint`. The C's own `utf32_isprint` lives at `engine/angband/src/z-util.c:268-381`; the C's consumer of the hook is `engine/angband/src/ui-output.c:312` (`ch = (text_iswprint(*s) ? *s : L' ')`).
* **Measured:** glibc 2.39 in the oracle's `C.UTF-8` locale vs the Rust's `utf32_isprint`, over U+0000..U+10FFF: **2,876 code points differ** — 2,856 where the Rust says printable and glibc does not (U+0378…, U+2028, …), 20 the other way (U+FE00… variation selectors, U+FEFF, …).
* **Process gap:** `docs/DIVERGENCES.md:9-13` ("Platform differences … None recorded yet") and `:15-18` ("Declared divergences: None. The port reproduces the C's behaviour, defects included. **A difference that is not here is a bug.**"); `docs/DEFECTS.md` has one entry (the queue defect). RULES 27 wants a DEFECTS entry first, RULES 26 a platform-difference record. The M2 report's "What was not checked" list does not mention it — only the T2.2 handover does.
* **Also:** the Rust's own comment (`util.rs:903`) offers U+00A0 as an example of a difference. It does not differ — glibc `iswprint(U+00A0)` = 1 and `utf32_isprint(U+00A0)` = 1. U+2028 does differ.
* **Reproduced: yes** (the 69,632-code-point sweep, in a copy of the tree).

## F4 (minor) — `rand_loc` hard-codes the C's *unspecified* argument-evaluation order

* **Rust:** `angband/src/base/types.rs:45-55` (draws y, then x).
* **C:** `engine/angband/src/z-type.c:65-68` — `loc(rand_spread(grid.x, x_spread), rand_spread(grid.y, y_spread))`; the order of evaluation of function arguments is unspecified (C11 6.5.2.2p10).
* gcc 13.3.0 (the oracle) and gcc 12.2.0 at `-O0/-O1/-O2/-O3/-Os` all evaluate right-to-left here, which is what the Rust does; clang evaluates left-to-right in practice, so a clang build of the oracle would draw a different stream. `docs/DIVERGENCES.md:9-13` is where RULES 26 wants such a site recorded.
* **Reproduced: partly** — gcc only; clang is not installed in this sandbox.

## F5 (minor) — "compared byte for byte" is not what the comparator does

* `parity/src/check.rs:265-300` compares the parsed JSON with `json_difference_ordered_with` (`parity/src/diff.rs:70-186`), and the whole `$.build` object is excluded from the ordered walk (`check.rs:288-290`).
* The comparison is an **ordered, full-payload JSON comparison with exact number literals** — stricter than bytes in some respects (field order, missing/extra fields and array lengths are differences; `1` ≠ `1.0`) — but whitespace and indentation are irrelevant, so a re-indented reference is accepted. "197 cases, all identical" is right; "compared byte for byte" (`docs/reviews/M2-report.md:21-22, 83-85`) is not.
* **Reproduced: yes** (re-indented reference accepted; `1` → `1.0`, a reordered key and a dropped case are all rejected).

## F6 (minor) — the exit criterion's "upstream's z suites … ported and green" hides six unported upstream cases

* Upstream's z + message + trivial suites at the pin are **16 files / 95 cases**; the Rust ports 15 files / 89. Not ported: `engine/angband/src/tests/z-virt/string.c` `make`, `make-null`, `free-null` (only `string_append` is in scope, RULES 26); `engine/angband/src/tests/z-virt/mem.c` `alloc`, `realloc` (the file is not ported at all); `engine/angband/src/tests/z-file/path-normalize.c` `invalid_unc_path` (its body is `#ifdef WINDOWS`, so it asserts nothing on Linux, but the C still counts it).
* The report's body says "`z-virt` is only its `string` suite (4/4)", but neither the report nor its "not checked" list says that **6 of upstream's 95 cases are absent**. The PLAN's exit line reads as if all of upstream's z suites are in.

## F7 (minor) — the report's z-file unit-test count is wrong

* `docs/reviews/M2-report.md:110` says "nine unit tests over a real directory". `angband/src/base/file.rs` has **11** `#[test]` functions, of which **8** use the `temp_dir` helper (`angband/src/base/file.rs:1320-1324`). Neither number is "nine unit tests over a real directory".

## F8 (minor) — the message bus hands the event bus a lossy copy of the message

* **Rust:** `angband/src/game/message.rs`, `msg`/`msgt` — `event_signal_message(..., Some(&buf.to_string_lossy()))`, and `format_message`'s `CString::new(...).expect("the formatter writes no NUL before its end")`.
* **C:** `engine/angband/src/message.c:395-419` and `:428-445` pass the raw bytes to `event_signal_message(EVENT_MESSAGE, …, buf)`.
* Non-UTF-8 bytes become U+FFFD in the event's copy (the stored message keeps the bytes), and an interior NUL panics in Rust where the C's `string_make` would truncate at it. Angband's own messages are ASCII today, so this is latent — but the bus's payload should be bytes (a `CString`), not a `String`.

## F9 (nit) — the RNG trace record cannot reproduce the C's trace line

* The C's patch logs `angband_trace_rng_draw(m, r, __FILE__, __func__, __LINE__)` (`engine/patches/09-rng-trace.patch`, both `Rand_div` sites and `Rand_simple`) — the file and the line, as well as the bound and the mapped result.
* The Rust's `RngDraw` (`angband/src/base/rand.rs:41-46`) carries only `bound`, `result`, `function`. The bound/result semantics match the C (the *mapped* value, logged even for a rejected advance), but a byte-identical transcript will need the same file:line. No Rust trace exists yet, so this is not against M2's claim; it belongs in the M3 backlog.

## F10 (nit) — `backlog/README.md:15` still says "104 tasks"

* `backlog.py check` counts 108 (I re-ran it: "backlog: 108 tasks and 72 packages in 13 milestones: OK"). The report lists this as item 6 of "not checked"; it is a one-line fix and it is the only drift I found in the backlog.

---

## What I re-ran at the pin (sandbox, no Docker)

| gate | result |
| --- | --- |
| `cargo fmt --all --check` | clean, exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | all green |
| `scripts/backlog.py check` | OK — 108 tasks, 72 packages, 13 milestones |
| `scripts/backlog.py cnames --engine-root engine/angband` | 0 names absent or unclaimed |
| `scripts/backlog.py coverage --engine-root engine/angband` | 0 unclaimed |
| `scripts/backlog.py path --milestone M2 --engine-root engine/angband` | 383 functions reachable from 377 entries; 377 claimed; 6 declared not ported; **0 unclaimed** |
| `scripts/backlog.py pins` | the engine pin is unchanged (`c14fa18b0c94c29904ce834f243a5d2af1152935`) |
| `parity check --vector rng` | fails closed, **exit 3**, with the expected message |
| GitHub issue #240 | open |

The report's own counts are exact as far as I could re-run them: `angband` 96 unit tests; `angband-parity` 74 (31 unit + 12 CLI + 8 reference-corpus + 23 across the eleven `vector_*.rs`); 89 upstream cases in 15 suites (`trivial 2/2`, `z-expression 4/4`, `z-util guard 4/4 + meanvar 6/6 + rational 4/4 + util 6/6`, `z-virt/string 4/4`, `z-bitflag 22/22`, `z-dice 4/4`, `z-file filename-index 3/3 + path-normalize 6/6`, `z-quark 2/2`, `z-queue 6/6`, `z-textblock 5/5`, `message 11/11`); and the vector total is 197 cases over 11 vectors, as the reference files hold.

## What I took on trust (cannot be re-run here)

* **The whole oracle-side gate.** This sandbox has **no cmake and no Docker daemon**, so the oracle cannot be built: `harness/suite.sh` for `upstream`/`scenarios`/`smoke` (six runs, `result=OK`), the run-A-vs-run-B and run-A-vs-reference diffs, `engine/tests/test_trace.py` (24/24), the whole `engine/tests/test_*.py` (40 tests, 2 skipped), `scripts/tests` 106/106, `harness/tests` 19/19, `gen-stubs.py --check`, `count-stubs.py` (2,654) and its GCC `-aux-info` cross-check, and `check-types.py`. The report says the same thing (item 2 of its "not checked" list) and adds that CI ran the container on every task head; I took that on trust.
* **That the committed references are byte-for-byte what the C produces at this commit.** I verified their *provenance* (they carry `"impl": "oracle"`, the pin, and the oracle's `git_rev`/`source_sha256`/`binary_sha256`/`cc`/`libc`) and that the Rust producers reproduce them, but I could not re-capture them.
* **The formatter's evidence is "about glibc 2.39, which the oracle links"** (the report's item 3). My own differentials were also against glibc 2.39, so F2 is a divergence from the oracle's libc, not from a different one. My C probes were built with gcc 12.2.0, not the oracle's 13.3.0 — F2 does not depend on the compiler.

## On the report's "not checked" list

Items 1, 2, 3, 4 and 6 hold as written (I re-ran 1, 3's premise, 4 and 6). Item 5 (`backlog.py sync` needs GraphQL) is not checkable here. Item 7 is right, and the report is careful to hold the milestone to a base-parity claim rather than a gameplay one. **What the list does not mention, and should: F2, F3, F4 and F1.**

## What I checked and found clean

* **The RNG** (`z-rand.c` → `angband/src/base/rand.rs`), function by function: the WELL1024a state update and index wrap, `Rand_state_init`'s cycling order, `Rand_div`'s rejection loop and partition size, `rand_fix`, `Rand_normal`'s table and binary search, `rand_sample`, `damroll`/`damcalc`, `m_bonus`/`m_bonus_calc`, `randcalc`, `random_chance_check`/`random_chance_scaled`, and `Rand_simple`'s seed mixing — including the vector-capture substitution (time 0, pid 1) that the C's patch makes under `ANGBAND_VECTOR_CAPTURE`. No divergence.
* **The message buffer** (`message.c` → `angband/src/game/message.rs`): the de-duplication rule and its `(uint16_t)-1` guard, the 2,048-entry eviction, the colour list's order and the `COLOUR_DARK` rule, and `message_lookup_by_name`'s `strtoul` semantics (base 10, leading whitespace, a leading minus, overflow, a trailing non-space → −1).
* **The event bus** (`game-event.c` → `angband/src/game/event.rs`): head insertion and dispatch order, the removal semantics (first match on both function and user), and the typed signals' payloads. The Rust's "a handler cannot change the bus" restriction is not a divergence: no C handler registers a handler during dispatch.
* **`%p`** matches glibc in every shape I probed (`%p`, `%#p`, `%08p`, `%20p`, `%-20p`, `%020p`, `%.5p`, and NULL → `(nil)`).
* The vectors really do call the Rust implementation (no baked-in constants), the comparator is strict, and an empty or short candidate is rejected.

## What a finding becomes

Per RULES 25 and the review prompt: F1–F3 (and F4–F8 if the owner agrees) become issues of milestone 3, fixed through task PRs into `main`; a new exact pin is then recorded for the re-review. F1 and F2 are the two I would put first: F1 because the milestone's headline evidence is currently unprotected, F2 because it is a divergence from the C inside a function this milestone claims to have confirmed.

Posting it is not acceptance (RULES 1a); the owner merges the review PR, and `m2` is recorded on that merge.


---

## Addendum summary

MiniMax M3.1 posted the addendum at the same reviewed commit. The verdict
remained **request changes**. [Posted addendum](https://github.com/diegoami/angband-rs/pull/272#issuecomment-7848810857)

| Finding | Summary |
| --- | --- |
| F11 | The C flag iterator reads outside the set when started at the sentinel. Rust starts at the first valid flag. |
| F12 | The Rust queue uses zeroes in slots that C leaves uninitialized when it resizes a wrapped queue. |
| F13 | The C signed division overflows for the minimum integer divided by minus one. The Rust expression implementation uses explicit wrapping for that case. |
| F14 | The reviewer found additional mutation cases that the vectors and upstream suites did not detect. |

The addendum also discussed vector pin and case-count reporting and
clarified the C expression grammar and colour-name lookup. The upstream defects and follow-ups were
recorded during M3. [M3 report](M3-report.md)
