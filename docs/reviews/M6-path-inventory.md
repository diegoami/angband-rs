# M6 path and ownership inventory

Traced at the verified T6.1 merge, `e0925ae8e0820d94dca5825fe9b01db203ae829b`,
with the C engine pinned at `c14fa18b0c94c29904ce834f243a5d2af1152935`.
[T6.1 capture recipes](../../parity/reference/character/README.md)

## Reachability

| Inventory | C entries | Reachable | Claimed | Declared exclusions | Unclaimed | Reachable Rust placeholders |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| M6 broad trace before the ownership changes | 3,154 | 3,379 | 3,140 | 23 | 216 | 443 |
| M6 broad trace with the queue claims | 3,156 | 3,379 | 3,142 | 23 | 214 | 443 |
| Captured entry points before the ownership changes | 7 | 443 | 434 | 6 | 3 | 50 |
| Captured entry points with the queue claims | 7 | 443 | 436 | 6 | 1 | 50 |

The broad selector uses the milestone's existing wildcard. It includes
paths that run into generation, combat, commands, saves and frontends. The
focused trace starts at the fixture functions that exercise numeric results
and presentation mechanics. Both are conservative static traces. A C claim
records the owning work. The Rust placeholder count describes implementation
status separately. The M6 traces return nonzero at this baseline. The M5
trace still passes with eight declared file-boundary stubs under #428 and #431.

```sh
python3 scripts/backlog.py path --milestone M6 --engine-root engine/angband --verbose
python3 scripts/backlog.py path --milestone M6 --engine-root engine/angband \
  --entry player_generate,calc_bonuses,get_mon_num,pick_and_place_monster,monster_desc,lore_append_flavor,find_path --verbose
```

## Ownership and prerequisites

