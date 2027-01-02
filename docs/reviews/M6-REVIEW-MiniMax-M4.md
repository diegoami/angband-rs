# M6 review: monsters and the character

**Reviewer:** MiniMax-M4 (`minimax-coding-plan/MiniMax-M4#Code Mode`) in OpenCode, named by the owner by launching this session with the prompt as posted on this PR (no other record of the naming is on the PR). **Pinned commit:** `16563df0d3945d5b258fbc0267a60b53f5a0c304`. **Head at review time:** the same commit; every finding is against it. The prompt records 40 of 472 tasks as Claude in Claude Code and 432 as unrecorded; this reviewer is not of the Claude family, the only one recorded. This is a list of findings, not an approval or a request for changes; acceptance is the owner's (RULES 1a, 6).

## Verdict

The exit criterion holds on the evidence I could reproduce, with two qualifications on the evidence itself (B1, B2) and one bug in ported code (A1). Nothing I found contradicts a claim of the report, and the report's own list of what was not checked is accurate as far as I could test it. The path audit's "0 unclaimed" is true for what it audits, which is narrower than the milestone's code (D3).

## What I ran

- `cargo test --workspace --no-fail-fast` on `16563df0` under the shared lock: 226 test binaries, **895 passed, 0 failed, 0 ignored**, the report's figure.
- `python3 scripts/backlog.py check` (778 tasks, 72 packages), `cnames --engine-root engine/angband` (0), `pins` (c14fa18b), `path --milestone M6 --engine-root engine/angband` (3,627 reachable, 3,603 claimed, 23 declared not ported, 0 unclaimed, 1 deferred), `check-draw-order.py` (19 multi-draw argument lists), `check-types.py`.
- Eight line-by-line comparisons of the C beside the Rust over `rules/effects.rs`, `rules/project/*`, `rules/handler_*.rs`, `mon/*` and `player/*`, about 42,000 lines of Rust. I re-read every finding they returned against both sources; what did not hold is not listed below.
- I did not build the oracle or re-capture any reference.

## A. A bug in ported code

**A1. The earthquake sets the mana redraw bit instead of the health bar's.** `angband/src/rules/handler_attack.rs:781` declares `const PR_HEALTH: u32 = 0x0000_0080`, which is the C's `PR_MANA` (`player-calcs.h:58`); the C's `PR_HEALTH` is `0x200` (`player-calcs.h:60`). The handler's "Update the health bar" line (`handler_attack.rs:1395`; C `effect-handler-attack.c:1606`) therefore sets `0x80`. Every other module uses `0x200` (`mon/util.rs:80`, `mon/make.rs:62`, `rules/project/mon.rs:57`, `rules/handler_general.rs:1141`), and T6.440's handover note says `PR_HEALTH` was intended. Reachable: `lib/gamedata/trap.txt:484` (`effect:EARTHQUAKE:NONE:5`) through `hit_trap`, `effect_do`, the handler. Nothing catches it: `trap-effects.tsv` has no earthquake row, `hit_trap.rs` zeroes `upkeep.redraw` but does not compare it, and upstream's `effects/earthquake.c` is not ported. Effect: `redraw_stuff` signals `EVENT_MANA` instead of `EVENT_MONSTERHEALTH`, and the terminal build would leave the health bar stale after an earthquake. One constant.

## B. The evidence for the exit criterion

**B1. The references the exit criterion is judged against were recorded outside the declared build identity, and carry no record of the build they came from.** GOALS D4: every reference is recorded in the pinned CI container (GCC 13.3.0). RULES 18: each reference has a `REFERENCE` naming the build. The four numeric vectors are right: their build block names `cc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0`, `arg_order rtl` and the binary's SHA-256. The birth and terminal manifests, the T6.10 birth fixture and the lore spoiler were not: the report says "Both runs used GCC 14.2.0" and that the gate "ran in a cloud container, not the CI container"; T6.80's note says "Use the pinned C build with GCC 14.2.0"; T6.10's says "the local GCC 14.2.0 build". The projection and summoning fixtures (`parity/tests/fixtures/project-*.tsv`, `summoning.tsv`) name no build at all. None of these TSV fixtures has a `REFERENCE`, and the capture scripts run the oracle binary directly, so `harness/run.sh`'s compiler check does not apply. The practical risk is low (GCC 13 and 14 both evaluate arguments right to left on x86-64, and the only compiler-dependent behaviour registered so far, defect 9, is in savefile loading), but the references cannot be reproduced under the declared identity and the gate table does not flag the deviation. Either re-record them in the CI container, where the capture scripts already run, or record the owner's acceptance with that reason.

