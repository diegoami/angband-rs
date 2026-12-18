# M1 report: the frame and the yardstick

## Verdict and scope

M1 supplies the pinned oracle, observation/trace contract, headless driver,
harness, CI container/workflow, references, Rust type/list/module frame, generated
signatures, test support, parity loaders/comparators, and backlog checks. The
oracle remains upstream Angband `c14fa18b0c94c29904ce834f243a5d2af1152935`; no C
source, reference, or engine pin was changed.

The final generated frame has **2,653 unique `todo!()` signatures**: 1,920 retained
header declarations and 733 internal/callback definitions; 2,638 are source-backed
and 15 are declaration-only. All are counted by exact citation and linked into the
workspace. The workspace has nine members, including library-only frontend frames.

Thirty-six implementation/fix tasks are merged below; #28/T1.26 is the exit task
and this report. No per-task reviewer was substituted for the milestone review.
The owner chooses the reviewer of the pinned `main` → `reviewed` PR.

**Who wrote M1 (added by T2.32 after review finding F19).** The review prompt
posted on PR #196 names Kimi K3.1 Pro in OpenCode for the continued generator,
signature and exit execution and says the milestone was written by multiple
sessions. The family of the earlier sessions is not recorded in the repository and
is not asserted here, so which family wrote most of M1 cannot be read from the PR.
The reviewer the owner named was MiniMax-M4 in OpenCode
(`minimax-coding-plan/MiniMax-M4#Code Mode`); `docs/reviews/README.md` keeps the
record for each milestone.

## Gate evidence on the merged implementation

The gate ran in the pinned CI container under `flock
/tmp/angband-validation.lock`, from the merged implementation at `9d4cd84` before
this exit bookkeeping. It built `build/oracle` and the `ANGBAND_TRACE=1` Debug
`build/oracle-trace-debug` with GCC 13.3.0/Linux x86-64/RTL ordering.

- `upstream`, `scenarios`, and `smoke` each ran twice through
  `harness/suite.sh`; each printed `result=OK`. All 52 cases were therefore
  captured twice. `harness/diff --suite` compared every principal and auxiliary
  output against the committed reference and against the other fresh run.
  Disposable reference copies followed CI's established normalization: only
  generated BUILD_ID and config `binary_sha256` provenance was updated. No
  committed reference changed.
- The complete trace command was `ANGBAND_TRACE_FULL=1
  ORACLE_TRACE_OFF_BIN=build/oracle/game/angband
  ORACLE_TRACE_DEBUG_BIN=build/oracle-trace-debug/game/angband
  ORACLE_TRACE_BIN=build/oracle-trace-debug/game/angband
  ORACLE_TEST_TIMEOUT=1200 python3 -m unittest discover -s engine/tests -p
  'test_trace.py' -v`. It passed **14/14 in 881.576s with no skips**. All eight
  case/configuration names passed trace-off plus two Debug trace/RNG runs. The
  deliberate one-field C mutation changed only its player digest as required.
- The combined `engine/tests/test_*.py` run then passed **29 tests in 33.806s**.
  Its three visible skips were exactly: the inapplicable empty-patch-series test,
  the optional absent `vendor/angband` checkout, and the complete matrix's
  default-disabled setup. The complete matrix had just run separately with no
  skips. There was no crash, timeout, missing output, or hidden skipped case.
- Harness tests passed **11/11**; script tests passed **5/5**. Type checking
  reported **31 lists/1,175 entries; 109 C records/1,135 fields**, with event
  enum/union checks. Draw-order checks found 19 multi-draw argument lists and
  retained right-to-left reference order.
- `cargo fmt --all --check`, workspace clippy with warnings denied, and workspace
  tests passed for all nine members: **68 Rust tests plus the custom trivial 2/2**
  and all doc-tests. The parity suite's 40 tests cover all committed artifacts,
  149 vector cases, 27 saves, and 200,609 streamed records. Each of the 11 vector
  producer-only commands exited 2 and named M2/no Rust producer as required; an
  unexpected pass would have failed the gate.
- `gen-stubs.py --check` was clean; `count-stubs.py` reported expected/actual
  **2,653**, with zero missing, invented, duplicate, malformed, or unlinked. That
  is a **self-consistency** result (the stubs against the generator's own
  inventory), not evidence that the inventory matches the C: at M1 that evidence
  was the review's compiler re-derivation. T2.25 (#208) added the independent
  check to `count-stubs.py` (GCC `-aux-info`; see `docs/STUBS.md`).
  Backlog `check` reported 81 tasks/72 packages; `cnames`, coverage
  (**833 ported/1 partial/294 not ported/0 unclaimed**), pins, INDEX/MODULES
  comparisons, and M2's path check passed. `git diff --check`, the
  oracle/reference `git diff --exit-code`, and final `git status --porcelain`
  showed no unexpected change.

