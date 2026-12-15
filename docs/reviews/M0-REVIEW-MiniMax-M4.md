<!-- A copy of the review posted on PR #1 (https://github.com/diegoami/angband-rs/pull/1#issuecomment-7711597414), kept so it travels with the code. The comment on the PR stays the record. -->

## Review of M0, Foundation: findings

**Reviewer:** MiniMax-M4 (minimax-coding-plan), in OpenCode. The prompt names no model ("if you are reading this, that is you"); the owner launched this session with the prompt as posted and nothing else from another context.
**Pinned commit:** `aec04cd1003cacbd03b903712ce0c1bab174c2d7`. **Head at review time:** `aec04cd…`, the same commit, clean tree. The findings cover the pinned commit.
**The C used for the checks:** borg-reborn-rs at `5adfae905`, `engine/angband/` (`engine/UPSTREAM`: commit `c14fa18b…`, tree `096169a…`), read only.

### Findings

**F1. The reference corpus at the pin is the smoke suite only; `full` has no reference at the pin, and five documents say the opposite.** High. Sure (the `REFERENCE` files were read).
- Where: `docs/GOALS.md:160` (D2), `docs/SPEC.md:100-101`, `PLAN.md:99-101`, `backlog/tasks/M1/T1.8-the-reference-suites.md` (*Checks*), `docs/handover/2026-12-14-T0-foundation.md:42`.
- What: in borg-reborn-rs at its pin, `harness/reference/smoke-borg-rs/REFERENCE` and `smoke-borg-rs-defaults/REFERENCE` carry `engine_upstream=c14fa18b…`; `full-rust/REFERENCE` carries `engine_upstream=42cd156a…`, `smoke-rust` `574b618c…`, `smoke-exact-rust` `e473720…` (the 4.2.6 tag). Its `harness/README.md:113` says the same: "`smoke-borg-rs`: the default (borg-rs) core's smoke outputs. `smoke-rust`, `full-rust`, `smoke-exact-rust`: the reborn core's outputs at the commit their `REFERENCE` names; regression references, not oracles."
- So at the pin there are eight recorded games (the four smoke cases under two Borg configurations), not 3 + 45. T1.8's check "the `smoke` and `full` final states equal borg-reborn-rs's references for the same key streams" cannot pass for `full`: `full-rust` was recorded 27 commits behind the pin, and 48 engine and data files changed since, `lib/gamedata/constants.txt` among them (GitHub compare `42cd156a…c14fa18b`), so its key streams do not describe a game of the pin. G3's "references at the pin" for `full` do not exist; and the only `full` key streams in that repository were made by the reborn core, while D12 makes borg-core (the borg-rs core) the consumer.
- Change: before the backlog is filed, either ask the owner to record `full` with the borg-rs core at the pin in borg-reborn-rs (an issue there, RULES 7) and make T1.8 need it, or drop `full` from G1 and G3 until it exists. Each suite row of SPEC §5 should name the reference directory and its engine commit.

**F2. M4's exit cannot be reached with the tasks as written: generating a level calls code that M5 to M8 own.** High. Sure (the call sites were read at the pin).
- Where: `PLAN.md:82`, `backlog/tasks/M4/T4.9`, `T4.11`, `T4.12`, `T4.13`, `T4.15`.
- What: on the path of `prepare_next_level` (`generate.c:1390`) and `cave_generate` (`generate.c:1088`) with default options:
  - every object: `object_prep` calls `copy_slays`, `copy_brands` (`obj-make.c:871-872`; obj-slays.c, P5.2), `copy_curses` (`obj-make.c:873`; obj-curse.c, P5.8) and `tval_can_have_charges` (`obj-make.c:848`; obj-tval.c, P5.2); `apply_magic` calls `tval_is_wearable`, `tval_is_weapon` (`obj-make.c:979,984`); `apply_curse` calls `append_object_curse` (`obj-make.c:901`); `ego_apply_magic` calls `create_obj_flag_mask` (`obj-make.c:402,405`; obj-properties.c, P5.2); `make_object` calls `object_value_real` (`obj-make.c:1213`; obj-power.c, P5.5); `init_money_svals` calls `tval_sval_count`, `tval_sval_list` (`obj-make.c:191,194`);
  - every object placed: `floor_carry` calls `ignore_item_ok` (`obj-pile.c:980`; obj-ignore.c, P5.7); a merge calls `object_is_equipped`, `tval_is_money`, `object_fully_known`, `curses_are_equal` (`obj-pile.c:400-474`) and `player_know_object` (`obj-pile.c:588`);
  - every monster: `place_monster` calls `monster_group_assign` (`mon-make.c:1033`; mon-group.c, P6.2); `place_new_monster` calls `monster_group_index_new` (`mon-make.c:1374`); `place_new_monster_one` calls `turn_energy` (`mon-make.c:1163`; game-world.c, P8.4); `mon_create_drop` calls `get_lore` (`mon-make.c:766`; mon-lore.c, P6.3) and `monster_is_unique` (`mon-make.c:778`; mon-predicate.c, P6.1);
  - the town: `town_gen_layout` and `town_gen` call `player_place` (`gen-cave.c:2667,2723`; player-util.c, P6.8);
  - every attempt: `check_break` (`generate.c:1125`; game-input.c, P8.1), `event_signal_string` and `event_signal_flag` (`generate.c:1160,1230`; game-event.c, P8.1); a quest level: `is_quest` (`generate.c:1146`; player-quest.c, P6.9).
