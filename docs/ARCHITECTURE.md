# Architecture decision record, version 1

*Status: accepted by the owner for T1.9 on 2026-12-15. The oracle is upstream
Angband `c14fa18b0c94c29904ce834f243a5d2af1152935`; the behavioral contract is
[SPEC.md](SPEC.md), and the owner's decisions are in [GOALS.md](GOALS.md). This
record fixes the state and interface conventions on which M1's types and
signature generator build. It does not authorise a difference from the C.*

## 1. Decisions

The seven questions left by M0 are answered as follows.

| # | Decision | Reason |
| --- | --- | --- |
| 1 | **Free functions over explicitly named, disjoint state parts.** `Game` owns the parts and supplies lifecycle operations; it is not a façade of `&mut self` methods for the ported C functions. | The C interleaves arena access, messages, random draws, events and prompts. Narrow arguments and index-based loops permit disjoint borrows without changing call or event order. |
| 2 | **Three object containers, not one level arena.** The chunk, the character's gear/quiver, and each store's stock own separate indexed object lists. Gear has `held_m_idx = 0`, as in the C. | These are distinct containers at the pin (`player.h:447-490`); merging them would invent an index space and change movement and save code. |
| 3 | **The game computes eligibility; `Ui` displays and chooses.** Item and spell filters run before the prompt and produce an ordered candidate view. | This is the existing `item_tester`/spell-filter boundary (`game-input.c:168-209,227-244`). It also prevents a frontend from needing mutable engine state while choosing. |
| 4 | **One save codec, with directional reader and writer objects.** `SaveReader` and `SaveWriter` share the primitive encoding and checksum algorithms; they do not expose nonsensical read operations on a writer or vice versa. | This improves the M0 proposal of one trait with both directions. The C has one codec but directional state (`savefile.h:65-81`); directional types make invalid use unrepresentable without changing a byte. |
| 5 | **`StrBuf<const N: usize>` is a byte buffer with C capacity and termination semantics.** `String` is used only where the C has no fixed bound. | `strnfmt`'s size, return value and truncation are observable (`z-form.c:vstrnfmt:185`; `z-form.c:strnfmt:613-626`). Counting Rust Unicode scalar values instead would not reproduce them. |
| 6 | **`Result` crosses data, load, save and fatal-exit boundaries.** Ordinary C sentinel returns stay sentinel returns. `quit(NULL)` becomes a normal exit outcome; `quit(text)` becomes `Fatal` after the installed quit hook and log behaviour. | This distinguishes expected failure and process exit without a panic or process-global exit. It retains `z-util.c:plog:901-908` and `z-util.c:quit:922-935`. |
| 7 | **One explicit headless command language, listed in §10.** Both drivers execute the same setup commands, reject unknown or malformed commands, and emit the same run files. | A scenario is an input to parity, not engine-specific setup hidden in a frontend. The base is upstream's command table (`main-test.c:119-131`). |

## 2. Layers, crates and modules

The dependency direction remains base → data → world/entities → rules → game →
interface → frontend. The milestones follow the actual call graph, so a module
may receive a function from a later file when the path rule requires it
(RULES 28). There are no engine dependencies outside the standard library.

| Layer | Rust location | Milestones |
| --- | --- | --- |
| Base: Z layer, messages and events | `angband/src/base/`, `angband/src/game/{message,event}.rs` | M2 |
| Data and options | `angband/src/data/` | M3 |
| Cave, sight and map | `angband/src/cave/` | M4 |
| Objects | `angband/src/obj/` | M5 |
| Monsters, character and path finding | `angband/src/mon/`, `angband/src/player/` | M6 |
| Generation and traps | `angband/src/gen/`, `angband/src/cave/trap.rs` | M7 |
| Rules | `angband/src/rules/` and the remaining entity modules | M8 |
| Game, commands, saves and startup | `angband/src/game/` | M9 |
| Interface | `angband/src/ui/` | M10 |
| Frontends | `frontends/{headless,gcu,sdl2}/`; non-UI tools in `frontends/tools/` | M9, M10, M12 |

