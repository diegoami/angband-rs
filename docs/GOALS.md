# Goals

*What we build, what "the same game" means, and the decisions the owner
confirmed or amended at the milestone 0 review (RULES 3; see *Owner decisions*). The contract itself is
in [SPEC.md](SPEC.md); where this file and the spec differ, this file wins,
and the PR that finds the difference proposes a fix to whichever is wrong.*

## The question

Angband is a C program of about 119,000 lines of engine (rules, world,
entities, generation, saves), 44,500 of interface logic, 30,400 of frontends
and 14,700 of headers, with 45 data files (53,500 lines) that hold most of the
game. Two
Rust Borgs in the family already play it from outside, through the engine
boundary borg-reborn-rs built (bindgen over the C headers, the screen read as
text). The owner asked for the game itself in Rust:

| Option | What it means | For | Against |
| --- | --- | --- | --- |
| **A. The same game in Rust** | A parity port: the C decides what the game does; the Rust engine reproduces it, checked against the C on recorded games | Every recording, save, Borg and measurement of the family keeps its meaning; a difference is always a bug or a declared divergence; the port can be verified piece by piece while it is written | The C's defects are reproduced too, until each is declared; the C's habits (global state, evaluation order, 32-bit arithmetic) constrain the design |
| **B. A new engine for Angband's rules** | A clean-room Rust design: the rules, re-expressed; data read as is | Freedom of design; no C names | Nothing checks it but taste and play; every formula is a chance to differ silently; the Borgs' and the zoo's history does not transfer |
| **C. Angband in the browser, with mods** | What Neo Angband did (TypeScript, a mod SDK) | A different audience | A different project; the owner already has it |
| **D. Mechanically translated C** | A transpiler's unsafe Rust, refactored later | Fast to something that runs | The result is C in Rust syntax; the refactor costs more than a port, and nothing about it is easier to verify |

## Recommendation: A, a parity port with the C as the oracle

**Port the game to Rust in dependency order, with the C engine at the pin as
the oracle, and check every piece against it.** Concretely:

1. **The C is never changed.** The engine tree, `engine/angband/`, is upstream
   at the pin, byte for byte. Our only changes are a declared patch series of
   observation hooks applied to a copy at build time, each shown not to change
   the game with its guard off.
