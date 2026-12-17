# Trace contract, version 1

*Normative for the C oracle's `ANGBAND_TRACE` patches, the Rust engine and
`angband-parity`. The C references are upstream commit
`c14fa18b0c94c29904ce834f243a5d2af1152935`. Trace code is observation-only:
it draws no random numbers, mutates no game state and performs none of saving's
side effects.*

## 1. Observation points and output

An observation is emitted:

1. at every `textui_get_cmd(CTX_GAME)` command boundary, before the next command
   is obtained (`ui-game.c:textui_get_cmd:623-641`);
2. immediately after each successful `cave_generate` return
   (`generate.c:cave_generate:1088-1238`), after the new current chunk and
   player position are installed.

`ANGBAND_TRACE_DIR` selects the output directory. The trace writes `trace.log`;
the RNG patch writes `rng.log`. No output path is implicit in the repository or
user's home directory. Failure to open/write a trace stream is a harness failure,
not a reason to drop an observation.

Replayed keys reach the command boundary through the keymap. `ui-input.c:inkey_ex`
applies `keymap_find(mode, key)` to the key it returns (`ui-input.c:1952-1954`),
so the observation after a recorded key is the one after the command the keymap
maps it to: `pref.prf` maps `3` to `;3`, and `;` is Walk. `keys.log` holds the
keys before the keymap; the table is `keymaps` of `data-after-textui-init.jsonl`
(docs/VECTORS.md) and is part of what a replay needs (docs/SPEC.md §2).

Each trace line is ASCII/UTF-8, one line per observation:

```text
ANGBAND_TRACE 1 <point> <turn> <depth> <player> <level> <monsters> <objects> <rng> <messages>
```

- `point` is `command` or `level`;
- `turn` and `depth` are signed decimal C `int32_t`/`int` values;
- the five digest fields are 16 lowercase hexadecimal digits, FNV-1a 64 as below;
- `messages` is `-` when no `message_add` occurred since the previous
  observation. Otherwise it is a comma-separated sequence of
  `<type>:<text-hex>`, in `message_add` order, repeats included. `type` is the
  C `uint16_t` in decimal; `text-hex` is the lowercase hexadecimal encoding of
  every byte of the C string, excluding its terminating NUL. Commas, colons and
  newlines in text therefore need no special escaping. The pending sequence is
  cleared by emission only, not by reading it.

The five digests are named `player`, `level`, `monsters`, `objects` and `rng`.
Their order in the line is fixed. `messages` is text, not a digest, so a diff
shows the actual first differing message.

## 2. Digest encoding

The C primitive writers `wr_byte`, `wr_u16b`, `wr_s16b`, `wr_u32b`, `wr_s32b`
and `wr_string` define the source widths below; the trace uses the same values
but tags fields explicitly.

Each digest starts with FNV-1a 64 offset `0xcbf29ce484222325`. For each encoded
byte `b`, update `h = (h XOR b) * 0x100000001b3`, modulo 64 bits. Print `h` as
16 lowercase hex digits.

Every field has an explicit field tag before its value: a string tag is encoded
as its unsigned 32-bit byte length in little endian followed by its bytes (no
NUL). Each digest begins with its domain tag and `1` as the contract version.
This prevents two different field layouts from producing the same byte stream.

- `u8`: one byte;
- signed/unsigned 16/32-bit integers: 2/4 bytes little endian, signed values
  first converted modulo the corresponding unsigned width;
- C `int`, C enum and C `bool`: signed 32-bit except `bool`, which is one byte
  zero or one;
- `size_t`/`uint64_t` when a record actually uses them: unsigned 64-bit;
- strings: `u32 byte length` plus bytes; NULL and empty differ (NULL is a one-byte
  zero presence marker; present is one followed by the string encoding);
- pointer/reference identity: a presence byte, then the C index in its declared
  width and its container tag. Never hash an address;
- arrays: fixed arrays in increasing index order without a synthetic count;
  dynamic arrays/lists with `u32 count`, then each element with its index in the
  C's order. A NULL list and an empty list differ;
- records: the record's tag, then fields in the order stated below. Union/tagged
  values have a one-byte variant tag before the selected payload;
