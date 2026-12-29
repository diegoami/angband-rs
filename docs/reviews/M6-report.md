# M6 gate audit

The stock character replay and extended monster spoiler match their pinned C captures. The M6 call-path gate remains open. This report records the two completed output comparisons and the call-path audit on verified main [`6580f3ef`](https://github.com/diegoami/angband-rs/commit/6580f3efe8b4113a0e79ca035b29781f8fac9030). [Main push CI 52499475412](https://github.com/diegoami/angband-rs/actions/runs/52499475412)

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

The stock C rerun used the pinned test sources after normal initialization, with a scratch user directory. All 76 cases in the 14 named suites passed. The Rust evidence column identifies the scope actually executed.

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
| `player/digging` | 1/1 | Equipment preview and resource invariants in `upstream_player_calcs`. The live dig command and equipment restoration remain under [#111](https://github.com/diegoami/angband-rs/issues/111). |
| `player/history` | 1/1 | Seeded chart order, artifact ledger and note cases in `player_history`. |
| `player/timed` | 14/14 | Upstream timer and resistance transitions, including live hook effects, in `upstream_player_timed`. |
| `player/util` | 2/2 | The precise resource cases and turn transitions in `upstream_player_util`. |
| `game/status` | 8/8 | Visibility, memory and trap labels and colours in `upstream_game_status`. |

The six-file cave directory matches the frozen oracle and includes all ten `vec-path` search cases and the seven `run-east` observations. The latter uses a fixture movement callback for its empty floor. It exercises Rust running decisions, player energy, and continuation. Live movement and command dispatch remain with [#111](https://github.com/diegoami/angband-rs/issues/111).

## Call paths

The broad M6 audit starts at the cumulative claimed C functions through M6. The smaller traces cover the vector entry points, stock birth acceptance, normal level entry, and the extended spoiler. The static walk follows alternate branches and does not resolve every indirect call. A claim records implementation ownership. Reachable Rust placeholders are counted separately.

| Trace | Entries | Reachable | Claimed | Declared exclusions | Unclaimed | Reachable Rust placeholders |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Broad M6 audit | 3,278 | 3,407 | 3,261 | 23 | 123 | 171 |
| Seven numeric and synthetic vector entry points | 7 | 443 | 437 | 6 | 0 | 0 |
| Stock birth acceptance and extended monster spoiler | 2 | 676 | 670 | 6 | 0 | 7 |
| Normal level entry | 1 | 393 | 387 | 6 | 0 | 0 |
| Extended monster spoiler | 1 | 237 | 232 | 5 | 0 | 0 |

```sh
python3 scripts/backlog.py path --milestone M6 --engine-root engine/angband --verbose
python3 scripts/backlog.py path --milestone M6 --engine-root engine/angband \
  --entry player_generate,calc_bonuses,get_mon_num,pick_and_place_monster,monster_desc,lore_append_flavor,find_path --verbose
python3 scripts/backlog.py path --milestone M6 --engine-root engine/angband \
  --entry do_cmd_accept_character,spoil_mon_info --verbose
python3 scripts/backlog.py path --milestone M6 --engine-root engine/angband \
  --entry on_new_level --verbose
python3 scripts/backlog.py path --milestone M6 --engine-root engine/angband \
  --entry spoil_mon_info --verbose
```

The broad trace includes stock store initialization, combat, command dispatch, saves and frontends. The repository excludes `run_step` from the default trace through M8 because its full movement command belongs to M9. The original audit lifted that skip for a separate diagnostic and reported 75 unclaimed functions and 57 placeholders. The frozen cave replay tests running through the empty-floor callback. [Initial M6 inventory](M6-path-inventory.md)

The focused `store_reset` trace passes at [`393f12d80f9d`](https://github.com/diegoami/angband-rs/commit/393f12d80f9d1b92046b4b32e772eff092b886de). It reaches 257 C functions with 252 claims, five declarations, and no unclaimed functions or Rust placeholders. The broad rerun at that commit still has 188 unclaimed C functions and 245 reachable Rust placeholders. [Stock-reset merge CI](https://github.com/diegoami/angband-rs/actions/runs/52394224440)

The normal command insertion and gameplay prompt merges reduced the focused level-entry path to one unclaimed call and one Rust placeholder, `spell_by_index`. On the verified prompt merge `4c756b9d`, the broad audit reports 127 unclaimed C calls and 178 reachable Rust placeholders. The focused spoiler trace still passes. The full stock and spoiler tests also passed locally again on verified spell-query main `6580f3ef`, including all 495 birth snapshots, all 990 terminal snapshots, and both CLI boundaries. [Prompt push CI](https://github.com/diegoami/angband-rs/actions/runs/52496185399) · [Command insertion push CI](https://github.com/diegoami/angband-rs/actions/runs/52493331185)

The normal spell queries resolved the remaining level-entry call. On their verified merge, both level entry and the extended spoiler have zero unclaimed calls and zero reachable Rust placeholders. The broad M6 audit reports 123 unclaimed calls and 171 placeholders. It records 119 unclaimed calls and 171 placeholders after the verified target-hit merge `608e5a41`. [Spell query PR](https://github.com/diegoami/angband-rs/pull/1085) · [Spell query push CI](https://github.com/diegoami/angband-rs/actions/runs/52499475412) · [Target-hit push CI](https://github.com/diegoami/angband-rs/actions/runs/52500852919)

The ledger now assigns `object_learn_on_use` to P9.3, which owns its live `cmd-obj.c` consumers. The closed calculation task's test fixture sets awareness while preparing its inventory. The remaining object-use learning function stays visible as a placeholder in the M6 trace. [Object commands #111](https://github.com/diegoami/angband-rs/issues/111) · [Calculation task #703](https://github.com/diegoami/angband-rs/issues/703)

## Implementation merges

| Work | Pull request | Main push CI |
| --- | --- | --- |
| Birth | [#839](https://github.com/diegoami/angband-rs/pull/839) | [52343401944](https://github.com/diegoami/angband-rs/actions/runs/52343401944) |
| Utilities and experience | [#840](https://github.com/diegoami/angband-rs/pull/840) | [52344849235](https://github.com/diegoami/angband-rs/actions/runs/52344849235) |
| History | [#843](https://github.com/diegoami/angband-rs/pull/843) | [52349085380](https://github.com/diegoami/angband-rs/actions/runs/52349085380) |
| Quests | [#844](https://github.com/diegoami/angband-rs/pull/844) | [52350483252](https://github.com/diegoami/angband-rs/actions/runs/52350483252) |
| Pathfinding and cave replay | [#845](https://github.com/diegoami/angband-rs/pull/845) | [52351533414](https://github.com/diegoami/angband-rs/actions/runs/52351533414) |
| Stock terminal replay | [#1027](https://github.com/diegoami/angband-rs/pull/1027) | [52471159703](https://github.com/diegoami/angband-rs/actions/runs/52471159703) |
| Extended C monster spoiler manifest | [#958](https://github.com/diegoami/angband-rs/pull/958) | [52488769630](https://github.com/diegoami/angband-rs/actions/runs/52488769630) |
| Ordinary extended monster spoiler | [#1069](https://github.com/diegoami/angband-rs/pull/1069) | [52490893142](https://github.com/diegoami/angband-rs/actions/runs/52490893142) |

## Milestone state

All eleven M7 tasks are already filed. M6 stays in progress while the broad call-path gate and milestone acceptance remain open. [M6 exit #712](https://github.com/diegoami/angband-rs/issues/712) · [M7 backlog](../../backlog/INDEX.md#m7-the-dungeon-generates)
