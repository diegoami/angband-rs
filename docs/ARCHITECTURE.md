# Architecture decision record, version 1

*Status: proposed for the owner's acceptance in T1.9. The oracle is upstream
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

GOALS D5's proposed data-parser exception is **not decided by this record**.
Until the owner answers #146, the ordinary rule is that a function belongs to
its defining C file's module. If the owner declares the exception, a data
file's parser instead lives in `data/<data-file>.rs` and the defining file's
own module retains the non-parser functions. T1.27 must not guess between
these layouts.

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
| `z_info`; `r_info`, `k_info`, `e_info`, `a_info`, `f_info`, `trap_info`, `dungeon_info`; races, classes, bodies, quests, room/vault/pit tables; projections, summons, blows; brands, slays, curses; hints, histories, shapes, timed-effect and graphics tables | `GameData`, loaded once. Static records are immutable after loading. The fields the C mutates for a character are not hidden behind interior mutability: kind `aware`, `tried`, ignore/everseen state and flavours, and random artifacts live in the running character state named below. |
| `l_list` | `GameState::lore`, one `MonsterLore` per race, indexed by `ridx`. It is per-character learned state, not immutable data (`mon-init.c:45,1911-1913`; `load.c:533-538`). |
| `aup_info` | `GameState::artifact_upkeep`, indexed by `aidx`, including `created`, `seen` and `everseen`; saved with the character (`obj-util.c:49`; `load.c:1069-1073`). |
| `player`, the remembered map, `turn`, `daycount`, day/seed and character-generated flags | `GameState::player` and `GameState::clock`/`character` flags. The known map remains associated with the character as in the C. |
| `character_saved`, `character_dungeon`, `play_again`, the flavor/randart seeds and the world level names | Explicit fields of `GameState`, with the same lifetime and reset points as the C; none is process-global. |
| `cave`, `chunk_list` and persisted level names | `GameState::chunk` and `GameState::chunks`. A persisted chunk owns its squares, entities, traps and flow state. |
| a chunk's `monster_groups`, each monster's `group_info`, and its `heatmap` | The current or persisted `Chunk`, with the C's group indices and per-monster records (`cave.h:198-211`; `monster.h:423-429`). They are not regenerated as a Rust-specific cache. |
| the cave's `noise` and `scent` heatmaps | The same `Chunk`, in the C's grid order and integer types (`cave.h:170-199`). A heatmap is game state, not a UI cache. |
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

### What moves between data and character state

The physical location of a field does not decide its owner. A record loaded
from gamedata may contain both immutable definitions and per-character fields.
`GameData` keeps the definitions; `GameState` keeps the mutable values in the
same C index order, and save/dump code names them explicitly. In particular,
random artifacts and artifact upkeep are not silently shared by two `Game`
instances. Known-object state follows the same rule.

## 4. Function shape and borrowing

### Signature construction

For each C function, M1's generator emits a free Rust function with:

1. the C name in snake_case and a `file:function:lines` citation;
2. an injected argument for each global state part the definition actually
   reads or writes, unless that exact state is already a C parameter;
3. the C parameters in their original order and widths;
4. the C return convention, except at the explicit error boundaries in §7.

Injected arguments precede the C arguments and use this canonical order when
present: `&Paths`; `&GameData` (or `&mut GameData` only while loading);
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
- `Rng` and `Messages` are separate fields, so they remain callable while a
  different field is borrowed. Nested calls take their required parts
  explicitly; no `RefCell` is used to conceal a conflict.
- Event dispatch is synchronous at the C call site. The dispatcher receives
  `&mut EventBus`, the event payload and an explicit handler context/read view.
  A mutable arena borrow is ended before dispatch. There is no deferred event
  queue: deferring redraw to a “safe point” changes frames and possibly reads.
- A prompt is likewise called only after temporary mutable borrows end. It gets
  an immutable `UiView` plus its query and returns a value/index; the caller
  resumes mutation afterwards. `UiView` is a set of immutable references, not
  a copy or snapshot of game state.
- If a needed combination cannot be expressed safely, the fix is a smaller
  state view or a signature-fix task (RULES 23), never global state, unchecked
  aliasing, deferred events or reordered draws.

## 5. Objects, monsters and indices

The C's index conventions are part of the save and transcript contracts.

- A chunk owns `Vec<Option<Monster>>` and the object arena for its floor piles
  and monster inventories, with the C's capacities, free-slot search,
  compaction and linked-list order (`object.h:402-420`; `cave.h:202-211`). A
  monster index or object index is meaningful only with its container; Rust wrappers
  may make that relationship explicit, but the persisted integer is unchanged.