- run-length encoding in a save writer is **not** used. Hash the logical field
  values in row-major order, so a change is attributed to the field, not to an
  RLE implementation detail.

A digest never calls `wr_*`: among other side effects, `wr_dungeon` compacts
monsters (`save.c:wr_dungeon:960-978`), and the dummy writers allocate/free
records. The trace encodes equivalent logical markers without doing those
things. Save-time compaction itself is checked by save round-trip tests, not by
mutating an observed game.

## 3. Save-writer field recipes

The saver table is `savefile.c:savers:103-129`. The following list is normative
and is also the inventory `engine/tests/test_trace.py` checks. Helper writers
are included where the saver uses them. Declarations with no definition or no
saver entry (`wr_randarts`, `wr_ghost`, `wr_monster_groups`, `rd_monster_groups`)
are stale API declarations, not silently treated as writers.

### 3.1 Object and monster records

`wr_item` (`save.c:72-198`) encodes, in this order:

```text
item-version marker 0xffff; ITEM_VERSION; oidx;
grid.y; grid.x; tval name; formatted kind name (empty when sval is zero);
pval; number; weight; artifact name or empty; ego name or empty;
effect presence; timeout; to_h; to_d; to_a; ac; dd; ds;
origin; origin_depth; `origin_race` name or empty; notice;
flags[0..OF_SIZE); modifiers[0..OBJ_MOD_MAX);
brand presence then brands[0..brand_max) when present;
slay presence then slays[0..slay_max) when present;
`curses` presence then each curse's power and timeout in [0..curse_max);
for each `el_info` element in [0..ELEM_MAX), res_level then flags;
held_m_idx; mimicking_m_idx;
activation index or zero; time.base; time.dice; time.sides;
inscription string or empty.
```

The object digest additionally encodes every running field/link of `struct
object` (`object.h:422-473`), including the real/known twin link, prev/next and
container-qualified `oidx`, so fields the writer represents indirectly cannot
hide an ownership difference. Dynamic effect/activation data is encoded by its
full record chain, not only its pointer's presence.

`wr_monster` (`save.c:204-256`) encodes:

```text
midx; race name; `original_race` name or "none"; grid.y; grid.x;
hp; maxhp; mspeed; energy; MON_TMD_MAX; m_timed[0..MON_TMD_MAX);
mflag[0..MFLAG_SIZE); known_pstate.flags[0..OF_SIZE);
known_pstate.res_level[0..ELEM_MAX); `mimicked_obj` marker;
held objects in list order, each as wr_item; dummy-held-object marker;
`group_info[PRIMARY_GROUP]` index and role; `group_info[SUMMON_GROUP]` index and role.
```

The monster digest also covers all running `struct monster` fields
(`monster.h:398-433`), including held/mimicked links, target, both group records
and heatmap storage, in C declaration order after the save-facing fields. No
stable replacement ID is invented when the C moves a monster index.

`wr_trap` (`save.c:261-277`) encodes `t_idx`/trap-kind description (or empty), grid.y,
grid.x, power, timeout and flags[0..TRF_SIZE). The level's trap list also carries
the instance's kind/next links and grid identity.

### 3.2 Saver table order

