# Oracle vector format

*T1.6 defines the Z-layer capture format. These are C outputs used by the later
parity crate, not a claim that the Rust implementation exists yet.*

## File and provenance

Every `parity/reference/z/<name>.json` file is deterministic UTF-8 JSON:

```json
{
  "format": "angband-rs/vector@1",
  "name": "vec-rng",
  "build": {
    "impl": "oracle",
    "engine_upstream": "c14fa18b...",
    "source_sha256": "...",
    "binary_sha256": "...",
    "cc": "cc (Ubuntu 13.3.0-...) 13.3.0",
    "arg_order": "rtl"
  },
  "cases": [
    { "name": "quick-seed-0", "seed": 0, "draws": 100000 }
  ]
}
```

`build` contains every `key=value` line of the capturing binary's `BUILD_ID`, in
file order, as JSON strings. The example elides the other identity fields. Cases
then carry explicit inputs and outputs: numbers, booleans, strings, nulls, arrays
and hexadecimal byte strings as named. A field's order is fixed by the C capture
code. No wall time, host-dependent pointer or uninitialised byte is included.

The driver commands are `vec-rng`, `vec-dice`, `vec-expr`, `vec-bitflag`,
`vec-queue`, `vec-quark`, `vec-textblock`, `vec-form`, `vec-color`, `vec-util`
and `vec-message`. A command takes no arguments and writes `<name>.json` beneath
the run output (`vec-rng` writes `rng.json`). Existing files are not overwritten.
The normal run still writes its logs and summary, so capture failure is visible
to `harness/run.sh`.

Capture through the harness so `BUILD_ID` accompanies the run. Each committed
file must be captured twice in separate fresh directories and compare byte for
byte. `engine/tests/test_vectors.py` performs exactly that check for all eleven
commands without writing into the references:

```sh
ci/run.sh env BUILD_NAME=oracle-trace-debug ANGBAND_TRACE=1 \
  CMAKE_BUILD_TYPE=Debug harness/build.sh
ci/run.sh python3 -m unittest discover -s engine/tests -p 'test_vectors.py' -v
```

`ANGBAND_BIN` selects another traced Debug binary. The harness gives each child a
120-second limit and the test runner has an outer limit too; a timeout is a failed
capture, never an omitted case.

The reference integrity test checks the recorded compiler for vectors, data
dump headers and committed `BUILD_ID` files. It uses the Ubuntu GCC package
and version pinned in `ci/Dockerfile`. The harness suite check uses that
same pin. The build records retain libc, CMake and the other fields used
for reproducing a capture.

## RNG vectors

`rng.json` covers quick and WELL1024a modes at seeds 0, 1, 305419896 and
4294967295. Each of those eight cases performs exactly **100,000 iterations**.
The case's `rotation` array is the normative function sequence, with aspect and
level selection recorded beside it. It covers `Rand_div`, both `randint` forms,
range/spread/chance helpers, damage rolls/calculation, `m_bonus` and its aspects,
`Rand_normal`, `Rand_sample`, `random_chance_check`/`scaled`, and `randcalc` plus
its validity/variation checks.

For every result, FNV-1a 64 starts at `14695981039346656037`; each result is
hashed as four little-endian bytes, multiplying by `1099511628211` after each
byte. The file includes the resulting digest, the first and last eight results,
final `Rand_value`, `state_i`, and a digest of all 32 final `STATE` words. Thus
every draw affects the vector without storing a hundred-thousand-element array.
A wrong draw order, bound, signed conversion or state update changes the digest.

`Rand_simple` has a separate 1,000-draw case over bounds 1, 2, 17 and 1,000,000.
Its digest hashes each bound then result. At the pin this external, non-game
generator mixes time and PID into its private state. For capture only, a Debug
`ANGBAND_TRACE` build with `ANGBAND_VECTOR_CAPTURE=1` uses the equivalent of time
0 and PID 1, whose XOR contribution is one. It still logs the draw. Normal traced
and untraced games never take this substitution; it is a capture input, not a
change to the gameplay RNG.

## Other Z-layer vectors

