<!-- A copy of the re-review posted on PR #1 (https://github.com/diegoami/angband-rs/pull/1#issuecomment-7720759548), kept so it travels with the code. The comment on the PR stays the record. -->

## Re-review of M0, Foundation: findings

**Reviewer:** MiniMax-M4 (minimax-coding-plan), in OpenCode. The prompt names no model ("the owner names it"); the owner launched this session with the re-review prompt as posted and nothing else from another context. The first review was by the same model, so this one checks the fixes of its own findings against the C and the tool, not against the record of what was meant.
**Pinned commit:** `0232b58ba9d8586059db6238f7f80f3562f9b7fc`. **Head at review time:** `0232b58…`, the same commit, clean tree. The findings cover the pinned commit.
**The C used for the checks:** borg-reborn-rs (Parametrized-Borg) at `5adfae905`, `engine/angband/` (`engine/UPSTREAM`: commit `c14fa18b…`, tree `096169a…`), read only.

### Findings

**R1. M3's exit reaches about 90 functions that no task of M1 to M3 claims; the six shared files are claimed by their four hooks and nothing else.** High. Sure (every call site was read at the pin).

- Where: `backlog/tasks/M3/T3.8-…md:12`, `T3.4-…md:12`, `T3.7-…md:12`, `T3.10-…md:12`, `T3.11-…md:18,22`; `docs/reviews/README.md:28` (F3); `PLAN.md:101`.
- What: traced from the modules M3 runs (`init_game_constants`, `quarks_init`, `messages_init`, `init_arrays`, `run_template_parser`, `store_init`, `init_options`) over the C's call graph with the `parser_reg` hooks and the `file_parser` tables resolved, 820 functions are reachable and 137 are claimed by no task of M1 to M3 (the M1 stub tasks excluded) and named by no line of `backlog/not-ported.txt`:
  - `src/generate.c` (28): `run_template_parser`, which is the `generate_module` init itself (`generate.c:641`), the 25 line handlers `parse_profile_*`, `parse_room_*`, `parse_vault_*` that `init_parse_profile`, `init_parse_room` and `init_parse_vault` register, and `cleanup_room`, `cleanup_vault`. T3.8 claims 11 functions of this file, none of them these.
  - `src/player-timed.c` (21): the 20 `parse_player_timed_*` handlers and `timed_name_to_idx`. T3.4 claims 4.
  - `src/obj-chest.c` (10): the `parse_chest_trap_*` handlers. T3.8 claims 4.
  - `src/store.c` (9): `store_init`, the `store_module` init (`store.c:334`), and `parse_store`, `parse_owner`, `parse_slots`, `parse_turnover`, `parse_normal`, `parse_always`, `parse_buy`, `parse_buy_flag`. T3.8 claims 3.
  - `src/mon-summon.c` (8): the 7 `parse_summon_*` handlers and `summon_name_to_idx` (`finish_parse_summon`, `mon-summon.c:191`). T3.7 claims 4.
  - `src/player-quest.c` (4): `parse_quest_name`, `parse_quest_level`, `parse_quest_number`, `parse_quest_race`. T3.8 claims 4 others.
  - callees of T3.10's lookups that T3.10 does not claim: `src/obj-tval.c:de_armour` (`tval_find_idx`, `obj-tval.c:397`), `src/obj-tval.c:tval_find_name` (`lookup_kind`, `obj-util.c:504`), `src/obj-desc.c:obj_desc_name_format` (`lookup_sval`, `obj-util.c:597`), `src/mon-util.c:create_mon_flag_mask` (`lore_update`), `src/effects.c:effect_subtype` (`grab_effect_data` in `init.c`: every `effect:` line of `class.txt`, `chest_trap.txt`, `player_timed.txt`, `curse.txt`… resolves its subtype there), `src/mon-timed.c:mon_timed_name_to_idx`, `src/player-util.c:shape_name_to_idx` and `lookup_player_shape` (both from `effect_subtype`), `src/player-spell.c:object_kind_to_book` (`parse_always`, `store.c:217`), `src/ui-visuals.c:visuals_cycler_cycle_by_name` (moot if T3.10's `visuals_cycler_set_cycle_for_race` is the empty stub its body promises).
  - 47 functions of `src/ui-entry.c` (27), `src/ui-entry-renderers.c` (19) and `src/ui-entry-combiner.c` (1): `init_arrays` runs `ui_entry_renderer_parser` and `ui_entry_parser` (`init.c:4428-4429`), which are P10.6's. No task says `init_arrays` skips them; T3.10's "declared empty" covers the two `bind_*` functions, not these parsers.