**B2. `player/digging` is not ported; "14 of 14" overstates.** The upstream suite has one case (`src/tests/player/digging.c:test_autoswap_side_effects`): tunnel through `cmdq_execute`, then `find_path`, asserting `chp`, `chp_frac`, `csp` and `csp_frac` unchanged. The Rust test that stands for it (`angband/tests/upstream/player_calcs.rs:188`) calls `calc_bonuses`, `calc_digging_chances` and `player_best_digger` directly; it never calls `find_path` or the tunnel command. The `find_path` half is ported in M6 (`player/path.rs`) and could be covered now; the command half waits for #111. The report's table says as much; the criterion line and the prompt's "14 of 14" do not. The other thirteen suites' case counts match the C's, and `player/pathfind` is a faithful port.

## C. Latent differences that will bite a later milestone

**C1. The shape-relocation hook has no implementation.** `ShapeRelocation` (`mon/util.rs:183`) is a closure threaded through `MonsterTransition` and `EffectRuntime`, and every construction site passes one that panics (`mon/util.rs:330, 585, 2643, 2987, 3806`, `mon/timed.rs:649`, `cave/trap.rs:863`, `player/attack.rs:257, 1516`, and the tests). `monster_change_shape` and `monster_revert_shape` call it (`mon/util.rs:468, 491`) when the new race cannot occupy the monster's grid; the C teleports the monster (`mon-util.c:1716-1720`). Not reachable in M6, since nothing sets `MON_TMD_CHANGED` outside the `MON_POLY` projection handler, which has no production caller. The first blocked revert after polymorph lands in M8 will panic. Not in the report.

**C2. `calc_spells` joins realm nouns with ", " where the C uses " or " before the last.** `player/calcs.rs:1374-1387` against `player-calcs.c:1447-1453`; the Rust's own twin `player_can_study` (`player/util.rs:3073-3086`) does it right. Message text is state. Unreachable at the pin: every casting class in `class.txt` has one realm.

**C3. `choose_history` is not byte-exact.** `player/birth.rs:907-909` stores `history.to_string_lossy()`, so every byte that is not valid UTF-8 becomes U+FFFD; the C's `string_make` copies bytes (`z-virt.c:73-90`). The name path beside it is byte-exact (`my_strcpy`). The history is dumped and saved, so a history typed with a non-UTF-8 byte, which the oracle's key stream can send, dumps differently. `parity/tests/fixtures/queued-birth-text-choices.tsv` has a byte-name case and no byte-history case.

**C4. `effect_do` has no `EF_RANDOM` or `EF_SELECT` arm.** A chain whose chosen sub-effect is itself `RANDOM` or `SELECT` leaves `completed` unchanged (`rules/effects.rs:902-1054`); the C's handlers return true (`effect-handler-general.c:493-496, 3614-3617`), and the second copy of the loop (`player/timed.rs:276`) does too. No nested `RANDOM` or `SELECT` exists in the pinned data.

**C5. Deleting a monster resets the whole target, and a commanded monster's deletion skips `handle_stuff`.** `mon/make.rs:2313-2315, 2461-2463, 2637` assign `Target::default()`, clearing `fixed` and `old`; the C calls `target_set_monster(NULL)`, which with a fixed target keeps `set`, `grid`, `fixed` and `old_target` (`target.c:152-174`; the Rust's own port of that function has the branch at `rules/target.rs:102-105`). And the `CommandExpiry` hook makes `handle_stuff` a no-op (`mon/make.rs:2166-2199`, with the stale comment "leaves updates queued for T6.13/T6.14", both merged) where the C's `player_set_timed` ends with `handle_stuff(p)` (`player-timed.c:909`). The first needs `target_fix` (M9's thrown items and missiles), the second `MON_TMD_COMMAND` (the `COMMAND` effect, not among the 24 handlers).