- A square holds the head indices of its object pile and monster/trap links.
  `next`/`prev`, `held_m_idx` and `target_m_idx` retain their C meanings,
  including negative store holders, zero for floor/gear as context dictates,
  and positive monster holders.
- The character owns a separate gear arena plus the C's inventory/equipment and
  quiver slot arrays (`player.h:447-490`). Equipment/quiver entries contain
  indices into that arena. Inventory count and ordering follow the C rather
  than `Vec::retain` or hash ordering.
- Each store owns its stock objects and list links. Moving an object between
  floor, gear, monster and store containers is an explicit transfer that
  removes it from the old container and inserts it in the C's order; no object
  has two owners and no index silently crosses index spaces.
- An object's known twin is owned with the actual object, as an optional known
  `Object` record, not as an independent global pointer. The chunk/character
  known-object arrays contain the corresponding object indices (`object.h`'s
  `object.known` at line 429). Creation, deletion, merging and save/load keep
  the actual and known lifetimes in the C's order. No known twin is used to
  mutate the actual object implicitly.
- Monster groups, group roles, targets and heatmaps use indices into their
  owning chunk. Group compaction/copying retains the C's index reassignment.

`Vec<Option<T>>` is an ownership device, not permission to renumber compactly.
Any slot reuse or compaction is ported from the C and covered by its vector,
save or level check.

## 6. Interface seams

### `Ui`

Every function pointer and wrapper of `game-input.h:42-96` belongs to one `Ui`
trait: string, quantity, yes/no and command prompts; repeat/aim directions and
points; spell-from-book and spell selection; item, curse and effect selection;
debug confirmation; panel geometry/visibility; map visibility; ability display;
and break checking. The trait preserves prompt text, mode bits, output values,
boolean/int sentinels and the C's no-hook fallback (`game-input.c:59-99`,
`168-177`, `199-209`). A null/headless policy supplies those fallbacks where no
scripted answer exists.

For items and spells, the engine evaluates the C filter in the C's iteration
order and builds an ordered `ItemQuery`/`SpellQuery`. It passes eligible
handles and the display data required by the prompt to `Ui`. The frontend may
render, reject or choose, but cannot apply the filter itself or mutate the
arena. The returned index is validated and applied after the call.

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
exit hook, called before the outcome is returned. A clean quit and a fatal quit
are distinct outcomes. Panics are reserved for Rust bugs and violated internal
invariants, never used in place of a C return, parse failure or `quit`.

## 7. Savefiles and errors

`SaveReader` and `SaveWriter` own a byte buffer/stream, position and checksum
(`savefile.c:159-164,191-216`). Shared private codec functions implement the exact `wr_byte`,
`wr_u16b`, `wr_s16b`, `wr_u32b`, `wr_s32b`, `wr_string`, padding and matching
read operations of `savefile.h:65-81`. Integers are little-endian and strings
retain the C's byte/termination rules. Version checks, block order, checksums
and the panic-save naming flow remain where the C puts them.

A load builds a fresh `Game`/`GameState`; it never overlays process globals.
A save borrows one state without mutating its RNG or queues. C and Rust saves
must load in both directions and continue identically; byte identity remains
the M9 target under GOALS D10.

Errors are typed at boundaries:

- data loading returns `Result<T, DataError>` with the upstream parser error,
  file and line;
- save/load returns `Result<T, SaveError>` with I/O, format/version and checksum
  distinctions needed by the caller;
- the top-level loop returns a clean exit or `Fatal` carrying the exact text to
  log;
- allocation/capacity failures follow the C's failure path where it has one;
- an existing C `false`, `0` or `-1` answer is not converted into an exception
  merely because Rust can represent `Result`.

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

The engine's default feature set is empty. Its features are:

| Feature | Replaces / controls | Constraint |
| --- | --- | --- |
| `headless` | the `USE_TEST`-style scripted/headless support needed by tests and the headless binary | no gameplay change; run outputs remain deterministic |
| `rng-trace` | debug observation of every RNG draw | observation only; no extra draw, message or timing input |
| `wizard` | the wizard/debug command build selection | availability only; enabling it does not silently alter an ordinary game |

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
stub review. It still requires the owner's explicit acceptance of the record
before T1.9 merges, and the stub waves do not merge before that acceptance.

The separate D5 parser-routing question remains **#146** and is intentionally
not decided here. It must be answered before T1.27 chooses parser destinations.
No other owner decision is reopened by this record.