- The F3 row's "the six shared files are claimed by function for their parsers" is true of the four hooks of each file. With `todo!()` stubs, the first line of `dungeon_profile.txt`, `room_template.txt`, `vault.txt`, `store.txt`, `quest.txt`, `chest_trap.txt`, `player_timed.txt` or `summon.txt` panics.
- Change: T3.8 claims `run_template_parser`, the 25 handlers, `cleanup_room`, `cleanup_vault`, `store_init` and its 8 handlers, the 4 `parse_quest_*` and the 10 `parse_chest_trap_*`; T3.4 claims the 20 `parse_player_timed_*` and `timed_name_to_idx`; T3.7 claims the 7 `parse_summon_*` and `summon_name_to_idx`; T3.10 claims `de_armour`, `tval_find_name`, `obj_desc_name_format`, `create_mon_flag_mask`, `effect_subtype`, `mon_timed_name_to_idx`, `shape_name_to_idx`, `lookup_player_shape`, `object_kind_to_book`, with the module files they need in `owns`; T3.11 says that `init_arrays` skips the two UI parsers of `pl[]`, or claims them. A tool check would keep it honest: for every claimed `init_parse_*`, `cnames` should require the handlers it registers.

**R2. M7's exit reaches five more functions that nothing through M7 claims; "the two crossings that remain are claimed" is wrong.** High. Sure on the call sites.

- Where: `docs/reviews/README.md:27` (F2); `backlog/tasks/M7/T7.8-…md:12,18`; `T7.2-…md:18`; `backlog/packages/M5/P5.3-…md:18`.
- What: with the claims of M1 to M7 (M5 and M6 as packages), `prepare_next_level` and `cave_generate` reach 569 functions, 37 of them unclaimed. Five are on the path with the default options:
  - `src/game-world.c:level_by_depth`: `get_join_info` calls it four times for every dungeon level (`generate.c:894-960`), `cave_store` too.
  - `src/effects.c:effect_lookup`: `append_object_curse` (`obj-curse.c:161`) for every cursed object whose curse carries a timed effect.
  - `src/obj-chest.c:pick_chest_traps` and `pick_one_chest_trap`: `apply_magic` for every chest (`obj-make.c:996`).
  - `src/target.c:target_set_monster`: `wipe_mon_list` ends with it (`mon-make.c:627`), and `classic_gen`, `modified_gen`, `moria_gen`, `hard_centre_gen`, `lair_gen` and `cave_clear` all call `wipe_mon_list`. `target_get_monster` joins it when the list is compacted or a monster deleted.
- The other 32 are reached only through branches the matrix does not take; I read each. Five of them are in `prepare_next_level`'s `birth_levels_persist` branch, which T7.8 ports whole: `mon-move.c:restore_monsters` and `regen_monster`, `game-world.c:age_scent`, `forget_noise`, `is_daytime`. Say in T7.8 that they stay stubs until M8 and M9 because the matrix runs with the option off.
- The same `effect_lookup` and `pick_chest_traps` are on M5's `vec-make` path; P5.3's "It reaches" list names P5.5, P5.8 and P5.11 and not these.
- Change: T7.8 claims `src/game-world.c:level_by_depth` and `src/target.c:target_set_monster`; T7.2 or a new M7 task claims `src/effects.c:effect_lookup` and `src/obj-chest.c:pick_chest_traps`, `pick_one_chest_trap`; P5.3's list gets the same two.

**R3. M4's exit has the same shape: the view walk reaches `trap.c` (M7) and `obj-knowledge.c` (M5), which no M4 task claims.** High. Sure on the call sites; the trigger is T4.1's chunk, which the task says has traps.

