# Provenance

*What was copied from where, once: copied code is ours from then on (GOALS
D5, RULES 16). A task that copies records it here in its own PR; this file is
append-only. A pin of a source is in [pins.json](../pins.json).*

## At M0 (2026-12-14)

| What | From | Licence | Notes |
| --- | --- | --- | --- |
| `LICENSE` | borg-reborn-rs `LICENSE` (diegoami/borg-reborn-rs at `5adfae905`), itself GPLv2 | GPLv2 | The family's licence (GOALS D14) |
| The repository conventions: `AGENTS.md`, `RULES.md`, `PLAN.md`, the handover notes (one file per task), the review prompt, the milestone review PR `main` → `reviewed`, the rules' numbering | borg-reborn-rs `AGENTS.md`, `RULES.md`, `PLAN.md`, `docs/handover/README.md` | GPLv2 | Rewritten for this repository; the method and several sentences are theirs |
| `RULES.md` 17 (the shared lock), the models policy | borg-reborn-rs `RULES.md`; the owner's `~/.config/opencode/AGENTS.md` | — | The owner's machine conventions |
| The structure of `pins.json` and `scripts/setup.sh`'s contract | borg-reborn-rs `pins.json`, `scripts/setup.sh` | GPLv2 | |
| `docs/GOALS.md`'s shape (the question, the recommendation, the principles, the owner decisions) | borg-reborn-rs `docs/GOALS.md` | GPLv2 | |

## Planned copies (the task records the commit it copied)

| What | From | Task |
| --- | --- | --- |
| `engine/angband/`: upstream Angband at the pin, byte for byte | angband/angband `c14fa18b` (GPLv2 or the Angband licence; Ben Harrison, James E. Wilson, Robert A. Koeneke and the Angband contributors) | T1.1 |
| The patch series 01 to 07 (frontend registration, turn callback, seeding, fixed date, message log, key log, command boundary) | borg-reborn-rs `engine/patches/` | T1.2 |
| The headless frontend | borg-reborn-rs `engine/frontend/main-borgh.c` | T1.3 |
| The harness scripts (`build.sh`, `run.sh`, `suite.sh`, `identity.sh`, `arg-order.sh`) | borg-reborn-rs `harness/` | T1.4 |
| The CI container (`ci/Dockerfile`, `check-toolchain.sh`, `run.sh`, `gha-shell.sh`, the `ci-container` action) | borg-reborn-rs `ci/`, `.github/actions/` | T1.5 |
| The constructed worlds and their maker | borg-reborn-rs `harness/worlds/`, `scripts/make-world.py` | T1.8 |
| The sources refresher | borg-reborn-rs `scripts/refresh-sources.py` | T2.0 |
| `borg-core/`, borg-rs's decision core vendored at a pin, and its vendor script | diegoami/borg-rs through borg-reborn-rs `borg-core/`, `scripts/borg-core-vendor.py` | P10.2 |

## At M1

| What | From | Licence | Notes |
| --- | --- | --- | --- |
| `engine/UPSTREAM`, `engine/apply-patches.sh`, `engine/CMakeLists.txt`, `engine/sources.cmake`, `engine/tests/test_engine.py`, `scripts/setup.sh` | borg-reborn-rs at `5adfae90569b0194e9d7deb7383441fabf2bef6a` | GPLv2 | T1.1: adapted to a Borg-free oracle and this repository's pins; the engine itself came from `git archive` of the upstream pin |
| `engine/patches/01-frontend-registration.patch` through `07-command-boundary.patch` | borg-reborn-rs at `5adfae90569b0194e9d7deb7383441fabf2bef6a`; their headers identify the borg-rs origins | GPLv2 or the Angband licence, as upstream | T1.2: exact byte copies, verified by SHA-256 |
| The oracle frontend's inherited driver/virtual-terminal/synthetic-start code (`main-oracle.*`, `main-borgh.h`, `synthetic-build.*`, `11-synthetic-start.patch`) | borg-reborn-rs `engine/frontend/main-borgh.*`, `synthetic-build.*` and `engine/patches/09-synthetic-start.patch` at `5adfae90569b0194e9d7deb7383441fabf2bef6a` | GPLv2 or the Angband licence, as upstream | T1.3: adapted to `-moracle`, scripted/reference replay and no Borg; the oracle command/case/run contract is documented in `engine/frontend/README.md` |
| The CI container (`ci/Dockerfile`, `check-toolchain.sh`, `run.sh`, `gha-shell.sh`, `image-tag.sh`, `README.md`) and `ci-container` composite action | borg-reborn-rs `ci/` and `.github/actions/ci-container/action.yml` at `5adfae90569b0194e9d7deb7383441fabf2bef6a` | GPLv2 | T1.5: adapted to angband-rs, its oracle and image names; unused bindgen, clang/MinGW and Borg-specific tooling removed |
| The harness build/run/suite/identity/argument-order scripts and the starting point for `harness/diff` | borg-reborn-rs `harness/` at `5adfae90569b0194e9d7deb7383441fabf2bef6a` | GPLv2 | T1.4: rewritten around the Borg-free oracle case contract, complete observation logs and first-draw diagnostics; no Borg profile/core machinery retained |
| `engine/upstream-tests.cmake`'s unit-test inventory and object-library/runner arrangement | the pinned `engine/angband/CMakeLists.txt`, `src/tests/run-tests` and `run-tests` | GPLv2 or the Angband licence, as upstream | T1.32: adapted to the wrapper's patched copy and explicit Borg-free source list; upstream sources are unchanged |

## At M2

| What | From | Licence | Notes |
| --- | --- | --- | --- |
| `scripts/refresh-sources.py` and its synthetic-repository test approach | borg-reborn-rs `scripts/refresh-sources.py`, `scripts/tests/test_refresh_sources.py` at `5adfae90569b0194e9d7deb7383441fabf2bef6a` (refresher last changed there in `95c28592743a0fd3c5abbdf85a35ec961d625950`) | GPLv2 | T2.0: retained branch-aware source resolution, reporting and atomic pin updates; removed Borg death-index/reference-copy machinery, added recording watches, engine-move cost and a hard engine-pin guard |

## At #225 (2026-12-17)

| What | From | Licence | Notes |
| --- | --- | --- | --- |
| `harness/suites/smoke`, `harness/suites/cases/smoke/*.case` and `*.keys`, and the eight `harness/reference/smoke/*/` references | The key streams, seeds, identities, stop turns, synthetic starts and option sets of Parametrized-Borg's (borg-reborn-rs's) `harness/reference/smoke-borg-rs` and `smoke-borg-rs-defaults` at the engine pin `c14fa18b`, as read at `5adfae90569b0194e9d7deb7383441fabf2bef6a` | GPLv2 | T1.8 copied the key streams once and recorded every reference with this repository's oracle (`harness/reference/smoke/*/REFERENCE`). **#225 (2026-12-17): this corpus is canonical here.** Parametrized-Borg is historical provenance only (`pins.json`: `historical`): no build, test, setup, CI, parity or runtime command reads it, and the pin's later commit `edf654a36b09` (which changed all eight of its own smoke groups, T2.0) is never consulted. A future `full` reference is imported once into canonical angband-rs data, with its exact provenance recorded here, and is never read from there |

## Copyright

Angband is the work of Ben Harrison, James E. Wilson, Robert A. Koeneke and
the Angband contributors, under the GNU General Public License version 2 or
the Angband licence. Every file of `engine/angband/` keeps its header. The
Rust port is a derivative work under the same terms; the crate's root
(`angband/src/lib.rs`) carries the notice, and each module cites the C file it
ports.