- T4.12 says only "The identification calls they make are P5.2's modules, stubbed until then". With `todo!()` stubs the first object placed panics, so the level matrix (T4.16, the M4 exit) cannot pass.
- Change: add the creation dependencies to M4 as tasks with `file:function` claims (the tool supports them), or move the boundary so that object and monster creation come after obj-tval, obj-slays, obj-curse, obj-properties, obj-power, obj-ignore, mon-group, mon-lore, mon-predicate and the named functions of player-util.c, game-world.c and game-input.c.

**F3. M3's exit has the same shape: loading the data needs about 25 functions owned by M4 to M9, and `init_angband` runs modules that do not exist yet.** High. Sure.
- Where: `PLAN.md:81`, `T3.3`, `T3.4`, `T3.5`, `T3.6`, `T3.7`, `T3.9`.
- What: the parsers and finish hooks call `message_lookup_by_name` (`init.c:744,807,864,927`; `obj-init.c:351`; `mon-init.c:164,606`; `player-timed.c:176`; `mon-summon.c:79`; message.c, P8.1), `effect_value_base_by_name` and `free_effect` (`obj-init.c:1266,1422`; `mon-init.c:735,971`; `player-timed.c:533`; `obj-chest.c:183,276`; effects.c, P7.1), `proj_name_to_idx` (`mon-init.c:394`; `player-timed.c:348`; project.c, P7.4), `create_mon_spell_mask` (`mon-init.c:1447`; mon-spell.c, P7.9), `lore_update` (`mon-init.c:2663`; mon-lore.c, P6.3), `stat_name_to_idx` and `lookup_realm` (`init.c:2926,3768`; player.c, P6.6), `tval_find_idx` (`init.c:3608`; `generate.c:400`; obj-tval.c, P5.2), `bind_player_ability_to_ui_entry_by_name` and `bind_object_property_to_ui_entry_by_name` (`init.c:1384`; `obj-init.c:3414`; ui-entry.c, P9.6), `visuals_cycler_set_cycle_for_race` (`mon-init.c:1735`; ui-visuals.c, P9.10), and `lookup_kind`, `lookup_sval`, `lookup_monster`, `lookup_monster_base`, `lookup_feat_code`, `object_new`, `object_free` (M4). `init_angband` (`init.c:4550`) runs `obj_make_module`, `mon_make_module`, `rune_module`, `ignore_module`, `player_module`, `messages_module` and `ui_visuals_module` (`init.c:4518-4535`), whose init functions are M4, M5, M6, M8 and M9 code. The flavor assignment the dump varies by seed is `flavor_assign_random` in obj-util.c (M4), not in obj-init.c.
- Change: one M3 task, "the lookups the data files need", with `file:function` claims and `owns` for those modules; or state the dump's scope in T1.7 and in the M3 exit (39 of the 44 parsed data files; `ui_entry*.txt`, `ui_knowledge.txt` and `visuals.txt` at M9).