- Where: `backlog/tasks/M4/T4.1-…md:18`, `T4.3-…md:18,22`, `T4.4-…md:18`.
- What: `update_view` → `update_one` calls `square_reveal_trap` (`trap.c:445`) for every seen grid (`cave-view.c:850`); `square_note_spot` (`cave-map.c:222`) calls `square_memorize_traps` (`trap.c:502`), which calls `square_remove_all_traps`; `square_know_pile` (`cave-square.c:1163`) calls `object_see` and `object_touch` (`obj-knowledge.c:903,960`) for every object on a grid the walk sees. `display_feeling` (`cmd-cave.c`) joins them if a chunk carries feeling squares at the threshold. T4.3's body names only `trap.c:place_trap` as M7's. The first review traced the old M4 (generation), not this one.
- Change: T4.4 claims the three `trap.c` functions by name (T7.7 keeps the file); T4.1 says whether its chunks carry objects, and if they do T4.3 claims `object_see` and `object_touch`.

**R4. The first data dump's point does not exist as described: at the pin the data files are read *by* the initialisation modules.** Medium-high. Sure.

- Where: `PLAN.md:101`; `backlog/tasks/M1/T1.7-…md:18`; `backlog/tasks/M3/T3.4-…md:18`, `T3.11-…md:22`; `docs/handover/2026-12-15-M0-review.md:28`.
- What: `init_angband` (`init.c:4550`) runs `init_game_constants` (`constants.txt`), then the modules in order: z_quark, messages, ui_visuals (`visuals.txt`), arrays (35 files and the two UI parsers), player, generate (`dungeon_profile`, `room_template`, `vault`), rune, obj_make, ignore, mon_make, store (`store.txt`), options, ui_player, ui_equip_cmp. There is no point "after the data files are read and before the initialisation modules run". Taken where the phrase leads, after `init_arrays`, the dump holds no dungeon profile, room template, vault or store, and T3.8's "the first data dump" check passes on four empty tables. Taken after `store_module`, five modules have already run.
- Change: name the point ("after `store_module`'s init, the last module that reads a data file, the dump scoped to the tables the 39 files fill"; the modules before it fill none of those tables), and say which modules the Rust runs in that order.

**R5. `scope` now leaves the rules without a legal path: six things a session is told to do fail it.** Medium-high. Sure (each reproduced in a scratch clone).