The engine is one crate because upstream's domains have real cycles. Shared
records live in `angband/src/types/`, domain records in that domain's
`types.rs`, and X-macro lists in `angband/src/list/`. A C function keeps its
name in snake_case; a C record keeps its fields in declaration order. A C file
maps mechanically to the module named by [MODULES.md](MODULES.md), generated
from the backlog; that map, not a second hand-maintained list here, accounts
for every claimed file. `backlog/not-ported.txt` accounts for the rest.

GOALS D5's data-parser exception was **declared by the owner on 2026-12-16**
(#146). For its nine named C files, a data file's registered parser lives in
`data/<data-file>.rs` and the defining file's own module retains the non-parser
functions. Existing UI and randart routing stays as the module map records it.
T1.27 derives these routes from `file_parser` registrations; it does not guess
from filenames.

The workspace also contains the `angband-parity` crate, the C oracle under
`engine/`, harnesses and committed references, and the backlog/tooling. Build
output, raw runs and saves are not architecture inputs and are not committed.

## 3. State ownership

`Game` is an owner, not a global and not a universal mutable receiver. It owns
`GameData` and the running parts below. Construction, loading, saving and the
top-level loop may destructure it into narrowly borrowed parts; ported C
routines receive only the parts they use. There is no `static` mutable state,
thread-local state, lazy global or hidden singleton. Two games can be built in
one process without sharing observations, options or random state.

| C state | Rust owner and representation |
| --- | --- |
| `z_info`; `r_info`, `k_info`, `e_info`, `a_info`, `f_info`, `trap_info`, `dungeon_info`; races, classes, bodies, quests, room/vault/pit tables; projections, summons, blows; brands, slays, curses; hints, histories, shapes, timed-effect and graphics tables | `GameData`, loaded once for each `Game`. Static definitions are immutable after loading. Only the C's named mutable fields are written, through explicit `&mut GameData`, never interior mutability: kind `aware`, `tried`, `ignore` and `everseen`; flavours and random artifacts; and race `cur_num`/`max_num` (`monster.h:309-327,366-367`; `object.h:239-249`). |
| `l_list` | `GameState::lore`, one `MonsterLore` per race, indexed by `ridx` (`mon-init.c:45,1911-1916`). Only per-life `pkills` and `thefts` enter the savefile (`save.c:356-373`; `load.c:500-544`); the broader persistent lore is read from and written to `lore.txt` (`mon-init.c:2622-2667`; `mon-lore.c:2147-2170,2306-2319`). |
| `aup_info` | `GameState::artifact_upkeep`, indexed by `aidx`, including `created`, `seen` and `everseen`; saved with the character (`obj-util.c:49`; `load.c:1069-1073`). |
| `player`, the remembered map, `turn`, `daycount`, day/seed and character-generated flags | `GameState::player` and `GameState::clock`/`character` flags. The known map remains associated with the character as in the C. |
| `character_saved`, `character_dungeon`, `play_again`, the flavor/randart seeds and the world level names | Explicit fields of `GameState`, with the same lifetime and reset points as the C; none is process-global. |
| `cave`, `chunk_list` and persisted level names | `GameState::chunk` and `GameState::chunks`. A persisted chunk owns its squares, entities, traps and flow state. |
| a chunk's `monster_groups`, each monster's `group_info`, and its `heatmap` | The current or persisted `Chunk`, with the C's group indices and per-monster records (`cave.h:198-211`; `monster.h:423-429`). Saves retain the group indices/roles and reconstruct membership in the C's order; the per-monster `heatmap` is not saved or actively computed at this pin. |
| the cave's `noise` and `scent` heatmaps | The same `Chunk`, as `height × width` `u16` grids (`cave.h:170-199`; `cave.c:353-363`). They are running state, not saved fields: loading reconstructs/ages them exactly where the C does (`savefile.c:654-672`; `game-world.c:1256-1288`). |
| `Rand_state`, `state_i`, `Rand_value`, `Rand_quick`, `STATE` | One `Rng` in `GameState`; the fields the C saves retain that representation, and every draw is traceable. No convenience random source exists elsewhere. |
| the message buffer | `Messages` in `GameState`. Message text and order are observable state. |
| command queue and repeat state | `CommandQueue` in `GameState`. |
| event handler registry | `EventBus` in `GameState`; frontend handler state is explicit and separate. |
| stores and their stock | `GameState::stores`; each store owns its stock arena and list links. |
| target and current targeting state | `GameState::target`, with the character's target kept in the same saved/running split as the C. |
| `dun` and generation hooks | A `Dun` created for one generation and passed down. Hooks are explicit typed parameters or enums, never mutable globals. |
| options table / character option values | The table in `GameData`; the values in `Player`. Replays supply the case's option set before the first key. |
| `ANGBAND_DIR_*`, `configpath`, `libpath`, `datapath`, `userpath` | An immutable `Paths` value constructed at startup and passed to loaders and frontends. |
| save encoding buffer, position and checksum (`savefile.c:159-164`) | The `SaveReader` or `SaveWriter` performing that operation. |
| `Term`, `angband_term[]`, `window_flag[]`, panel geometry, `inkey_flag`, `inkey_hack` | `Terminals`, owned by the interface/frontend, never by game rules. |
| `plog_aux`, `quit_aux`, `core`, `argv0` | The frontend's `Log`/exit/signal adapter and process metadata. Fatal control flow is a value returned to that adapter; a core dump remains a host action, never a Rust game-rule side effect. |

### Mutable fields inside data records

`GameData` belongs to one `Game`, not to the process. A record loaded from
gamedata may contain both immutable definitions and per-character fields. The
record keeps every C field in order; the named mutable fields above remain in
that record and require `&mut GameData`, while all other fields are read-only
after loading. Save/dump code names the mutable fields explicitly. Random
artifacts, artifact upkeep, lore and known-object state are never silently
shared by two `Game` instances.

## 4. Function shape and borrowing

### Signature construction

For each C function, M1's generator emits a free Rust function with:

1. the C name in snake_case and a `file:function:lines` citation;
2. an injected argument for each global state part the definition actually
   reads or writes, unless that exact state is already a C parameter;
3. the C parameters in their original order and widths;
4. the C return convention, except at the explicit error boundaries in §7.

Injected arguments precede the C arguments and use this canonical order when
present: `&Paths`; `&GameData` (or `&mut GameData` while loading and for the
named mutable fields above);
`&Player`/`&mut Player`; `&Chunk`/`&mut Chunk`; `&mut ChunkList`; `&mut Stores`;
`&mut Lore`; `&mut ArtifactUpkeep`; `&mut Rng`; `&mut Messages`;
`&mut CommandQueue`; `&mut EventBus`; `&mut Target`; `&mut dyn Ui`;
`&mut dyn Log`. Read-only access is the default; a mutable reference requires
a write in the C body. A C `player *` or `chunk *` parameter remains in its C
position even when other state is injected. The generator names any special
case in `docs/STUBS.md`; it does not infer away a global merely to make a
signature prettier.

At a call site, `Game` is destructured once into fields, so independent parts
can be borrowed together. Helpers receive those fields rather than `&mut Game`.
Only lifecycle/orchestration methods on `Game` are allowed; putting ported game
rules on `Game` would recapture every borrow and defeat this decision.

### Loops, events and prompts

- Arena traversal uses the C's indices and loop bounds, not a Rust iterator
  whose borrow survives a call. A reference to one entry ends before messaging,
  drawing, prompting or another arena access; the entry is looked up again by
  index when the C would use it again. This changes no traversal order.
  `process_monsters` is the representative case (`mon-move.c:1877-1978`).
- `Vec<Option<Object>>` growth moves Rust records, unlike the C's separately
  allocated objects. Every reference into an arena therefore ends before an
  insertion, split, merge or deletion that can grow/reuse it; only the typed
  index survives. Gear recalculation likewise uses a cursor and the C's
  positional bookkeeping because it can append while traversing
  (`player-calcs.c:1023-1172`).
- `Rng` and `Messages` are separate fields, so they remain callable while a
  different field is borrowed. Nested calls take their required parts
  explicitly; no `RefCell` is used to conceal a conflict.
- Event dispatch is synchronous at the C call site. The dispatcher receives
  `&mut EventBus`, the event payload and an explicit handler context/read view.
  Registration at the list head and dispatch retain the C's handler order
  (`game-event.c:31-62`). A mutable arena borrow is ended before dispatch.
  There is no deferred event queue: deferring redraw to a “safe point” changes
  frames and possibly reads.
- A prompt is likewise called only after temporary mutable borrows end. It gets
  an immutable `UiView` plus its query and returns a value/index; the caller
  resumes mutation afterwards. `UiView` is a set of immutable references, not
  a copy or snapshot of game state.
- If a needed combination cannot be expressed safely, the fix is a smaller
  state view or a signature-fix task (RULES 23), never global state, unchecked
  aliasing, deferred events or reordered draws.

## 5. Objects, monsters and indices

The C's index conventions are part of the save and transcript contracts.

- A chunk owns `Vec<Option<Monster>>` and the real-object arena for its floor
  piles and monster inventories (`object.h:402-420`; `cave.h:202-211`). Object
  index zero is the no-index sentinel. `list_object` fills holes and grows the
  table in the C's order; objects do **not** use the monsters' compaction
  (`cave.c:439-496`). Monsters append/recycle and compact last-entry-into-hole
  exactly as `mon_pop`/`compact_monsters` do (`mon-make.c:482-550,641-684`).
  A typed index names its container; it is not a globally unique or stable
  generation ID, and the C-visible/persisted integer is unchanged.
- **`ObjectId` is a slot of the arena of the container that holds the object, not
  `object.oidx`.** `oidx` is the slot of the chunk list and a plain `Object::oidx`
  field; it is zero for gear and store stock. A pile `prev`/`next`, a `known` link
  and a holder head (`Square::obj`, `Monster::held_obj`, `Player::gear`/`gear_k`,
  `Store::stock`/`stock_k`) stay inside one container, so the field names it. A
  reference that may point into any container (`PlayerUpkeep::object`,
  `EventMissile::obj`) is an `ObjectRef`: the `ObjectContainer` (chunk, known chunk,
  gear, known gear, stock, known stock) and the slot. `EffectId` is a link of an
  effect chain (`struct effect *`), never the effect kind (`Effect::index`).
  `Player::upkeep` is one owned `PlayerUpkeep` per player, and `Player::obj_k`
  the one owned rune-knowledge object, in no container; so `Player` is not
  `Clone` (`player.c:494-498`; `obj-pile.c:713-735`).
- A square holds the head indices of its object pile and monster/trap links.
  `next`/`prev` and `target_m_idx` retain their C meanings. At this pin
  `held_m_idx` is **zero for every non-monster holder** (floor, gear, store or
  detached) and positive for a monster holder; there is no negative store
  convention (`obj-gear.c:862-876`; `mon-util.c:1362-1393`;
  `store.c:870-894,912-985`).
- The character owns separate real and known gear lists, plus the C's
  inventory/equipment and quiver arrays (`player.h:447-490,604-619`). Equipment,
  pack and quiver entries alias real gear through typed IDs; they do not own
  copies. C-visible gear `oidx` remains zero. Saving writes real and known gear
  as separate ordered sequences terminated by `FINISHED_CODE`, not internal
  Rust indices (`save.c:716-742`; `load.c:1140-1205`). Inventory count and
  ordering follow the C rather than `Vec::retain` or hash ordering.
- Each store owns separate real `stock` and known `stock_k` lists. Moving an
  object between floor, gear, monster and store containers is an explicit
  transfer that removes it from the old container and inserts it in the C's
  order; no object has two owners and no index silently crosses index spaces.
- Real and known objects are **separately owned** records linked by typed IDs.
  On a level, the real chunk table and the player's known-chunk table align by
  `oidx`, and `real.known` names the known entry (`cave.c:504-537`;
  `obj-knowledge.c:862-955`). `known` is not `Box<Object>` ownership: a known
  twin can keep an imagined real orphan alive, and the C frees real and known
  lists separately (`obj-pile.c:294-355`). Creation, sensing, deletion and
  loading preserve those lifetimes and list links.
- `object_copy`/`object_split` define copying; a derived Rust `Clone` must not
  invent deep or shallow graph semantics (`obj-pile.c:713-735,779-821`).
- Monster groups, group roles, targets and heatmaps use indices into their
  owning chunk. Group compaction/copying retains the C's index reassignment;
  loading reconstructs group membership in the C's saved-index order
  (`mon-group.c:267-317`; `load.c:1448-1486`).

`Vec<Option<T>>` is an ownership device, not permission to renumber compactly.
Every slot reuse, growth and compaction is ported from the C and covered by its
vector, save or level check.

## 6. Interface seams

### `Ui`

Every function pointer and wrapper of `game-input.h:42-96` belongs to one `Ui`
trait: string, quantity, yes/no and command prompts; repeat/aim directions and
points; spell-from-book and spell selection; item, curse and effect selection;
debug confirmation; panel geometry/visibility; map visibility; ability display;
and break checking. The trait preserves prompt text, mode bits, output values,
boolean/int sentinels and every no-hook fallback: false for the ordinary
boolean prompts, zero for quantity, `-1` for both spell prompts, `-2` for an
effect when random is allowed and `-1` otherwise, true for `panel_contains`
and `map_is_visible`, no-op for void functions, and false for `check_break`
(`game-input.c:59-163,168-247,263-276,300-367`). `confirm_debug` retains its
messages, `EVENT_MESSAGE_FLUSH` and nested `get_check`, rather than becoming a
plain default-false method (`game-input.c:281-295`). A null/headless policy
supplies the fallbacks where no scripted answer exists.

For items and spells, the engine evaluates the C filter in the C's iteration
order and builds an ordered `ItemQuery`/`SpellQuery`. This is a Rust seam
choice, not a claim about current C ownership: `textui_get_item` currently
scans using the forwarded predicate (`ui-object.c:1322-1456`). The query keeps
inventory, equipment, quiver and floor candidates as separate ordered sets so
labels, bounds, location switching and quiver tags survive; `scan_items`
supplies the reusable game-side order (`obj-pile.c:1295-1327,1376-1420`).

`Ui` receives eligible handles and display data. It may render, reject or
choose, but cannot apply the filter itself or mutate an arena. The returned
index is validated and applied after the call. No-item messages and updates to
`player->upkeep->command_wrk` are performed by the game-side wrapper at the C's
points around the call; redraws, screen save/restore and menu state remain
frontend state (`ui-object.c:1458-1595`). Nested inscription checks use another
prompt with the same immutable view. A spell result retains both spell status
and the selected-book output, since C can set the book even when spell
selection fails (`ui-spell.c:379-400`).

The headless frontend implements `Ui` from the case script and declared policy;
GCU and SDL2 implement it with their screens. Screen functions behind a prompt
remain interface code reached through that frontend.

### Events, commands, terminal and Borg

`game-event.h` events retain their numeric identity, payload and synchronous
order. `cmd-core.c` remains the interface-to-game command queue, including
repeats/resting/running. `ui-term.c` remains the virtual terminal: windows of
attribute/character cells, cursor, terminal stack and frontend operations. No
game rule writes directly to a host terminal.

The Borg key hook is a key source ahead of the physical keyboard which yields
to a real key. The M11 read seam is a read-only view over exactly the declared
state/data/terminal reads; it is not a mutable back door into `Game`.

### Logging and exit

`Log` replaces `plog_aux`; without an installed frontend logger, the adapter
writes the C's `argv0: text` form to stderr. `quit_aux` becomes the frontend's
exit hook, called before the outcome is returned. The adapter exists before
`Game`, and one layer has exactly-once responsibility for the ordered cleanup
that `main.c:100-144,570-587` installs; Rust drops must not run it a second
time. A clean quit and a fatal quit are distinct outcomes. Panics are reserved
for Rust bugs and violated internal invariants, never used in place of a C
return, parse failure or `quit`.

## 7. Savefiles and errors

`SaveReader` and `SaveWriter` own a byte buffer/stream, position and checksum
(`savefile.c:159-164,191-216`). Shared private codec functions implement the exact `wr_byte`,
`wr_u16b`, `wr_s16b`, `wr_u32b`, `wr_s32b`, `wr_string`, padding and matching
read operations of `savefile.h:65-81`. Integers are little-endian and strings
retain the C's byte/termination rules. Version checks, block order, checksums
and the panic-save naming flow remain where the C puts them.

A load builds a fresh `Game`/`GameState`; it never overlays process globals.
Reader compatibility sizes and flags are session fields of `SaveReader`, not
new globals (`load.c:54-94`). Block callbacks name their state arguments
explicitly. Saving is **not** read-only: `wr_dungeon` compacts monsters between
blocks (`save.c:960-978`), so its callback receives controlled mutable access
rather than a blanket `&Game`. C and Rust saves must load in both directions
and continue identically; byte identity remains the M9 target under GOALS D10.

Errors are typed at boundaries:

- data loading returns `Result<T, DataError>` with the upstream parser error,
  file and line;
- save/load returns `Result<T, SaveError>` for I/O and format/version failures,
  while preserving the C's distinction between recoverable rejection and fatal
  buffer exhaustion (`savefile.c:208-216,475-585`);
- the top-level loop returns a clean exit or `Fatal` carrying the exact text to
  log;
- allocation/capacity failures follow the C's failure path where it has one;
- an existing C `false`, `0` or `-1` answer is not converted into an exception
  merely because Rust can represent `Result`.

A reader does not add checksum or exact-consumption rejection the C lacks:
`buffer_check` is maintained as in `sf_get`/`sf_put`, but block dispatch retains
the C's checks (`savefile.c:88-98,191-216,475-501`). Nor may an early Rust `?`
skip postprocessing the C performs after a failed load (`savefile.c:632-679`).
Formatting an error must not reword an in-game message. Error payloads may add
diagnostic context around the preserved text.

## 8. Mechanical parity rules

### Types, arithmetic and ordering

`byte` is `u8`; `s16b`, `u16b`, `s32b`, `u32b` are `i16`, `u16`, `i32`, `u32`;
C `int` is `i32`; `size_t` is `usize` at buffer boundaries. C `bool` is Rust
`bool` only where its numeric value is never used; otherwise it is `i32`.
Arrays and flag sets keep the C's declared lengths and bit positions. Field
order remains the C's even though Rust does not promise C struct layout; save
code writes fields explicitly and never dumps Rust memory.

Arithmetic uses the C's signed/unsigned conversions and width. Where the C
relies on wraparound, the Rust operation is explicitly wrapping with a citation;
elsewhere debug overflow checks remain useful defect detectors. Shifts,
division/remainder of negative values and saturating helpers follow the C
operation, not a mathematically tidier substitute. Floating point is never
introduced for an integer calculation.

Random calls occur at the same point with the same bound. Where GCC on x86-64
evaluates a C argument list containing several draws right to left, Rust uses
separate statements in that order and cites the C line (RULES 15). Iteration
uses the C's array, list or row-major order. In particular, `point_set` is an
append-only array with linear search, not a hash set. Wall time, unordered
container iteration and frontend timing cannot affect play.

### Strings and formatting

`StrBuf<N>` stores at most the C buffer's bytes, including space for its NUL;
it exposes the C's used length and truncation result. Input and output remain
UTF-8 bytes with upstream's code-point helpers where the C uses them. No Rust
`format!` substitution is allowed to change a conversion, padding rule or
truncation boundary visible to the game.

`strnfmt`, `vstrnfmt` and their growable-buffer relatives are ported with the
C's format strings and conversions (`z-form.c:vstrnfmt:185`;
`z-form.c:strnfmt:613-626`). Macro wrappers may make calls ergonomic, but they
must resolve to that implementation and preserve its return value.