| Boundary | Existing ownership and required follow-up |
| --- | --- |
| Monster selection, placement and visibility | `GameData.monsters.records` owns the loaded races. `GameState.chunks` owns the live chunks, and each chunk owns its monster slots. Pass `MonsterRaceId` and `MonsterId` across selection, placement and update boundaries. The generated selection return currently ties a mutable race to the data, RNG and state borrows. The update stub asks for overlapping chunk and monster borrows. T6.24 resolves the signatures before T6.3, T6.5 and T6.9. [#725](https://github.com/diegoami/angband-rs/issues/725) |
| Group membership | Group entry points should resolve the selected monster by ID through the owning chunk. `Chunk.monster_groups` retains group IDs and the C index convention. T6.5 owns the backing group records and membership transitions. The T6.24 signature task covers the shared placement and group boundary. [#700](https://github.com/diegoami/angband-rs/issues/700) · [#725](https://github.com/diegoami/angband-rs/issues/725) |
| RNG | The seeded probes capture the full complex generator after each operation. In Rust, the caller owns one explicit `&mut Rng` for draws in the captured order. Race selection returns an ID before placement borrows mutable state again. Keep deterministic predicates and presentation checks free of new draws. [#725](https://github.com/diegoami/angband-rs/issues/725) |
| Description and lore | Use the loaded race catalogue for identity and the caller's panel result for rendering. The C trace reaches `panel_contains`, which stays with the frontend work in P9.1. T6.25 prepares headless signatures for T6.4 and T6.6 using the existing typed lore slots in `GameState.lore`. [#726](https://github.com/diegoami/angband-rs/issues/726) · [#109](https://github.com/diegoami/angband-rs/issues/109) |
| Visibility-related object knowledge | T6.3 owns `equip_learn_flag` and `equip_learn_element` by function and depends on the existing T6.20 learning work. Its other query and projection files keep their recorded owners. [#698](https://github.com/diegoami/angband-rs/issues/698) |
| Shared player calculations | Reuse the current `calc_bonuses` boundary with `GameData`, the shared point-in-time `GameState`, the mutable player and a separate output state. The weapon override already supports hypothetical equipment without changing the slots. T6.13 owns additional calculation and inventory coverage. [#703](https://github.com/diegoami/angband-rs/issues/703) |
| Queue lifecycle | The capture trace reaches `cmdq_flush` and `cmd_cancel_repeat` through player disturbance. T6.26 brings those two transitions into M6. T6.15 depends on it. T7.8 retains its broader generation work and now depends on the same queue seam. [#727](https://github.com/diegoami/angband-rs/issues/727) · [#93](https://github.com/diegoami/angband-rs/issues/93) |
| Path replay | T6.18 uses T6.13 for unlocking and digging calculations and T6.15 for disturbance, movement and digger queries. Its final claim still includes the full six-file M4 cave comparison. [#709](https://github.com/diegoami/angband-rs/issues/709) |

The two signature tasks have disjoint Rust paths. The queue task owns its
own module. All three explicitly wait for T6.2. The remaining M6 character
birth and lore-output requirements stay recorded in
[PLAN](../../PLAN.md), including the output work in [#428](https://github.com/diegoami/angband-rs/issues/428)
and [#431](https://github.com/diegoami/angband-rs/issues/431).

## Captured-path Rust placeholders

All 50 names below have C source citations. The first two rows include the sole remaining unclaimed C function,
`panel_contains`, and the two newly assigned queue functions.

| C file | Count | Functions |
| --- | ---: | --- |
| `src/cmd-core.c` | 2 | `cmd_cancel_repeat`, `cmdq_flush` |
| `src/game-input.c` | 1 | `panel_contains` |
| `src/gen-util.c` | 2 | `grid_to_i`, `i_to_grid` |
| `src/mon-desc.c` | 1 | `monster_desc` |
| `src/mon-group.c` | 6 | `monster_add_to_group`, `monster_group_assign`, `monster_group_by_index`, `monster_group_index_new`, `monster_group_new`, `monster_group_start` |
| `src/mon-lore.c` | 5 | `get_lore`, `lore_append_flavor`, `lore_is_fully_known`, `lore_learn_flag`, `lore_record_sighting` |
| `src/mon-make.c` | 10 | `add_to_monster_rating`, `get_mon_num`, `get_mon_num_prep`, `mon_create_drop_count`, `mon_create_mimicked_object`, `mon_hp`, `mon_pop`, `pick_and_place_monster`, `place_monster`, `place_new_monster` |
| `src/mon-predicate.c` | 8 | `monster_is_camouflaged`, `monster_is_esp_detectable`, `monster_is_in_view`, `monster_is_invisible`, `monster_is_mimicking`, `monster_is_shape_unique`, `monster_is_unique`, `monster_is_visible` |
| `src/mon-util.c` | 2 | `monster_carry`, `update_mon` |
| `src/player-birth.c` | 2 | `get_history`, `player_generate` |
| `src/player-calcs.c` | 1 | `calc_unlocking_chance` |
| `src/player-path.c` | 1 | `find_path` |
| `src/player-util.c` | 9 | `disturb`, `energy_per_move`, `player_best_digger`, `player_is_resting`, `player_is_trapsafe`, `player_of_has`, `player_resting_cancel`, `player_resting_is_special`, `player_resting_set_count` |

## Broad trace: unclaimed C callees

These are the 214 functions still unclaimed through M6 in the broad trace
after the queue claims. They are retained as open inventory for the
remaining ports and future milestone boundaries.

| C file | Count | Functions |
| --- | ---: | --- |
| `src/cmd-core.c` | 23 | `cmd_copy`, `cmd_disable_repeat_floor_item`, `cmd_get_arg`, `cmd_get_arg_choice`, `cmd_get_arg_string`, `cmd_get_nrepeats`, `cmd_idx`, `cmd_release`, `cmd_set_arg`, `cmd_set_arg_choice`, `cmd_set_arg_direction`, `cmd_set_arg_item`, `cmd_set_arg_number`, `cmd_set_arg_string`, `cmd_set_repeat`, `cmd_verb`, `cmdq_execute`, `cmdq_peek`, `cmdq_pop`, `cmdq_push`, `cmdq_push_copy`, `cmdq_push_repeat`, `process_command` |
| `src/effects.c` | 1 | `effect_simple` |
| `src/game-input.c` | 8 | `check_break`, `confirm_debug`, `get_aim_dir`, `get_check`, `get_quantity`, `map_is_visible`, `panel_contains`, `view_ability_menu` |
| `src/game-world.c` | 4 | `level_by_depth`, `make_noise`, `on_new_level`, `play_ambient_sound` |
| `src/gen-cave.c` | 1 | `arena_gen` |
| `src/gen-chunk.c` | 5 | `chunk_find_name`, `chunk_list_add`, `chunk_list_remove`, `chunk_validate_objects`, `chunk_write` |
| `src/gen-room.c` | 3 | `draw_rectangle`, `fill_rectangle`, `generate_mark` |
| `src/gen-util.c` | 7 | `cave_find`, `cave_find_get_grid`, `cave_find_in_range`, `cave_find_init`, `find_empty`, `place_closed_door`, `uncreate_artifacts` |
| `src/generate.c` | 15 | `calc_mon_feeling`, `calc_obj_feeling`, `cave_clear`, `cave_generate`, `cave_store`, `choose_profile`, `cleanup_dun_data`, `find_cave_profile`, `forget_cave`, `get_join_info`, `get_min_level_size`, `labyrinth_check`, `place_feeling`, `prepare_next_level`, `sanitize_player_loc` |
| `src/mon-attack.c` | 2 | `chance_of_monster_hit_base`, `check_hit` |
| `src/mon-blows.c` | 1 | `blow_index` |
| `src/mon-spell.c` | 10 | `breath_dam`, `mon_spell_dam`, `mon_spell_has_damage`, `mon_spell_is_innate`, `mon_spell_is_valid`, `mon_spell_lore_damage`, `mon_spell_lore_description`, `monster_spell_by_index`, `monster_spell_is_breath`, `nonhp_dam` |
| `src/mon-summon.c` | 1 | `select_shape` |
| `src/obj-chest.c` | 1 | `is_trapped_chest` |
| `src/player-attack.c` | 21 | `attempt_shield_bash`, `blow_after_effects`, `blow_side_effects`, `chance_of_melee_hit`, `chance_of_missile_hit`, `critical_melee`, `critical_shot`, `hit_chance`, `is_debuffed`, `make_ranged_shot`, `make_ranged_throw`, `melee_damage`, `o_critical_melee`, `o_critical_shot`, `o_melee_damage`, `o_ranged_damage`, `player_damage_bonus`, `py_attack`, `py_attack_real`, `ranged_damage`, `test_hit` |
| `src/player-spell.c` | 6 | `player_object_to_book`, `player_spells_free`, `player_spells_init`, `spell_book_count_spells`, `spell_by_index`, `spell_okay_to_study` |
| `src/project-obj.c` | 1 | `inven_damage` |
| `src/project-player.c` | 1 | `adjust_dam` |
| `src/savefile.c` | 7 | `check_header`, `find_loader`, `load_block`, `next_blockheader`, `note`, `savefile_load`, `try_load` |
| `src/score-util.c` | 4 | `highscore_cmp`, `highscore_regularize`, `highscore_valid`, `highscore_where` |
| `src/score.c` | 7 | `build_score`, `enter_score`, `highscore_add`, `highscore_count`, `highscore_read`, `highscore_write`, `total_points` |
| `src/sound-core.c` | 1 | `register_sound_pref_parser` |
| `src/store.c` | 19 | `black_market_ok`, `mass_produce`, `mass_roll`, `store_can_carry`, `store_carry`, `store_choose_owner`, `store_create_item`, `store_create_random`, `store_delete`, `store_delete_random`, `store_find_kind`, `store_get_choice`, `store_is_staple`, `store_maint`, `store_object_absorb`, `store_ownerbyidx`, `store_reset`, `store_shuffle`, `store_update` |
| `src/target.c` | 4 | `target_get_monster`, `target_okay`, `target_set_monster`, `target_sighted` |
| `src/trap.c` | 7 | `hit_trap`, `pick_trap`, `place_trap`, `square_free_trap`, `square_remove_trap`, `square_set_door_lock`, `square_set_trap_timeout` |
| `src/ui-birth.c` | 1 | `ui_init_birthstate_handlers` |
| `src/ui-display.c` | 4 | `init_display`, `subwindow_flag_changed`, `subwindow_set_flags`, `subwindows_set_flags` |
| `src/ui-entry-renderers.c` | 3 | `convert_chars_to_attrs`, `ui_entry_renderer_customize`, `ui_entry_renderer_lookup` |
| `src/ui-event.c` | 3 | `dehex`, `keycode_find_code`, `keypress_from_text` |
| `src/ui-input.c` | 4 | `get_char`, `inkey`, `inkey_aux`, `inkey_ex` |
| `src/ui-keymap.c` | 3 | `keymap_add`, `keymap_make`, `keymap_remove` |
| `src/ui-mon-lore.c` | 2 | `lore_description`, `lore_title` |
| `src/ui-output.c` | 2 | `c_prt`, `prt` |
| `src/ui-prefs.c` | 8 | `finish_parse_prefs`, `parse_prefs_color`, `parse_prefs_entry_renderer`, `parse_prefs_inscribe`, `parse_prefs_keymap_action`, `parse_prefs_keymap_input`, `parse_prefs_message`, `parse_prefs_window` |
| `src/ui-term.c` | 24 | `Term_activate`, `Term_addstr`, `Term_clear`, `Term_erase`, `Term_flush`, `Term_fresh`, `Term_fresh_row_both`, `Term_fresh_row_both_dblh`, `Term_fresh_row_pict`, `Term_fresh_row_pict_dblh`, `Term_fresh_row_text`, `Term_get_cursor`, `Term_gotoxy`, `Term_inkey`, `Term_queue_chars`, `Term_set_cursor`, `Term_what`, `Term_xtra`, `is_padding_changed`, `log_keypress`, `term_init`, `term_nuke`, `term_win_init`, `term_win_nuke` |