| Saver | Fields and loop order, in addition to cited helpers |
| --- | --- |
| `wr_description` (`save.c:49-66`) | The exact 1024-byte-buffer formatted string: dead `<full_name>, dead (<died_from>)`; otherwise `<full_name>, L<lev> <race> <class>, at DL<depth>`. |
| `wr_randomizer` (`286-308`) | `Rand_value`; `state_i`; three zero compatibility words; `STATE[0..RAND_DEG)`; zero compatibility words through the historical 59-word boundary. `Rand_quick` is added as running RNG state. |
| `wr_options` (`314-336`) | `delay_factor`; `hitpoint_warn`; `lazymove_delay`; sidebar mode or zero; for every named option in increasing `OPT_*` order, option name and `player->opts.opt[i]`; zero sentinel. The running option digest also contains every option slot, including unnamed slots, so absence cannot hide state. |
| `wr_messages` (`339-353`) | `min(messages_num, 80)`; messages oldest first, each text then type. The pending message text sequence remains separately in the line. |
| `wr_monster_memory` (`356-373`) | `MFLAG_SIZE`; for each race with a name and nonzero `pkills` or `thefts`, race name, `pkills`, `thefts`; `No more monsters` sentinel. |
| `wr_object_memory` (`377-402`) | `k_max`; `OF_SIZE`; `OBJ_MOD_MAX`; `ELEM_MAX`; brand/slay/curse maxima; each kind's packed aware/tried/ignored-aware/everseen/ignored-unaware byte in kind order. |
| `wr_quests` (`405-415`) | `quest_max`; each `player->quests` entry's level then `cur_num`. |
| `wr_player` (`418-512`) | `full_name`; `died_from`; `history`; race/shape/class names; `name_suffix`; `hitdie`; `expfact`; age/ht/wt; `STAT_MAX`; stat_max, stat_cur, stat_map and stat_birth arrays; ht_birth/wt_birth/zero/au_birth; body.name/count and each slot type/name; zero padding; au; max_exp/exp/exp_frac/lev; mhp/chp/chp_frac; msp/csp/csp_frac; max_lev/max_depth/recall_depth; old_grid y/x; noise_falloff; noise_grid y/x; skip_cmd_coercion; unignoring; deep_descent; energy; word_recall; `TMD_MAX` and timed array; total_energy; resting_turn; eight zero future words. |
| `wr_ignore` (`515-605`) | `ignore_size` and bytes; `e_max`; `ITYPE_SIZE`; each ego's everseen byte and computed ignore-type set; aware inscription count then each tval/kind/name/note; unaware equivalent; rune inscription count then each rune index/note. |
| `wr_misc` (`611-672`) | `seed_randart`; `seed_flavor`; total_winner; noscore; is_dead; turn; `player->obj_k` flags, modifiers, per-element `el_info.res_level`/`el_info.flags`, brand/slay booleans and curse-power booleans; its ac/to_a/to_h/to_d/dd/ds. |
| `wr_artifacts` (`675-690`) | `a_max`; each artifact upkeep's created/seen/everseen/zero byte in `aidx` order. Randomised artifact content which later turns read is also encoded, even though the stale `wr_randarts` declaration has no writer. |
| `wr_player_hp` (`693-700`) | `PY_MAX_LEVEL`; `player_hp[0..PY_MAX_LEVEL)`. |
| `wr_player_spells` (`703-714`) | `class->magic.total_spells`; `spell_flags` in index order; `spell_order` in index order. |
| `wr_gear` (`716-742`) | `wr_gear_aux` first handles real gear, then known gear; each entry's equipment/other slot code and full `wr_item`; `FINISHED_CODE` after each list. List order is C order. |
| `wr_stores` (`745-765`) | `store_max`; each store's current owner `oidx` or zero and stock_num; each stock entry's known object then real object. The object digest also covers stock links, real/known arenas and every running store field. |
| `wr_dungeon` (`775-869,960-978`) | Player depth; daycount; player grid y/x; `SQUARE_SIZE`; unless dead, current then known chunk as `wr_dungeon_aux`. That helper encodes name-or-Blank, height, width, every square-info byte and feature in row-major order, feeling, feeling_squares, chunk turn, and (when persistent levels are enabled) each connector's x/y/feat/info followed by the sentinel. No compaction is executed. |
| `wr_objects` (`874-911,981-985`) | `wr_objects_aux` handles current then known chunk: `obj_max`; floor lists row-major with `wr_item`; unknown-location/imagined records in increasing `oidx`; dummy marker. NULL/empty and absent object slots differ. |
| `wr_monsters` (`916-932,987-990`) | `wr_monsters_aux` handles current then known chunk: `cave_monster_max`; every index from 1 upward with `wr_monster`. Dead slots are represented explicitly before any save-time compaction. |
| `wr_traps` (`934-958,993-997`) | `wr_traps_aux` handles current then known chunk: `TRF_SIZE`; every square's trap chain row-major; dummy marker. |
| `wr_chunks` (`1002-1046`) | `chunk_list_max`; each persisted chunk in list order with its terrain, objects, monsters and traps; when persistent levels are enabled, name, turn, depth, feeling, `obj_rating`/`mon_rating`, good_item, height, width, feeling_squares and all `FEAT_MAX + 1` feat_count entries. Running noise/scent and all non-saved chunk fields are added below regardless of that option. |
| `wr_history` (`1049-1071`) | `HIST_SIZE`; history length; each entry's type bytes, turn, dlev, clev, artifact name or empty, and event text, in history-list order. |

