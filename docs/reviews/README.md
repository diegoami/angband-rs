# Reviews and reports

- `M<n>-report.md`: written by a milestone's exit task before the review PR
  opens: each task and what it verified (the command and its result), what was
  not checked, the open questions, the changes the tasks forced on the
  architecture and the plan, and the re-estimate of what remains.
- `M<n>-REVIEW-<reviewer>.md`: a review posted on the review PR, copied here
  once posted, so it travels with the code; the PR's comment stays the record.
- `M<n>-THIRDPASS-<reviewer>.md`: a reviewer's answer, in chat, to whether
  another pass is worth its cost. It is not a delivered review (RULES 6); it
  is kept because its findings were acted on, and the record below says how.
- The review prompt itself is posted on the PR as a comment, from
  [../templates/review-prompt.md](../templates/review-prompt.md); a session
  never posts a review before the owner has named the reviewer (RULES 6).
  While the review is being written, nothing merges into `main` (RULES 1b).

| Milestone | Report | Review | Accepted |
| --- | --- | --- | --- |
| M4. The cave | [M4 report](M4-report.md) with the exit gate and M5 breakdown | MiniMax-M4 in MiniMax Code reviewed `60984b7` and passed the re-review at `081177f`. [First review](https://github.com/diegoami/angband-rs/pull/434#issuecomment-7975049337) · [Re-review](https://github.com/diegoami/angband-rs/pull/434#issuecomment-8002363815) | The owner approved [#434](https://github.com/diegoami/angband-rs/pull/434). Merged and tagged `m4` at `9e5e071` on 2026-12-23. |
| M6. Monsters and the character | [M6 report](M6-report.md) with the exit gate | [MiniMax-M4 in OpenCode](M6-REVIEW-MiniMax-M4.md) reviewed `16563df0`. [Posted review](https://github.com/diegoami/angband-rs/pull/1649#issuecomment-8305359156) | Pending |
| M5. Objects | [M5 report](M5-report.md) with the approved gate and M6 breakdown | DeepSeek V4.1 Flash in OpenCode, on [#714](https://github.com/diegoami/angband-rs/pull/714) | Merged 2026-12-26 at `1f4db8ae`. |
| M3. Reading the game | [M3 report](M3-report.md) with the exit gate and M4 breakdown | [MiniMax-M4 in MiniMax Code](https://github.com/diegoami/angband-rs/pull/364#issuecomment-7888840143) reviewed `6618493`. The 15 findings are [filed in M4](https://github.com/diegoami/angband-rs/milestone/5). | The owner approved [PR #364](https://github.com/diegoami/angband-rs/pull/364). Merged 2026-12-20 at `6907cc7`. |
| M2. The base and the buses | [M2 report](M2-report.md): complete gate, all 40 tasks, limitations and re-estimate | [MiniMax M3.1](M2-REVIEW-MiniMax-M3.1.md) requested changes on `2853a3e4`. [Review](https://github.com/diegoami/angband-rs/pull/272#issuecomment-7848719451) · [Addendum](https://github.com/diegoami/angband-rs/pull/272#issuecomment-7848810857) | The owner merged [PR #272](https://github.com/diegoami/angband-rs/pull/272) on 2026-12-18 at `775349bf`. |
| M1. The frame and the yardstick | [M1 report](M1-report.md): complete gate, all 37 tasks, limitations and re-estimate | [MiniMax-M4 in OpenCode, 2026-12-16](M1-REVIEW-MiniMax-M4.md), on `fdb3883`: 23 findings; [posted on PR #196](https://github.com/diegoami/angband-rs/pull/196#issuecomment-7784338199) and [filed as M2 issues](https://github.com/diegoami/angband-rs/pull/196#issuecomment-7785716743) | merged 2026-12-16 on the owner's word; `reviewed` at `cd0ad7b`, tag `m1` |
| M0. Foundation | the PR #1 body and `handover/2026-12-14-T0-foundation.md` | [MiniMax-M4, 2026-12-14](M0-REVIEW-MiniMax-M4.md), on `aec04cd`: 23 findings, processed 2026-12-15 ([the record](#m0-the-findings-and-what-was-done)); [MiniMax-M4 again, 2026-12-15](M0-REREVIEW-MiniMax-M4.md), on `0232b58`: 16 findings, 14 of the 23 closed, 9 partly; processed the same day ([the record](#m0-the-re-review)); then [its verdict on a third review, 2026-12-15](M0-THIRDPASS-MiniMax-M4.md), given in chat on `2f972b2` (not a delivered review, RULES 6): merge, with four defects in the tool, all fixed ([the record](#m0-the-third-pass)) | merged 2026-12-15 on the owner's word; `reviewed` and the tag `m0` start at that merge |

## Who wrote and who reviewed

RULES 6 asks for a reviewer of a different family from the one that wrote most of
the milestone. The record below says what the repository can show; a family nobody
recorded is **unrecorded**, not guessed.

| Milestone | Authors, as recorded | Reviewer |
| --- | --- | --- |
| M4. The cave | OpenAI Codex for T4.6 and T4.26. The remaining authoring families are unrecorded. | MiniMax-M4 in MiniMax Code (Mavis), named by the owner for both reviews |
| M3. Reading the game | OpenAI Codex for the tasks recorded in the [M3 report](M3-report.md#author-record). Remaining model families are unrecorded. | MiniMax-M4 in MiniMax Code (Mavis), named by the owner in the review session |
| M0. Foundation | Not recorded in `docs/` (this task did not search PR #1's comments or the M0 handover for a family). | MiniMax-M4 in OpenCode, twice (the review and the re-review), and in chat on a third pass |
| M1. The frame and the yardstick | The review prompt posted on PR #196 names Kimi K3.1 Pro in OpenCode for the continued generator, signature and exit execution and says "multiple sessions": the family of the earlier sessions is **unrecorded**, and which family wrote most of M1 cannot be read from the PR. | MiniMax-M4 in OpenCode (`minimax-coding-plan/MiniMax-M4#Code Mode`), named by the owner |
| M2. The base and the buses | 36 of 40 merged tasks were committed as `Claude`/`claude <noreply@anthropic.com>` (the Anthropic Claude family; the model is **unrecorded**), 4 (T2.0, T2.14, T2.17, T2.19) under the owner's identity (family **unrecorded**); see the [M2 report](M2-report.md) | MiniMax M3.1 (`MiniMax-M3.1-Flash`) through the connected GitHub app |

The review template ([../templates/review-prompt.md](../templates/review-prompt.md))
now asks for this table in every prompt.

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
| F7. `check --engine-root` failed on three claims | The packaging scripts are claimed as the files they are; `check --engine-root` passes. It enters CI's `backlog` job with T1.23, when the engine tree is in the repository (the re-review, R16) |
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

## M0: the re-review

The same reviewer, on `0232b58`, launched by the owner with the re-review
prompt. It judged 14 of the 23 findings closed and 9 partly, and found 16
more; every one held and was processed the same day.

| Finding | What was done |
| --- | --- |
| R1. M3's exit reached about 90 functions nobody claimed: the parsers' line handlers | Every function of the six shared files that loads a data file is claimed by function, generated from the tree's own index (the 25 handlers of `generate.c`, the 20 of `player-timed.c`, the 10 of `obj-chest.c`, the 9 of `store.c`, the 8 of `mon-summon.c`, the 4 of `player-quest.c`), and so are the callees of the lookups (T3.10: 11 more) and the two list initialisers. **A new command keeps it so**: `backlog.py path` traces a static call graph from a milestone's entry points; M3 now reaches 152 functions and names none unclaimed |
| R2. M7's exit reached five more functions | T7.8 claims `level_by_depth`, `target_set_monster`, `target_get_monster` and three functions of the command queue; P5.13 takes the chest functions M5's object maker reaches; P5.11 takes `effect_lookup`; the functions only the `birth_levels_persist` branch reaches are declared stubs. `path --milestone M7`: 746 reached, none unclaimed |
| R3. M4's exit reached `trap.c` and `obj-knowledge.c` | T4.4 claims the six functions of `trap.c` the walk reaches; T4.1's chunks carry no objects, no monsters and no feeling mark, and set their traps directly. **The path finder left M4 for M6** (P6.12): `find_path` weighs rubble by the character's best digger, the gear and a local `calc_bonuses`. `path --milestone M4`: 190 reached, none unclaimed |
| R4. The first data dump's point did not exist | The point is after `store_init`, the last module that reads a data file; T1.7, T3.4, T3.11 and PLAN say so, and T3.11 lists the modules the Rust runs in the C's order and those it skips |
| R5. `scope` left six things the rules ask for failing | `scope` accepts a new backlog file nobody claims, the exit task's bookkeeping (`backlog/`, `PLAN.md`, `docs/reviews/`), the three registries, the generator for M1's stub reviews, and the crate's pin in the source refresh tasks (which now own `angband/src/lib.rs`). *The third pass showed the first of these dead (RR1): it is now judged against the PR's base* |
| R6. `cnames` checked less than its row said | `check --engine-root` requires every `file:function` claim's function to be defined in that file; `cnames` reads `file.c:function` and `file.c` citations, checks the functions of headers declared nowhere, and holds a port task to what is claimed by its own milestone. *The third pass showed the header clause undoing the last of these for every non-static function (RR2): it now holds for a signature-stub task's own headers only* |
| R7. `save()` corrupted a `modules:` entry with a comma | Lists split on commas outside quotes; `check` round-trips every file through `save()`; the four files were regenerated |
| R8. The module map listed the stub tasks, paired files at random; `coverage --through M1` counted stubs as ports | The stub tasks are left out of the map and their `.c` claims out of coverage; the fallback refuses an item with several modules and several C files (it asks for `modules:` pairs, which the M1 and M3 tasks now have) |
| R9. `check` compared `owns` but not `ports` | `check` refuses two live items of one milestone claiming the same C file whole unless one needs the other; `init.c` and `obj-init.c` are claimed by function in M3; RULES 28 says what two tasks reaching one later file do (one task owning the module file, which both need: P5.13) |
| R10. Five of the named options do not exist at the pin | SPEC §2 and T1.3: the set is the reference's own (`game_options` of its `summary.json`, those that differ from the defaults), not a list of ours |
| R11. The corpus statement was imprecise | SPEC §5's `smoke` row gives the depth and player turns of the eight games; G1 is called what it is: a regression check of birth, the town and the first two dungeon levels, plus the scenarios T1.8 and P8.13 record |
| R12. `full` stayed in three gate rows | SPEC §10's G3 and G4 and GOALS's G3 and G4 carry the condition |
| R13. Two checks could not run in their milestone; one vector had no recorder | T2.12 and T3.11 name checks that run at their merge; T1.6 records `vec-message`; T7.1 records `vec-trap` |
| R14. D5's "one file to one module" had no declared exception | Proposed in GOALS D5, principle 5 and ARCHITECTURE §1 for the owner to declare: a data file's parser lives in `data/`, one module per data file |
| R15. Stale milestone and package numbers | Each corrected (SPEC §11, SOURCES, `pins.json`, ARCHITECTURE, P8.10, T2.12, T3.6) |
| R16. Smaller claims | The F7 row above; T1.24 says four kinds; T1.9's body lists the survey of other Rust ports |

The tool gained `path` (the path rule as a check), with each milestone's
entry points and declared skips; the count of items is now 71 tasks and 72
packages (P5.13 and P6.12 added, T4.5 become P6.12: #144, #145 filed, #61
closed).

## M0: the third pass

The owner asked the reviewer whether a third review was worth its cost.
MiniMax-M4 answered in its session, in chat, on `2f972b2` ([the
text](M0-THIRDPASS-MiniMax-M4.md)): **"My call: no third review. Merge."**,
on the strength of its own call-graph trace of that head, with four defects
in the guards the re-review had added. By RULES 6 a finding returned only in
chat is not a delivered review: the re-review stays the review of record, and
this is the reviewer's advice, which the owner acted on (*merge if OK, with
follow-ups if necessary*). Each defect was reproduced with the tool as it
stood at `2f972b2` before it was fixed.

| Finding | Reproduced | What was done |
| --- | --- | --- |
| RR1. `scope`'s allowance for a new backlog file was dead: `known_files` was read from the head, so a committed file was always "known"; T2.1 adding a signature-fix task still exited 1 | Yes: a new task file committed on top of T2.1's own change, "changes paths outside what it owns" | The allowance tests the PR's base (`git cat-file -e <base>:<path>`). The control, an existing task file, is still refused. RULES 22 and backlog/README.md say so |
| RR2. `cnames`' header clause had become unconditional: any non-static function of a later milestone passed as claimed in time, a regression from `0232b58` | Yes: the tool at `2f972b2` passes a port task that cites `make_object` with no excuse. Three real citations passed that way (T4.4's `handle_stuff`, P5.6's `calc_inventory`, P6.12's `move_player`) | The clause holds for a signature-stub task's own headers only. The three citations do say who ports the function, as an apposition (`` `…`, M6's ``, `` `…` (P6.9, …) ``): those two forms after a citation are excuses, on that line |
| RR3. `path --milestone M3` did not resolve `run_parser(pl[i].parser)` in `init_arrays`: the 36 parsers of `pl[]` were outside the check, so the R1 handlers were right but unguarded | Yes: M3 reached 152 functions where the reviewer's own trace reached 774 | The graph follows a list of file parsers (a `struct file_parser *` member closed as `} name[] = {…}`) from any `run_parser(list[i].member)`. M3 reaches 771 and names nothing unclaimed. The two UI parsers are a declared skip for all of their functions, as they were for their `init` |
| RR4. One excuse phrase anywhere in a body excused every name in it | Yes: an excuse on another line excused a citation it did not mention | An excuse holds for the names cited on its own line, and "defined nowhere" likewise. No body changed: every excuse already sat on the line of its names |

Found on the way, while reproducing RR3 and RR1:

- **A file parser's name string read as a call.** `chest_trap_parser = {
  "chest_trap", … }` made `init_arrays` reach `static void chest_trap(struct
  object *)`. The initializer's strings are stripped first.
- **Prototypes at the left margin were taken for definitions.** A prototype
  that runs over several lines (`static void simple_combine_init(int v, int
  a,`) matched the function pattern and swallowed the next function's body,
  so that function's calls were the prototype's name's. A line that ends with
  `;` before any `{` is no definition. The graph gains 22 bodies (27 found,
  5 false ones dropped: an `extern` declaration, two function-type typedefs
  and two Windows declarations) and 339 edges; M4 and M7's counts do not move.
- **A task file written by hand without `pr:` failed `check`** ("pr does not
  survive save(): '' becomes []": the parser reads an empty value as a list).
  An omitted or empty `issue:` or `pr:` now reads as empty. `check` also
  requires the milestone's exit task to need a new task; backlog/README.md
  says so under *Adding a task during work*.

What the pass asked of the tables: PLAN's M4 exit now carries T4.1's
constraint (its chunks hold no object, no monster and no feeling mark), and
SPEC's cave row says where the paths are checked (P6.12, M6). The R5 and R6
rows above say what the pass found in them.

Checked after the fixes: `check --engine-root`, `cnames` (0), `path` (M3 771,
M4 190, M7 746; none unclaimed), `coverage` (832 / 1 / 295 / 0), `pins`, the
index and the module map, `refresh --dry-run` (0 differ), `cargo fmt`,
`clippy`, `test`.

The follow-up is #146: the owner's word on D1 to D15, the other half of M0's
exit, D5's parser exception first.
