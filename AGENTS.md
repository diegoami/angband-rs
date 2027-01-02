# Agent entry

This file is for any session that works on this repository: a cloud session,
a local one, any model, or a person. It is the only entry point; `CLAUDE.md`
just includes it. Read it first, then:

1. [RULES.md](RULES.md);
2. [docs/handover/](docs/handover/README.md): where the work stands and what
   the last sessions left, one note per task, newest first (`ls -r
   docs/handover/`);
3. [PLAN.md](PLAN.md): the milestones, the gates and the method; which
   milestone is in progress;
4. [backlog/INDEX.md](backlog/INDEX.md): every task by milestone and wave,
   and [backlog/README.md](backlog/README.md): how the backlog works;
5. [docs/GOALS.md](docs/GOALS.md): what we build and the owner's decisions;
6. [docs/SPEC.md](docs/SPEC.md): the contract: the oracle, parity and its
   six levels of evidence, the transcript, the seams;
7. [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): the layers, the state
   model, what each C global becomes, and [docs/MODULES.md](docs/MODULES.md):
   which module ports which C file;
8. [docs/SOURCES.md](docs/SOURCES.md): what every related project is for
   here.

## What this repository is

Angband, the game, in Rust: a **parity port**. The game is upstream Angband
`c14fa18b` (4.2.6 plus master) byte for byte in `engine/angband/`; it is
**the oracle** and it is never changed (RULES 9). "Done" means the same seed,
data, options and key stream play the same game in Rust: the same vectors,
the same tables, the same levels, the same observation line at every command
boundary, the same saves, the same frames (SPEC.md §3). A difference is a
bug or a declared divergence, never an improvement made on the way.

The Rust Borgs of the family (borg-rs, borg-reborn-rs) are the consumers:
borg-core plays this engine through a read seam in M11, and their recorded
games are the transcripts every earlier milestone is checked against. The
C Borg is not ported.

## Starting

Work in a worktree of your own, never in the shared main checkout (RULES 5a).

```sh
git status --short
git log --oneline -5
gh issue list --label "in progress"        # who is working on what
python3 scripts/backlog.py check           # the backlog is consistent
python3 scripts/backlog.py waves -m M<n>   # the milestone's recorded waves
bash scripts/setup.sh                      # tools check; vendor/ at the pins (from M1)
cargo build --workspace && cargo test --workspace
```

From M1 on, the oracle builds and the suites run under the shared lock
(RULES 17), as in borg-reborn-rs:

```sh
flock /tmp/angband-validation.lock harness/build.sh          # the oracle (and later the Rust engine)
flock /tmp/angband-validation.lock harness/suite.sh smoke harness/out/smoke
harness/diff --suite smoke harness/out/smoke harness/reference/smoke
cargo run -p angband-parity -- check --vector rng            # a Rust module against the oracle's vector
python3 scripts/backlog.py cnames --engine-root engine/angband   # the C names a port task cites are real and claimed
```

## Choosing the work

**A session works inside the milestone PLAN.md marks *in progress*, on one
task at a time.** Several sessions work in parallel; the structure is what
keeps them apart (PLAN.md, *How the work is shared*):

1. Find the open tasks of the milestone:
   ```sh
   gh issue list --label task --label M<n> --state open
   python3 scripts/backlog.py waves -m M<n>
   ```
   Use the GitHub list to determine which tasks are open. Use `waves` to
   find their dependency order. Its counts reflect the task files at the
   last status sync, so recently merged tasks can still appear there.
2. Take the open task of the **lowest wave** whose *Needs* are all closed
   and that has no `in progress` label. Add the label `in progress` and
   comment with your branch name before you start.
3. ```sh
   git worktree add .worktrees/<short-name> -b task/<id>-<short-name> origin/main
   ```
   Do every edit, build, commit and push there. Push with an explicit
   refspec (`git push origin HEAD:refs/heads/<branch>`).
4. **Edit only what the task owns** (its `owns` in the backlog file, its
   own file, its handover note, the shared registries of backlog/README.md).
   A signature or a type that is wrong is a signature-fix task of its own
   that yours then needs (RULES 23). A function of a later milestone's file
   that your checks reach is claimed by `file:function` and ported by you
   (the path rule, RULES 28). A file of the engine tree that no task claims
   is claimed before it is ported (RULES 24). A task you find missing is an
   issue (RULES 25).

A wave says what can be *finished*: with the skeleton's stubs you may write a
task of a later wave against the stubs of its needs and test it when they
land; say so in the issue when you mark it `in progress`.

**The C decides** (RULES 11, 15, 16). Read the C file at the pin before you
port a function; take every formula, order and message from it; cite
`file:function:lines`. Keep the order of every random draw, the integer
widths and the format strings. Port the function's upstream test when one
exists. Do not improve what you port: a divergence is an issue first (RULES
27).

