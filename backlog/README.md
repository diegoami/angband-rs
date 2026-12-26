# The backlog

*Every task and every work package of the port is a file here, and the files
are the source of the GitHub issues. [INDEX.md](INDEX.md) is the generated
table; `scripts/backlog.py` is the tool. PLAN.md keeps the milestones and the
method; this page says how the backlog works. Revised after the M0 review of
2026-12-14.*

## What is in here

```
backlog/
  tasks/M1/T1.1-the-oracle-tree.md         a task: one PR, one issue, one session (M1 to M4, M7)
  packages/M5/P5.1-the-object-vectors-...  a package: a work unit of M5, M6, M8 to M13, broken into tasks later
                                         (file issues, like tasks: 104 tasks and 72 packages, as `backlog.py check`
                                         reports; INDEX.md links each issue)
  not-ported.txt                           what is not ported, and which of four things it is
  INDEX.md                                 generated: every item by milestone and wave
```

## A file's front matter

```yaml
---
id: T3.10                      T for a task, P for a package; n.m: milestone n
kind: task
title: "Port the lookups the data files call"
milestone: M3
lane: data                     the ownership domain (a label on the issue)
estimate: 2d                   rough, one session's day
status: open                   open | in progress | merged | broken | dropped
issue:                         the GitHub issue, written by `backlog.py file`
pr:                            the PR, written by the session that merges it
needs: [T3.4, T3.5]            the tasks that must be merged first
ports: [src/effects.c:effect_value_base_by_name, src/init.c]
owns: [angband/src/rules/effects.rs, angband/src/data/init.rs]
verified_by: [data-dump]       the oracle evidence that shows it is done
modules: ["angband/src/data/parser.rs <- src/parser.c, src/parser.h"]
---
```

- **`ports:`** is what the item takes from the C: a path, a directory ending
  in `/`, or `file:function` for part of a file (the path rule, RULES 28).
  With `backlog/not-ported.txt` it covers every file of the engine tree:
  `python3 scripts/backlog.py coverage --engine-root engine/angband` fails on
  a file nobody claims, and `--through M<n>` shows the coverage as it stands
  at the end of one milestone. Only an item of a port lane (a `base`, `data`,
  `world`, `object`, `monster`, `player`, `rules`, `game`, `save`, `ui`,
  `frontend` or `borg` lane, a lane `types` item, a signature-stub task and
  T1.25) ports; a file only an `oracle`, `parity`, `ci` or `process` item
  claims is counted **read** (it is claimed, not ported). When a claim and a
  line of `backlog/not-ported.txt` both cover a file, the more specific path
  decides: a line for one file of a directory an item claims is an explicit
  exclusion from that claim (`tests/README` is *kept* although `tests/` is
  claimed), and a line for a directory does not override a claim inside it.
  The same path claimed whole and listed is an error.
- **`owns:`** is what only it edits (RULES 22).
- **`modules:`** pairs each Rust file with the C files ported into it; the
  module map ([../docs/MODULES.md](../docs/MODULES.md)) is generated from
  these pairs, and falls back to pairing every owned Rust file with every
  ported C file when an item has none.
- **`verified_by:`** is the evidence: `upstream-test`, `vector` (the Z
  layer, the cave, the generators, the objects, the monsters, the rules),
  `data-dump`, `level-dump`, `transcript`, `save-roundtrip`, `frame-dump`,
  `spoiler`, `scenario`, `self-check`, `owner`.