## 4. Running state added to the saved fields

The saved recipes are necessary, not sufficient. The digests also encode:

- **Every square/chunk:** feat, all info bytes, light, view/seen state, monster,
  object and trap links; name, turn, depth, feeling/counts/ratings/good_item,
  dimensions, feat_count, noise and scent grids, decoy, group table and joins.
  This applies to current, known and persisted chunks. Noise/scent are hashed as
  running state even though the save reconstructs/ages them instead of writing
  the grids (`savefile.c:654-672`; `game-world.c:1256-1288`).
- **Character:** all of `player_state` and `known_state` (`player.h:401-438`);
  all `player_upkeep` fields (`player.h:447-495`), including pending notice,
  update/redraw bits, run/rest/path state and ordered inventory/quiver ID arrays;
  `wizard`, `food`, `hist.next/length`, current depth/grid and the identities of
  tracked monster/race/object/kind. These are values/IDs, never addresses.
- **Game lifecycle:** `character_generated`, `character_dungeon`, `play_again`,
  `character_saved`, `Rand_quick`, `turn`, `daycount`, current/max depth and the
  flavor/randart seeds.
- **Target:** the current target's `grid` and `midx` (`target.h:52-55`), plus
  whether targeting is active where the C keeps it separately.
- **Command queue:** `cmd_head`, `cmd_tail`, `last_command_idx`,
  `repeat_prev_allowed`, `repeating`; every queue slot in C array order; the
  copied `last_command`; and for each command (`cmd-core.h:236-255`) context,
  code, nrepeats, background_command and all four arguments. An argument carries
  its type, `name[20]` including termination and the selected union value
  (string/choice/object ID/number/direction/target/point). Unused bytes are
  represented deterministically from the actual value, never uninitialised
  memory. Repeat count is therefore covered both in each command and through the
  queue state (`cmd-core.c:239-261`).
  **Pointer liveness:** a ring slot is live when it is pending in the modulo
  interval `[cmd_tail, cmd_head)`, is `prev_cmd_idx(cmd_tail)` during an active
  repeat, or is `last_command_idx` while both `repeat_prev_allowed` and that
  command's `game_cmds[]` `repeat_allowed` are true. The copied `last_command`
  is live only when `last_command_idx == -1`, its code is not `CMD_NULL` and it
  is a permitted, repeatable command. Both conditions matter because
  `process_command()` sets `repeat_prev_allowed` even for non-repeatable BUY,
  whose store object can be deleted (`cmd-core.c:329-353`; `store.c:989-1004`).
  These are the records C can read on a later pop/repeat
  (`cmd-core.c:276-323,399-420,468-533`). In every other
  record, string and object arguments are encoded as absent (`NULL`) and are
  never dereferenced: retired slots deliberately retain stale addresses. No
  slot, argument type/name, non-pointer value or repeat bookkeeping is omitted.
- **Messages:** the saved history above and the pending sequence above.
- **Groups and entities:** real and known object twins, held/mimicked objects,
  monster target/group/role/member links, and store real/known stock, all in C
  iteration order.

Static definitions which never mutate need not be rehashed at every boundary;
the build/data digest identifies them. Every mutable table field which a later
turn reads is included: object-kind knowledge/ignore/inscriptions, race
`cur_num/max_num`, lore changes, artifact upkeep and random-artifact content,
flavour assignment, and player option values.

## 5. RNG draw log

A vector capture (`vec-*`, docs/VECTORS.md) restores the random state it replaced, so
the observation lines after it are those of a game without it, but it draws from the
generator and its draws are in this log. A log meant to be compared with another
producer's comes from a case with no vector command.