**C6. Four places where the C is undefined and the Rust picks a defined behaviour without a DEFECTS entry.**
- `project_m` reads `mon->grid` and `mon->race` after the monster was deleted (`project-mon.c:1499-1506`); the Rust substitutes `(0,0)` and `None` (`rules/project/mon.rs:1414-1418`), so the `EVENT_MAP` coordinates differ. The oracle registers no handler for that event.
- The earthquake's blast map is read one past `map[32][32]` at `r = 15` (`effect-handler-attack.c:1390, 1504-1505`); the Rust bounds-checks (`rules/handler_attack.rs:959, 1118, 1181-1184`). No pinned effect has radius 15; the largest is 13.
- `monster_carry` "always returns true" in the C (`mon-util.c:1362-1394`) and writes `player->cave->objects[obj->oidx]` unchecked; the Rust returns false, and the caller drops the object, when the remembered array is short (`mon/util.rs:1406-1418`).
- `update_smart_learn` dereferences `mon` in the C (`mon-util.c:806-812`); the Rust returns early (`mon/util.rs:2327-2333`).

None is reachable with the pinned data. RULES 27 wants a defect entry before a difference from the C, and these are differences in undefined corners.

**C7. Asserts kept where the oracle's Release build plays on.** `mon_inc_timed` keeps the C's `assert(timer > 0)` as `assert!` (`mon/timed.rs:505, 121`); the oracle is built `Release`, so the C continues and bumps a new effect to `MON_INC_MIN_TURNS`, where the Rust aborts. It needs a monster targeting another monster and a dice that can roll 0. The timed runner panics on any effect code outside its five and on an invalid chain (`player/timed.rs:231, 277`) where the C prints "Bad effect passed to effect_do()" and returns false; the pinned `player_timed.txt` uses three codes.

**C8. Smaller latent differences.**
- `calc_inventory` needs a remembered record before splitting a stack into the quiver; the C always splits (`player/calcs.rs:1119-1133, 1150-1157` against `player-calcs.c:1085-1107, 1139-1144`).
- `player_inc_check` counts the acting monster only when its race is set (`player/timed.rs:566-571` against `player-timed.c:943-945`).
- `buy_stat` at 18 returns 0 for the event payload where the C reads one past `birth_stat_costs` (`player/birth.rs:624` against `player-birth.c:741-748`).
- `make_ranged_shot` without a launcher returns before rolling the hit (`player/attack.rs:1715-1721` against `player-attack.c:1229-1241`); `do_cmd_fire` is a stub.
- A shapechanged blow with `num_blows == 0` keeps "hit" where the C takes the first blow's name (`player/attack.rs:2126-2150` against `player-attack.c:830-838`); no shape at the pin has none.
- `py_attack_real` loops over the whole slot table instead of the player's body (`player/attack.rs:1989-1990` against `player-attack.c:789`); harmless because `slot_object` clamps.

**C9. Citations in `rules/project/feat.rs` are off by 2 to 5 lines** for nine of the ten handlers: `LIGHT_WEAK` is cited as 54-72 and defined at `project-feat.c:50`, `COLD` is cited as 345-372 and defined at 343. RULES 16.

## D. Records

**D1. The module map omits eight M6 modules:** `mon/attack.rs`, `mon/blows.rs`, `player/race.rs`, `player/class.rs`, `player/properties.rs`, `rules/project/mon.rs`, `rules/project/obj.rs`, `rules/project/player.rs`. The generator pairs only an item that owns one `.rs` file with whole-file C claims and drops the rest without listing them (`scripts/backlog.py:501-548`). A `modules:` pair on the owning tasks fixes it.

**D2. `PLAN.md` still shows M5 as "Ready for review"** (line 114) and M1 as "review pending" (line 144), although M5's review was merged and tagged `m5` at `1f4db8ae` on 2026-12-26 (`docs/reviews/README.md:21`). A session that reads PLAN.md to find the milestone in progress sees two.