Then the body, the specification: **Port** (what it takes from the C, by
`file:function` where it matters), **Expose** (what it gives the other
tasks), **Keep** (the parity rules that bind it), **Checks** (the evidence,
and how to run it at the task's own merge).

**The citations of a port task are checked.** `` `function` `` cites a
function the milestone has ported: it must be defined at the pin and claimed
by a task or package of the citing item's milestone or an earlier one. `` `file.c:function` ``
adds that the function is defined in that file. `` `file.c` `` must exist. A
name declared in a header and defined nowhere passes only when its line says
so, and a later milestone's function only when **the line that cites it** says
it is not on the path: one of the phrases the tool lists (`does not reach`,
`stays a stub`, `declared empty`, ...), `is M5's` or `` `x`, M5's `` after the
citation, or `` `x` (P5.4, ...) ``, the item that ports it. An excuse on one
line does not cover the rest of the body (the third pass, RR4). For a
signature-stub task, a function declared in a header the task claims is
claimed: its stubs come from those headers. `python3 scripts/backlog.py cnames --engine-root engine/angband` checks
it (CI runs it from T1.23 on, with the engine tree in the repository).
`python3 scripts/backlog.py check --engine-root engine/angband` also requires
every `file:function` claim to be a function of that file.

## Waves: what can run at the same time

A task's **wave** is 1 + the largest wave of its needs inside its milestone
(`backlog.py waves`). The tasks of one wave do not need each other and own
disjoint paths (`backlog.py check` enforces the second for tasks and
packages alike), so one session can take each. A wave says what can be
*finished*: with M1's stubs, a task can be written against the stubs of its
needs and tested when they land, so the sessions of wave 2 may well start
while wave 1 is still merging.

**Each milestone begins with its evidence.** The source refresh (`T<n>.0`)
comes first, then the capture task (T1.6, T1.7, T3.1, T4.1, T7.1, and the
first package of M5 and M6): the oracle records the vectors, dumps and levels
the port tasks of the milestone are checked against, so each is checked at its
own merge. A breakdown keeps that order: the captures are tasks of their own,
first in their wave.

## Taking a task

```sh
git fetch origin
gh issue list --label task --label M3 --state open          # the open tasks of a milestone
python3 scripts/backlog.py waves -m M3                      # their waves
```

Choose from the GitHub issue list. The wave command reads the statuses
recorded in the backlog files, which may lag issue closures until the
next `backlog.py sync --write`.

Take the open task of the **lowest wave** whose *Needs* are all closed and
that has no `in progress` label. Add the label and comment with your branch
name before you start. Then, in a worktree of your own (RULES 5a):

```sh
git worktree add .worktrees/<short-name> -b task/T3.10-<short-name> origin/main
```

A PR has one task issue and says `Closes #N`; it changes only the task's
`owns`, its own backlog file (its `status`, `issue`, `pr`), its handover
note, and the shared registries (`docs/PROVENANCE.md`, `docs/DEFECTS.md`,
`docs/DIVERGENCES.md`, `backlog/not-ported.txt` appended to, and
`angband/Cargo.toml` for the `[[test]]` target of the upstream suite the
task itself ports (nothing else in the manifest);
`backlog/INDEX.md` and `docs/MODULES.md` regenerated); CI's `scope` check
fails it otherwise, judging a stacked PR against its own base. `scope` also
passes what the rules ask for: a backlog file the PR's base does not have
yet (a signature-fix task, a task found during work; it is judged against
the base, not against the tree, where a committed file is always known), an
exit task's bookkeeping
(`backlog/`, `PLAN.md`, `docs/reviews/`), the generator for M1's stub
reviews, and the crate's pin in the source refresh tasks. It adds its
handover note (`docs/handover/YYYY-MM-DD-<id>-<short-name>.md`) and sets
`pr:` in its task file. It is merged when CI is green and the owner says so
(RULES 1a). Nobody reviews it: the review is the milestone's (RULES 6).

**A signature that is wrong** is not fixed inside a port (RULES 23): the
port task files a signature-fix task (lane `types`, owning the file), adds it
to its own *Needs*, and the fix merges first; `scope` accepts the fix because
the task owns the path.

**A stub the path reaches**: the port task claims that function
(`file:function` in `ports`, the module file in `owns`) and ports it; the
milestone that owns the file completes it (RULES 28).
`python3 scripts/backlog.py path --milestone M<n> --engine-root engine/angband`
traces a static call graph of the C from the milestone's entry points (its
capture task's vectors, its driver's module list: declared in the tool) and
names every function of the path that nobody claims; a branch the check does
not take is a declared skip in the tool, with its reason. **Two tasks of one
milestone whose paths reach the same later file**: the functions become one
task of the milestone that owns that module file and that both need (P5.13),
or the second needs the first; `check` refuses two items claiming one C file
whole.

## The shared files

| File | Who edits it | How |
| --- | --- | --- |
| `docs/PROVENANCE.md` | any task that copies | appends a row |
| `pins.json` | the source refresh task of each milestone | its own PR; the engine pin moves only on the owner's word (RULES 21) |
| `backlog/INDEX.md`, `docs/MODULES.md` | nobody by hand | `backlog.py index --write`, `backlog.py modules --write` |
| `Cargo.toml`, `Cargo.lock`, every `mod.rs`, `angband/src/list/`, `angband/src/types/` | M1's skeleton and types tasks, then **only a task of their own** (RULES 23) | |
| `PLAN.md` | a milestone's exit task and the owner | the state column |
| `backlog/not-ported.txt` | whoever finds a file no task claims | a line with its kind and evidence (RULES 29) |

Everything else belongs to the task whose `owns` names it.

## Filing the issues

```sh
python3 scripts/backlog.py check                  # the files are consistent
python3 scripts/backlog.py check --engine-root engine/angband   # and every claimed file exists
python3 scripts/backlog.py labels --apply         # the labels and the GitHub milestones
python3 scripts/backlog.py file --dry-run         # what would be filed, in order
python3 scripts/backlog.py file                   # creates an issue per task file and writes `issue:` back
```