2. **The same seed and the same keys play the same game.** That is the
   yardstick, and the family already has a corpus to check it: recorded
   games with their key streams and option sets (borg-reborn-rs's eight smoke
   games at the pin; the cemeteries' recordings, those made at the pin),
   thousands of zoo games, the recorder's frames.
3. **Checked piece by piece while it is written.** Upstream's own unit tests
   (41,000 lines, 88 files) are ported as each module is; every module has
   vectors captured from the C; the static tables, the generated levels and
   the parsed data are compared as dumps before a single turn is played.
4. **Several sessions at once.** The frame comes first (the types, every
   signature, the module map, the oracle and its harness), so that after M1
   each port task owns its files, verifies itself, and never waits for another
   to write an interface (PLAN.md, *How the work is shared*).
5. **Defects are reproduced, then declared.** A port that fixes what it ports
   cannot be checked. A fix is a declared divergence with a switch, an issue
   and a test, and it lands after its module's parity check passes.

## What "the same game" means

Six levels of evidence, each a milestone's exit (SPEC.md §3):

| Level | What is compared | Where it is the gate |
| --- | --- | --- |
| **Vectors** | A function's outputs on inputs captured from the C: the random generators, dice, expressions, descriptions, flags, prices | every port task |
| **Data** | Every static table after the data files are read, and the options | M3 |
| **Cave** | Every predicate, the light, the view and the map of constructed chunks | M4 |
| **Levels** | Every generated level of a matrix of seeds and depths, grid by grid | M7 |
| **Transcripts** | A whole game's observation line at every command boundary: every field the savefile writes and the running state a later turn reads, with the messages | M9 (**G1**) |
| **Saves** | A save written by one engine loads in the other and continues identically | M9 |
| **Frames** | The terminal's buffers after every redraw, at every key | M10 (**G2**) |

The staged gates:

| Gate | Target | Milestone |
| --- | --- | --- |
| **G1** | **Plays the same game.** Every reference transcript replays key for key, with its option set, to identical observations; saves cross-load both ways | M9 |
| **G2** | **Shows the same screens.** Every frame of the scripted tests and the smoke suite is identical in the terminal build; a person plays it | M10 |
| **G3** | **The Borg plays it.** The Rust Borg's `smoke` games on the Rust engine equal borg-reborn-rs's references at the pin, and its `full` games when that reference exists | M11 |
| **G4** | **It ships.** A package plays from a clean machine; the `smoke` suite (and `full`, when its reference exists) runs in no more than twice the C's wall time | M13 |

The margins of G4 are proposals; the owner fixes them before the milestone.

## Principles

Each cites the evidence behind it.

1. **The C decides.** A formula, a table, a message or an order of operations
   is taken from `engine/angband/src/` or `lib/gamedata/` at the pin and cited
   there (`file:function:lines`, RULES 16). Nothing is designed from memory.
   *Evidence: the keypress parity of borg-rs and the replay references of
   borg-reborn-rs worked only because every lifted line cited the engine.*
2. **The order of the draws is the game.** A seed gives a game only if every
   random draw happens in the same order and with the same bound. The C
   leaves the order of a call's arguments to the compiler: the reference is
   GCC on x86-64, which evaluates them right to left, and a Rust port of an
   argument list with several draws is a sequence of statements in that
   order (RULES 15). *Evidence: borg-reborn-rs's `harness/arg-order.sh`: clang
   and every arm64 compiler play other games from the same seed.*
3. **Same widths, same arithmetic, and no new real numbers.** The C's
   integer widths are kept (`int16_t`, `uint32_t`, `byte`, `int`), wrapping
   where the C wraps. The engine computes in integers by design: `Rand_normal`
   is a table and a binary search (`z-rand.c:271`), the colour tables are
   built without floating point (`z-color.c:316`), and the one real number
   the game shows is the burden on the character sheet (`ui-player.c:720`).
   The port adds no floating point and keeps those sites as they are
   (RULES 26). *Evidence: `z-rand.c`'s own comment, "in a manner which is
   much faster than calling a transcendental function"; a search of the tree
   at the pin for `double` and `float` outside comments finds the formatter's
   conversions, that one line, and the statistics generator; two of upstream's
   own test suites compute in `double` too.*
4. **Messages are state.** A message's text is part of a transcript, so the
   C's format strings and conversions are kept (`strnfmt`), not reworded into
   Rust's formatting.
5. **The map from C to Rust is one to one and mechanical at the file and
   function level**: one C file to one module, a function keeps its name in
   snake_case, a struct keeps its fields in the C's order. A transcript
   difference names a digest; the digest names a module; the module is the C
   file. A redesign of names would put a translation table between every
   finding and every fix. *One exception, proposed by the M0 re-review (R14)
   for the owner to declare (D5): a data file's parser lives in `data/`, one
   module per data file, whatever C file holds it; that file's own module
   gets the rest.*
6. **No globals, but the same state.** The C's globals become fields: the
   static tables are one `GameData` the game owns; the running game (the
   character, the level, the turn, the messages, the command queue, the
   generators) is one game state. Objects and monsters live in arenas and are
   referred to by index, as the C already refers to them across a level.
   Rust's ownership replaces the C's manual memory; nothing else about the
   data changes (ARCHITECTURE.md).
7. **Upstream's own seams are the port's seams**: the command queue and the
   events between the game and the interface, the terminal abstraction under
   the interface, and the prompt family of `game-input.h` as the one trait the
   frontends implement. The first frontend is the headless driver, which
   replays scripts and answers prompts by policy: it is how every transcript
   is checked before a window exists.
8. **Every run counts.** A stall, a crash, a harness failure or a timeout in
   a check is reported, never dropped and never relabelled. No suite, seed
   list or assertion is weakened to get a green result (RULES 13).
9. **A difference is a bug or a declared divergence.** Divergences are
   listed in `docs/DIVERGENCES.md` with their reason, their switch and their
   test. An undeclared difference is a bug, even when the Rust looks better.
10. **The engine has no dependencies.** The engine crate uses the standard
    library only: no lock-file churn between parallel tasks, and nothing
    between the port and the arithmetic it must reproduce. A frontend may
    depend on crates; its PR says which and why.
11. **The data stays as it is.** Upstream's `lib/` is read directly: the
    45 gamedata files, the preference files, the help and the screens, the
    fonts, tiles and sounds. Nothing is compiled into another format.
12. **Changes are judged on the reference corpora, not on the case that
    motivated them.** A fix is shown on its vector, then the suites it touches
    still replay.
13. **A milestone's exit is a path of the C.** Every function on the path of
    a milestone's exit check is ported by then, from its own files or by a
    claim on a later milestone's file; the milestones follow the call graph,
    not the file names. *Evidence: the M0 review traced `prepare_next_level`
    into seventeen functions of the object, monster, character and game
    modules, and the data files' parsers into a dozen lookups.*

## Non-goals

- A redesign of the game's rules, balance or interface (option B above), a
  variant, or a mod SDK (Neo Angband has it).
- Porting the C Borg (69,000 lines). The Rust Borg of the family plays the
  Rust game through the read seam in M11; the C Borg's recorded key streams
  drive the tests as input.
- Fixing upstream's defects in the first pass (principle 9) or posting
  anything to angband/angband (RULES 8).
- The frontends of platforms out of scope (D11), and upstream's build systems.
- Performance work beyond G4's gate.

## Owner decisions

**Proposed on 2026-12-14; confirmed by the owner on 2026-12-16 (#146, closed),
with one amendment: D5's declared parser exception. "No other D1-D15 change was
requested."** A session does not reopen them (RULES 3); the owner may amend
them. The table below keeps the wording as proposed, D5 as amended.

| # | Decision | Proposed |
| --- | --- | --- |
| D1 | What angband-rs is | **The same game in Rust: a parity port, the C as the oracle** (A, above) |
| D2 | The engine pin | **Upstream Angband at `c14fa18b`** (4.2.6 plus master, 297 commits after the tag), the engine borg-reborn-rs plays: at this pin its `smoke-borg-rs` and `smoke-borg-rs-defaults` references exist (eight games), and its `full` reference does not (it was recorded at `42cd156ac`, 27 commits earlier; recording `full` at the pin is asked of that repository in diegoami/Parametrized-Borg#1792, for T1.8). `engine/angband/` is the tree byte for byte, our changes only as the declared patch series of observation hooks. The alternative is the `4.2.6` tag (`e473720`), the release Neo Angband targets, which would bring borg-runner's recordings and lose the smoke reference. The pin moves only on the owner's word, and a move re-records every reference (RULES 21) |
| D3 | Parity | **Transcript parity**: the same seed, data, options and key stream give the same observation line at every command boundary (SPEC.md §3), on the six levels of evidence above. **Defects are reproduced, then declared** (principle 9) |
| D4 | The oracle's build identity | **Linux x86-64, GCC 13.3.0 in the pinned CI container, glibc**: the C draws random numbers inside argument lists and leaves their order to the compiler, and GCC on x86-64 evaluates them right to left. Every reference is recorded in that container; another compiler plays other games from the same seed, which the harness refuses unless `ALLOW_OTHER_GAMES=1`. (The engine computes in integers, so the libm is not part of the identity; the one formatted real follows glibc's `printf`.) |
| D5 | The code follows the C | **One C file to one module, the C's names in snake_case, the C's field order and widths, `strnfmt` kept** (principles 3 to 5). **Declared exception (the owner, 2026-12-16, #146): a data file's parser lives in `data/`, one module per data file, whatever C file holds it (`init.c`, `obj-init.c`, `mon-init.c`, `generate.c`, `store.c`, `player-quest.c`, `obj-chest.c`, `player-timed.c`, `mon-summon.c`); each of those files' own module gets the rest** |
| D6 | The state model | **No globals: `GameData` and one game state; arenas and indices for objects and monsters; ownership for memory** (principle 6). The details are M1's architecture decision record (T1.9), accepted at the M1 review |
| D7 | Dependencies | **The engine crate uses the standard library only;** frontends choose their own, each in its PR |
| D8 | The data | **Upstream's `lib/` read as it is** (principle 11) |
| D9 | The seams | **Upstream's own: the command queue, the events, the terminal, and `game-input.h`'s prompts as the `Ui` trait;** the headless driver is the first frontend (principle 7) |
| D10 | Saves | **Compatible both ways**: the Rust engine reads the C's saves and writes saves the C reads, and a loaded game continues identically. Byte-identical save files are the target, confirmed or relaxed at the M9 review once the format is ported |
| D11 | Frontends in scope | **The headless driver, the terminal (GCU) and SDL2.** X11 and Windows are optional, in M12, which the owner opens; SDL 1.2, the IBM, DS, 3DS and Cocoa frontends and upstream's build systems are not ported (`backlog/not-ported.txt`) |
| D12 | The Borg | **Not ported.** borg-core (borg-rs's decision core, as borg-reborn-rs vendors it) plays the Rust game through the read seam in M11; the C Borg's key streams drive the tests as input |
| D13 | Workflow | **Milestones; a review only at each milestone's end.** A task PR merges into `main` when CI is green and the owner says so; at the milestone's end a pinned `main` → `reviewed` review PR, a reviewer the owner names (of another model family from the one that wrote most of the milestone, or the owner), findings as issues of the next milestone, the owner merges and tags `mN` (RULES 1a, 6) |
| D14 | Licence | **GPLv2**, like the family (borg-rs, borg-reborn-rs); Angband's copyright and its contributors' notices are kept (docs/PROVENANCE.md) |
| D15 | Compute | **The shared lock** `/tmp/angband-validation.lock` for local builds and suites, as the owner's other Angband work; the reference suites are recorded in CI's container; population runs are borg-zoo's and the owner's |