`09-rng-trace.patch` is enabled only by an `ANGBAND_TRACE` build without
`NDEBUG`. Every actual advancement of the C random state is logged exactly once,
in execution order; a wrapper around an instrumented lower-level draw does not
produce a second entry. One line per draw:

```text
ANGBAND_RNG 1 <sequence> <bound> <result> <file:function:line>
```

`sequence` starts at zero and increments for each logged draw. `bound` and
`result` are the C unsigned decimal values; a genuinely unbounded/state-level
operation uses `0` for bound and says so in a comment at its call site. The final
field is the source location of the instrumented state-advancing operation. The
trace adds no draw and never changes the requested bound. `harness/diff` first
compares observation lines, then uses the sequence to name the first differing
draw and its C site.

## 6. Checks and reporting

`engine/tests/test_trace.py` checks that:

- every saver-table writer and helper above is named in this contract;
- every `wr_*` definition in `save.c`/`savefile.c` is accounted for, and stale
  declarations are explicitly identified rather than mistaken for definitions;
- the guard-off patched copy is source-equivalent to upstream;
- guard-on replay of every smoke case leaves the reference's whole `state.log`
  unchanged, and two runs of the same case have identical `trace.log`/`rng.log`;
- a deliberate one-field test change changes exactly the digest containing that
  field. The check is a matrix (T2.30): the player's current hit points, the
  chunk's reproduction count (level), a race's maximum number (monsters), an object's
  stack size (objects) and `Rand_value` (rng), then three of the running-only state of
  section 4: a square's light, the command queue's repeat count and the target's
  monster. Each mutation is built into the patched tree, the one-turn game is played
  again, play is byte-identical, and every observation that differs differs in that
  digest alone;
- every case, crash, timeout or missing output is reported.

No passing subset is called a suite pass. Rust's parity implementation uses the
same version, field order and encoding; a format change increments the contract
version and re-records every reference.

## 7. The traced references

`harness/reference/smoke-trace/` (suite file `harness/suites/smoke-trace`) is the
transcript level's corpus: the eight smoke games replayed on a Debug build with
`ANGBAND_TRACE` (`CMAKE_BUILD_TYPE=Debug ANGBAND_TRACE=1 harness/build.sh`, whose
`BUILD_ID` says `angband_trace=1` and `c_flags=-DANGBAND_TRACE`). Each case holds
the usual outputs plus:

- `trace.log.xz`: the whole `trace.log`, 12 to 5,723 observation lines;
- `rng.log.xz`: the first 100,000 draws of `rng.log` (all of it for the two cases
  that die early), and in `REFERENCE`: `rng_draws` (the whole log's draws),
  `rng_prefix_draws`, `rng_prefix_sha256` and `rng_sha256` (the whole log's text).
  The whole log is 40,498 to 13.6 million draws, 3 to 729 MB, so it is not
  committed; `harness/suite.sh smoke-trace` regenerates it on the trace build.
- `REFERENCE` also holds the SHA-256 of every log (`trace_log_sha256`, ...), the
  line counts, and `smoke_keys_sha256`, `smoke_state_sha256`, `smoke_messages_sha256`:
  the hashes of the same logs in `harness/reference/smoke/<case>/`, which are equal
  (the trace changes no game).

`summary.json` says `"trace": true`; its `trace_dir`, the recording run's own path,
is recorded as `""`. Recording: build as above, run `harness/suite.sh smoke-trace
OUT` twice (`ANGBAND_BIN` the trace build, `RUN_TIMEOUT_SECONDS` generous), check
that the two runs are byte-identical but for `trace_dir`, then keep each case's
outputs with the five logs and the prefix compressed. The comparator
(`parity::transcript`) accepts a candidate whose `rng.log` is complete: its first
`rng_prefix_draws` draws must equal the reference's draw for draw, and its draw
count and SHA-256 must equal the recorded ones, so a difference after the prefix
is found, by the hash, though not located. `parity check --transcript
smoke-trace/<case> --actual DIR` runs it; it claims no Rust producer.