**D3. The Call paths table's "Declared exclusions" (23) counts only the not-ported declarations, and the audit's reach is narrower than the milestone's code in two ways the table does not show.** The tool skips 42 function names at M6 (`scripts/backlog.py:1163-1198`), among them `effect_do` and `handle_stuff` through M7 (lines 1179-1180). And the C reaches the effect handlers through the `effects[]` table, which the static graph does not follow, so the 88 handlers M6 leaves as stubs are outside the audit in any case; only the 24 handlers M6 claims by name are entries. That is why the count is 0 unclaimed. The report's prose says the audit cannot see the handler gap; the table's zero should be read with it.

**D4. The prompt's author table and the git author field disagree on two tasks.** `git log reviewed..main --format='%an'` records T6.255's implementation commits as `Claude` and T6.358's as the owner; the table lists T6.358 and omits T6.255. The recorded Claude share is 40 tasks either way.

## E. Checked and found correct

- The two "choices in the port" are the oracle's own behaviour, not divergences: `engine/patches/04-fixed-date.patch` fixes the date to time 0 ("no holiday monsters"), and the oracle's frontend sets no `panel_contains_hook`, so `panel_contains` returns true for every grid (`game-input.c:310-317`). Neither needs a DIVERGENCES entry; both tie the Rust to those oracle conditions.
- `get_mon_num`: the out-of-depth draw, the table walk, the single `randint0(100)` that gates both rerolls, the "keep the deepest" rule.
- `effect_do`'s sequencing against `effects.c:381-515`, including the `leftover` advance and the `choice` skip, in both Rust copies.
- The `PR_*` and `PU_*` constants of every file except `handler_attack.rs:781`; `target_set_monster`'s fixed branch; `player_set_timed`'s upper-bound clamp; `update_mon`'s "not the current level" return; `project`'s `diameter_of_source`, where the C's own parameter is `uint8_t`, so `rad as u8` is the C's conversion.
- `monster_list_sort`'s comment holds for the pinned libc: glibc 2.39, the version in the vectors' build block, reinstated the stable mergesort in January 2024, before the release.
- `z_info->r_max` after parsing equals the record array's length (`mon-init.c:1855`), as the Rust's `constants.r_max` has it.
- The deferral of `savefile_load` behaves as the report says: `PATH_DEFERRALS` covers M6 to M8 and the audit fails on it at M9. Its 13 block loaders are invisible to the audit because `savefile_load` reaches them through a function-pointer table.
- `stock_birth` is a real comparison: 495 profiles by SHA-256 of the complete JSONL against the C manifest, 990 terminal rows, and the CLI on both boundaries.

## F. What I did not check

- About 19,000 lines outside `mon/`, `player/` and `rules/` that M6 touched (`gen/`, `game/`, `obj/`, `cave/`, `data/`, `rules/store.rs`, `rules/target.rs`) beyond spot checks, in particular `gen/generate.rs`, `gen/cave.rs`, `game/cmd/core.rs`, `game/save/*`, `obj/knowledge.rs` and `obj/randart.rs`. They are M7 to M9 modules with M6 function claims; I read their task records, not their code.
- The 472 task records: the exit report, the evidence index's structure, the projection and exit handover notes, and samples.
- The fixtures against the C: I read their structure and rows, and regenerated none.
- No test was written for any finding.

## G. The report's open questions

- Defects 7 to 10 are registered with fixtures and issues, and no divergence has been made from them. Nothing to add.
- #731 and #737: the audit claims everything in its scope, but not the effect handlers (D3). Keep them open until M8's packages are broken down, or close them with that scope stated.
- The M8 packages: confirmed. `P8.1` to `P8.5` do not record what M6 ported. For the M7 exit's breakdown: `P8.1` has `effect_do` with 24 of the C's 112 handlers (17 of 75 in `effect-handler-general.c`, 7 of 37 in `effect-handler-attack.c`), with `effect_info` and `recharge_failure_chance` still stubs; `P8.4` and `P8.5` have `project`, `project_f`, `project_o`, `project_m` and `project_p` ported; `P8.2` has `summon_specific` and the three trap effects.

