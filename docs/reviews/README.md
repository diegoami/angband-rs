# Reviews and reports

- `M<n>-report.md`: written by a milestone's exit task before the review PR
  opens: each task and what it verified (the command and its result), what was
  not checked, the open questions, the changes the tasks forced on the
  architecture and the plan, and the re-estimate of what remains.
- `M<n>-REVIEW-<reviewer>.md`: a review posted on the review PR, copied here
  once posted, so it travels with the code; the PR's comment stays the record.
- The review prompt itself is posted on the PR as a comment, from
  [../templates/review-prompt.md](../templates/review-prompt.md); a session
  never posts a review before the owner has named the reviewer (RULES 6).
  While the review is being written, nothing merges into `main` (RULES 1b).

| Milestone | Report | Review | Accepted |
| --- | --- | --- | --- |
| M0. Foundation | the PR #1 body and `handover/2026-12-14-T0-foundation.md` | [MiniMax-M4, 2026-12-14](M0-REVIEW-MiniMax-M4.md), on `aec04cd`: 23 findings, processed 2026-12-15 ([the record](#m0-the-findings-and-what-was-done)) | pending |

## M0: the findings and what was done

The review is by MiniMax-M4 (minimax-coding-plan) in OpenCode, launched by
the owner with the prompt posted on PR #1. Every finding was checked against
the tree at the pin before it was acted on; all held.

| Finding | What was done |
| --- | --- |
| F1. At the pin only the eight smoke games have a reference; `full` does not | Corrected in GOALS D2, SPEC §5, T1.8 and the M0 handover. G1 and G3 no longer name `full`: it joins when it is recorded at the pin. On the owner's word the request was opened as diegoami/Parametrized-Borg#1792 (the repository of borg-reborn-rs, renamed). Every suite row names its reference and engine commit; a `REFERENCE` names its source and the hash of its option set |
| F2. M4's exit was unreachable: generating a level calls M5 to M8 code | The milestones now follow the call graph: M4 the cave, M5 objects, M6 monsters and the character, M7 the generation with the level matrix. **The path rule** (RULES 28, PLAN): a milestone ports every function its exit check reaches, by file or by `file:function`; the two crossings that remain are claimed (`game-world.c:turn_energy` in P6.6, `game-input.c:check_break` in T7.8) |
| F3. M3's exit had the same shape | T3.10 ports the nineteen lookups the data files call, by function; the six shared files are claimed by function for their parsers; `message.c` moved to M2; the oracle dumps twice (T1.7) and M3 compares the first dump, scoped to its 39 data files |
| F4. About 25 cited functions did not exist at the pin, a dozen were in another file | `scripts/backlog.py cnames` indexes the tree's definitions and fails on a port task that cites a function outside the files it claims; every body was rewritten from the index: 0 problems. The ownership the bodies claimed (T4.2, old T4.15) now matches `owns` |
| F5. `scope` flagged the shared registries, let a task edit another's file, failed stacked PRs | Fixed: shared registries pass, only the task's own backlog file passes, a stacked PR is judged against its own base (CI passes `--base origin/<base>`), and a change to the engine's pin outside a source refresh is refused |
| F6. `file` crashed in a worktree | The issue body is written to a temporary file outside `.git` |
| F7. `check --engine-root` failed on three claims | The packaging scripts are claimed as the files they are; `check --engine-root` passes and is in CI's `backlog` job |
| F8. The module map left out packages and paired files at random | Packages are included; a `modules:` pair in the front matter is the truth, and the map falls back to the old pairing only without one |
| F9. The observation line omitted state that changes play | SPEC §4: a digest covers every field the savefile writes plus the running state a later turn reads; T1.2 lists the `wr_*` writers and checks the contract against them |
| F10. The option set was not an input of a replay | SPEC §2; a case names its key script and its option set; the driver applies it before the first key; the set is hashed into the `REFERENCE` (T1.3, T1.4, T1.8) |
| F11. The trace's harmlessness was shown only with its guard off | SPEC §2 and T1.2: with the guard on, the same whole `state.log` again for every smoke case, since the references are recorded with it on |
| F12. No stubs for the interface, which M9's wizard commands call | T1.21: the interface's types and its forty headers' signatures |
| F13. Types M3 fills were in no task; two type tasks misattributed structs | Four headers added to T1.11; T1.12 corrected; `l_list`, `aup_info`, the known-object twins, the groups and the heat maps are in ARCHITECTURE §3 |
| F14. Seven tasks captured vectors into paths they did not own | Each milestone begins with its capture task (T3.1, T4.1, T7.1, P5.1, P6.1), and every port task is checked against what it recorded, at its own merge |
| F15. Three tasks had a check that could not run in their milestone | `object/alloc.c` goes with the object maker (P5.3), `cave/find.c` with `gen-util.c` (T7.2), and the cave tasks are checked by the cave vectors (T4.1) |
| F16. Two upstream suites use reals | RULES 26 says "the engine" and names them; they are ported with a fixed seed and their thresholds kept, and declared statistical checks (P5.3, P5.7, T1.25) |
| F17. `coverage` could not express a function-level exclusion | `not-ported.txt` takes `file:function` lines and every entry names its kind with its evidence (RULES 29); `coverage --through M<n>` shows a milestone's own coverage; a whole claim on a file the list also names is an error |
| F18. The record was accepted after the stubs built on it | T1.9 merges only when the owner has accepted the record itself (PLAN, RULES 1a) |
| F19. A signature fix had no legal path | RULES 23: a signature-fix task that the port task then needs |
| F20. `reference/` was not this repository's directory | Dropped; the shared registries are the three that exist |
| F21. No command updated a filed issue | `backlog.py refresh` |
| F22. Smaller wrong claims | Each corrected: the 37 of 38 parse suites, the `z-virt` suite, the formatter's five functions, `vec-util`, `point_set`, `SQUARE_VIEW` and `SQUARE_SEEN`, the line counts, the Borg's lines, `z-rand.c:271` |
| F23. A package of M7 read state only a package of M8 filled | P8.8 claims and ports the four scent and noise functions of `game-world.c` |

Of the ten questions: the proposed answers to the architecture's seven
questions are in ARCHITECTURE §10 for T1.9; three of Neo Angband's rules are
taken (SOURCES S4); the corpus question became F1. Left for the owner:
whether to record `full` at the pin; whether M10 and M11 run in parallel if
the reborn core, which does not read the terminal, is the consumer; whether
a re-review is wanted.
