# Plan

*The milestones, their exit criteria and the method. The goals and the owner's
decisions are in [docs/GOALS.md](docs/GOALS.md); where this plan and the goals
differ, the goals win: say so in your PR and propose a fix to whichever is
wrong. The tasks are in [backlog/](backlog/README.md), filed as issues; this
file keeps the milestones, the gates and the method, and does not list tasks
([backlog/INDEX.md](backlog/INDEX.md) does, generated). Revised on 2026-12-15
after the M0 review ([docs/reviews/](docs/reviews/README.md)).*

## Milestones, and when we stop for a review

We work in spurts. A **milestone** is a named set of tasks with one exit
criterion: a gate every task feeds. Inside a milestone several sessions work
at once, each on one task: a branch and a PR per task, merged into `main`
when CI is green and the owner says so ([RULES 1a](RULES.md)). **A review is
requested only at a milestone's end.** There is no per-task review.

**When the milestone's last task is merged, its exit task stops and opens the
review PR:**

```sh
gh pr create --base reviewed --head main --title "Milestone N review: <what it delivers>"
```

`reviewed` is a long-lived branch at the last reviewed state of `main`, so
the review PR's diff is exactly the milestone's work. Its body lists the
tasks, what each verified, what was not checked and the open questions, and
carries the review prompt, pinned to an exact commit, posted on the PR. The
owner names the reviewer ([RULES 6](RULES.md): the owner, or a model of
another family from the one that wrote most of the milestone); the session may
launch that reviewer, which posts its findings on the PR itself. The **owner
merges** the review PR (or tells a session to), which advances `reviewed`,
and an annotated tag `mN` is recorded on the merge. The findings become
issues of the next milestone. **The next milestone starts only after that
merge.**

M0 is the exception: there is no `reviewed` yet, so its review is the PR that
brings the foundation into `main` (whose first commit is a bootstrap);
`reviewed` starts at that merge.

**One acceptance comes earlier than a milestone's end.** The architecture
record (T1.9) is merged only when the owner has accepted the record itself,
because every type and every signature of M1 is built on it; the M1 review
then judges its consequences (the M0 review, finding F18).

## The path rule

A milestone's exit check runs a path of the C: loading the data files,
generating a level, replaying a game. **Every function on that path is ported
by the time the milestone ends**: from the milestone's own files, or by a
`file:function` claim on a file whose milestone comes later (that milestone
then completes the file). What the path does not reach stays a stub until its
own milestone, and the task says so.

A tool keeps the rule honest (RULES 28):
`python3 scripts/backlog.py path --milestone M<n> --engine-root engine/angband`
traces a static call graph of the C from the milestone's entry points and
names every function of the path that no task or package claims. The audits
reached 772 functions in M3, 192 in M4, and 659 in M7, with zero unclaimed in
each. The tool records the branches excluded from these checks and the
reason for each. M5 and M6 are traced during their breakdowns.

The M0 review showed why (findings F2 and F3): generating a
level reaches object, monster, character and game code; loading the data
files reaches lookups of a dozen modules. So the milestones follow the call
graph, not the file names, and two small modules come early because
everything messages and signals: the message buffer and the event bus (M2).

## How the work is shared

The structure exists so that several sessions work in parallel:

- **The frame comes first (M1).** Before any port, M1 lays down the Rust
  skeleton: every module file, every type of the pin, every function the C
  declares as a stub with its signature (generated from the headers by T1.27,
  reviewed by ten domain tasks plus T1.37's correction pass), the interface's included, and the module map. A port task then fills files that exist and calls functions
  whose signatures exist. It never adds a file to another domain's directory,
  and it never waits for another session to write an interface.
- **A task owns its paths.** Each task's `owns` in the backlog is the only
  paths its PR changes (RULES 22); CI's `scope` check enforces it. Types and
  signatures change in a task of their own (RULES 23).
- **Waves.** Inside a milestone, tasks are grouped by their *Needs* into
  waves ([backlog/INDEX.md](backlog/INDEX.md), column *Wave*): the tasks of
  one wave do not need each other and own disjoint paths, so one session can
  take each at the same time. A wave says what can be *finished and
  verified*; with the skeleton's stubs, a task can be *written* against the
  stubs of its needs and tested when they land.
- **Lanes.** A lane is an ownership domain (`oracle`, `base`, `data`,
  `world`, `object`, `monster`, `player`, `rules`, `game`, `save`, `ui`,
  `frontend`, `borg`, `parity`, `types`, `ci`, `process`), a label on the
  issues. A session may take tasks of any lane, one at a time.
- **Each task verifies itself at its own merge.** Every task names its oracle
  evidence (`verified_by`: upstream's own tests, a vector, a dump, a level
  matrix, a transcript, a save, a frame) and the capture task of its
  milestone records that evidence first, in wave 0 or 1, so a port task never
  waits for the end of the milestone to be checked.
- **Packages become tasks at the milestone before.** M1 to M7 are
  tasks now. M8 to M13 are packages (work units of C files with
  one owner domain), filed as issues like the tasks and closed when they are
  broken down. Each exit task breaks the next milestone's packages into
  tasks, so the review reads them and the breakdown benefits from what the
  milestone taught (backlog/README.md, *Breaking a package down*).

## The milestones

| Milestone | What it delivers | Exit (all must hold) | State |
| --- | --- | --- | --- |
| **M0. Foundation** | Research and sources, goals, the spec, the architecture's direction, the rules, this plan, the backlog and its tool, CI on a crate that builds | The owner confirms or amends D1–D15 in [GOALS.md](docs/GOALS.md) | **merged** on 2026-12-15, on the owner's word (#1; `reviewed` starts at that merge, with the tag `m0`). Reviewed twice by MiniMax-M4 (23 findings on 2026-12-14, 16 on 2026-12-15), both processed; asked whether a third review was worth its cost, the reviewer's verdict in chat was to merge, with four defects in the tool, fixed ([the record](docs/reviews/README.md)). The other half of the exit, the owner's word on D1–D15, was given on 2026-12-16 (#146, closed): D5's parser exception was declared and "no other D1-D15 change was requested" |
| **M1. The frame and the yardstick** | The oracle: the tree at the pin, the patch series and the trace contract, the headless driver, the harness, the CI container, the reference suites; the Rust frame: the lists and every type, the workspace with every module, every signature as a stub generated from the headers (the interface's included; ten domain tasks plus T1.37 review the generator's output), the module map, the test support; the parity crate; the coverage and name checks | The skeleton builds with CI green; the oracle builds in the container; with the trace on and off it replays the eight smoke games to the reference's whole `state.log`; every reference is recorded twice, identical; the z-layer vectors and the two data dumps are captured; `backlog.py check`, `coverage` and `cnames` pass; the owner has accepted the architecture record (T1.9) before the stub waves merge | **merged** on 2026-12-16 after MiniMax-M4's posted review (#196), on the owner's word; tag `m1` is at `cd0ad7b`. All 37 tasks are merged and the complete gate passed |
| **M2. The base and the buses** | `base/`: the random generators, dice, expressions, bit flags, colours, strings, the format macros, quarks, queues, text blocks, files, the error seam; and the two buses: the message buffer and the event bus | Upstream's z suites and its message suite ported and green (of `z-virt`, the `string_append` cases alone); every z vector identical; the formatter's real conversions confirmed, the one real-number site M2 ports (the burden, the statistics generator and the two upstream suites that use reals belong to P10.7, P9.6, P5.3 and P5.7; RULES 26) | **merged** on 2026-12-18. The owner merged review PR [#272](https://github.com/diegoami/angband-rs/pull/272) into `reviewed` at `775349bf`. The [M2 report](docs/reviews/M2-report.md) records the gate on `75b3432`. Review findings are tracked in M3 as #273–#280. |
| **M3. Reading the game** | `data/`: the parser, the data files' driver, the 39 data files of the game's tables with every function that loads them (the parsers' hooks and line handlers, whatever C file they live in) and the lookups they call, the options, the graphics modes, the visual preference reader and reset exercised by `parse/graphics`, `GameData` and `init_angband` | The data dump taken after `store_init` (the last module that reads a data file) is identical to the oracle's for the tables of those 39 files; the options and graphics dumps are identical; 37 of upstream's 38 parse suites ported and green (`ui_knowledge.c` is M10's); `backlog.py path --milestone M3` names nothing unclaimed | **merged** on 2026-12-20. The owner approved [review PR #364](https://github.com/diegoami/angband-rs/pull/364) at `6618493`, and `reviewed` advanced to `6907cc7`. The [M3 report](docs/reviews/M3-report.md) records the gate and [the M4 milestone](https://github.com/diegoami/angband-rs/milestone/5) tracks its 15 review findings. |
| **M4. The cave** | `cave/`: the chunk, the square and its 152 functions, sight and the map | Rust matches five of the six recorded cave vectors (`vec-cave`, `vec-view`, `vec-mapinfo`, `vec-distance`, and `vec-scatter`). T4.1’s chunks have no objects, monsters, or feeling marks. The full six-file Rust comparison needs `vec-path` from P6.12 in M6. Upstream’s `cave/scatter.c` is ported and the M4 path audit names nothing unclaimed. | **Merged** on 2026-12-23. The owner accepted [review PR #434](https://github.com/diegoami/angband-rs/pull/434) at `081177f`. The `m4` tag is on the review merge `9e5e071`. The [M4 report](docs/reviews/M4-report.md) links the accepted evidence. |
| **M5. Objects** | `obj/`: piles, predicates, lookups, flavours; how objects are made; descriptions; what an object is known to do; the gear; the info text; value and power; the random artifacts; ignoring and the lists; curses | Verified numeric object vectors and after-init object-table comparisons, synthetic description and object export tests, the ported object and artifact-name suites, and an M5 path audit with zero unclaimed functions. The owner deferred the full randart file and byte-identical spoiler exports to [#428](https://github.com/diegoami/angband-rs/issues/428) and [#431](https://github.com/diegoami/angband-rs/issues/431). | **Merged** on 2026-12-26. The `m5` tag is on `1f4db8ae`. See the [M5 report](docs/reviews/M5-report.md) for the approved evidence, its limits and the M6 handoff. |
| **M6. Monsters and the character** | `mon/` (the utilities, predicates, descriptions, groups, lore, timed effects, the list, and how monsters are made), `player/` (birth, race and class, the character's numbers, timed effects, hit points and experience, the history, the quests) and the path finder, which weighs rubble by the character's digger and bonuses | Every race and class at five seeds is born identical to the oracle (`dump-player`); the lore spoiler is byte-identical; the description, state, monster-making and path vectors are identical; upstream's `monster/monster`, `monster/desc`, `player/birth`, `player/pathfind`, `playerstat`, `calc-inventory`, `combine-pack`, `inven-carry-num`, `inven-wield`, `history`, `timed`, `util` and `game/status` suites ported; equipment preview is covered for `digging` and the command-level case remains open. The M7 tasks are filed | **Reviewed at `16563df0`.** Promotion is pending. The gate passed with savefile loading deferred to M9 by the owner; the independent review qualified C fixture provenance and digging coverage. See the [M6 report](docs/reviews/M6-report.md). |
| **M7. The dungeon generates** | `gen/`: the helpers, the room framework, the built-in rooms, the cave generators, which monsters a level gets, the traps' placement, and from one level to the next | **The level matrix is identical**: the town; depths 1 to 10, 20, 50 and 100; 20 seeds; grid by grid with every object, monster and trap; upstream's `cave/find.c` ported. The M8 tasks are filed | not started |
| **M8. Rules** | `rules/` and the rest of `mon/` and `player/`: the effect interpreter and its handlers, the projections, the melee of both sides, the monster's turn (with the scent and noise it reads), the spells and the summons, the shops, trap triggering, chest opening, the targeting | The effect-info and the spell info are identical; upstream's `effects/*`, `monster/attack`, `object/attack` and `game/mage` suites ported; the rules scenarios replay identically at the engine level | not started (packages) |
| **M9. The game** | `game/`: the `Ui` trait, the command queue and the commands, the loop, the wizard and spoiler commands, saves, scores, startup; the headless driver | **G1** (below) | not started (packages) |
| **M10. The terminal** | `ui/`: the virtual terminal, every screen, and the remaining preference directives; the terminal frontend | **G2** and the `after-textui-init` data dump comparison (below) | not started (packages) |
| **M11. The Borg and the zoo** | The key hook, the read seam, borg-core on the Rust engine, the zoo adapter | **G3** (below) | not started (packages); the owner may defer it |
| **M12. Graphics and sound** | The SDL2 frontend and sound; X11 and Windows as the owner opens them | The SDL2 build plays the `smoke` suite; its frames are compared and the differences the owner accepts are listed | optional (packages) |
| **M13. Release** | Packaging, the user guide, the performance gate, the first prerelease (`v0.1.0-alpha.1`) | **G4** (below) | not started (packages) |

GitHub milestones are created with the labels (`scripts/backlog.py labels
--apply`); each task issue is filed in its milestone as well.

## The gates

| Gate | Holds when | Milestone |
| --- | --- | --- |
| **G1. Plays the same game** | every case of `upstream`, `scenarios`, `scenarios-rules` and `smoke` (the eight games recorded at the pin) replays key for key, with its option set, to identical observation lines; every save the oracle wrote at a scenario's checkpoints loads in Rust and continues identically, and the reverse. `full` joins G1 when the owner has recorded it at the pin (T1.8) | M9 |
| **G2. Shows the same screens** | every frame of `upstream`, `scenarios` and `smoke` is identical in the terminal build; the differences the owner accepts are listed in `docs/DIVERGENCES.md`; the owner has played it | M10 |
| **G3. The Borg plays it** | the Rust Borg's `smoke` games on the Rust engine equal borg-reborn-rs's references at the pin (and its `full` games, when that reference exists) | M11 |
| **G4. It ships** | the package, unpacked on a clean machine, starts and passes the workflow's headless check; `smoke` on the release commit matches the reference; the `full` suite runs in no more than twice the oracle's wall time | M13 |

## Estimates

Rough, in lane-days (one session's day), from the C's sizes and what the Borg
ports of the family cost; to be redone at each milestone's exit from what the
milestone actually cost.

| Milestone | Lane-days | Waves | Parallel lanes it takes | Calendar, at those lanes |
| --- | --- | --- | --- | --- |
| M1 | 51 | 16 | 15 across the work; six in the largest review wave | implemented 2026-12-15→16; review merged 2026-12-16 |
| M2 | 62 | 17 | 5 | 41 tasks: the 12 ports, the 23 M1 review findings and 6 found on the way; implemented 2026-12-16→18; review merged 2026-12-18 |
| M3 | 69d + 1h | 28 | 4 tasks in the largest wave | 50 tasks. Review merged 2026-12-20. |
| M4 | 17d + 28h | 18 | 3 tasks in the largest wave | 26 tasks, including the M3 follow-ups, the exit, and the M4 review fixes. |
| M5 | 212d + 12h | 38 | 8 tasks in the largest wave | 141 tasks. Review merged 2026-12-26. Two deferred export tasks account for eight lane-days. |
| M6 | 77d + 680h | 8 planned | 7 tasks in the largest wave planned | 472 tasks, against 20 tasks and 42 lane-days planned. |
| M7 | 32 | 7 | 4 | about 2 weeks or more (the rooms chain is serial) |
| M8 | 47 | 4 | 8 | about 2 weeks |
| M9 | 43 | 7 | 5 | about 2 weeks |
| M10 | 50 | 5 | 8 | about 2 weeks |
| M11 | 17 | 3 | 3 | about a week |
| M12 | 26 | 2 | 3 | about 2 weeks (optional) |
| M13 | 6 | 2 | 2 | a few days |
| **All** | **674d + 41h** | | | Sum of the estimates above. Calendar depends on parallel lanes and reviews. |

M1 to M7 are counted from their tasks. M8 to M13 are counted
from their packages and carry more uncertainty. The signature stubs of M1 (2,653 unique
functions after the final inventory corrections) are generated from the headers
(T1.27), as the owner chose after the M0 review; ten domain tasks review the
output and T1.37 applies the reviewed corrections across earlier domains.

## How every milestone starts

1. **The source refresh** (`T<n>.0`, in its own PR): the pins move, the report
   says what moved upstream, and the engine pin stays unless the owner moves
   it (RULES 21).
2. **The capture task**: the oracle records the vectors, dumps and levels the
   milestone's port tasks are checked against.
3. **The tasks of wave 0 and 1**: those with no need inside the milestone. A
   session takes the open task of the lowest wave whose needs are merged and
   that has no `in progress` label, marks it and names its branch (AGENTS.md,
   *Choosing the work*).

## How every milestone is judged

- **By its exit criterion**, on the reference corpora recorded by the oracle,
  in CI's container (SPEC.md §3 to §5), and by the path rule above.
- **By upstream's own tests**, ported as each module is: 88 files, named
  `angband/tests/upstream/<suite>_<name>.rs`, run by `cargo test`.
- **By the backlog itself**: `scripts/backlog.py check` (every need exists,
  no two tasks of a wave share a path or claim a C file whole, every
  milestone has its exit task), `cnames` (every C function a port task cites
  is defined at the pin and claimed in time), `coverage` (every upstream file
  is ported by a task or declared not ported, over the whole plan or
  `--through` a milestone) and `path` (the path rule: nothing on a
  milestone's exit path is unclaimed).
- **By the report of its exit task** (`docs/reviews/M<n>-report.md`): what
  was verified and by which command, what was not checked, the open
  questions, the re-estimate of what remains.

## The tasks

**Tasks are GitHub issues**: one issue per task, labelled `task`, with its
milestone and lane labels, in the GitHub milestone of its PLAN milestone, with
a **Needs** line linking the issues it depends on. Packages are filed too,
labelled `package` (a task of M7 needs M6's captures, a package), and closed
with a comment listing their tasks when they are broken down. The issue body
is generated from the backlog file; the file is the source
(backlog/README.md). A finding of a milestone review becomes an issue in the
next milestone. A new task found during work is an issue (RULES 25).

M0's tasks were done in this file's first version and in its PR: T0.1 the
research and the sources, T0.2 the goals and the spec, T0.3 the
architecture's direction, T0.4 the plan, the backlog and its tool, T0.5 the
rules, the conventions and the crate that builds.

## After M13 (not planned yet)

- Following upstream's master as it moves (the pin's cadence; M1 measures
  what a move costs).
- A "fair-play" information profile for the Borg, measured by the zoo.
- Optional frontends (X11, Windows) if the owner opens them.
- What the review of M13 finds.