### The C's real-number exceptions

Only these upstream engine sites use reals, and they remain explicit:

1. the `%e`, `%E`, `%f`, `%g`, `%G` conversions in `z-form.c:vstrnfmt`;
2. the character-sheet burden, `total_weight / 10.0F` with `"%.1f lb"` at
   `ui-player.c:720-721` (M10);
3. the statistics generator `wiz-stats.c`/`main-stats.c` (P9.6), which is not
   play.

Two upstream test suites also use `double` (`tests/object/alloc.c` and
`tests/object/info.c`); their fixed-seed statistical checks remain tests, not
proof of transcript parity. None of these sites feeds a random draw. No new
real-number computation is added.

## 9. Configuration and Cargo features

`config.h` at the pin does **not** define a general feature switch list. It
defines `DEFAULT_CONFIG_PATH`, `DEFAULT_LIB_PATH` and `DEFAULT_DATA_PATH` as
`./lib/` (`config.h:51-61`) and derives `PRIVATE_USER_PATH` on the stated Unix
platform conditions (`config.h:64-70`). Those values become `Paths` defaults,
not gameplay globals. Startup reproduces the directory derivation in
`init.c:333-397`, including user/save/panic/score paths and the choice between
private and data paths. A replay case supplies paths explicitly; a test never
depends on the developer's home directory.

