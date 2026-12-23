# M3 report — Reading the game

M3 ports the parser, the data file driver, and the startup sequence for the
39 M3 data files at the oracle pin
`c14fa18b0c94c29904ce834f243a5d2af1152935`. It loads owned records into
`GameData` and returns the mutable startup state separately.

## Implementation structure

The parser and file driver use typed Rust context for callbacks and file
errors. Startup keeps the loaded tables in `GameData` and places the
mutable stores, lore, artifact upkeep, and message state in `GameState`. The
after-store dump is taken from those loaded records. Its table, entry, and
array order follows the C producer.

The phase moved several shared lookup and record types into prerequisite
tasks so readers could use them in the C initialization order. The
graphics suite added a narrow visual preference scope to M3 on the owner's
approval. The later frontend milestones retain their UI work.

## Exit gate

The host gate ran on merged main at
`86e73d8935dbd2e80a11ee3ab417f8a37d871ad8`.
The per-task CI jobs use the pinned container.

- The default workspace test compared each of three Rust loads with the
  same committed after-store fixture. A separate host run used fresh pinned
  C captures made with driver seeds 1, 17, and 314159. Both runs matched 43
  tables and 4,158 entries, or 4,202 records including the header and table
  summaries, for each Rust load. The comparison normalizes JSON object keys
  and preserves table, entry, and array order. The three fresh C files were
  byte-identical.
- The options and graphics-mode dump checks matched the pinned references.
- All 37 required upstream parser suites passed, covering 716 upstream cases
  and 21 additional Rust regression cases. The Rust-only dungeon-template
  suite adds two cases, for 739 passing cases across 38 parser suites. The
  scope assigns `ui_knowledge.c` to M10.
- The original pinned C and Rust `parse/graphics` runners each passed
  `prefs` and `defaults`. The `prefs` case loaded six tile modes. The Rust
  fixture uses the default race and class names already present in the
  loaded tables.
- Formatting, workspace Clippy with warnings denied, and workspace tests
  passed. The Python script and harness suites passed 106 and 19 tests.
  Backlog consistency, C symbols, coverage, scope, pin, generated registries,
  draw order, generated signatures, stub inventory, and type audits passed.
- The M3 path audit reached 772 functions. It found 766 claims, six declared
  exclusions, and zero unclaimed functions.
- The exit task synchronized backlog status with GitHub REST using
  `backlog.py sync --write`.

### Reproduce the after-store comparison