Two earlier gate attempts are not counted as passes. The first stopped on
un-normalized build provenance. The second passed all suite diffs but lacked the
fresh worktree's pinned vendor/Parametrized-Borg checkout. The checkout was
provisioned with `scripts/setup.sh --strict --only borg-reborn-rs`; the complete
gate above was then rerun from the start. No failed or incomplete run was used as
evidence of gameplay success.

This is oracle/reference and interface evidence, **not** a Rust gameplay parity
claim. No Rust vector/data/cave/level/transcript/save/frame producer exists yet.
Every producer-only vector command correctly fails closed with the owning M2
message; the parity crate's tests validate all committed inputs and explicit
candidate comparators without calling that gameplay parity.

## Tasks and what each verified

Every task PR ran the common CI gates (fmt, workspace clippy/tests, backlog,
oracle, parity, scope, and GitGuardian) to green. The table gives the additional
task-specific evidence; the linked handover retains its exact counts, failures
found, and limitations.

| Task | Issue / PR | Command and result |
| --- | --- | --- |
| T1.1 | #2 / #148 | `engine/tests/test_engine.py`: upstream pin/tree identity and no-engine-edit checks passed ([handover](../handover/2026-12-15-T1.1-oracle-tree.md)). |
| T1.2 | #6 / #155 | Trace-contract and patch-series tests proved guard/token/citation rules and patch application ([handover](../handover/2026-12-15-T1.2-trace-contract.md)). |
| T1.3 | #10 / #158 | `test_frontend.py`: scripted driver, options, output and smoke replay checks passed ([handover](../handover/2026-12-15-T1.3-oracle-driver.md)). |
| T1.4 | #12 / #164 | Harness tests and case replay/diff checks passed; provenance and complete file sets retained ([handover](../handover/2026-12-16-T1.4-harness.md)). |
| T1.5 | #7 / #161 | `ci/run.sh`/toolchain checks built and tested in the one pinned GCC/Rust container ([handover](../handover/2026-12-16-T1.5-ci-toolchain.md)). |
| T1.6 | #13 / #165 | `test_vectors.py`: all 11 Z commands captured twice, byte-identical; all 11 files/149 cases validate ([handover](../handover/2026-12-16-T1.6-z-vectors.md)). |
| T1.7 | #14 / #166 | `test_data_dump.py`: both data boundaries captured twice, identical; options/graphics and ASan checks passed ([handover](../handover/2026-12-16-T1.7-data-dump.md)). |
| T1.8 | #19 / #167 | `upstream`, `scenarios`, `smoke`: 52 cases captured twice with complete diffs and provenance ([handover](../handover/2026-12-16-T1.8-reference-suites.md)). |
| T1.9 | #3 / #147 | CI plus explicit owner acceptance of ARCHITECTURE before dependent types/stubs ([handover](../handover/2026-12-15-T1.9-architecture-record.md)). |
| T1.10 | #4 / #153 | `check-types.py` and core type/list tests: X-macro order, widths, IDs, capacities and chunk frame passed ([handover](../handover/2026-12-15-T1.10-core-types.md)). |
| T1.11 | #8 / #156 | Object/monster record tests retained field order, indices, known/real links and group conventions ([handover](../handover/2026-12-15-T1.11-object-monster-types.md)). |
| T1.12 | #11 / #163 | Player record tests retained fixed capacities, link roles and deliberate regression sizes ([handover](../handover/2026-12-16-T1.12-player-types.md)). |
| T1.13 | #5 / #151 | Workspace build/test established engine/parity/headless roots without hand-written leaf stubs ([handover](../handover/2026-12-15-T1.13-workspace-skeleton.md)). |
| T1.14 | #20 / #183 | `gen-stubs.py --task T1.14` + `count-stubs.py`: 699 at review, no missing/invented/unlinked; final corrected data share is 680 ([handover](../handover/2026-12-16-T1.14-data-layer-stubs.md)). |
| T1.15 | #21 / #184 | Scoped count/build: 299 cave/generator signatures; flow declaration-only cases and room/generator state checked ([handover](../handover/2026-12-16-T1.15-world-stubs.md)). |
| T1.16 | #22 / #186 | Scoped count/build: 315 object signatures; member/global defect fixed and exact cross-domain comparison filed ([handover](../handover/2026-12-16-T1.16-object-stubs.md)). |
| T1.17 | #23 / #187 | Scoped count/build: 173 monster signatures after D5 fallback correction; summon callback and lore cases checked ([handover](../handover/2026-12-16-T1.17-monster-stubs.md)). |
| T1.18 | #24 / #188 | Scoped count/build: 178 player signatures; path parent ownership and quest/timed D5 split checked ([handover](../handover/2026-12-16-T1.18-player-stubs.md)). |
| T1.19 | #25 / #189 | Scoped count/build: 185 rules signatures; named-parser state propagation added and tested ([handover](../handover/2026-12-16-T1.19-rules-stubs.md)). |
| T1.20 | #26 / #190 | Scoped count/build: 290 game signatures; directional save state and function-type event callbacks checked ([handover](../handover/2026-12-16-T1.20-game-stubs.md)). |
| T1.21 | #27 / #191 | Scoped count/build: 321 UI declarations plus 25 concrete UI type frames and two new tests ([handover](../handover/2026-12-16-T1.21-interface-stubs.md)). |
| T1.22 | #15 / #169 | `cargo test -p angband-parity`: 40 tests; all 753 artifacts, 149 vector cases, 27 saves and 200,609 streamed records validated ([handover](../handover/2026-12-16-T1.22-parity-crate.md)). |
| T1.23 | #16 / #173 | All six CI jobs green; throwaway #174 rejected exactly the intended README scope violation and closed unmerged ([handover](../handover/2026-12-16-T1.23-ci-workflow.md)). |
| T1.24 | #9 / #160 | Coverage/index/module tooling passes with four explicit file dispositions and no unclaimed file ([handover](../handover/2026-12-15-T1.24-coverage-map.md)). |
| T1.25 | #17 / #177 | Combined runner: oracle 966/966 plus 5/5, Rust trivial 2/2; fixtures/framework tests passed ([handover](../handover/2026-12-16-T1.25-test-support.md)). |
| T1.26 | #28 / this exit PR | This report and the complete merged-result gate above; M2 breakdown verified without starting M2. |
| T1.27 | #18 / #182 | Generator self-test, exact full count, ten scoped build checks, idempotence and scope passed ([handover](../handover/2026-12-16-T1.27-signature-generator.md)). |
| T1.28 | #150 / #152 | List/core/event root wiring and ownership needs corrected; workspace build/tests passed ([handover](../handover/2026-12-15-T1.28-module-root-wiring.md)). |
| T1.29 | #154 / #179 | Complete trace/mutation gate: 14/14 in 724.037s, no skips; eight cases, off/two-Debug and one-field mutation ([handover](../handover/2026-12-16-T1.29-trace-replay-checks.md)). |
| T1.30 | #157 / #162 | Unused command-slot regression proves no stale object-pointer dereference ([handover](../handover/2026-12-16-T1.30-trace-ring-fix.md)). |
| T1.31 | #149 / #170 | Scope regression tests cover real spaces/newlines and reject an unowned path ([handover](../handover/2026-12-16-T1.31-scope-whitespace.md)). |
| T1.32 | #171 / #172 | Borg-free upstream build/run proves no C Borg object or ALLOW_BORG definition enters tests ([handover](../handover/2026-12-16-T1.32-borg-free-tests.md)). |
| T1.33 | #175 / #176 | Projection record frame/tests cover every C field kind and generated test-data use ([handover](../handover/2026-12-16-T1.33-projection-type.md)). |
| T1.34 | #168 / #178 | Trace diff tests name RNG versus message fields and reject one-field changes correctly ([handover](../handover/2026-12-16-T1.34-trace-diff-fields.md)). |
| T1.35 | #180 / #192 | Scoped count/build: 198 base declarations; generic not-ported filtering removes both setuid functions ([handover](../handover/2026-12-16-T1.35-base-stubs.md)). |
| T1.36 | #181 / #193 | Scoped count/build: 14 frontend/sound declarations; all nine workspace members build/lint/test ([handover](../handover/2026-12-16-T1.36-frontend-stubs.md)). |
| T1.37 | #185 / #194 | Full regeneration: exactly 11 predicted earlier files corrected; final 2,653 count is clean ([handover](../handover/2026-12-16-T1.37-generator-corrections.md)). |