The engine's default feature set is empty. `rng-trace` is its debug observation
feature: it adds no draw, message or timing input. `headless` selects the
scripted support of the headless frontend crate/binary (the role of `USE_TEST`),
not a second ruleset in the engine. Statistics and spoiler drivers are likewise
separate binaries (`USE_STATS`/`USE_SPOIL`), not global game-state switches.

There is **no `wizard` Cargo feature**. The pin has no `ALLOW_WIZARD` macro:
wizard mode is runtime state, entered with confirmation and `NOSCORE_WIZARD`
(`cmd-misc.c:34-67`), and `-w` sets `arg_wizard` (`main.c:403-405`). Compiling
those commands out, or making a feature change their availability, would be a
new packaging policy rather than a translation of `config.h`.

Each frontend crate selects its own host backend (`gcu`, SDL2 and its sound
support). Platform macros for frontends that GOALS D11 excludes are not
recreated. `ALLOW_BORG` is not an engine feature because the C Borg is not
ported; M11's Rust Borg uses explicit key/read seams. Test-only setup commands
are not enabled in a shipped play frontend.

A feature must not provide a second ruleset. Any intentional behaviour change
still requires the defect/divergence process of RULES 27.

## 10. Headless command and scenario contract

The command language is line-oriented, UTF-8 and case-sensitive. Setup commands
run at declared command boundaries after seed and options are set. Every
accepted command is logged; unknown commands, bad names/indices, malformed
numbers and impossible placements fail the run loudly. No command silently
falls back to a different race, kind or location. The case records seed,
options, world and command script, so both drivers can perform identical setup
before replaying keys.