The oracle captures this boundary during module initialization, before
`init_angband` calls `Rand_init`. Rust's `GameData::load` copies the requested
seeds into `GameState` and passes a default RNG to initialization. The three
loads verify the same startup data boundary. Seed-dependent comparisons
belong at a later boundary. [M3 review finding F1](https://github.com/diegoami/angband-rs/issues/365)

Run from the repository root with the usual oracle build tools and Rust
workspace toolchain. The capture directories contain the C build identity
alongside each dump. The test reports `4202 records` for each seed.

```sh
flock /tmp/angband-validation.lock bash <<'SH'
set -euo pipefail
oracle=$(BUILD_NAME=m3-after-store-proof harness/build.sh)
captures=$(mktemp -d "$PWD/build/m3-captures.XXXXXXXX")
for seed in 1 17 314159; do
    case_file="$captures/seed-$seed.case"
    printf 'seed %s\n--\ndump-data after-store-init\nquit\n' "$seed" > "$case_file"
    ANGBAND_BIN="$oracle" RUN_TIMEOUT_SECONDS=120 \
        harness/run.sh "$captures/seed-$seed" "$case_file"
done
dump=data-after-store-init.jsonl
cmp "$captures/seed-1/$dump" "$captures/seed-17/$dump"
cmp "$captures/seed-1/$dump" "$captures/seed-314159/$dump"
ANGBAND_M3_ORACLE_CAPTURES="$captures" \
    cargo test -p angband-parity --test data_dump -- --nocapture
SH
```

### Parser suite results

| Suite | Passing cases | Pinned upstream cases |
| --- | ---: | ---: |
| `parse/a-info` | 29 | 29 |
| `parse/blowe` | 14 | 14 |
| `parse/blowm` | 11 | 10 |
| `parse/body` | 6 | 5 |
| `parse/brand` | 12 | 11 |
| `parse/c-info` | 48 | 48 |
| `parse/curse` | 28 | 27 |
| `parse/e-info` | 30 | 30 |
| `parse/f-info` | 24 | 23 |
| `parse/flavor` | 4 | 4 |
| `parse/graphics` | 2 | 2 |
| `parse/h-info` | 5 | 3 |
| `parse/hints` | 1 | 1 |
| `parse/k-info` | 40 | 40 |
| `parse/lore` | 1 | 1 |
| `parse/mbase` | 10 | 9 |
| `parse/mspell` | 23 | 23 |
| `parse/names` | 5 | 5 |
| `parse/objact` | 18 | 16 |
| `parse/objbase` | 11 | 11 |
| `parse/objprop` | 21 | 20 |
| `parse/p-info` | 26 | 25 |
| `parse/pain` | 5 | 4 |
| `parse/parser` | 32 | 32 |
| `parse/partrap` | 34 | 34 |
| `parse/pit` | 20 | 20 |
| `parse/pprop` | 8 | 7 |
| `parse/proj` | 20 | 19 |
| `parse/ptimed` | 37 | 36 |
| `parse/r-info` | 50 | 50 |
| `parse/realm` | 8 | 8 |
| `parse/slay` | 14 | 13 |
| `parse/store` | 5 | 5 |
| `parse/v-info` | 9 | 8 |
| `parse/world` | 2 | 1 |
| `parse/z-info` | 97 | 95 |
| `parser/shape` | 27 | 27 |
| `parse/dungeon-templates` (Rust-only) | 2 | 0 |

The Rust CI job audits the workspace test log using
`python3 scripts/check-parser-suites.py <workspace-test-log>`.

## Merged implementation tasks

The linked handover notes record the checks and limits for each task.

| Task | Scope | Issue | PR | Merge | Evidence |
| --- | --- | --- | --- | --- | --- |
| T3.0 | Source refresh | #43 | #282 | `d539a5f` | [Handover](../handover/2026-12-19-T3.0-source-refresh.md) |
| T3.1 | The data vectors from the oracle | #44 | #283 | `a32bacd` | [Handover](../handover/2026-12-19-T3.1-data-vectors.md) |
| T3.2 | Port parser.c and datafile.c | #45 | #286 | `434dabe` | [Handover](../handover/2026-12-19-T3.2-parser-datafile.md) |
| T3.3 | Port randname.c and the names file | #46 | #291 | `0c74118` | [Handover](../handover/2026-12-19-T3.3-randname.md) |
| T3.4 | Port the simple tables of init.c | #47 | #342 | `92c54e0` | [Handover](../handover/2026-12-20-T3.4-simple-tables.md) |
| T3.5 | Port the tables of the fight | #48 | #348 | `cda6b85` | [Handover](../handover/2026-12-20-T3.5-fight-tables.md) |
| T3.6 | Port the object tables | #51 | #355 | `a131795` | [Handover](../handover/2026-12-20-T3.6-object-tables.md) |
| T3.7 | Port the monster tables | #52 | #354 | `2faf68c` | [Handover](../handover/2026-12-20-T3.7-monster-tables.md) |
| T3.8 | Port the dungeon and shop tables and the graphics modes | #49 | #346 | `c17ea3c` | [Handover](../handover/2026-12-20-T3.8-dungeon-tables.md) |
| T3.9 | Port option.c: the options table | #50 | #306 | `b79aedd` | [Handover](../handover/2026-12-19-T3.9-options.md) |
| T3.10 | Port the lookups the data files call | #53 | #358 | `d9082cd` | [Handover](../handover/2026-12-20-T3.10-data-lookups.md) |
| T3.11 | Port init_angband and build GameData | #54 | #359 | `32a1eff` | [Handover](../handover/2026-12-20-T3.11-init-gamedata.md) |
| T3.13 | Fail Cargo when a ported upstream test case fails | #273 | #281 | `8d112cb` | [Handover](../handover/2026-12-18-T3.13-upstream-suite-exit.md) |
| T3.14 | Give the data parser owned Rust signatures | #284 | #285 | `44824d7` | [Handover](../handover/2026-12-19-T3.14-parser-signatures.md) |
| T3.15 | Match glibc when alternate %g rounds into exponent notation | #274 | #287 | `f7c37b5` | [Handover](../handover/2026-12-19-T3.15-form-carry.md) |
| T3.16 | Match glibc iswprint in the pinned C.UTF-8 locale | #275 | #288 | `934d057` | [Handover](../handover/2026-12-19-T3.16-c-utf8-iswprint.md) |
| T3.17 | Give the names parser and generator owned signatures | #289 | #290 | `f483553` | [Handover](../handover/2026-12-19-T3.17-names-signatures.md) |
| T3.18 | Port shared parser name lookups | #292 | #293 | `cb65ab1` | [Handover](../handover/2026-12-19-T3.18-parser-name-lookups.md) |
| T3.19 | Retain named expression bases | #294 | #295 | `824b5ff` | [Handover](../handover/2026-12-19-T3.19-named-expression-bases.md) |
| T3.20 | Give shared effect parsers typed inputs | #296 | #297 | `14865dd` | [Handover](../handover/2026-12-19-T3.20-effect-parser-signatures.md) |
| T3.21 | Port the shared effect parser routines | #298 | #299 | `359b881` | [Handover](../handover/2026-12-19-T3.21-shared-effect-parser.md) |
| T3.22 | Give the basic table readers owned signatures | #300 | #301 | `d88d565` | [Handover](../handover/2026-12-19-T3.22-basic-table-signatures.md) |
| T3.23 | Give dungeon and graphics readers owned signatures | #302 | #303 | `0d13ac7` | [Handover](../handover/2026-12-19-T3.23-dungeon-parser-signatures.md) |
| T3.24 | Give option pages and file hooks owned signatures | #304 | #305 | `99315d1` | [Handover](../handover/2026-12-19-T3.24-option-signatures.md) |
| T3.25 | Give brand and projection readers owned signatures | #307 | #308 | `98aa12e` | [Handover](../handover/2026-12-19-T3.25-brand-projection-signatures.md) |
| T3.26 | Port the brand and projection readers | #309 | #310 | `9464e4c` | [Handover](../handover/2026-12-19-T3.26-brand-projection-readers.md) |
| T3.27 | Give the activation reader owned signatures and text | #311 | #312 | `2e67be3` | [Handover](../handover/2026-12-19-T3.27-activation-signatures.md) |
| T3.28 | Give the constants reader owned signatures | #313 | #314 | `53ba413` | [Handover](../handover/2026-12-19-T3.28-constants-signatures.md) |
| T3.29 | Pass file parser context to finish callbacks | #315 | #319 | `1d57152` | [Handover](../handover/2026-12-19-T3.29-contextual-finish.md) |
| T3.30 | Accept C strings in the expression parser | #316 | #323 | `d2b4e4f` | [Handover](../handover/2026-12-20-T3.30-expression-cstr.md) |
| T3.31 | Port the shared object type name lookups | #317 | #325 | `07848eb` | [Handover](../handover/2026-12-20-T3.31-tval-lookups.md) |
| T3.32 | Give template readers owned byte-preserving records | #318 | #326 | `ada5ab3` | [Handover](../handover/2026-12-20-T3.32-template-records.md) |
| T3.33 | Give the remaining basic readers owned text and history state | #320 | #328 | `9508e29` | [Handover](../handover/2026-12-20-T3.33-basic-reader-records.md) |
| T3.34 | Give the monster base, pain, and slay readers owned types | #321 | #332 | `2e2f015` | [Handover](../handover/2026-12-20-T3.34-monster-base-slay-types.md) |
| T3.35 | Port the early monster base and pain readers | #322 | #335 | `539cefd` | [Handover](../handover/2026-12-20-T3.35-monster-base-readers.md) |
| T3.36 | Give the remaining player data readers owned parser records | #324 | #334 | `996815a` | [Handover](../handover/2026-12-20-T3.36-player-reader-records.md) |
| T3.37 | Port the slay table before timed effects | #327 | #339 | `ede5b54` | [Handover](../handover/2026-12-20-T3.37-slay-reader.md) |
| T3.38 | Give shop, quest, and chest-trap readers owned parser records | #329 | #341 | `d0aad87` | [Handover](../handover/2026-12-20-T3.38-world-reader-records.md) |
| T3.39 | Give data-record lookups typed tables | #330 | #343 | `ca2e198` | [Handover](../handover/2026-12-20-T3.39-data-lookup-records.md) |
| T3.40 | Port early lookups for the class, object, quest, and shop readers | #331 | #344 | `f65288c` | [Handover](../handover/2026-12-20-T3.40-early-record-lookups.md) |
| T3.41 | Give terrain, trap, curse, and object-property readers typed state | #333 | #345 | `b2420b9` | [Handover](../handover/2026-12-20-T3.41-fight-reader-records.md) |
| T3.42 | Read class, book, and spell data after object kinds | #336 | #357 | `ec56af6` | [Handover](../handover/2026-12-20-T3.42-class-reader.md) |
| T3.43 | Give the class reader owned parser records | #337 | #350 | `1a790b0` | [Handover](../handover/2026-12-20-T3.43-class-reader-records.md) |
| T3.44 | Record the M2 findings about unspecified C results | #276 | #338 | `7c13401` | [Handover](../handover/2026-12-20-T3.44-m2-behavior-docs.md) |
| T3.45 | Run both graphics parser cases with loaded data | #340 | #362 | `86e73d8` | [Handover](../handover/2026-12-20-T3.45-graphics-parser-suite.md) |
| T3.46 | Give the object readers owned parser records | #347 | #351 | `51c49ee` | [Handover](../handover/2026-12-20-T3.46-object-reader-records.md) |
| T3.47 | Give the monster readers owned parser records | #349 | #352 | `77d7179` | [Handover](../handover/2026-12-20-T3.47-monster-reader-records.md) |
| T3.48 | Give data initialization owned state | #353 | #356 | `bdf4e3d` | [Handover](../handover/2026-12-20-T3.48-data-init-state.md) |
| T3.49 | Give the graphics preference reader owned state | #360 | #361 | `433c088` | [Handover](../handover/2026-12-20-T3.49-graphics-preference-types.md) |

T3.12 (#55) records the exit evidence and opens the milestone review.

### Author record

The Codex session recorded OpenAI Codex as the authoring tool for T3.10,
T3.11, T3.12, T3.42, T3.45, T3.48, and T3.49. The model family is
unrecorded for the remaining tasks. The repository records those commits
under the owner's Git identity. The owner chooses the reviewer.

## Limits and open issues

The gate covers data loading, startup, parser behavior, options, and
graphics preferences reached by the two graphics tests. Later milestones
cover gameplay, birth, the remaining preference directives, and UI
rendering. The C and Rust executables are compared through the recorded
data boundaries.

M2 findings #273 through #276 closed during M3. The outstanding findings
include M2 report wording (#277), message event bytes (#278), RNG trace
locations (#279), and mutation coverage (#280). Other open issues include
undefined vector inputs (#240), C citations in the RNG source (#257), and
backlog refresh concurrency (#159).

### Oversized slay, brand and curse tables

At the C pin, each finish handler reports `PARSE_ERROR_TOO_MANY_ENTRIES`
above 254 records. It still installs a truncated table with slot zero
reserved, sets its maximum to 255 and returns the error
(`obj-init.c:finish_parse_slay:813-845`,
`obj-init.c:finish_parse_brand:986-1019`,
`obj-init.c:finish_parse_curse:1371-1412`). The Rust finish handlers also
set the maximum to 255 and return `TooManyEntries` without publishing a
table. The curse handlers in both languages still check the weight
adjustments and retain the oversized-table error if an adjustment fails.

The C startup quits on that parser error (`init.c:init_arrays:4480-4481`).
The Rust startup returns `FileParseError::Quit` before returning loaded
state (`angband/src/data/init.rs`). The error paths were checked in source.
The shipped files contain 11 slays, 10 brands and 27 curses, so the
startup capture exercises the successful paths.
[M3 review finding F14](https://github.com/diegoami/angband-rs/issues/378)

### After-store table coverage

The raw `after-store-init` reference has 69 tables and 100,185 entries.
The M3 projection selects 43 tables and 4,158 entries for the 39 data
files and the state they load. The other 26 tables contain 96,027 entries.
[M3 review finding F11](https://github.com/diegoami/angband-rs/issues/375)

| Scope | Tables outside the M3 projection | Entries |
| --- | --- | ---: |
| M5 object allocation, ignore levels and runes | `alloc_ego_table`, `ego_ignore`, `ignore_level`, `money_type`, `obj_alloc`, `obj_alloc_great`, `obj_total_tval`, `obj_total_tval_great`, `runes` | 93,453 |
| M6 monster allocation | `alloc_race_table` | 617 |
| Runtime monster-base selection | `monster_base_singletons` | 2 |
| M10 UI entries, knowledge and keymaps | `keymap_state`, `ui_entries`, `ui_entry_renderer_state`, `ui_entry_renderers`, `ui_entry_state`, `ui_knowledge_state` | 74 |
| M10 visual dump state | `visual_features`, `visual_flavors`, `visual_monsters`, `visual_objects`, `visual_projections`, `visual_traps`, `visuals_cyclers`, `visuals_flickers`, `visuals_race_cycles` | 1,881 |

`monster_base_singletons` holds `kin_base` and `shape_base`. Both values
are `null` at the captured startup boundary. The C sets them during
monster shape selection (`mon-util.c:monster_change_shape:1594-1664`), so
the table represents runtime monster selection state. The projection
includes `object_kind_singletons`, which holds four object-kind references
initialized with the loaded artifact data.

### Form and utility vector provenance

The committed `form.json` and `util.json` captures carry `inputs_dirty: yes`.
Their `git_rev` identifies the checkout's commit at capture time. The
`source_sha256` incorporates the oracle input files as they were built,
including the pending changes. Those inputs match the following committed
trees. [M3 review finding F5](https://github.com/diegoami/angband-rs/issues/369)

| Capture | Recorded `git_rev` | Commit with the recorded oracle inputs | Recorded `source_sha256` |
| --- | --- | --- | --- |
| `vec-form` | `434dabe` | `f7c37b579b4b1f1c7dc5d9138d6f2ca75a57ffd9` | `da274ae55768e4e9a8e8138178d65d348b767a7b24ba7f05c4c5872030c194c0` |
| `vec-util` | `f7c37b5` | `934d05708c30b939d4b092d023044e1380fc6d32` | `0b2c8f2d267c2b06bafc96f005c52b6d5ac36a04793e33f1bb2e2a07798445e0` |

The check hashed the sorted oracle input paths and Git blob IDs using the
build-input format in `harness/identity.sh`. To verify either row, run
`harness/identity.sh source-hash oracle` in a clean checkout of its matching
commit. Both captures record GCC 13.3.0, glibc 2.39, and the same pinned C
revision. The utility capture includes `C.UTF-8` printability for that libc.
The original build records preserve the actual checkout and runtime used to
capture those cases. A clean rebuild has a different strict build identity
because the Git revision and dirty-input flag differ.

## M4 breakdown

The six filed M4 tasks total 15 lane-days. Source refresh and oracle
vector capture precede chunk predicates, square behavior, and sight and
map work. T4.4 reuses the trap lookup delivered in T3.45. The M4 path
audit reached 192 functions, with 187 claimed, five declared exclusions,
and zero unclaimed. M4 starts after the owner accepts the M3 review.

| Task | Estimate | Needs | Scope |
| --- | ---: | --- | --- |
| T4.0 | 1d | T3.12 | Source refresh |
| T4.1 | 2d | T1.4 | The cave vectors from the oracle |
| T4.2 | 3d | T1.15, T2.13, T4.1 | Port cave.c: the chunk and its grid functions |
| T4.3 | 4d | T4.2 | Port cave-square.c: the square |
| T4.4 | 4d | T4.3, T3.45 | Port cave-view.c and cave-map.c: sight and the map |
| T4.6 | 1d | T4.0, T4.2, T4.3, T4.4 | M4 exit: the milestone report and the review |
