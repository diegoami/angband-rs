# angband-rs

[Angband](https://angband.github.io/angband/), the roguelike, in Rust: a
**parity port**. The game is upstream Angband `c14fa18b` (4.2.6 plus master),
and the Rust engine is built to play the same game from the same seed and the
same keys, checked against the C at every step: the same random draws, the
same tables, the same levels, the same messages, saves and screens.

**Status: M0, the foundation** (2026-12-14). There is nothing to play yet:
this milestone settles the goals, the contract, the plan and the backlog. The
engine tree at the pin, the oracle's harness and the first Rust modules are
M1; a game that plays through to the end of a reference game is M9.

## What "the same game" is checked against

| Level | What is compared with the C | Milestone |
| --- | --- | --- |
| Vectors | a function's outputs on inputs captured from the C | every port task |
| Data | every static table after the data files are read | M3 |
| Cave | every predicate, the light, the view and the map of constructed chunks | M4 |
| Levels | every level of a matrix of seeds and depths, grid by grid | M7 |
| Transcripts | a whole game's state and messages at every command | M9 |
| Saves | a save written by one engine loads in the other | M9 |
| Frames | the terminal's buffers after every redraw | M10 |

The C engine is the oracle: upstream at the pin, byte for byte, never edited
([docs/SPEC.md](docs/SPEC.md)).

## Building

The repository is a Cargo workspace with the Rust toolchain of
[rust-toolchain.toml](rust-toolchain.toml) (the same one CI uses):

```sh
cargo build --workspace
cargo test --workspace
python3 scripts/backlog.py check       # the backlog is consistent
```

The engine crate has no dependencies. From M1 on, the oracle's build and the
suites need CMake, a C compiler and Python 3, and run in CI's container
(`ci/run.sh`) so that every reference is one compiler's
([AGENTS.md](AGENTS.md), *Starting*).

## The layout

```
angband/     the engine crate (M1 lays out its modules; M2 to M10 fill them)
parity/      the checks against the oracle, and what the oracle captured
frontends/   the headless driver (M9), the terminal (M10), SDL2 (M12)
engine/      the oracle: upstream Angband at the pin, our observation patches, its headless driver
harness/     build, run, suite, diff: the scripts and the reference games
backlog/     every task and work package as a file; the source of the issues
docs/        goals, spec, architecture, sources, the handover notes, the reviews
```

## Read next

| If you want to | Read |
| --- | --- |
| know why it is built this way and what the owner decided | [docs/GOALS.md](docs/GOALS.md) |
| know exactly what "the same game" means | [docs/SPEC.md](docs/SPEC.md) |
| see the milestones, their gates and how sessions work in parallel | [PLAN.md](PLAN.md) |
| pick a task | [backlog/INDEX.md](backlog/INDEX.md) and [backlog/README.md](backlog/README.md) |
| understand the design | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| work on the repository as a session | [AGENTS.md](AGENTS.md), then [RULES.md](RULES.md) |
| see the related projects and their pins | [docs/SOURCES.md](docs/SOURCES.md), [pins.json](pins.json) |

The Rust Borgs of the family, [borg-rs](https://github.com/diegoami/borg-rs)
and [borg-reborn-rs](https://github.com/diegoami/borg-reborn-rs), play the C
engine today; from M11 on borg-core plays this one, and their recorded games
are the transcripts this port is checked against.

## Licence

Licensed under GPLv2 (see [LICENSE](LICENSE)), like borg-rs and
borg-reborn-rs. Angband itself is dual-licensed, GPLv2 or the Angband
licence, and is the work of Ben Harrison, James E. Wilson, Robert A. Koeneke
and the Angband contributors; its notices are kept
([docs/PROVENANCE.md](docs/PROVENANCE.md)).

Throwaway scope-gate regression; never merge.