**F4. The task bodies name about 25 functions that do not exist at the pin and attribute a dozen more to the wrong file.** High. Sure (grep over `src/*.c`, `src/*.h`).
- Absent at the pin: `generate_level` (T4.15's title, `PLAN.md:82`, `backlog/INDEX.md:99`; the entry points are `prepare_next_level` and `cave_generate`), `unchanged_levels` (T4.15), `chunk_new`, `chunk_dispose`, `dungeon_flow_info`, `update_flow` (T4.2; `cave_update_flow` is declared at `cave.h:245` and has no definition in `src/*.c`), `kick_out`, `room_alloc` (T4.7), `alloc_race_index`, `pit_encode`, `get_pit_mon` (T4.10), `place_monster_one`, `monster_new` (T4.13), `pile_remove` (T4.11), `run_path` (T4.5), `dice_parse`, `dice_test` (T2.4), `my_strfmt` (T2.7), `color_name_to_index`, `color_index_to_name`, `color_ascii_to_idx` (T2.6), `seed_flavor`, `seed_randart`, `seed_town` (T2.1; the first two are globals of `game-world.c:43-44`), `kind_by_tval`, `flavor_assign_new` (T3.5), `target_ok` (P7.12), `timed_effect` (T1.12).
- In another file: `cave_light`, `cave_unlight`, `cave_illuminate`, `cave_known` are cave-map.c's (T4.2 says cave.c); the `square_*` predicates are cave-square.c's (T4.2: "every `square_*` predicate of the file"); `scatter` is cave.c's (T4.6 says gen-util.c); `get_mon_num` is mon-make.c's (T4.10 says gen-monster.c); `object_new` is obj-pile.c's (T4.12); `object_similar` is obj-pile.c's and `object_is_equipped` obj-gear.c's (T4.11 says obj-util.c); `plog` and `quit` are z-util.c's (T2.2 says debug.c); `tval_sval_count` is obj-tval.c's (T3.5 says obj-init.c); `process_monsters` and `reset_monsters` are mon-move.c's (P8.4); `distance` is cave-view.c's (T2.2 says T4.2); `struct quest` is player.h's, `pit_profile` generate.h's, `summon` mon-summon.h's, `monster_lore` mon-lore.h's (T1.11, T1.12).
- Why it matters: T4.2's body claims what T4.3 and T4.4 own; T4.15's body claims gen-util.c's placement functions (`alloc_object`, `vault_monsters`) that only T4.6 owns; T3.5's "allocation tables" and "flavor assignment" are in obj-make.c and obj-util.c (M4). This is the opposite of GOALS principle 1 and RULES 11.
- Change: regenerate the function lists from the tree at the pin (a script over the headers and the definitions), then re-read each of the 66 bodies against it before filing; where a body and an `owns` disagree, the `owns` wins.

**F5. `backlog.py scope` flags every shared registry, so no task can append to one; it lets a task edit any other task's file in its milestone; it fails stacked PRs.** High. Sure (reproduced in a scratch clone).
- Where: `scripts/backlog.py:546-551`.
- What: `if not own and not is_shared(path): own = any(...)` never sets `own` for a shared path, so `docs/PROVENANCE.md`, `pins.json`, `backlog/INDEX.md`, `docs/MODULES.md` and `reference/` always end in `bad`. T2.0 changing only `pins.json` (which it owns) exits 1; T2.2 appending one row to `docs/PROVENANCE.md` exits 1. The same probe edited `backlog/tasks/M2/T2.5-port-z-bitflag-c.md` under T2.1 and `scope` passed it (line 547 allows the whole milestone directory). With the default base (the merge base with `main`), a stacked PR, which RULES 5 allows, is failed for the lower branch's files (T2.1 on an unmerged T2.2: `angband/src/base/util.rs` flagged).
- Change: `own = is_shared(path) or any(overlaps(path, p) for p in d["owns"])`; allow only `path == d["path"]` among task files; refuse a change to `pins.json`'s `angband.commit` outside the refresh task (RULES 21); CI passes `--base origin/${{ github.base_ref }}`.

**F6. `backlog.py file` crashes in a worktree, which RULES 5a requires.** Medium-high. Sure (reproduced).
- Where: `scripts/backlog.py:657,666`.
- What: `.git` is a file in a linked worktree; `NotADirectoryError: [Errno 20] Not a directory: '…/.git/backlog-issue.md'` (run with a stub `gh` that exits 1, so nothing was created on GitHub). The exit task that files the next milestone's issues always runs in a worktree.
- Change: a temporary file outside `.git`.

**F7. `check --engine-root` fails on the backlog as filed; only `coverage` was run against the tree.** Medium-high. Sure.
- Where: `backlog/packages/M12/P12.1-packaging-and-the-user-guide.md:12`.
- What: `scripts/pkg_deb/`, `scripts/pkg_src/` and `scripts/pkg_win/` are files at the pin, not directories. `python3 scripts/backlog.py check --engine-root <the pin's tree>` prints three errors and exits 1; `coverage` passes (856 ported, 272 not ported, 0 unclaimed). T1.22's and T1.23's CI jobs run the engine-root checks, so the job is red from the first M1 merge.
- Change: claim the three files without the slash; add `check --engine-root` to the M0 checks.

**F8. The module map lists no package and is a cross product for multi-file tasks.** Medium. Sure.
- Where: `scripts/backlog.py:410,415-418`; `docs/MODULES.md`.
- What: `kind != "task"` skips every package, so no module of M5 to M12 is in the map (`grep -c 'P[0-9]' docs/MODULES.md` gives 0), although its header says "the task or package that owns it" and `docs/ARCHITECTURE.md:196` says the map answers "who owns this file". T1.10's 44 headers are listed under each of its 11 type modules; T2.8 maps `z-queue.c` to `base/quark.rs`.
- Change: include packages; take the pairing from a `modules:` field in the front matter instead of the cross product.

**F9. The observation line, as SPEC §4 summarises it, omits state that changes play.** Medium. Sure for the omissions.
- Where: `docs/SPEC.md:74-82`.
- What: `struct object` (`object.h:422`) is digested as "kind, ego, artifact, pval, count, the flags real and known, its pile position"; not `timeout` (a light's fuel, a rod's recharge), `to_h`, `to_d`, `to_a`, `ac`, `dd`, `ds`, `modifiers`, `el_info`, `brands`, `slays`, `curses` (their timeouts), `effect`, `time`, `activation`, `notice`, `mimicking_m_idx`, `origin`, `origin_depth`, `origin_race`, `note` (the inscription), `oidx`, `weight`. `struct monster` (`monster.h:399`) is digested as "race, position, hit points, speed, energy and timed effects"; not `maxhp`, `cdis`, `mflag`, `mimicked_obj`, `held_obj`, `known_pstate`, `target`, `group_info`, `heatmap`, `min_range`, `best_range` (`known_pstate` and `group_info` are saved, `save.c:232-255`). `struct square`: not `light`. Outside the structs: the stores' stock, `quests`, `aup_info[].created`, `seen` and `everseen` (`object.h:306-313`, saved at `load.c:1069-1073`), the persisted chunks of `chunk_list`, the command queue and its repeat count (`cmd-core.c:242-261`), the player's target.
- A difference in any of these passes every observation line and surfaces turns later, at a place that names the wrong module.
- Change: the rule "the line digests every field the savefile writes, plus the running state the savefile does not write but a later turn reads"; T1.2 can check the first half against `wr_*` in `save.c`.

**F10. The key streams are fair only if the oracle applies options that the Borg and the frontend wrote; no task says where they come from.** Medium. Sure for the writes.
- Where: `docs/SPEC.md:51`, `T1.3`, `T1.8`.
- What: `borg-core/src/borg_init.rs:872-900` sets at least eleven options through `option_set` (`rogue_like_commands`, `auto_more`, `pickup_always`, `pickup_detail`, `use_old_target`, `pickup_inven`, `show_piles`, `show_labels`, `show_flavors`, `easy_open`, `easy_alter`); `engine/frontend/main-borgh.c:930-957` sets `auto_more`, `birth_force_descend` and `birth_no_recall` around the synthetic start; borg-reborn-rs's `docs/ENGINE-READS.md` lists `option_set` and `Rand_quick`, `Rand_value`, `state_i`, `STATE` as writes (the RNG swap, saved and restored). None of it is in the key stream. T1.2's check would catch a mismatch, but only after a session has found the option set in another repository.
- Change: T1.3 and T1.8 name the per-case option set as an input of the run contract, hashed in each `REFERENCE` as borg-reborn-rs hashes `run_config.<case>`; T1.2 compares the whole `state.log`, not the final state alone.

**F11. The trace patches are shown harmless with their guard off, but every reference is recorded with them on.** Medium. Sure.
- Where: `docs/SPEC.md:30-32`, `T1.2` (*Checks*).
- What: "with the guard on, the same script played twice gives identical trace files" is determinism, not equivalence. Nothing shows that a run with `08-trace.patch` on has the same `state.log` as with it off, which is what the references rest on.
- Change: add "state.log identical with the guard on and off, for every smoke case".

**F12. The frame has no stubs for the interface layer, and M8's wizard and spoiler commands call it.** Medium. Sure.
- Where: `T1.14` to `T1.20` (no `src/ui-*.h` in any M1 task; 40 headers, about 326 declarations), `backlog/packages/M8/P8.5-port-the-wizard-and-spoiler-commands.md`, `PLAN.md:47-50`.
- What: cmd-wizard.c calls `prt`, `screen_save`, `screen_load` (ui-output.c), `Term_clear`, `Term_fresh`, `Term_putch` (ui-term.c) and `inkey_ex` (ui-input.c); wiz-spoil.c calls `lore_description` (ui-mon-lore.c). Those modules belong to M9 packages. P8.5 cannot declare them without leaving its `owns`.
- Change: a "Signature stubs: the interface" task in M1, or move the four wizard and spoiler files to M9.

**F13. M1's type tasks do not create types that M3's parsers fill, and T1.11 and T1.12 name structs that live in other headers.** Medium. Sure.
- Where: `T1.10`, `T1.11`, `T1.12`.
- What: `struct obj_property` (`obj-properties.h:170`), `struct blow_method` and `struct blow_effect` (`mon-blows.h:31,75`), `struct summon` (`mon-summon.h:29`) and `struct monster_lore` (`mon-lore.h:30`, the global `l_list`) are in no type task's `ports`. T1.11 says `pit_profile`, `summon` and the lore struct are monster.h's; they are `generate.h:98`, `mon-summon.h` and `mon-lore.h`. T1.12 says `quest` is player-quest.h's (it is `player.h:136`) and names `timed_effect` (player-timed.h has `timed_effect_data`, `timed_grade`, `timed_failure`). The stub tasks that port those headers own no type file.
- Change: add the four headers to T1.11's ports; add `l_list` to the table of `docs/ARCHITECTURE.md` §3.

**F14. Seven tasks are told to capture a vector into paths they do not own, and two checks name commands no task defines.** Medium. Sure.
- Where: `T3.2` (`vec-randname`), `T4.4` (`dump-view`), `T4.6` (`vec-genutil`), `T4.8` (`vec-rooms`), `T4.10` (`vec-genmon`), `T4.12` (`vec-make`), `T4.13` (`vec-monmake`); `T4.2` (`dump-predicates`); `T4.7` (a level built from a chosen profile).
- What: none of these `owns` anything under `engine/frontend/` or `parity/reference/`; `SHARED` (`scripts/backlog.py:55`) lists `reference/`, which is neither. T4.1's commands are `gen <depth>` and `dump-level` only.
- Change: make `parity/reference/` and `engine/frontend/vec_*.c` shared and append-only, or add a capture task per milestone ahead of its port tasks as `backlog/README.md` already says for M5 on; add `dump-predicates` to T4.1 and make T4.2 and T4.3 need it.

**F15. Three tasks have a check that cannot run in their milestone.** Medium. Sure.
- Where: `T3.5`, `T4.5`, `T4.2`, `T4.3`, `T4.14`.
- What: T3.5 ports `src/tests/object/alloc.c`, which tests `get_obj_num` and `obj_make_module.init` in obj-make.c (T4.12, M4). T4.5 ports `src/tests/cave/find.c`, which tests `cave_find*` in gen-util.c (T4.6, the same wave, not a need). T4.2, T4.3 and T4.14 are verified only by the level matrix, which is T4.16 in wave 6. T4.3 also lists `transcript` evidence, which is P8.12's.
- Change: `needs: [T4.6]` on T4.5; move `object/alloc` to T4.12; give the cave tasks a check they can run at their own merge.

**F16. Two upstream suites use reals and one is not deterministic, so RULES 26's "three uses" and RULES 12 collide.** Medium. Sure.
- Where: `RULES.md:179-185`, `RULES.md:115-119`, `docs/GOALS.md:97-99`, `T3.5`, `PLAN.md:83`.
- What: `src/tests/object/alloc.c:14-300` computes a G-test in `double` with `log()` and says "There is a non-deterministic element to this test… can happen even if get_obj_num() performs correctly"; `src/tests/object/info.c:53,482-617` uses `double` for damage averages. Outside `src/tests`, `src/*.c` has reals only in wiz-stats.c, so the claim is true for the engine and false for the tree.
- Change: RULES 26 says "the engine" and names the two test files; T3.5 says how the statistical part is made deterministic (fixed seed, threshold kept) or is left out of parity.

**F17. `coverage` cannot express a function-level exclusion, and six files count as ported at M3 when only their parsers are.** Medium. Sure.
- Where: `scripts/backlog.py:470-481`; `T2.2`, `T2.10`, `T3.3`, `T3.6`, `T3.7`; `backlog/not-ported.txt:16-17`.
- What: a claim wins over not-ported.txt, so `z-virt.c` and `z-debug.h` count as ported (T2.2 claims them whole) although not-ported.txt lists them; T2.10 says `safe_setuid_grab` and `safe_setuid_drop` are "not ported (`backlog/not-ported.txt`)", which has no such line. T3.3, T3.6 and T3.7 claim `player-timed.c`, `mon-summon.c`, `generate.c`, `store.c`, `player-quest.c` and `obj-chest.c` whole for their parsers, so the 856 includes six files whose logic is M4 to M7 work.
- Change: let not-ported.txt take `file:function` lines; make the M3 tasks claim `file:function` for each parser; add the two setuid functions.

**F18. The architecture record is accepted at the M1 review, but the types and stubs that embody it merge before that review.** Medium. Sure.
- Where: `PLAN.md:79`, `T1.9` (*Checks*), `T1.10` to `T1.20` (all need T1.9), `RULES.md:24-39`.
- What: T1.9 is wave 0, the stub tasks are waves 2 to 4, the review follows T1.25. If the owner amends the record at the review (the seven questions of ARCHITECTURE §10), the stubs change by RULES 23 PRs and M1's exit fails after everything is merged; the rules do not say what happens then.
- Change: make the owner's acceptance of T1.9 a condition of its own merge and keep the M1 review for its consequences, or review the frame (T1.2, T1.9 to T1.13) before the stub waves start.

**F19. RULES 23 and 22 leave a signature fix no legal path.** Medium. Sure.
- Where: `RULES.md:168-170`, `RULES.md:162-167`, `backlog/README.md:93`.
- What: a signature lives in a file another task owns; the fix PR fails `scope` unless its task owns the path, and `check` refuses two tasks of one milestone owning the same path unless one needs the other. RULES 5 wants one issue per PR.
- Change: say who owns a signature-fix PR (the owner of the file, as the task's first PR; or a new task that needs it) and let `scope` accept it.

**F20. `reference/` is borg-reborn-rs's directory, not this repository's.** Medium. Sure.
- Where: `scripts/backlog.py:55`, `backlog/README.md:91`, `T2.0`, `T3.0`, `T4.0`, `docs/ARCHITECTURE.md:46`, `AGENTS.md:153`.
- What: this layout has `parity/reference/` and `harness/reference/`; the refresh tasks own a top-level `reference/` that nothing else uses.
- Change: name the two real directories in `SHARED` and in the refresh tasks, or drop the reference refresh from `T<n>.0`.

**F21. No command updates an issue after its file changes.** Low-medium. Sure.
- Where: `backlog/README.md:104-110`, `scripts/backlog.py` (`file`, `sync`).
- What: a finding that amends a task file after filing leaves the issue body stale.
- Change: `backlog.py refresh`.

**F22. Smaller wrong claims.** Low-medium. Sure.
- `PLAN.md:81`: "37 parse suites": `src/tests/parse` has 38 files; `ui_knowledge.c` is P9.6's, so 37 is right only if the exit says which one is excluded.
- `T2.2`: "Upstream's `z-util` and `z-virt` suites ported": `z-virt/mem.c` and `z-virt/string.c` test `mem_alloc`, `mem_realloc`, `string_make` and `string_free`, which are not ported; only the three `string_append` cases can be.
- `T2.7` omits `format`, `vformat`, `vformat_kill`, `plog_fmt` and `quit_fmt` (z-form.c), which init.c and the generators call.
- `T2.2`: "`vec-util` where T1.6 captured one": T1.6's list has no `vec-util`.
- `docs/SPEC.md:124-125`: "`point_set`, the flow" have "the C's own hash and probe": `z-type.c:97-119` is an append-only array with a linear `point_set_contains`.
- `T4.4`: "`CAVE_VIEW` and `CAVE_SEEN`": the flags are `SQUARE_VIEW` and `SQUARE_SEEN` (`list-square-flags.h:18-19`).
- `docs/GOALS.md:10-12`: at the pin the non-ui, non-main `.c` files are 118,944 lines, `ui-*.c` 44,541 and `main-*.c` 30,412; the engine figure is 133,616 only with the 14,672 header lines. `docs/handover/2026-12-14-T0-foundation.md:46`: the 69,429 borg lines are not part of the 208,569 top-level lines.
- `docs/GOALS.md:92`: `z-rand.c:268` is the first line of the comment; the sentence quoted is at `z-rand.c:271-272`.

**F23. A package of M7 reads state that only a package of M8 fills.** Low-medium. Sure for the dependency.
- Where: `backlog/packages/M7/P7.8-port-mon-move-c-the-monster-s-turn.md`, `backlog/packages/M8/P8.4-port-game-world-c-the-game-loop.md`.
- What: mon-move.c reads `cave->noise.grids` and `cave->scent.grids` (`mon-move.c:108-122,372-400`), which only game-world.c fills (`update_scent` at `game-world.c:385`, `make_noise` at `:1173`, called from `process_player` at `:658-659`). P8.4 needs P7.8, and `check` refuses a need of a later milestone, so the two cannot be ordered. A rules scenario in which the character moves and a monster tracks by sound needs M8 code.
- Change: port the four scent and noise functions in M7 as `file:function` claims, or keep the M7 scenarios free of noise until M8.

### The ten questions

1. **The decisions.** D1 is sound for what the owner wants: the Borgs' recordings keep their meaning, and a clean-room engine has nothing to check it against. D2: the pin is right only with F1 fixed; 297 commits verified (`ahead_by 297, behind_by 0` from the GitHub compare API); the 4.2.6 tag would bring borg-runner's recordings, which SOURCES S5 describes as games of upstream 4.2.6, and lose the smoke reference. D3 is workable as written. D5 is right for debugging against transcripts and needs one declared exception for the six files whose parsers are split (F4, F17). D12 loses little: borg-rs's keypress parity is the evidence that the C Borg's effect on the engine is keys alone; what is lost is the C Borg as a control on the Rust engine. D13: with no per-task review, the owner's word is the only review before `main`; F18 is the cheap way to have the frame reviewed before twenty tasks are built on it.
2. **The yardstick.** The definition is checkable in principle, but the digest as summarised is too narrow (F9), the corpus at the pin is eight games (F1) and it needs the option set (F10). Before M1: `full` with the borg-rs core at the pin (owner, in borg-reborn-rs); cemetery recordings made at the pin only (SOURCES S5 calls them "an inexhaustible supply" without saying that their engine commits vary); a human-like corpus at the pin (borg-runner's are at 4.2.6 and cannot be replayed at `c14fa18b`).
3. **The frame first.** It holds for types and cross-file calls. What it forces too early is the answer to ARCHITECTURE §10 Q1 (a stub cannot be written without choosing between `&mut Game` methods and free functions over parts), the shape of `Ui`, the error strategy and the string type. It does not cover the interface (F12) or the types M3 needs (F13). What I would do: generate the signatures with a script from the headers plus a pass over the bodies for the globals they read; default to free functions over disjoint parts with index loops, because the C's loops over monsters and objects while messaging, drawing and drawing random numbers are where the borrow checker will hurt; accept the record before the stubs (F18). The seven stub tasks cover roughly 1,900 signatures in seven lane-days, which is optimistic unless generated.
4. **The state model.** The direction is right. Missing from §3: `l_list`, `aup_info` (the per-artifact `created`, `seen`, `everseen`, saved), the known-object twins (`obj->known`, `p->cave->objects[oidx]`, saved at `save.c:762`), `monster_groups`, the heatmaps. §10 Q2 is a false dichotomy: the C has three containers (the chunk's `objects`, `player->upkeep->inven` and `quiver`, the stores' stock lists). Where the borrow checker will hurt: events signalled from inside loops that hold `&mut` to the chunk (the handlers read the state they are called from, and a queue drained at safe points changes when frames are drawn, which G2 compares), `Messages` and `Rng` called while iterating monsters, and `Ui` prompts that need a read view while the caller holds a mutable borrow. §10: Q1 free functions over parts, `Game` as owner; Q2 gear in its own list with `held_m_idx = 0`, as the C has it; Q3 the game computes the eligible set and `Ui` shows and chooses, as `item_tester` already does; Q4 one trait with a reader and a writer; Q5 `StrBuf<N>`, since truncation is behaviour; Q6 `Result` on load, save and data paths, the loop returns `Fatal` where the C calls `quit`; Q7 as T1.3 says.
5. **The milestones.** M2's exit is checkable after F16 and F22. M3's and M4's are not reachable as written (F2, F3). The order is right in spirit, but object and monster creation cannot come before the object and monster modules. M8 is not one milestone too many; it is where G1 lives. M9 (50 lane-days) is on the path to M10 because P10.1 needs P9.13, and for the borg-rs core that is real (`borg-core/src/engine.rs` reads and writes the terminal); for the reborn core it is not (it reads `map_info`). The owner may want M9 and M10 in parallel if the reborn core is the consumer.
6. **The backlog as a contract.** All 66 task files were read. Sizes are plausible except the stub tasks (above) and T4.9 (4,046 lines in four days). `owns` do not overlap inside a milestone (`check` passes), but three bodies disagree with their `owns` (F4). Needs: T4.5 lacks T4.6, T3.5 lacks obj-make.c, T4.2 lacks T4.1's `dump-predicates`; no needless need found.
7. **The tool.** F5, F6, F7, F8, F17, F20, F21. `check`'s needs, cycle and exit tests are sound: a cycle must lie inside one milestone because needs cannot point forward, and the exit test is transitive. `coverage` is right for file and directory claims.
8. **The rules.** F19 (23 against 22), F18 (1a against the record's acceptance), F16 (12 against 26). RULES 1b's first sentence ("a pinned review PR is never updated") cannot hold for a `main` → `reviewed` PR while anything merges into `main`. RULES 21 has no conflict with upstream moving while the engine pin stays frozen; what is missing is the cost of a later move, which M1 can measure.
9. **Neo Angband.** Three things it has that this plan lacks and that would save time: the ledger's rule that every "not ported" note resolves to ported, divergence, or unreachable in upstream with a `file:line`, and that an unadjudicated note is open work (the function-level complement to not-ported.txt, F17); the ratchets that keep "declared and never used" facts true (its `RSF_BR_MANA` note: the bit position is persisted in saves); and `docs/C-BUGS.md`, one issue per upstream defect with an evidence level, which is what D3 needs before a divergence is declared. Rightly not taken: the pack, the mod SDK, the statistics baseline as a yardstick.
10. **The claims about the C.** Verified: the pin and its tree id; 164 `.c` and 168 `.h` at the top level, 152 `.c` without `main-*.c`; 45 data files and 53,563 lines; 88 test files and 41,021 lines; the engine's three real-number sites; `Rand_normal`'s table and the `z-color.c:316` comment; `struct dun_data *dun` exists; `hit_trap` is trap.c's; the module order of `init_angband`. Wrong: F4 and F22.

### What I checked, and how

- `python3 scripts/backlog.py check` (OK), `check --engine-root …/borg-reborn-rs/engine/angband` (3 errors), `coverage --engine-root …` (856 / 272 / 0), `pins`, `file --dry-run` (66), `waves -m M1`, `modules | diff - docs/MODULES.md`.
- `scope` and `file` in a scratch clone under `/tmp/opencode`: nothing pushed, nothing created on GitHub, `gh` was a stub that exits 1. Five probes, with the results in F5 and F6.
- A script over the backlog's `ports` and the tree's definitions that lists, for every M1 to M4 file, the functions it calls that a later milestone owns; the call sites of F2 and F3 were then read.
- Greps over `src/*.c` and `src/*.h` for every function name the task bodies mention, for the structs of the type tasks, for `double` and `float`, for the parsers and for the module tables.
- borg-reborn-rs at `5adfae905` (read only): `harness/reference/*/REFERENCE`, `harness/README.md`, `harness/suites/`, `harness/profiles/`, `docs/ENGINE-READS.md`, `borg-core/src/engine.rs`, `borg-core/src/borg_init.rs`, `engine/frontend/main-borgh.c`.
- neo-angband-tracker at `b4af7034` (read only): `parity/README.md`, `parity/ledger/`, `parity/DEFERRALS.md`, `parity/DIVERGENCES.md`, `parity/PORT_TODO.md`, `docs/C-BUGS.md`.
- The GitHub compare API for `4.2.6…c14fa18b` (297 commits) and `42cd156a…c14fa18b` (27 commits, 48 engine and data files).

### What I did not check, and why

- The bodies of the packages of M5, M6 and M9 to M12 beyond their front matter (P7.1, P7.8, P7.10 to P7.13, P8.1, P8.4, P8.5 and P8.10 to P8.12 were read in full).
- The oracle's build and the replay of the smoke key streams: this repository has no oracle yet, and I did not build borg-reborn-rs's.
- The engine commit of each cemetery recording, and which borg-runner games exist at the pin.
- `backlog.py labels`, `file` and `sync` against GitHub.
- The estimates, beyond the stub workload and the file sizes quoted.
- The M0 crate's own checks (`cargo build`, `test`, `clippy`, `fmt`) were not re-run; the tree was clean at the pinned commit.