The base commands are upstream's `#`, `key`, `noop`, `quit`, `verbose`,
`version?`, `player-birth`, `player-class?` and `player-race?`
(`main-test.c:119-131`). The oracle driver adds:

| Command | Meaning |
| --- | --- |
| `gen <depth>` | generate the requested level through the normal game path |
| `dump-level` | emit the canonical level dump |
| `dump-data <after-store-init\|after-init>` | emit every static table at the named initialisation boundary |
| `dump-options` | emit the option table |
| `dump-graphics` | emit graphics modes |
| `dump-player` | emit every character/running-state field required by the character vectors |

The fixed scenario construction commands are:

| Command | Meaning |
| --- | --- |
| `world <name>` | load `harness/worlds/<name>`: an ASCII map plus an explicit legend for features and markers; construct exactly that map |
| `place-player <y> <x>` | place the character on an existing suitable grid |
| `place-monster <race> <y> <x> <awake\|asleep>` | create the named race at the grid with the requested initial sleep state |
| `place-object <kind> <y> <x> [count]` | create a named object kind on the floor, with count defaulting to the kind's ordinary single-item behaviour |
| `place-trap <kind> <y> <x>` | place the named trap |
| `place-chest <kind> <y> <x> [trap]` | place the named chest and optional named chest trap |
| `set-player <field> <value>` | set one whitelisted scenario field (level, experience, hit/mana points, a base stat, timed state, or an option); unsupported fields fail |
| `give-object <kind> [count]` | create and carry the named object through the ordinary inventory path |
| `equip-object <slot> <kind>` | create and wield/wear the named object in the named equipment slot through the ordinary gear path |

