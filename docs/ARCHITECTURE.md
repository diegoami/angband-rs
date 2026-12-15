# Architecture

*The direction, written at M0. T1.9 turns it into the architecture decision
record of M1 (version 1), which the owner accepts at the M1 review; the open
questions at the end are decided there. The contract is [SPEC.md](SPEC.md);
the module map each task fills is [MODULES.md](MODULES.md).*

## 1. The layers, kept

Upstream's own layering is sound and the port keeps it. Code of a layer may
not depend on the layer above it.

| Layer | Upstream | In Rust | Milestones |
| --- | --- | --- | --- |
| **Base** | the Z layer (`z-*.c`): randomness, dice, expressions, bit flags, colours, strings, formatting, files, quarks, queues, text blocks; and the two buses everything uses: `message.c`, `game-event.c` | `angband/src/base/`, `angband/src/game/message.rs`, `angband/src/game/event.rs` | M2 |
| **Data** | the parser, `datafile.c`, `init.c` and every data file's loader; the lookups the loaders call; the options | `angband/src/data/` | M3 |
| **World** | `cave*.c` (M4); the path finder (M6: it weighs rubble by the character's digger and bonuses); the generators (`gen-*.c`, `generate.c`) and the traps (M7) | `angband/src/cave/`, `angband/src/player/path.rs`, `angband/src/gen/` | M4, M6, M7 |
| **Entities** | objects (`obj-*.c`, M5); monsters (`mon-*.c`) and the character (`player*.c`) (M6) | `angband/src/obj/`, `angband/src/mon/`, `angband/src/player/` | M5, M6 |
| **Rules** | the effect interpreter and its handlers, the projections, the monster's turn and attacks, the spells, the shops, the targeting | `angband/src/rules/` and the rest of `mon/`, `player/` | M8 |
| **Game** | the `Ui` trait (`game-input.c`), the command queue and the commands, the game loop, saves, scores, the wizard commands, startup | `angband/src/game/` | M9 |
| **Interface** | `ui-*.c`: the virtual terminal and every screen | `angband/src/ui/` | M10 |
| **Frontends** | `main.c` and one `main-*.c` per platform | `frontends/<name>` | M9 (headless), M10 (terminal), M12 (SDL2) |

The order follows the call graph, not the file names (PLAN.md, *The path
rule*): the cave before the objects and monsters that live on it, those
before the generators that place them, all of them before the rules and the
loop.

The engine crate is one crate, `angband`, because the C's domains depend on
each other in cycles (effects reach objects, monsters, the character and the
level; monster AI picks up objects; the character wears objects). Within it,
one C file maps to one module, named after it (`obj-make.c` is
`obj/make.rs`, `cave-square.c` is `cave/square.rs`. The cross-domain structs
live in `types/` and each domain's `types.rs`; the flag lists of `list-*.h`
in `list/`. **One exception, proposed by the M0 re-review (R14) for the owner
to declare in GOALS D5:** a data file's parser lives in `data/`, one module
per data file, whatever C file holds it (`init.c`, `obj-init.c`,
`mon-init.c`, `generate.c`, `store.c`, `player-quest.c`, `obj-chest.c`,
`player-timed.c`, `mon-summon.c`); each of those files' own module gets the
rest.

## 2. The workspace

```
angband-rs/
  angband/            the engine crate: src/{list,types,base,data,cave,gen,obj,mon,player,rules,game,ui,headless}
                      tests/common (the ported test framework and test data), tests/upstream (ported suites)
  parity/             angband-parity: the loaders, the digests, the `parity` binary, the checks (tests/)
  frontends/headless/ the first frontend (binary angband-headless)
  frontends/tools/    angband-spoil, angband-dump (binaries without a frontend)
  frontends/gcu/      the terminal frontend (M10); frontends/sdl2 (M12)
  engine/             the oracle: angband/ (upstream, byte for byte), UPSTREAM, patches/, frontend/, the build, tests/
  harness/            build, run, suite, diff, identity: the scripts and the references
  ci/                 the CI container and the one toolchain
  scripts/            backlog.py, setup.sh, check-types.py, count-stubs.py, check-draw-order.py, refresh-sources.py ...
  parity/reference/   what the oracle captured: vectors, dumps, levels, spoilers (committed)
  backlog/            the tasks and packages (backlog/README.md)
  docs/               goals, spec, this file, sources, provenance, the contracts, handover/, reviews/
  pins.json           the pinned commits of every related repository
```

## 3. The state model: what each C global becomes

The C keeps its state in globals. Rust keeps the same state, owned, in three
kinds of thing:

| C global | Becomes | Owner |
| --- | --- | --- |
| `z_info` and every static table (`r_info`, `k_info`, `e_info`, `a_info`, `flavors`, `classes`, `races`, `bodies`, `f_info`, `trap_info`, `dungeon_info`, `quests`, `room_templates`, `vaults`, `pit_info`, `projections`, `summon_info`, `blow_methods`, `blow_effects`, the names of brands, slays and curses, the hints, the histories, the shapes, the timed effects, the graphics modes) | `GameData`: loaded once by `init_angband`, owned by the game, immutable after loading **except** the fields the C writes per character: a kind's `aware`, `tried` and `squelch`, the flavor assignment, the random artifacts. These are listed in `gamedata.rs` and are what the savefile reads and writes | M3 |
| `player`, `cave`, `chunk_list`, `turn`, `daycount`, the day, `character_generated`, `character_dungeon`, `play_again`, the seeds, `stores`, the target, the level names of `world` | the game state (`Game`): the character with its remembered map, the current chunk and the persisted chunks, the clock, the flags, the shops, the targeting state | M4 to M9 |
| `l_list` (the lore: one `monster_lore` per race, written as the character learns and saved with it) | the game state's lore table | M3 (the lookups), M6 |
| `aup_info` (each artifact's `created`, `seen` and `everseen`, saved) | the game state, beside the artifacts' table | M5 |
| the known-object twins (`obj->known`, the chunk's `objects[oidx]`, saved) and the monster groups and heat maps (saved) | the arenas' known copies and the chunk's groups and maps | M5, M6 |
| `Rand_state`, `state_i`, `Rand_value`, `Rand_quick`, `STATE` | `Rng`: one generator owned by the game state; its fields are what the savefile writes | M2 |
| the message buffer of `message.c` | `Messages` in the game state | M2 |
| the command queue and the repeats of `cmd-core.c` | `CommandQueue` in the game state | M9 |
| the event handlers of `game-event.c` | `EventBus` in the game state (the interface registers its handlers) | M2 |
| `dun` (the level being generated) and the generator hooks (`get_mon_num_hook`, `mon_pit_hook`) | a `Dun` created per generation and passed down; the hooks are parameters | M4 |
| the options: the table (`option.c`) and a character's values (`player->opts`) | the table in `GameData`; the values in the character | M3 |
| `ANGBAND_DIR_*` | `Paths`, built at startup and passed to the data loader and the frontends | M3, M9 |
| the savefile's writers and readers (`wr_byte`, `wr_u16b`, ..., `rd_byte`, ...) and the encoding state `savefile.c` keeps (the checksum, the key, the position) | a `Savefile` with a writer and a reader: the state is the object's, not a file of statics | M9 |
| `Term`, `angband_term[]`, `window_flag[]`, the panel geometry, `inkey_flag`, `inkey_hack` | the interface's state (`Terminals`), never game state; the key hook is a key source in the interface | M10, M11 |
| `plog_aux`, `quit`, `core` | a `Log` the frontends implement; a fatal error unwinds as a `Result` | M2 |

A function the C gives a parameter keeps it (as `py_attack(p, cave, grid, ...)`).
A global it reads silently becomes a parameter in the order the architecture
record fixes (the game state first, then the C's own parameters). No
`static`, no thread-local, no lazy global: a test builds a game state the way
it wants and nothing leaks between tests.

## 4. Objects and monsters: arenas and indices

The C already refers to a level's monsters, objects and traps by index, and
keeps linked lists through them (`next`, `prev`, a square's `obj` and `mon`,
an object's `held_m_idx`, a monster's `target_m_idx`). The port keeps that:

- a chunk owns `Vec<Option<Object>>` and `Vec<Option<Monster>>` with the C's
  capacities and its slot-reuse logic (the compaction of a full list moves
  indices and is part of a transcript);
- a pile is a chain of indices in the C's order; a square holds the head;
- `held_m_idx` keeps the C's conventions (negative: a store; zero: the
  floor or the character's gear; positive: the holder), so the savefile and
  the dumps are the C's;
- the gear and quiver are the C's arrays of indices into the arena-free
  gear list the character owns (T1.11 decides: an arena of the character's
  own, or the same `Vec<Option<Object>>`).

## 5. The seams

**Game → interface: `Ui`.** The game needs the player's answers. Upstream's
`game-input.h` is the list: `get_string`, `get_quantity`, `get_check`,
`get_com`, `get_rep_dir`, `get_aim_dir`, `get_point`, `get_spell_from_book`,
`get_spell`, `get_item`, `get_curse`, `get_effect_from_list`, `get_panel`,
`confirm_debug`, `panel_contains`, `map_is_visible`, `view_ability_menu`,
`check_break`. Each becomes a method of one trait, `Ui`, that a frontend
implements: the headless driver by script and policy, the terminal by
screens and keys. The screens behind a prompt (`display_inven`, the spell
menu) are the interface's, reached through the trait.

**Game → interface: events.** `game-event.h`'s events (`EVENT_MESSAGE`,
`EVENT_MAP`, `EVENT_STATS`, `EVENT_INVENTORY`, `EVENT_MONSTERLIST`, and the
rest) are signalled by the game and handled by the interface, as in the C.

**Interface → game: the command queue.** Keys become commands through the
interface's keymaps and menus and are pushed on the queue; the game loop pops
them. Resting, running and repeating live in the queue's state.

**Interface: the terminal.** `ui-term.c`'s terminal (windows of attribute and
character pairs, a cursor, a stack of terminals, the extra operations the
frontends provide) is ported whole in M10. A frontend implements the extra
operations; the screens draw through the terminal only.

**The log.** `plog` and `quit` (of `z-util.c`) become a `Log` trait the frontend installs.
The C's `quit()` on a corrupt save unwinds in Rust as a `Result::Err(Fatal)`
the frontend reports; a `panic!` is reserved for bugs, and no ported path
panics where the C does not abort.

**The Borg.** The key hook is a key source in the interface that answers
before the keyboard and yields to a real key. The read seam is a read-only
view over the game state, the data and the terminal buffers (M11).

## 6. What the port keeps, mechanically

- **Names**: a function keeps the C's name in snake_case (`object_desc`,
  `py_attack`, `square_set_feat`, `make_attack_normal`); a type is the C's
  struct in Rust's capitals (`Object`, `MonsterRace`, `Chunk`, `Player`);
  a constant keeps the C's (`OF_...`, `RSF_...`, `FEAT_...`, as the C spells
  them) so a finding in a transcript names the same symbol in both trees.
- **Widths**: `s16b` is `i16`, `u16b` is `u16`, `s32b` is `i32`, `u32b` is
  `u32`, `byte` is `u8`, `bool` is `bool` where the C never uses its numeric
  value and `i32` where it does, `int` is `i32`. Wrapping arithmetic where
  the C wraps; the other arithmetic is checked by the overflow checks of
  debug builds, so an overflow the C hides is found.
- **Buffers**: a function the C gives a buffer and its size keeps the size
  (`object_desc(buf, max, ...)`): the truncation is behaviour the transcript
  sees. The port has a fixed-capacity string type for this and uses `String`
  only where the C had no bound.
- **Formatting**: `strnfmt!(buf, "...", args)` and its relatives keep the
  conversions of `z-form.c` (T2.7); the ported format strings are not
  rewritten.
- **Order**: an argument list with several random draws becomes statements
  evaluated right to left, with a comment naming the C line; the check
  `scripts/check-draw-order.py` (T1.23) lists every C call site with more
  than one draw so each can be matched to its port.
- **Iteration**: the order of every loop the C fixes is kept.

## 7. Real numbers

The engine computes in integers, on purpose. `Rand_normal` draws
`randint0(32768)` and binary-searches a table (`z-rand.c`), "in a manner
which is much faster than calling a transcendental function"; the colour
module builds its gamma table with integer series expansions, "so that
floating point isn't needed" (`z-color.c:316`). A search of the tree at the
pin for `double` and `float` outside comments finds three uses:

- the formatter's real conversions `%e`, `%E`, `%f`, `%g`, `%G`
  (`z-form.c`), which hand the value to `snprintf`;
- one line of play: the burden on the character sheet (`ui-player.c:720`,
  `"%.1f lb"` with `total_weight / 10.0F`);
- the statistics generator (`wiz-stats.c`, `src/stats/`, `main-stats.c`),
  which is not play (P9.6).

The port adds no floating point (RULES 26). The first is ported as the same
conversions on `f64` (T2.7); the second keeps its one division and its
conversion (P10.7); the third is ported only if the owner wants the generator.
None of the three feeds a draw, so the oracle's identity is the compiler's
argument order (GOALS D4), not its libm.

## 8. Features

`headless` (the driver; on for tests and the headless binary), `rng-trace`
(the draw log; debug builds), `wizard` (the debug commands, as upstream's
`ALLOW_WIZARD`), and one per frontend in its own crate. The engine's default
features are none.

## 9. How the work is shared

The structure exists so that sessions work in parallel without stepping on
each other (PLAN.md, *How the work is shared*):

- **M1 lays the frame**: every module file, every type, every signature, as
  stubs generated from the headers (T1.27) and reviewed by eight tasks, the
  interface's included. A port task then fills in files that
  exist, calls functions whose signatures exist, and adds nothing to another
  domain's directory.
- **One writer per path** (RULES 22): each task's `owns` in the backlog is
  the only paths its PR changes, besides its handover note and the shared
  registries; CI's `scope` check enforces it.
- **Types and signatures change in a task of their own** (RULES 23), merged
  before the tasks that need the change.
- **The module map is generated** from the backlog ([MODULES.md](MODULES.md)),
  so the question "who owns this file" has one answer.
- **The path rule** (RULES 28) decides what a milestone ports: what its exit
  check reaches, claimed by file or by function.

## 10. The seven questions, and what the M0 review proposed

T1.9 answers them; the owner accepts the record before the stub waves merge
(PLAN.md). The review of M0 (MiniMax-M4, 2026-12-14) proposed the following;
each is to be taken, rejected or improved with the reason.

1. **One game-state struct with methods, or free functions over its
   parts?** Proposed: free functions over disjoint parts, with `Game` as the
   owner, because the C loops over monsters and objects while messaging,
   drawing and drawing random numbers, which is where the borrow checker
   hurts; `Rng` and `Messages` are passed separately from the chunk.
2. **The gear list**: the character's own arena, or the level's? Proposed:
   the gear in its own list with `held_m_idx = 0`, as the C has it: the C
   has three containers (the chunk's objects, the character's inventory and
   quiver, the stores' stock).
3. **`Ui`'s item prompts**: the game computes the eligible set and `Ui`
   shows and chooses, as the C's `item_tester` already does.
4. **`Savefile`**: one trait with a reader and a writer.
5. **The fixed-capacity strings**: `StrBuf<N>`, since truncation is
   behaviour.
6. **Errors**: `Result` on the load, save and data paths; the loop returns
   `Fatal` where the C would `quit`.
7. **The headless driver's scenario commands**: the list T1.3 fixes, so
   both engines build the same worlds.

Where the review expects the borrow checker to hurt, for T1.9 to design
against: events signalled from inside loops that hold a mutable borrow of
the chunk (the handlers read the state they are called from; a queue drained
at safe points changes when frames are drawn, which G2 compares); `Messages`
and `Rng` called while iterating monsters; and `Ui` prompts that need a read
view while their caller holds a mutable one.