- **dice.json**: valid, malformed and variable-bearing dice strings; accepted
  state and resolved base/dice/sides/m_bonus; evaluation at every aspect with a
  bound expression; and a fixed-state roll. The empty string and divide/operator
  failures remain cases, not skipped inputs.
- **expr.json**: operation inputs and per-call results, final values for valid
  expressions, copy equality, custom base values, negation, truncation, invalid
  operators/operands, zero division, null input/expression and operation limits.
- **bitflag.json**: sizes zero through three; raw bytes; membership/count/next,
  predicates, on/off/negate, union/intersection/difference, copy/wipe/setall and
  varargs test/set/clear/mask. Size zero deliberately uses no real flag index.
- **queue.json**: circular queue wrap, pop and resize results, then priority
  queue input priorities/payloads, peek, push-pop, resize, pop order and validity.
- **quark.json**: duplicate strings, empty and UTF-8 text, returned indices,
  duplicate reuse and every index-to-string lookup. The capture resets the quark
  package first, so unrelated initialization cannot renumber the cases.
- **textblock.json**: appended formatted/plain/coloured/pict/textblock content,
  wide-character values and attributes, plus line starts and lengths at widths
  5, 10 and 80.
- **form.json**: `strnfmt` return value and output bytes as hex, bounded
  `strnfcat` end/output bytes as hex, mixed integer/string/hex/char conversions,
  padding, precision, truncation,
  one-byte buffers, percent handling and the resizing `format` interface. Every
  case passes the format exactly the arguments it consumes (the first recording
  read one too many in `mixed` and the wrong one in `percent`: T2.40 corrected
  both and re-recorded). T2.40 (#245) adds 48 real-conversion cases: `%f %F %e %E
  %g %G` with default and explicit precision, width, left-justification, `+`,
  space, `0` and `#` flags, ties and carries, negative zero, `1e100`, `DBL_MAX`,
  the smallest subnormal, infinities, NaN, and truncation at the buffer's end.
  Each records the format, the buffer size, the value's IEEE bits
  (`value_bits`), the return value and the output as hex: the double passed to
  the C formatter is the site under test (RULES 26), the only real-number
  computation M2 ports.
- **color.json**: every colour's name, index character, character lookup, reverse
  text lookup, RGBA table, per-attribute translations and `get_color` results;
  gamma tables 128, 192, 256 and 300 include samples and a digest of all 256
  entries. The C's integer gamma algorithm is used as-is.
- **util.json**: UTF-8 length/clip/forward/backward movement, UTF-32 conversion
  limits and invalid values, DJB2 hashes, case/prefix/suffix/string searches,
  copy/append truncation, case conversion, escaping/unescaping, hex parsing,
  spaces/vowels, guarded 32/16-bit arithmetic, GCD, rational construction/product/
  sum/scaling/remainder, mean and variance. Binary output uses explicit hex.
  The UTF-32 conversion's output buffer keeps a NUL as its last byte, so a limit
  of 0 (which writes nothing, not even a terminator) records the 31 bytes the
  driver set and `valid-limit-0-untouched: true`; no byte beyond the array is read
  (T2.26).
- **message.json**: formatted `msg`/`msgt`, separated and consecutive repeats,
  types, colours, lookups and sound names; every current message's text/type/
  count/colour newest first; then 2,050 distinct additions prove the 2,048-entry
  eviction boundary by count and newest/oldest text.

The C function's actual output is recorded in every case. The milestone review
can mutate any formula, ordering, bound or representation and see the affected
field/digest change. T1.22 supplies the Rust loaders and `parity check` commands;
their absence in this task is not presented as parity.

## Initialized static-data dumps

T1.7 adds canonical JSON Lines files, one per named boundary (the M1 review's F22
separated the last two):

| Boundary | File | Taken |
| --- | --- | --- |
| `after-store-init` | `data-after-store-init.jsonl` | immediately after `store_init`, the last module that reads a data file |
| `after-init` | `data-after-init.jsonl` | the end of `init_angband()`: the first status event of `textui_init()`, which `main.c` calls right after it, before it loads a pref file |
| `after-textui-init` | `data-after-textui-init.jsonl` | where the script's `dump-data after-textui-init` stands: after `textui_init()`, so with the pref files, the knowledge menus and the keymap loaded; the recorded one is before birth |

`after-store-init` and `after-init` are captured at their boundary, wherever the script
names them; `after-textui-init` is taken at the script position, so a dump taken later in a
script holds whatever the game has changed since (kind awareness, lore, ignore lists), and
only the one taken before the first key is initial data. **At the pin the first two hold the
same tables**: nothing between `store_init` and the end of `init_angband` changes a dumped
table. `textui_init()` then adds the knowledge menus (`ui_monster_categories`) and the
keymap (`keymaps`) and rewrites seven tables: the five `visual_*` tables the pref files set
and the two state tables `ui_knowledge_state` and `keymap_state`. `engine/tests/test_data_dump.py`
and `parity/tests/references.rs` check these relations, so a pin that changes them fails there.
The Rust side checks the first two with `parity check --data`; the third is loadable
(`DataKind::AfterTextuiInit`) and has no comparison command until a producer can emit it.

Every file starts with:

```json
{"record":"header","format":"angband-rs/data-dump@1","boundary":"after-init","build":{}}
```

`build` contains every `BUILD_ID` key/value, as strings. Each table has a summary
`{"record":"table","table":"objects","count":N}` and exactly N entries in C order:
`{"record":"entry","table":"objects","index":I,"fields":{...}}`. `fields`
preserves declaration order and includes every scalar, string, fixed/dynamic
array, bit set and nested record. Linked lists use traversal indices. A record
pointer becomes a deterministic table/index/reference object, never an address.
Arrays include only their logical extent, never uninitialised tail capacity.
Parser links or strings which upstream has genuinely freed carry an explicit
status marker instead of an unsafe dereference; no live field is omitted as
merely private. The oracle's read-only accessors for private tables are guarded
by `USE_ORACLE` and do not alter game behavior.

**The replay keymap** (T2.15, the M1 review's F2). The keymap is not game data: `textui_init()`
loads it from `pref.prf` after `init_angband()`, and `inkey_ex` applies it to every
key, replayed ones included (SPEC.md §2). Two tables carry it. `keymap_state` has one
entry: `initialized`, `modes` (2), `n_orig`, `n_rogue`, and the probe domain
(`probe_codes` 65536, `probe_mods` 32). It is `initialized: false` at
`after-store-init` and `after-init`, where no `keymaps` table follows, and true at
`after-textui-init`.
`keymaps` has one entry per trigger and mode, ordered by mode (`original` 0,
`roguelike` 1), `trigger_code`, `trigger_mods`: `trigger_text`, `n_actions`,
`actions` (each `{type, code, mods}`, in order) and `action_text`. Upstream keeps the
list private and offers only `keymap_find`, so the oracle asks it for every
(code 0 to 0xffff, mods 0 to 0x1f) in both modes, which covers every ASCII code,
the special keys and `ESCAPE`; the list order and the `user` flag are not
observable and are not recorded. Completeness is checked outside the C: at the pin
`pref.prf` has 259 `keymap-input` lines, and the dump has 259 entries (118 and 141).

The dump includes `z_info` itself, all 39 parser-read data domains, their nested
records and later derived tables. Table counts agree with the corresponding
`z_info` maxima and the actual entry sequence. There is no partial-table-access
exclusion. Raw output is UTF-8 JSONL with escaped strings or explicit byte hex,
never struct padding, addresses or wall time.

`dump-options` retains `options.jsonl`, one `option` record per named option with
index, name, description, kind, default and page. `dump-graphics` retains
`graphics.jsonl`, one `graphics` record per mode with its ID, blend/overdraw/cell
settings and path/pref/file/menu names. These outputs accompany the same
BUILD_ID-bearing capture and are compared byte for byte as well.

```sh
ci/run.sh harness/build.sh
ci/run.sh python3 -m unittest discover -s engine/tests -p 'test_data_dump.py' -v
```

The test runs both boundaries plus options/graphics twice and compares every
output byte. It checks the schema, required domains, nonempty tables, entry counts
and indices, `z_info` count agreement, and option/graphics fields. As with the Z
vectors, T1.22's later Rust checks are not claimed here.

## Cave vectors (T4.1)

The cave commands use the original synthetic fixture in
`engine/frontend/vec_cave.c`. The fixture has a lit room, a dark room,
passages, doors and rubble, plus an isolated row with one square per terrain
feature index. The test player carries no equipment. The chunk contains no
items, monsters or feeling markers. The fixture attaches named traps with
fixed powers and timeouts through the pinned `square_set_trap` function.
Run the commands before entering a dungeon.

Each command takes no arguments and writes `vec-<name>.json` with the
`angband-rs/vector@1` header and the capturing binary's `BUILD_ID`. Grid
coordinates are `[x,y]` with zero at the upper left. The `fixture` presents
its map rows, a legend of `[glyph,feature,room,glow]`, square flags as
`[grid,flag]`, and traps as `[grid,kind,power,timeout,visible]`. Cells to the
right of the map and below it are permanent wall, except at `gallery_row`.
The gallery square at `x = feature + 1` has that feature.

- `vec-cave` records terrain and grid predicates in the order of the named
  predicate arrays. A predicate result is `0` or `1` at the corresponding
  string position. Grid cases include the occupant, raw light,
  neighboring floor count and `next_grid` results for directions 1 through
  9. Wall adjacency and staircase predicates require an interior grid. The
  chunk case combines feature counts, the decoy coordinate and the result of
  counting known floors around the test player.
- `vec-view` and `vec-mapinfo` reposition the test player at the recorded
  coordinates, call `update_view`, then capture each grid in row-major order.
  The `columns` array names the values in each tuple. View output includes
  raw square light, `SQUARE_VIEW` and `SQUARE_SEEN`. Map info captures what
  the player can see or remembers, including mimicked terrain indices and
  the visible trap index. Absent traps are `null`.
- `vec-distance` calls `distance`, `los` and `motion_dir` on named grid pairs.
- `vec-scatter` calls `scatter` and `scatter_ext` at each fixed seed, starting
  the quick RNG from that seed for both calls. It records the seeds after
  each call, the position from `scatter`, and the ordered results from
  `scatter_ext`, including partial or empty results.
- `vec-path` records the direction buffer returned by `find_path` in the
  oracle's order (consume from the end) and the turn cost from
  `prepare_pfdistances` and `pfdistances_to_turncount` with the specified
  options. A turn cost or step count of `-1` indicates an unavailable path
  for that query. The run case calls `run_step` to start and continue the
  run, capturing the position, run counter and energy use for each call.
  The public entry point exercises the private `run_init` and `run_test`.

To capture twice with one build and compare byte for byte, run these
commands through `ci/run.sh` from the repository root:

```sh
export BUILD_NAME=cave-vectors
ANGBAND_BIN=$(flock /tmp/angband-validation.lock harness/build.sh)
export ANGBAND_BIN
proof=$(mktemp -d)
flock /tmp/angband-validation.lock harness/run.sh "$proof/a" parity/reference/cave/capture.case
flock /tmp/angband-validation.lock harness/run.sh "$proof/b" parity/reference/cave/capture.case
for name in cave view mapinfo path scatter distance; do
    cmp "$proof/a/vec-$name.json" "$proof/b/vec-$name.json"
done
```

Compare a separately produced candidate with `parity check --cave --actual DIR`.
The candidate directory contains the six `vec-*.json` files. The reference
recipe `capture.case` is an input to the oracle and is excluded from the
comparison. Missing vectors, extra candidate files and differences in results
are reported by the checker.

## Object vectors and spoiler digests (T5.1)

The object commands run in separate processes at the end of `init_angband`,
using the same pre-preference status event as `dump-data after-init`. The
case contains one capture command. It exits at that boundary, before birth,
preference loading, and gameplay. The fixture selects the Warrior class,
seeds the complex RNG with `0x5a17` at index zero, and uses `0x5eed` when
assigning flavors. Every file has a `vector@1` header and the capturing
binary's `BUILD_ID`.

| Capture | Cases |
| --- | --- |
| `vec-make` | 64 attempts for each good/great combination at depths 0, 10, 35, and 75. Every eighth attempt requests a chest. Odd attempts set the extra-roll bit. A failed allocation is a `null` object in its original position. Each row records the returned value and RNG index. |
| `vec-objdesc` | Each named kind, ego, and artifact, four knowledge states, stack counts 0, 1, and 2, and the numeric description modes in `template_desc`. Separate chest rows cover empty, locked, singly and multiply trapped, unlocked, and disarmed chests. Each row records the byte count and SHA-256 of the UTF-8 description, excluding the terminating NUL. |
| `vec-flags` | The same templates and knowledge states, with actual and known flag, brand, and slay indices. |
| `vec-power` | Detached initialized kind, ego, and artifact cases first, followed by the same generated attempts as `vec-make` with their power results. T5.14 can compare the first group before T5.15 supplies allocation. |
| `vec-randart` | Seeds `1` and `0x5a17`, each starting from the standard artifact table. Records contain the numeric generated artifact fields, plus the byte count and digest of the C writer's complete `randart.txt` for each seed. |
| `vec-curse` | Each curse's lookup, flag-conflict result and weight boundaries, and every ordered pair of curses applied at powers 20 and 30. The pair cases also test lower-power reapplication, artifact curse copying, equality and removal. Curse effects belong to M8. |

A kind is prepared at level zero with `AVERAGE`. An ego uses the first kind on
its eligible list and applies its magic at that kind's level. An artifact uses
`make_fake_artifact`. Named templates without a usable kind have an
`available:false` row with their ID. Knowledge values 0–3 are sensed, unaware,
aware, and fully known. The fixture sets the known record and the kind's
awareness directly. IDs are the pinned table indices, and array order follows
the C tables. Curse entries are `[index, power, timeout]`, and element entries
are `[resistance, flags]`.

`vec-spoilers` records byte counts and SHA-256 digests for five outputs.
`objects.txt` and `artifacts.txt` use the upstream spoiler routines called by
`-mspoil -o` and `-mspoil -a`, with the standard artifacts and flavor awareness.
The pinned CLI has no ego, flavor, or terrain mode. `egos.txt` calls the same
`object_info_ego` helper as the ego knowledge menu and writes each textblock
with no indentation and an 80-column wrap, starting each entry with `[ID]`
and a newline. `flavors.prf` and `terrain.prf` call `dump_flavors` and
`dump_features` with the default glyphs from `textui_prefs_init`. These files
are hashed in the scratch run; the committed references use only their sizes
and digests. The Rust spoiler verifier compares those values for its own
output.

Run the following inside `ci/run.sh` from the repository root, under the
shared validation lock. Use the same binary for both captures so build
metadata is identical. The recipe preserves harness output and failures
under `runs/`.

```sh
export BUILD_NAME=object-vectors
ANGBAND_BIN=$(flock /tmp/angband-validation.lock harness/build.sh)
export ANGBAND_BIN
proof=$(mktemp -d build/object-proof.XXXXXX)
flock /tmp/angband-validation.lock parity/reference/objects/capture.sh "$proof/a"
flock /tmp/angband-validation.lock parity/reference/objects/capture.sh "$proof/b"
diff -r "$proof/a/objects" "$proof/b/objects"
diff -r "$proof/a/spoilers" "$proof/b/spoilers"
```

The corpus contains 108,040 object cases and five spoiler digests. Ego index
10 has a name but no eligible base kind at the pin. The made-object batch
includes 104 unsuccessful allocations. The make and power rows for all
1,024 attempts have the same object and value fields.

The M5 path audit records the capture entries and the upstream-suite roots.
The 26 capture entries reach 449 functions, with all of them claimed or
already accounted for in the ledger. The two preference-loading branches of
`reset_visuals` belong to M10 and are skipped because this fixture selects
`load_prefs=false`. The full M5 audit exposes later-milestone dependencies
from the upstream test setup and combat sampler. That evidence boundary is
tracked in [T5.31](https://github.com/diegoami/angband-rs/issues/454) before
T5.18.

## Object-info statistical samples (T5.31)

`parity/reference/objects/info/object-info.jsonl` records the empirical side
of upstream `object/info` in the original suite order. The 142 comparisons
cover melee (46), launched weapons (58), and thrown weapons (38). Each record
identifies the suite function and source line. It gives the C prediction in
tenths, the sample mean and variance as hexadecimal binary64 bits, and the RNG
checkpoint after the sample. The checkpoint carries the quick-mode flag, quick
value, WELL cursor, and all 32 WELL words. The suite takes 10,000 hits per
sample. Its original 0.05 absolute tolerance and five-standard-deviation
bound both still apply. The test starts the complex RNG with seed 1 before
engine initialization.

The capture script compiles a scratch copy of the pinned suite using the
upstream-test build's compiler and linker commands. The first run calls the
live sampler and saves its outputs. The second reads the JSON tape, restores
its RNG at each sample boundary, and runs all original assertions with the
original suite setup. Replay also checks the prediction at each assertion
against the live run. Two independent captures must produce identical JSONL.
Each run uses its own game-data copy so birth writes stay in scratch.

`parity/reference/objects/info/damage-inputs.jsonl` captures the numeric
inputs to those same 142 damage queries (T5.119). Each row gives the
zero-based case number, test function, query name and source line,
comparison line, throw flag, and comparison operands. Direct selections
identify the normal result or an exact brand or slay output index. The
version 2 input fixture records the four assignments that copy a property
result and the twenty that select the larger of two property results
before the comparison. Each assignment carries its original output slots
in source order. The header includes the pinned build, table dimensions,
and pools of distinct object and player snapshots.
`target` and each nonempty entry in `equipment` reference `[real, known]`
object snapshots. `equipment` follows the player's body slot order, and
`target_slot` identifies a target that is already equipped. The `player`
reference supplies the body slot types, weapon and shooting slots, current
combat state, stats, learned runes, active timed counters, and the inputs
used to project bonuses. Object snapshots carry numeric template IDs,
kind awareness, flags, modifiers, combat fields, and indexed properties.
Brand and slay lists distinguish an absent table from a present table with
no selected entries.

The scratch wrapper records inputs before each query and pairs it with the
next sample assertion. It also checks that any captured assignment
reproduces the value used by the C assertion. The script compares the full
numeric inputs from live sampling and replay before pooling records.
Static definitions for the numeric IDs come from the pinned loaded tables.
T5.124 reconstructs the query inputs in Rust.

`parity/reference/objects/info/damage-results.jsonl` captures each query's
complete outputs (T5.129). Rows use the same case, group, function and
source lines as the input fixture. They carry the normal damage, every brand
and slay slot in table order, the return flag for property presence, and the
off-weapon flag. An untouched output is `null`, including index zero in the
brand and slay arrays. The C wrapper calls the projection once with initialized
scratch outputs and forwards the writes to the original suite arguments. The
normal output identifies the path that also writes the off-weapon flag. The
script compares the full outputs from live sampling and replay alongside the
existing inputs and statistical tape.

```sh
flock /tmp/angband-validation.lock ci/run.sh bash -ec '
  cmake -G "Unix Makefiles" -S engine -B build/object-info-test -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_EXPORT_COMPILE_COMMANDS=ON -DORACLE_HARNESS=OFF -DORACLE_UPSTREAM_TESTS=ON
  cmake --build build/object-info-test --target oracle-test-object-info game_lib -j2
  python3 scripts/capture-object-info.py build/object-info-test build/info-capture-a
  python3 scripts/capture-object-info.py build/object-info-test build/info-capture-b
  cmp build/info-capture-a/samples.tape build/info-capture-b/samples.tape
  cmp build/info-capture-a/object-info.jsonl build/info-capture-b/object-info.jsonl
  cmp build/info-capture-a/object-info.jsonl parity/reference/objects/info/object-info.jsonl
  cmp build/info-capture-a/damage-inputs.jsonl build/info-capture-b/damage-inputs.jsonl
  cmp build/info-capture-a/damage-inputs.jsonl parity/reference/objects/info/damage-inputs.jsonl
  cmp build/info-capture-a/damage-results.jsonl build/info-capture-b/damage-results.jsonl
  cmp build/info-capture-a/damage-results.jsonl parity/reference/objects/info/damage-results.jsonl
'
```

`cargo test -p angband-parity --test object_damage_replay` restores the RNG
checkpoint where each sample returned, computes every damage output in Rust,
and checks the recorded C outputs, the selected prediction, and the original
statistical bound. The original C suite still checks setup, cleanup and the
other assertions around the projections in upstream-test CI. M8's attack
port (P8.6) owns the live melee, shot, and throw sampler paths.

M5 exit evidence still covers all six upstream suites.

| Upstream suite | M5 evidence owner |
| --- | --- |
| `object/pile` | T5.9 runs the pile assertions and checks arena lifetimes. |
| `object/util` | T5.3 runs the utility assertions. |
| `object/alloc` | T5.15 runs the fixed-seed frequency checks with the original acceptance bound. |
| `object/slays` | T5.6 runs the brand and slay assertions using a constructed player and explicit timed counters. T5.138 reconciles those fixture calls in the path audit. |
| `object/info` | T5.124 replays all 142 damage comparisons against the T5.31 tape, and T5.129 checks every output. T5.18 owns the remaining assertions and object-info output for the spoiler comparison. |
| `artifact/name` | T5.19 runs the artifact name assertions. |

The M5 path audit follows the `object/info` replay at the recorded query
boundary. T5.31 supplies the sample and post-sample RNG checkpoint. T5.124
installs the recorded player, equipped and target pairs, computed player
state, and timed counters. T5.129 compares normal damage, every brand and
slay slot, property presence, and the off-weapon flag. The original C record
and replay runs still execute the fixture setup, teardown, and assertions.

T5.132 adds exclusions only at the following calls in
`src/tests/object/info.c`. The three existing `collect_damage_results`
edges to live melee, shot, and throw sampling remain assigned to P8.6 (M8).

| Fixture calls | M5 replay boundary | Live coverage owner |
| --- | --- | --- |
| `setup_tests` → `player_make_simple` | Loads the recorded race, class, body, stats, learned properties, and player state. | Birth P6.7 (M6) and command dispatch P9.2 (M9). |
| `setup_tests` → `t_build_arena`, `player_place`, `place_new_monster`; `teardown_tests` → `wipe_mon_list` | The empirical tape carries the arena and monster's effect on the samples. The Rust query uses the recorded player and item state. | Actor placement P6.10 and monster placement and teardown P6.6 (M6). The live sampler uses the arena in P8.6 (M8). |
| The three damage tests and `collect_damage_results` → `update_stuff` | Restores the equipment, carried weight, and computed player fields used by the queries. | Equipment upkeep P6.9 (M6). |
| Four temporary-property add helpers and `remove_all_temporary_brands_and_slays` → `player_set_timed` | Installs the recorded active counters before each query. | Timed transitions P6.10 (M6). |

The three `object/info` test roots still reach both damage queries and
their `calc_bonuses` calls, and all their existing assertion edges remain
in the audit. The suite's remaining unclaimed path reaches
`equipped_item_slot` (P6.9) through `object_touch`, `player_know_object`,
and `gear_to_label`. After T5.132, the 52 M5 roots reached 1,562 functions,
down from 1,615, with 142 unclaimed functions, down from 164.

T5.138 reconciles five calls in `src/tests/object/slays.c`. The T5.6 Rust
suite constructs its player and synthetic timed-property records and
writes the active counters directly to exercise the same queries. The
original C suite still runs its setup, timed transitions, and assertions.

| Fixture call | Pinned C lines | Live coverage owner |
| --- | ---: | --- |
| `setup_tests` → `player_make_simple` | 35 | Birth P6.7 (M6) and command dispatch P9.2 (M9). |
| `set_temporary_brand` and `set_temporary_slay` → `player_set_timed` | 283, 312 | Timed transitions P6.10 (M6). |
| `clear_temporary_brand` and `clear_temporary_slay` → `player_clear_timed` | 292, 321 | Timed transitions P6.10 (M6). |

All six `object/slays` test roots still reach their production brand and
slay queries and assertion paths. The 52 M5 roots now reach 1,301 functions
and report one unclaimed function, the `object/info` path to
`equipped_item_slot` tracked by T5.137. T5.24 runs the combined path audit
at M5 exit.