## Architecture and plan changes forced by the work

- **D5 is declared.** Registered parsers in its nine C files live in
  `data/<actual-parse_file-name>.rs`; non-parsers return to the defining file's
  domain. `pit_parser`'s `pits` label does not override its actual `pit` read.
  Existing UI and randart routing remains.
- **State is explicit and callable.** Direct global accesses seed requirements;
  direct C calls and named `file_parser` callbacks propagate them. Player/chunk C
  parameters retain position; `Ui`, `Terminals`, `Log`, `Rng`, `Messages`,
  `CommandQueue`, `EventBus`, `Target`, `Stores`, `Lore`, `ArtifactUpkeep`,
  `ChunkList`, `Dun`, and lifecycle views stay separate.
- **Save state is directional.** The existing `SaveReader`/`SaveWriter` frame is
  used; no generic process-global codec was introduced.
- **Types are safe frames.** `Chunk<Object, Monster>` is instantiated; real/known
  IDs and list capacities remain explicit. C function-type typedefs and pointer
  typedefs both become callbacks. The UI event union has a safe enum
  representation. Unrepresented/private types remain named opaque markers, not
  invented field layouts.
- **Module/root ownership was corrected.** Base and frontend/sound reviews were
  added as T1.35/T1.36, `player/path` moved to its parent owner, missing
  save/history/init declarations were assigned, and lore/room_template routes were
  fixed. T1.37 applies all reviewed generator corrections to earlier outputs.
