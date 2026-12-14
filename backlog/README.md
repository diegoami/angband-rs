# The backlog

*Every task and every work package of the port is a file here, and the files
are the source of the GitHub issues. [INDEX.md](INDEX.md) is the generated
table; `scripts/backlog.py` is the tool. PLAN.md keeps the milestones and the
method; this page says how the backlog works.*

## What is in here

```
backlog/
  tasks/M1/T1.1-the-oracle-tree.md      a task: one PR, one issue, one session
  packages/M5/P5.1-port-obj-desc-c-...  a package: work units of M5 to M12, to be broken into tasks
  not-ported.txt                        what is not ported and why
  INDEX.md                              generated: every item by milestone and wave
```

M1 to M4 are tasks. M5 to M12 are packages: each exit task breaks the next
milestone's packages into tasks, so the breakdown benefits from what the
milestone taught and the review reads the tasks it will judge next.

## A file's front matter

```yaml
---
id: T2.1                      T for a task, P for a package; n.m: milestone n
kind: task
title: "Port z-rand.c: the generators and every draw"
milestone: M2
lane: base                    the ownership domain (a label on the issue)
estimate: 2d                  rough, one session's day
status: open                  open | in progress | merged | broken | dropped
issue:                        the GitHub issue, written by `backlog.py file`
pr:                           the PR, written by the session that merges it
needs: [T1.6, T1.13]          the tasks that must be merged first
ports: [src/z-rand.c, src/z-rand.h]   the upstream files it ports
owns: [angband/src/base/rand.rs, parity/tests/vector_rng.rs]   the paths only it edits
verified_by: [vector]         the oracle evidence that shows it is done
---
```

Then the body, the task's specification: **Port** (what it takes from the C),
**Expose** (what it gives the other tasks), **Keep** (the parity rules that
bind it), **Checks** (the evidence, and how to run it).

`ports:` and `not-ported.txt` together cover every file of the engine tree:
`python3 scripts/backlog.py coverage --engine-root engine/angband` fails on a
file nobody claims (RULES 24). A claim is a path, a directory ending in `/`,
or `file:function` for part of a file.

## Waves: what can run at the same time

A task's **wave** is 1 + the largest wave of its needs inside its milestone
(`backlog.py waves`). The tasks of one wave do not need each other and own
disjoint paths (`backlog.py check` enforces the second), so one session can
take each. A wave says what can be *finished*: with M1's stubs, a task can be
written against the stubs of its needs and tested when they land, so the
sessions of wave 2 may well start while wave 1 is still merging.

## Taking a task

```sh
git fetch origin
gh issue list --label task --label M2 --state open          # the open tasks of a milestone
python3 scripts/backlog.py waves -m M2                      # their waves
```

Take the open task of the **lowest wave** whose *Needs* are all closed and
that has no `in progress` label. Add the label and comment with your branch
name before you start. Then, in a worktree of your own (RULES 5a):

```sh
git worktree add .worktrees/<short-name> -b task/T2.1-<short-name> origin/main
```

A PR has one task issue and says `Closes #N`; it changes only the task's
`owns` (and its handover note, and the shared registries: `docs/PROVENANCE.md`,
`pins.json`, `backlog/INDEX.md`, `docs/MODULES.md`, `reference/`); CI's
`scope` check fails it otherwise. It adds its handover note
(`docs/handover/YYYY-MM-DD-<id>-<short-name>.md`) and sets `pr:` in its task
file. It is merged when CI is green and the owner says so (RULES 1a). Nobody
reviews it: the review is the milestone's (RULES 6).

## The shared files

Only these are edited by more than one task, and only as append or regenerations:

| File | Who edits it | How |
| --- | --- | --- |
| `docs/PROVENANCE.md` | any task that copies | appends a row |
| `pins.json`, `reference/` | the source refresh task of a milestone | its own PR |
| `backlog/INDEX.md`, `docs/MODULES.md` | nobody by hand | `backlog.py index --write`, `backlog.py modules --write` |
| `Cargo.toml`, `Cargo.lock`, every `mod.rs`, `angband/src/list/`, `angband/src/types/` | M1's skeleton and types tasks, then **only a PR of their own** (RULES 23) | |
| `PLAN.md` | a milestone's exit task and the owner | the state column |

Everything else belongs to the task whose `owns` names it.

## Filing the issues

```sh
python3 scripts/backlog.py check                  # the files are consistent
python3 scripts/backlog.py labels --apply         # the labels and the GitHub milestones
python3 scripts/backlog.py file --dry-run         # what would be filed, in order
python3 scripts/backlog.py file                   # creates an issue per task file and writes `issue:` back
```

Then commit the task files ("backlog: file the issues"). Issues are filed in
milestone and wave order, so a task's *Needs* are lower numbers than its own;
`file` refuses to file a task whose need is not filed. The issue's text is
generated from the file: edit the file, never the issue.

## Ending a milestone

The exit task (`T<n>.<last>`, titled `<milestone> exit: ...`, needed by
nobody and needing everything else) runs the milestone gate, runs
`backlog.py sync --write` (the issues' states back into the files), writes
`docs/reviews/M<n>-report.md`, and opens the pinned review PR with the prompt
of `docs/templates/review-prompt.md`. Then it stops (RULES 6).

## Breaking a package down

An exit task also turns the next milestone's packages into tasks:

1. For each package, split its `ports` (the C files) into PR-sized tasks
   (roughly one to three C files or 500 to 2,500 lines each), with the
   captures and the vectors as tasks of their own, first in their wave;
2. each task's `owns` partitions the package's `owns` (a directory claim
   becomes the files), and two tasks of one wave never share a path;
3. each task keeps the package's `verified_by` evidence in its *Checks*, and
   names the vector or capture it needs (which the capture task records);
4. add the exit task, needing every other task of the milestone;
5. set the package's `status: broken`, run `backlog.py check`, `index
   --write`, then `backlog.py file -m M<n>`.

## Adding a task during work

A task found while another is being done is an issue (RULES 25): write its
file (`kind: task`, the current milestone if the milestone cannot pass its
exit without it, otherwise a later one), run `backlog.py check`, and file it
alone (`backlog.py file` files only tasks without an issue).

## The tool

```
backlog.py check [--engine-root DIR]   schema, ids, needs (existing, acyclic, no later milestone),
                                       ownership inside a milestone, one exit task per milestone
backlog.py list [-m M2] [--wave N]     the items
backlog.py waves [-m M2]               the parallel groups with their lane-days
backlog.py index [--write]             INDEX.md
backlog.py modules [--write]           docs/MODULES.md: module -> C files -> owner
backlog.py coverage --engine-root DIR  every upstream file ported, partially ported, or declared not ported
backlog.py scope --task T2.3           the paths a PR changes outside the task's owns (CI)
backlog.py labels [--apply]            the labels and milestones on GitHub
backlog.py file [-m M2] [--dry-run]    create the issues, write `issue:` back
backlog.py sync [--write]              the issues' states back into the files
```

The front matter is YAML in a subset the tool reads itself (scalars, `[a, b]`
lists and block lists); keep to it, since `check` refuses anything else.
