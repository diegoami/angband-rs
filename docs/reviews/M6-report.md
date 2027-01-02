# M6 exit report: monsters and the character

The M6 exit criterion in [PLAN](../../PLAN.md) holds on `main` [`77c59b3f`](https://github.com/diegoami/angband-rs/commit/77c59b3fc522fd840e2df603a73c546f9db854c3), with one exception the owner approved: savefile loading waits for M9. The independent review of `16563df0` is [recorded here](M6-REVIEW-MiniMax-M4.md). Promotion is pending.

## The gate

Run on `77c59b3f` in a cloud container, not the CI container. [CI on the same commit](https://github.com/diegoami/angband-rs/actions/runs/53244077584) passed all six jobs, including the oracle job, which builds the pinned C and runs every upstream test.

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo test --workspace` | 895 passed, 0 failed, 0 ignored |
| `python3 -m unittest discover -s scripts/tests -p 'test_*.py'` | pass |
| `python3 scripts/check-types.py`, `check-draw-order.py` | pass |
| `python3 scripts/backlog.py check`, `cnames`, `coverage` (with `--engine-root engine/angband`), `pins` | pass |
| `python3 scripts/backlog.py path --milestone M6 --engine-root engine/angband` | pass: 0 unclaimed, 1 deferred |

The vectors were compared with the committed C references. Four numeric character vectors carry the pinned GCC 13.3.0 build identity. The birth, terminal and lore captures cited below used GCC 14.2.0 and lack `REFERENCE` records. The projection and summoning captures lack an identified build. The [pinned CI re-capture](https://github.com/diegoami/angband-rs/actions/runs/53298278607) ran each of the 11 fixture recipes twice on GCC 13.3.0 and reproduced the committed bytes. The [headless](../../frontends/headless/tests/fixtures/REFERENCE) and [parity](../../parity/tests/fixtures/REFERENCE) receipts record the build and fixture digests.

## The exit criterion

| Requirement | Evidence |
| --- | --- |
| Every race and class at five seeds is born identical (`dump-player`) | `stock_birth`: every birth dump and every terminal dump matches the pinned C bytes |
| The lore spoiler is byte-identical | `extended_monster_spoiler` matches the committed C manifest |
| Description, state, monster-making and path vectors are identical | `cargo test`: see *Vectors and suites* |
| The named upstream suites are ported | 13 complete suites. The equipment-preview check covers part of `player/digging`; see *Vectors and suites*. |
| The M7 tasks are filed | 11 open tasks, T7.0 to T7.10 |

## Character birth and monster lore

- The T6.10 birth comparison covers 495 profiles across five seeds, 11 races, and nine classes. It matches numeric state, outfit, the HP progression, spells, known gear, and RNG checkpoints. A separate randart case and six control snapshots cover the in-memory generator, point buy, rerolls, previous stats, and quickstart. The C and Rust fixtures supply the same three controlled store draws. The stock reset now matches C at birth. The separate terminal replay exercises live startup and scripted setup. [Stock reset T6.78](../../backlog/tasks/M6/T6.78-stock-store-reset.md) · [Command queue #110](https://github.com/diegoami/angband-rs/issues/110) · [Headless driver #112](https://github.com/diegoami/angband-rs/issues/112) · [Birth UI #130](https://github.com/diegoami/angband-rs/issues/130)
- The Rust headless `dump-player` writer matches all 530 records of a synthetic snapshot emitted by the exact pinned C writer. That comparison covers field order, string escaping, flags, gear and upkeep indexes. The first terminal snapshot follows town generation and already contains the player's town coordinates. [Writer T6.76](../../backlog/tasks/M6/T6.76-player-dump.md) · [Level transition #93](https://github.com/diegoami/angband-rs/issues/93)
- The stock C headless driver produced 990 complete `dump-player` results in each of two runs. For seeds `1`, `17`, `101`, `2026`, and `65535`, each race/class menu combination ran in a fresh process with automatic replay birth, `-n -uM6Fixture`, `--no-borg-init-draw`, and fresh scratch output and user directories. The replay file contained `0 1 1b 0`. The setup script ran before any replay key was delivered. The script ran `dump-player`, `set-player level 5`, `give-object light:Lantern`, `dump-player`, and `quit`, in that order. Both runs used GCC 14.2.0 and produced identical per-dump SHA-256 digests. The UTF-8 manifest uses tab-separated `seed`, `race`, `class`, `level`, `rows`, and `sha256` columns in that order, with LF line endings and rows in increasing seed, zero-based menu index, and level order. Its SHA-256 is `d9a71ede5ec806bda2f4322e5e9ea8396bd77cd7b61b2d9a47e6e4307e8b898c`. The ordinary Rust headless replay matches all 990 rows by record count and complete JSONL byte digest. For each of the 495 fresh characters, it runs town preparation, level entry, and the pre-input display update, then captures the same character after the level-five and Lantern setup. Both boundaries also match the committed bytes through the CLI. [Terminal replay T6.163](../../backlog/tasks/M6/T6.163-stock-terminal-replay.md) · [C manifest](../../frontends/headless/tests/fixtures/stock-player-dumps.tsv)
- The Rust `dump-player-at-birth` command matches the pinned C writer at birth acceptance for all 495 fresh stock births, with real shop stock, across the five seeds and every race/class combination. Both C captures produced the same per-profile record counts and byte digests. The Rust suite compares each complete JSONL and also checks the command's stdout. The separate terminal replay includes initial town placement and the level-five script. [Stock birth T6.81](../../backlog/tasks/M6/T6.81-stock-birth-dump.md) · [Terminal C manifest T6.80](../../backlog/tasks/M6/T6.80-stock-player-dump-matrix.md)
- In a pinned C diagnostic at seed 17 for race and class zero, changing only the controlled store reset to the stock implementation changed the resulting gold from 146 to 137, flavor seed from 212059050 to 77865013, and the next `randint0(100000)` from 79223 to 36884. This identifies a material dependency in the full birth comparison. The stored fixture says `player-birth-controlled-store` to make its boundary explicit.
- The ordinary `angband-headless spoil-monsters GAMEDATA USER FILE` command initializes the stock character and writes the full extended lore through `spoil_mon_info` and `lore_description`. The complete UTF-8 output matches the C file byte for byte. The CLI test compares the file size and digest, the preamble, and all 623 race records against the committed manifest. It also checks the output error path. [Exporter T6.186](../../backlog/tasks/M6/T6.186-stock-monster-spoiler.md) · [C manifest](../../parity/tests/fixtures/extended-monster-spoiler.tsv)
- The pinned C `-mspoil -- -M monsters.txt` exporter, built with `USE_SPOIL`, produced the same 560,019-byte file in two fresh runs with GCC 14.2.0 and locale `C.UTF-8`. Both files had SHA-256 `862bd159f37b20d10479fa5f3a53a6034f54ac305d8f0f0de587aa300ea36ba9`.
- The previously deferred randart file output and object spoiler exports remain tracked separately. [#428](https://github.com/diegoami/angband-rs/issues/428) · [#431](https://github.com/diegoami/angband-rs/issues/431)

## Vectors and suites

`vec-state` matches 495 cases. `vec-monmake` matches 40 seeded placement cases with its drop policy disabled. Dedicated placement and deletion tests exercise drops and disguises with the normal generator. The 32 `vec-monutil` cases and 20 synthetic `vec-mondesc` cases also match, within the inputs and outputs recorded by the fixtures. [M6 capture recipes](../../parity/reference/character/README.md)

The earlier stock C rerun used the pinned test sources after normal initialization, with a scratch user directory. All 76 cases in the 14 named suites passed. The Rust evidence column identifies the scope actually executed.

| C suite | C cases | Rust evidence |
| --- | ---: | --- |
| `monster/monster` | 2/2 | Base and kin tests, plus placement and removal in `upstream_monster_monster`. |
| `monster/desc` | 7/7 | `monster_description_replay` covers all seven upstream cases and 928 calls with synthetic names. It checks the complete output buffer, including the terminator and untouched bytes. [`T6.75`](../../backlog/tasks/M6/T6.75-monster-description-replay.md) |
| `player/birth` | 1/1 | The upstream level and catalogue assertions plus the controlled matrix in `player_birth`. |
| `player/pathfind` | 1/1 | `upstream_player_pathfind`. |
| `player/playerstat` | 2/2 | Stat and resource boundaries in `upstream_player_playerstat`. |
| `player/calc-inventory` | 9/9 | All nine cases in `upstream_player_calcs`. |
| `player/combine-pack` | 4/4 | `upstream_player_gear`. |
| `player/inven-carry-num` | 10/10 | `upstream_player_gear`. |
| `player/inven-wield` | 14/14 | `upstream_player_gear`. |
| `player/digging` | 1/1 | Equipment preview and resource invariants in `upstream_player_calcs`. Matching the `find_path` portion is tracked in [#1655](https://github.com/diegoami/angband-rs/issues/1655). The command-queue tunnel case remains under [#111](https://github.com/diegoami/angband-rs/issues/111). |
| `player/history` | 1/1 | Seeded chart order, artifact ledger and note cases in `player_history`. |
| `player/timed` | 14/14 | Upstream timer and resistance transitions, including live hook effects, in `upstream_player_timed`. |
| `player/util` | 2/2 | The precise resource cases and turn transitions in `upstream_player_util`. |
| `game/status` | 8/8 | Visibility, memory and trap labels and colours in `upstream_game_status`. |

The six-file cave directory matches the frozen oracle and includes all ten `vec-path` search cases and the seven `run-east` observations. The latter uses a fixture movement callback for its empty floor. It exercises Rust running decisions, player energy, and continuation. Live movement and command dispatch remain with [#111](https://github.com/diegoami/angband-rs/issues/111).

## Call paths

| Trace | Entries | Reachable | Claimed | Declared not ported | Unclaimed in scope | Reachable Rust placeholders |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Broad M6 audit | 3,622 | 3,627 | 3,603 | 23 | 0 | 1 (deferred) |
| Seven vector entry points | 7 | 443 | 437 | 6 | 0 | 0 |
| Stock birth acceptance and extended monster spoiler | 2 | 676 | 670 | 6 | 0 | 0 |
| Normal level entry | 1 | 393 | 387 | 6 | 0 | 0 |
| Extended monster spoiler | 1 | 237 | 232 | 5 | 0 | 0 |
| Stock store reset | 1 | 257 | 252 | 5 | 0 | 0 |

The [initial inventory](M6-path-inventory.md) and the earlier audit recorded 123 unclaimed functions and 171 placeholders.

The one deferral is `savefile.c:savefile_load`. On 2027-01-02 the owner deferred it to M9, whose package P9.8 ports the 13 block loaders it calls. The audit accepts this for M6 to M8 and fails on it again at M9 ([T6.475](../../backlog/tasks/M6/T6.475-load-deferral.md)).

The path audit follows names in the C. It excludes 42 named functions at M6, including `effect_do` and `handle_stuff` through M7. These skips are separate from the 23 declared not-ported functions in the broad trace. The graph does not traverse the `effects[]` dispatch table. The 24 claimed handlers are named entries and the other 88 handlers are outside the audit. The zero above applies to the traced functions. Behavioral parity requires the separate vector and replay checks.

## What was not checked, and known gaps

- **Most effects do nothing.** `effect_do` in `rules/effects.rs` has handlers for 24 of the C's 112 handlers and passes over the rest without an error. Potions, scrolls and spells that use another code have no effect. The audit cannot see this. It needs an issue against the milestone that owns the remaining handlers.
- **Timed effect runner.** It does not resolve named dice bases, which `effect_do` now does.
- **Code nothing calls yet.** Window settings from preferences, renderer appearances (the appearance names are not loaded from the game data, so every name is unknown) and `sanitize_player_loc`.
- **Checked by reading the C only.** The handler registrations, the application of window settings, and the renderer preference directive were not run against the C.
- **Choices in the port.** Seasonal monsters are never summoned. The trap hit treats every grid as on the panel.
- **Packages of M8.** The projection and summoning code was brought into M6 by the owner's decision. The M8 package files do not yet say what is already done.
- **Review depth.** The projection handlers were written by parallel agents and checked by their C comparisons and CI, not read line by line by the session that merged them.
- **CI** checks the M5 path audit, not the M6 one.

## Open questions for the owner

| Question | Where |
| --- | --- |
| Removing a trap from the middle of a stack loops forever, as in C (defect 7) | [#1034](https://github.com/diegoami/angband-rs/issues/1034) |
| The player relocation can loop forever, as in C (defect 8) | [#1204](https://github.com/diegoami/angband-rs/issues/1204) |
| A narrow saved history record can set flags (defect 9) | [#1457](https://github.com/diegoami/angband-rs/issues/1457) |
| A blocked randart data file crashes the C (defect 10) | [#1548](https://github.com/diegoami/angband-rs/issues/1548) |
| Close the two M6 tracking issues now that the audit claims everything? | [#731](https://github.com/diegoami/angband-rs/issues/731) · [#737](https://github.com/diegoami/angband-rs/issues/737) |

Randart file output and the object spoiler exports stay deferred in [#428](https://github.com/diegoami/angband-rs/issues/428) and [#431](https://github.com/diegoami/angband-rs/issues/431).

## The tasks

472 task files, including this one. Their titles, pull requests and recorded kind of evidence are in [M6-task-evidence.md](M6-task-evidence.md). By `verified_by`: 203 vector, 212 self-check, the rest data dumps, spoilers, upstream tests or combinations. A self-check is weaker evidence than a comparison with the C.

## Estimate

M6 was planned as 20 tasks and 42 lane-days. It took 472 tasks whose own estimates add up to 77 days and 680 hours. Most of the growth is signature, type and call-path tasks that the package breakdown did not see. Expect the same at M7: its 11 tasks and 32 lane-days count the ports, not the prerequisites. No new figure is given for M7, because nothing measures that growth in advance.

## Changes to the plan and the architecture

- M8's projection and summoning code moved into M6 (owner decision).
- Savefile loading stays at M9 (owner decision).
- A command implementation may stay a placeholder while its milestone is later; the path audit names each one.


## Independent review follow-ups

The review prompt lists T6.358 among Claude's 40 tasks and omits T6.255.
The implementation commit authors give Claude T6.255 and the owner T6.358.
The corrected count for Claude remains 40.

| Finding | Follow-up |
| --- | --- |
| Earthquake redraw | [#1651](https://github.com/diegoami/angband-rs/issues/1651) |
| CI-build reference provenance | [#1650](https://github.com/diegoami/angband-rs/issues/1650) |
| Digging path and live command coverage | [#1655](https://github.com/diegoami/angband-rs/issues/1655), [#111](https://github.com/diegoami/angband-rs/issues/111) |
| Shape relocation before monster polymorph | [#1654](https://github.com/diegoami/angband-rs/issues/1654) |
| Realm messages and history bytes | [#1653](https://github.com/diegoami/angband-rs/issues/1653) |
| Nested effects and timed behavior | [#1658](https://github.com/diegoami/angband-rs/issues/1658) |
| Target state and timed updates after monster deletion | [#1656](https://github.com/diegoami/angband-rs/issues/1656) |
| Undefined C cases and other deferred differences | [#1657](https://github.com/diegoami/angband-rs/issues/1657), [#1659](https://github.com/diegoami/angband-rs/issues/1659) |