- Where: `scripts/backlog.py:62, 692-737`; `RULES.md:167-184, 205-212`; `backlog/README.md:99-126, 148-181`.
- What: F5's fix passes only the task's own backlog file, the three registries and its `owns`. These are flagged:
  - RULES 23 and 25: the new file of a signature-fix task or of a task found during work (`backlog/tasks/M2/T2.14-…md` in T2.1's PR).
  - The exit task (backlog/README, *Ending a milestone*, *Breaking a package down*): `sync --write` rewrites other tasks' `status`, the breakdown writes the next milestone's task files and marks its packages `broken`, `file` writes `issue:` into them, and PLAN.md's state column is "the exit task's and the owner's". The exit tasks own only `docs/reviews/M<n>-report.md`.
  - RULES 27: `docs/DEFECTS.md` and `docs/DIVERGENCES.md` are owned by nobody.
  - RULES 29 and the README's table: `backlog/not-ported.txt` is "whoever finds a file no task claims", but only T1.24 owns it.
  - RULES 23 in M1 and T1.14 to T1.21: "what is wrong is fixed in the generator … and regenerated", but `scripts/gen-stubs.py` and `docs/STUBS.md` are T1.27's.
  - RULES 21: a pin move changes `pins.json` (the `T<n>.0` tasks') and `angband/src/lib.rs` (T1.13's); no task owns both, so `backlog.py pins` fails on a legal move. The refresh task itself may move the engine pin: `scope` passes and `pins` catches it.
- Change: `scope` accepts a new file under `backlog/tasks/` or `backlog/packages/` that no item claims; for a task titled `<M> exit`, `backlog/**`, `PLAN.md` and `docs/reviews/**`; `docs/DEFECTS.md`, `docs/DIVERGENCES.md` and `backlog/not-ported.txt` as append-only registries; `scripts/gen-stubs.py` and `docs/STUBS.md` while M1's stub tasks are open; `angband/src/lib.rs` in every `T<n>.0`'s `owns`.

**R6. `cnames` checks less than its row says: the file of a `file:function` claim is never compared, and the `` `file:function` `` citation is not read.** Medium. Sure (probes).

- Where: `scripts/backlog.py:565-655`; `docs/reviews/README.md:29`; `backlog/README.md:59-62`.
- What the index misses: nothing in the top-level `src/*.c` (no definition escapes the regex; none has its return type on its own line). It does not read `src/tests/`, `src/stats/` or `src/borg/`, and it treats a name declared in a header and defined nowhere as "nothing to attribute": 34 such names exist at the pin, `cave_update_flow` among them, and T1.15 and T4.2 cite it without the tool verifying their "defined nowhere". A definition the regex did not match would fall into the same bucket, so a miss there would let a wrong name through; today there is none.
- What the check misses:
  - a claim's file: with T3.10 claiming `src/obj-desc.c:lookup_kind` and citing `lookup_kind`, `check --engine-root`, `coverage` and `cnames` all pass, though `lookup_kind` is `obj-util.c`'s;
  - a citation written `` `file:function` ``, the form the rewritten bodies use: `src/init.c:no_such_function` in T3.10's body passes;
  - single-word names, which are never checked for existence.
- Change: in `check --engine-root`, require every `file:function` claim's function to be defined in that file; in `cnames`, read `` `file:function` `` and `` `file` `` citations too, and fail on a name with an empty definition set unless the body says it is defined nowhere.

**R7. `save()` corrupts a `modules:` entry that contains a comma, and four filed task files are already corrupted in this commit.** Medium. Sure (reproduced).

- Where: `scripts/backlog.py:94-98, 106-115, 185-197`; `backlog/tasks/M2/T2.1-…md:15`, `T2.2-…md:15`, `T2.8-…md:15`, `backlog/tasks/M3/T3.2-…md:15`; `docs/MODULES.md:13,15,17,20`.
- What: `parse_front_matter` splits a `[…]` list on every comma, so a quoted element with a comma comes back as two half-quoted elements, and `file` and `sync --write` write that back. The four lines now read `modules: ["\"angband/src/base/rand.rs <- src/z-rand.c", "src/z-rand.h\""]` and so on. The map shows four module names with a stray quote and has lost 16 pairs (`z-rand.h`, `z-util.h`, `h-basic.h`, `z-type.c`, `z-type.h`, `debug.c`, `debug.h`, `z-quark.h`, `z-queue.c`, `z-queue.h`, `parser.h`, `list-parser-errors.h`, `datafile.c`, `datafile.h`, `guid.c`, `guid.h`). The issue bodies do not carry `modules`, so the 142 issues are unaffected (`refresh --dry-run`: 0 differ).
- Change: split on commas outside quotes; repair the four lines.

**R8. The module map lists the M1 stub tasks as owners, against its own header, is a cross product for the M3 data tasks, and `coverage --through` counts stubs as ported.** Medium. Sure.

- Where: `scripts/backlog.py:412-451, 454-562`; `docs/MODULES.md:5-7, 13-20, 28-32, 40-76, 108-111`; `backlog/tasks/M1/T1.14-…md:12`, `T1.15-…md:12`, `T1.19-…md:12`, `T1.20-…md:12`.
- What: the header says "the skeleton's stub tasks of M1 are left out"; the map lists T1.14, T1.15, T1.19 and T1.20 as owners on 144 of its 216 rows, through the fallback cross product (T1.14: 18 modules × 8 C files). The same fallback makes `data/constants.rs` the porter of `src/init.c` and of all ten parse tests of T3.4, and `data/dungeon_profile.rs`, `data/quest.rs` the porters of `src/grafmode.c`; the function claims of T3.8 are dropped from the map, so it never says that `dungeon_profile.rs` ports `generate.c`'s parser. `coverage --through M1` reports 181 files ported, 22 of which are `.c` files that M1 only stubs.
- Change: skip items titled "Signature stubs" in `modules` and in `coverage`'s `--through` (as `modules` did before the F8 fix), and give T3.3 to T3.8 `modules:` pairs, or make the fallback refuse a multi-file item.

**R9. `check` compares `owns` but not `ports`, and the path rule has no procedure for two tasks of one milestone reaching one later file.** Medium. Sure.

- Where: `scripts/backlog.py:264-278`; `RULES.md:213-219`; `backlog/README.md:111-113`; `backlog/tasks/M3/T3.4-…md:12`, `T3.5-…md:12`, `T3.6-…md:12`, `T3.11-…md:12`.
- What: T3.4, T3.5 and T3.11 each claim `src/init.c` whole and T3.5 and T3.6 each claim `src/obj-init.c` whole, with no need between T3.4 and T3.5; `check` passes, `coverage` lists all of them as owners, and `cnames` lets each cite any function of the file. Which task ports which function is in the body text only. The collision the path rule will meet in work is the same shape: two tasks of one milestone find their path reaching two functions of one later file, both must own that module file, and `check` refuses the second unless one needs the other; RULES 28 says "claims that function" and stops there.
- Change: `check` refuses two live items of one milestone claiming the same C file whole unless one needs the other (then `init.c` and `obj-init.c` go by function, as F17 asked for the six others); RULES 28 says what the second claimant does: a need, or a new task of the milestone that owns the module file.

**R10. The option list that F10's fix carried over names five options that do not exist at the pin.** Medium. Sure.

- Where: `docs/SPEC.md:52-57`; `backlog/tasks/M1/T1.3-…md:20`.
- What: `pickup_detail`, `show_piles`, `show_labels`, `easy_open` and `easy_alter` are set by the C Borg (`src/borg/borg-init.c:421-440`) and by borg-core, but `option_set` (`option.c:156`) returns false for them at `c14fa18b`. In the eight references' `summary.json`, the options that differ from `list-options.h`'s defaults are `pickup_always` in all eight and `birth_force_descend`, `birth_no_recall` in the synthetic case. The mechanism (the set is an input, hashed) is right; the list is not the oracle's.
- Change: name the options that exist at the pin, and say that the set is read from the reference's `game_options`.

**R11. The corpus: G1 on the eight smoke games is a regression check of birth, the town and dungeon levels 1 to 2; the documents are honest about the depth and understate what else G1 runs.** Medium-low. Sure (the eight summaries were read).

- Where: `docs/SPEC.md:123`; the PR body, *What was not checked*; `docs/handover/2026-12-15-M0-review.md:74`.
- What: per configuration, three games of 20,000 game turns reach `max_depth` 1 (2 with the defaults) at character level 3, with 2,000 to 3,400 player turns; the fourth is a synthetic start at depth 2 that dies within 2,600 turns (36 with the defaults). The handover and Parametrized-Borg#1792 say "dungeon level 3 at most", which is the honest figure; SPEC §5 says "three games of 20,000 turns" without the depth or the player turns. G1 also runs `upstream`, `scenarios` and `scenarios-rules`, none recorded yet (T1.8, P8.13), so "G1 rests on eight smoke games" understates what the gate will replay and overstates what exists today. `full` is asked for (#1792, open, labelled `owner`).
- Change: SPEC §5's `smoke` row states the depth and the player turns; the M1 report says what the eight games do and do not cover.

**R12. F1's fix left `full` in two gate rows.** Low-medium. Sure.

- Where: `docs/SPEC.md:192-193`; `docs/GOALS.md:72`; `PLAN.md:123`.
- What: SPEC §10's G3 ("the Rust Borg's `smoke` and `full` games") and both G4 rows name `full` without the condition `PLAN.md:122` has. G4 is M13's and cannot be evaluated as written while `full` has no reference at the pin.
- Change: the same condition in the three rows, or G4 names `smoke` until `full` exists.

**R13. Two checks cannot run in their milestone, and one vector has no recorder.** Low-medium. Sure for (a), (c), (d); medium for (b).

- Where: `backlog/tasks/M2/T2.12-…md:22`; `backlog/tasks/M3/T3.11-…md:22`; `backlog/tasks/M2/T2.11-…md:22`; `backlog/tasks/M7/T7.7-…md:22`.
- What: (a) T2.12: "the event part of the first transcript (M8's scenarios) replays from then on": M8 is Rules now, and a transcript replays at M9. (b) T3.11: "the driver's `birth` script of the `upstream` suite reaches the same first message": `player-birth` is `player_generate` (`main-test.c:103`), M6's. (c) T2.11: `vec-message` is in no capture task (T1.6's list ends at `vec-util`) and T2.11 owns no capture path (`engine/frontend/vec_z.c` is T1.6's). (d) T7.7: `pick_trap` "against `vec-gen`", which T7.1 does not record.
- Change: (a) and (b) name a check that runs at the task's merge or move to M9 and M6; (c) T1.6 records `vec-message`, or a capture task opens M2; (d) T7.1 records a trap vector.

**R14. D5 says one C file to one module; the M3 tasks split nine C files' parsers over 39 data modules, and the exception is not declared.** Low-medium. Sure.

- Where: `docs/GOALS.md:107-108, 173`; `docs/ARCHITECTURE.md:32`; `backlog/tasks/M3/T3.4-…md:18` ("each as its own module returning its table"), T3.5, T3.7, T3.8.
- What: `init.c`, `obj-init.c` and `mon-init.c` have their parsers in `data/constants.rs`, `data/class.rs`, `data/monster.rs`…; `generate.c`'s in `data/dungeon_profile.rs`, `data/room_template.rs`, `data/vault.rs`; `store.c`'s in `data/store.rs`; `player-quest.c`'s in `data/quest.rs`; `obj-chest.c`'s in `data/chest_trap.rs`; `player-timed.c`'s in `data/player_timed.rs`; `mon-summon.c`'s in `data/summon.rs`. The first review asked for one declared exception for the six shared files; D5, principle 5 and ARCHITECTURE §1 still state the rule without it, and RULES 3 binds sessions to D5 as written.
- Change: the owner declares the exception ("a data file's parser lives in `data/`, one module per data file; the C file's own module gets the rest") in D5 and ARCHITECTURE §1, or the parsers go into their file's module.

**R15. Stale milestone and package numbers after the renumbering.** Low. Sure.

- Where: `docs/SPEC.md:202` ("(M11) … (M12)": M12, M13); `docs/SOURCES.md:58` ("M10's read seam": M11), `:113` ("M10's adapter": M11), `:122` ("M9's frame check": M10); `pins.json` (borg-zoo "M10", borg-cemetery "transcripts for M8", angband-recorder "M9's check"); `docs/ARCHITECTURE.md:176` ("P8.6" is `player-attack.c`; the statistics generator is P9.6) and `:179` ("P9.7" is `save.c`; the burden is `ui-player.c`'s, an M10 package); `backlog/packages/M8/P8.10-…md:18` ("The parser was T3.7's": T3.8's); `backlog/tasks/M2/T2.12-…md:22` ("M8's scenarios"); `backlog/tasks/M3/T3.6-…md:18` (the flavor assignment's entry point is `obj-util.c:flavor_init`; `flavor_assign_random` is its static helper).

**R16. Smaller claims.** Low. Sure.

- `docs/reviews/README.md:32` (F7): "`check --engine-root` passes and is in CI's `backlog` job". `.github/workflows/ci.yml:33-44` runs `check` without the engine root (`engine/angband/` arrives with T1.1) and no job runs `cnames` or `coverage` yet, though `backlog/README.md:61-62` says "CI runs it".
- `backlog/tasks/M1/T1.24-…md:18`: "every entry says which of three things it is"; RULES 29 and `backlog/not-ported.txt` say four, and an `unreachable` entry exists (`old_class.txt`).
- `docs/SOURCES.md:136`: "T1.9 searches before the architecture is fixed" for other Rust ports; T1.9's body does not list the survey.

### The 23 findings of the first review

| | | | |
| --- | --- | --- | --- |
| F1 partly (R12) | F2 partly (R2, R3) | F3 partly (R1, R4) | F4 closed (the names are right; the guard is narrower than the row says: R6) |
| F5 closed (it opened R5) | F6 closed | F7 partly (R16) | F8 partly (R7, R8) |
| F9 closed | F10 partly (R10) | F11 closed | F12 closed |
| F13 closed | F14 partly (R13c) | F15 partly (R13a, R13b) | F16 closed |
| F17 closed (R8, R9 are new) | F18 closed | F19 partly (R5) | F20 closed |
| F21 closed (it opened R7) | F22 closed | F23 closed | |

F22: each correction was checked: 37 parse suites claimed and 38 files in `src/tests/parse`; `z-virt` and `string_append`; the formatter's eight names; `vec-util`; `point_set`; `SQUARE_VIEW` and `SQUARE_SEEN`; the line counts; `z-rand.c:271`.

### The ten questions, where the answers changed the plan

- **The frame (question 3).** The generator (T1.27) and the eight reviewing tasks are in; the cost is R5's fifth bullet: the reviewers must edit the generator they do not own.
- **The state model (question 4).** ARCHITECTURE §3 now carries `l_list`, `aup_info`, the known-object twins, the groups and the heat maps, and §10 the seven proposed answers with the borrow-checker notes. Nothing to add.
- **The milestones (question 5).** The order follows the call graph and the estimates agree with the tasks (M1 41, M2 19, M3 30, M4 18, M7 27; all 396). The exits of M3, M4 and M7 are not yet closed (R1 to R4).
- **The rules (question 8).** 1b, 22, 23, 26, 27, 28 and 29 read consistently with the new structure; 22 against 23, 25, 27 and 29 is R5.
- **Neo Angband (question 9).** The three rules are in SOURCES S4 and in the tool (`not-ported.txt`'s kinds, `cnames` and `coverage` as ratchets, `docs/DEFECTS.md`). The ratchet is weaker than described (R6, R8).
- **The decisions.** D2's corpus statement is now accurate (R11 is about precision). D5 needs the exception R14 describes. The others were not re-examined beyond what the findings touch.

### What I checked, and how

- `python3 scripts/backlog.py check`, `check --engine-root …/borg-reborn-rs/engine/angband`, `pins`, `index | diff - backlog/INDEX.md`, `modules | diff - docs/MODULES.md`, `coverage --engine-root …` (832 ported, 1 partial, 295 not ported, 0 unclaimed), `coverage --through M1, M2, M3, M4, M7`, `cnames --engine-root …` (0), `refresh --dry-run` (0 differ, 142 current) and `sync` (0 changed); the last two read only.
- A static call graph of the top-level `src/*.c` (direct calls, function-like macros, `parser_reg` hooks, `file_parser` and `init_module` tables, the room-builder table), traced from M3's modules, from `prepare_next_level` and `cave_generate`, from M4's view walk and from M2's files, against the claims of the tasks (the M1 stub tasks excluded) and `not-ported.txt`. Every call site named in R1 to R3 was then read in the C.
- Probes in a scratch clone under `/tmp/opencode`; nothing pushed, nothing created on GitHub, `gh` stubbed for `file`: `scope` (a shared registry, another task's file, a stacked PR with and without `--base`, a related pin, a new task file, the exit task's bookkeeping, `not-ported.txt`, the refresh task moving the engine pin), `cnames` (a wrong-file claim, a `` `file:function` `` citation of an absent function, bare citations, a name defined nowhere), `file` in a linked worktree.
- A round trip of every item's front matter through `save()`.
- borg-reborn-rs at `5adfae905` (read only): `harness/reference/*/REFERENCE`, `harness/README.md`, `harness/suites/smoke`, the eight `summary.json`, the defaults of `list-options.h` against each case's `game_options`.
- GitHub (read only): PR #1's comments, issues #2 to #143 (142 open, each with its milestone; 72 tasks, 70 packages), diegoami/Parametrized-Borg#1792 (open, labelled `owner`).

### What I did not check, and why

- The oracle's build and the replay of the smoke key streams: this repository has no oracle yet, and I did not build borg-reborn-rs's. D4's build identity is therefore unchecked.
- The packages of M5, M6 and M8 to M13 beyond their front matter (P5.3, P5.7, P6.6, P8.1, P8.8, P8.10 to P8.13 were read in full). M5's and M6's exits were not traced; they are packages, and the path rule is applied when they are broken down.
- The estimates, beyond the sums.
- The call graph resolves no other function pointers (event handlers, `get_mon_num_hook`, `dun->` hooks): R1 to R3 are lower bounds.
- Task bodies not read in full: M1's T1.1, T1.10 to T1.13, T1.15 to T1.19, T1.22; M2's T2.0, T2.3 to T2.6, T2.8 to T2.10, T2.13.
- `backlog.py labels`, and `file` against GitHub.
- The engine commit of each cemetery recording.