Tasks **and packages** are filed, labelled `task` or `package`, in
milestone and wave order, so an item's *Needs* are lower numbers than its
own; `file` refuses to file an item whose need is not filed (a task of M7
needs the captures of M6, a package). When a package is broken into tasks,
its issue is closed with a comment that lists them, and `sync` then marks the
package `broken`. The issue's text is generated from the file: edit the
file, never the issue. **After a filed file changes** (a review's amendment,
a re-estimate), `python3 scripts/backlog.py refresh` re-posts the bodies
that differ (`--dry-run` lists them).

## Ending a milestone

The exit task (`T<n>.<last>`, titled `<milestone> exit: ...`, needed by
nobody and needing everything else) runs the milestone gate, runs
`backlog.py sync --write` (the issues' states back into the files), writes
`docs/reviews/M<n>-report.md`, and opens the pinned review PR with the prompt
of `docs/templates/review-prompt.md`. Then it stops (RULES 6).

## Breaking a package down

An exit task also turns the next milestone's packages into tasks:

1. The captures first: a task that records the milestone's vectors from the
   oracle, in wave 0 or 1, owning its `engine/frontend/vec_*.c` and its
   `parity/reference/<domain>/`.
2. For each package, split its `ports` (the C files) into PR-sized tasks
   (roughly one to three C files or 500 to 2,500 lines each), applying the
   path rule: a function of a later milestone's file that a task's checks
   reach is claimed by `file:function` and ported there.
3. Each task's `owns` partitions the package's `owns` (a directory claim
   becomes the files), and two tasks of one wave never share a path or claim
   a C file whole. Give the tasks `modules:` pairs when a task owns several
   modules or ports several files.
3b. Run `backlog.py path --milestone M<n> --engine-root engine/angband` with
   the capture task's entries added to the tool, and claim what it names
   (RULES 28); a branch the check will not take becomes a declared skip.
4. Each task keeps the package's `verified_by` evidence in its *Checks*, and
   names the vector or dump it needs (which the capture task records).
5. Add the exit task, needing every other task of the milestone.
6. Set the package's `status: broken`, close its issue with a comment that
   lists the tasks, run `backlog.py check`, `cnames`, `index --write`,
   `modules --write`, then `backlog.py file -m M<n>`.

## Adding a task during work

A task found while another is being done is an issue (RULES 25): write its
file (`kind: task`, the current milestone if the milestone cannot pass its
exit without it, otherwise a later one), run `backlog.py check`, and file it
alone (`backlog.py file` files only tasks without an issue). `issue:` and
`pr:` may be left out; `file` writes the first. `check` requires that the
milestone's exit task needs the new task, directly or through another, so
add it to the needs of the task that found it (a signature-fix task goes
into its port task's).

## The tool

```
backlog.py check [--engine-root DIR]   schema, ids, needs (existing, acyclic, no later milestone),
                                       ownership and whole-file claims inside a milestone (tasks and packages),
                                       one exit task per milestone, a front matter that survives save(),
                                       and with the tree: every claim names a function of its file
backlog.py list [-m M2] [--wave N]     the items
backlog.py waves [-m M2]               the parallel groups and lane-days from the recorded task statuses
backlog.py index [--write]             INDEX.md
backlog.py modules [--write]           docs/MODULES.md: module -> C files -> owner
backlog.py coverage --engine-root DIR [--through M3]
                                       every upstream file ported, partially ported, read (claimed by a
                                       reader lane only) or declared not ported
backlog.py cnames --engine-root DIR    every C name a port task cites: defined at the pin, claimed in time
                                       (an excuse holds for its own line)
backlog.py path --milestone M3 --engine-root DIR
                                       the path rule: every function reachable from a milestone's
                                       entry points is claimed by then (a static call graph, the
                                       parsers of a list like init.c's pl[] included; a lower bound)
backlog.py scope --task T2.3 [--base origin/<branch>]
                                       the paths a PR changes outside what the task owns (CI)
backlog.py labels [--apply]            the labels and milestones on GitHub
backlog.py file [-m M2] [--dry-run]    create the issues (tasks and packages), write `issue:` back
backlog.py refresh [--dry-run]         re-post the issues whose file changed after filing
backlog.py sync [--write]              the issues' states back into the files
backlog.py pins                        pins.json and the crate's constants name one pin
```

Only the Python standard library is used. The front matter is YAML in a
subset the tool reads itself (scalars, `[a, b]` lists and block lists); keep
to it, since `check` refuses anything else.