The whitelist and exact argument forms are implemented once in the oracle
command table and mirrored by the Rust driver; adding a command or field is a
declared change to the case format, not an invisible convenience. Scenario
placement is test input, not a second dungeon generator. Any random operation
used by an ordinary creation/inventory path goes through the game's `Rng` and
is traced in both engines. The stop rules are turn cap, death, requested level
and quit. Every run writes `keys.log`, `messages.log`, `trace.log`, `state.log`
and `summary.json`, including failure rather than dropping the case.

## 11. Verification consequences

- M1's type checker compares records and list sizes against the pinned headers;
  the signature generator is deterministic and is the only writer of stubs.
- Each ported function carries its C citation and its module's own check. A
  signature change is a separate types task.
- The oracle and Rust drivers consume the same case file, options and scenario
  commands. Observation points, events, RNG draws and frames are not delayed to
  accommodate Rust borrowing.
- Tests create independent `Game` values. A test that depends on another test's
  static data, RNG, messages or options is a defect.
- Saves and dumps name container and index explicitly where ambiguity is
  possible; transcript differences identify the state part and C module.
- No check may drop a case or weaken an assertion to accommodate these design
  choices.

## 12. Survey of other Rust Angband ports

A GitHub/web survey on 2026-12-15 found two repositories describing themselves
as Rust Angband reimplementations. Their heads were inspected through GitHub at
these exact commits:

| Repository | Commit | What is there | Use here |
| --- | --- | --- | --- |
| `dan-ot/rust-angband` | `197858e6859a6b1f94f923b82941379282008746` | A 2021 Cargo skeleton whose entire `src/main.rs` prints `Hello, world!`; README calls it a spiritual 4.2.3 reimplementation; Angband licence text | No implementation to read or copy |
| `utilForever/angband-rs` | `9ca49f9abf1b43abb5ed9f591fd15b6ca3578e75` | README, `.gitignore` and GPLv2 `LICENSE`; no Rust source in the repository tree | No implementation to read or copy |

Neo Angband remains the substantive port already recorded in SOURCES S4, but
it is TypeScript and deliberately uses a different content/API design. No code
was copied in this survey, so it creates no PROVENANCE entry. If another Rust
implementation appears later, saves, data parsing and terminal handling are
useful reading only after its commit and licence are recorded.

## 13. Acceptance and remaining owner input

This record answers all seven architecture questions; none is deferred to a
stub review. The owner explicitly accepted the record and authorised T1.9's
merge on 2026-12-15. The M1 review still judges its consequences.

The separate D5 parser-routing question was **#146**; the owner declared it on
2026-12-16 (section 2: data-file parsers live in `data/`, one module per data
file), before T1.27 chose parser destinations, and closed #146 the same day.
This record does not decide it. No other owner decision is reopened by this
record.