- **Trace and CI defects were fixed independently.** Command-ring liveness,
  whitespace-safe scope paths, Borg-free upstream tests, projection test data, and
  RNG/message diagnostics are in their own PRs.
- **PLAN's stub wording changes from eight reviews to ten plus T1.37.** Its M1
  state becomes *in review*; no M2 work is started.

## What was not checked / open questions

1. **No Rust gameplay exists.** The signature build is not vector, transcript,
   save, level, frame, or Borg parity. Producers belong to their later milestones.
2. **No `full` reference exists at the pin.** It remains outside the gate. The
   owner request is diegoami/Parametrized-Borg#1792; no old-pin `full-rust` capture
   was substituted.
3. **No cave/level/frame reference format is invented.** Those evidence levels are
   M4/M7/M10 work. Optional win/x11 library builds do not claim working host
   frontends.
4. **Opaque markers and stub lifetimes are not ownership proofs.** Implementations
   must establish actual borrows/ownership and use the signature-fix process when
   a generated frame is insufficient.
5. **The generator is a targeted C scanner, not a compiler.** Its selected feature
   profiles and source tests are pinned; a future engine/source refresh must rerun
   the complete inventory and gate.
6. **Review acceptance is still pending.** The owner names the reviewer and merges
   the review. Nothing here authorizes M2 or a release.

No unresolved M1 implementation issue remains after this exit PR. CI's Node.js
20-to-24 deprecation annotations were non-failing platform warnings, not test
failures or skipped checks.

## Re-estimate from M1

M1's original table said 41 lane-days and seven waves. The actual task inventory
is 51 lane-days and 16 waves: ten more nominal days came from the generator's real
state/type edge cases, the two missing review domains, and final corrections. The
work was nevertheless completed in the 2026-12-15→16 sessions because task PRs are
small and CI runs overlap; lane-days are not wall-clock measurements.

The following revisions apply the observed cost of callback/state analysis and
record ownership to M2–M7, rather than carrying the old estimates unchanged:

| Milestone | Previous lane-days | Revised | Reason |
| --- | ---: | ---: | --- |
| M2 | 19 | **22** | RNG macros, formatter variadics/reals, queues and file/error seams need explicit state and tests. |
| M3 | 30 | **34** | Actual parser registration, hook state and D5 ownership need implementation-specific checking. |
| M4 | 15 | **18** | Chunk/global separation and the cave call graph are wider than file-local predicates suggested. |
| M5 | 38 | **43** | Real/known objects, gear/store containers and pointer-to-ID ownership need careful porting. |
| M6 | 39 | **44** | Groups, lore, timed effects, path callbacks and player state add cross-domain checks. |
| M7 | 27 | **32** | Generator callbacks and named parser/state propagation add work beyond room syntax. |

With M1's +10 and these +25, the plan's old 398-lane-day total becomes **433**
(the already-expanded current backlog was 408 before these M2–M7 revisions). M2's
calendar remains about four to five days at five lanes; M3/M5/M6 about eight to
nine days at their lanes; M4 about five; M7 remains a two-week serial-leaning
milestone. These are planning estimates, not deadlines.

## M2 breakdown and entry condition

M2 was already broken into **14 tasks/19 lane-days**, so no package needed another
breakdown and no new task was invented. Its four waves begin with T2.0 (source
refresh), T2.1 and T2.2; T2.13 is the exit task. The final check:

```text
python3 scripts/backlog.py path --milestone M2 --engine-root engine/angband
M2: 270 functions reachable from 265 entries; 0 are claimed by no task or package up to M2
```

The report's revised M2 planning estimate is 22 lane-days; the issue/task estimates
remain the original per-task values until the owner accepts the review. M2 is **not
started** by this exit task. It starts only after the owner merges the M1 review.