## Ending a task

1. CI's checks pass: `cargo fmt --check`, `cargo clippy --workspace
   --all-targets -- -D warnings`, `cargo test --workspace`, and the task's
   own check against the oracle (`cargo run -p angband-parity -- check
   ...`), run on the merged result;
2. the handover note, a new file in `docs/handover/` (RULES 5b), says what
   was done, what was found, what is left (each item an issue) and anything
   the owner has to decide;
3. the task file has `pr: <number>`;
4. the PR says what changed, how it was checked (the command and its result)
   and what was not checked, a section *For the reviewer* says where to look,
   and it ends with `Closes #N`;
5. when CI is green on the exact head, merge within the owner’s authorized
   PR, queue, or milestone scope (RULES 1a). Continue in dependency order.
   The review covers the milestone after its implementation PRs are merged.

## Ending a milestone

Once all implementation PRs have merged into `main`, run the whole gate, run
`python3 scripts/backlog.py sync --write`, write
`docs/reviews/M<n>-report.md` (the tasks and what each verified, what was not
checked, the open questions, the re-estimate), break the next milestone's
packages into tasks (backlog/README.md), and open the pinned review PR
`main` → `reviewed` with the prompt of `docs/templates/review-prompt.md`.
**Then stop.** Do not start the next milestone: it starts when the owner has
merged the review.

## Models

This repository is **model agnostic**: nothing in it depends on which model
writes the code, and the engine uses no model. **The owner chooses the
reviewer** of each milestone (RULES 6): a session does not pick one and never
reviews its own work in its own context. The exit task writes the review
prompt, pinned to an exact commit, and posts it on the review PR; the owner
names the reviewer (the owner, or a model of another family from the one
that wrote most of the milestone), and the session may then launch that
reviewer with the prompt and nothing else from its context. The reviewer
posts its review on the PR itself, as a conversation comment.

## Where things are

| Path | What |
| --- | --- |
| `README.md` | The front door: what this is and where to read next |
| `PLAN.md` | The milestones, the gates, the method; the state of each milestone |
| `RULES.md` | The rules of every session |
| `backlog/` | Every task and package as a file; `INDEX.md` (generated), `not-ported.txt` |
| `scripts/backlog.py` | Keeps the backlog, the issues and the index in step |
| `docs/GOALS.md`, `docs/SPEC.md` | What we build and the owner's decisions; the contract |
| `docs/ARCHITECTURE.md`, `docs/MODULES.md` | The design and the module map (generated) |
| `docs/SOURCES.md`, `docs/PROVENANCE.md`, `pins.json` | The related projects and their pins; what was copied from where |
| `docs/TRACE-CONTRACT.md`, `docs/VECTORS.md`, `docs/PARITY.md`, `docs/DIVERGENCES.md`, `docs/DEFECTS.md` | The transcript's format (T1.2), the vector formats (T1.6), how to read coverage (T1.24), the declared differences (RULES 27), the register of upstream defects a divergence needs first |
| `docs/handover/`, `docs/reviews/`, `docs/templates/` | One note per task; the milestone reports and the posted reviews; the templates |
| `angband/` | The engine crate: `src/{list,types,base,data,cave,gen,obj,mon,player,rules,game,ui,headless}`, `tests/common` (the ported test framework), `tests/upstream` (the ported suites) |
| `parity/` | `angband-parity`: the loaders, the digests, the `parity` binary and the checks; `parity/reference/` is what the oracle captured |
| `frontends/` | `headless` (the first frontend, M9), `tools` (the spoiler and dump binaries), `gcu` (the terminal, M10), `sdl2` (M12) |
| `engine/` | The oracle: `angband/` (upstream, byte for byte, never edited), `UPSTREAM`, `patches/`, `frontend/` (the headless driver), the build and its tests |
| `harness/` | `build.sh`, `run.sh`, `suite.sh`, `diff`, `identity.sh`, the suites and the references |
| `ci/`, `rust-toolchain.toml` | The CI container and the one toolchain every build and every reference uses |
| `scripts/` | `backlog.py`, `setup.sh`, `check-types.py`, `gen-stubs.py`, `count-stubs.py`, `check-draw-order.py`, `refresh-sources.py`, `run-upstream-tests.sh` |

## Local machine notes

Heavy runs take `flock /tmp/angband-validation.lock`, like the owner's other
Angband work (RULES 17). The engine tree, the oracle's build and the suites
are built in CI's container (`ci/run.sh`) so that every reference is one
compiler's (GOALS D4). The related repositories (borg-reborn-rs, borg-rs,
neo-angband-tracker, borg-zoo, the cemeteries) may have checkouts in sibling
directories or in `vendor/`: read them, never write to them (RULES 7).
