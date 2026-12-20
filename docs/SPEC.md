# Specification

*The top-level contract of angband-rs (the role `docs/SPEC.md` has in
borg-reborn-rs). The goals and the owner's decisions are in
[GOALS.md](GOALS.md); where they differ, the goals win. The backlog turns this
contract into tasks: [../backlog/README.md](../backlog/README.md).*

## 1. What this is

Angband, the game, in Rust: the engine (rules, world, entities, generation,
the game loop, saves and scores), the interface logic and the frontends, with
the data of upstream Angband read as it is. It is a **parity port**: the C
engine at the pin is the oracle, and "done" means the six levels of evidence
of §3 hold. In scope: everything under upstream's `src/` and `lib/` except
what [../backlog/not-ported.txt](../backlog/not-ported.txt) lists with its
reason (the C Borg, the frontends out of scope, the build systems, the memory
macros).

## 2. The oracle

**The tree.** `engine/angband/` is upstream Angband at the pin (GOALS D2),
byte for byte, extracted with `git archive` of the commit; `engine/UPSTREAM`
records the repository, the commit, the tree id and the path, and a test
checks the tree at HEAD against it. The tree is never edited.

**The patch series.** `engine/patches/` holds our observation hooks, applied
to a copy at build time (`engine/apply-patches.sh DEST`): the seeding and the
fixed date, the message log, the key log, the turn callback and the command
boundary (copied from borg-reborn-rs, docs/PROVENANCE.md), and ours: the
trace (§4), the first data dump (§3) and the RNG draw log. Each patch sits
under its own guard, off by default, and is shown to change nothing **both
ways**: with the guard off the oracle replays a reference key stream to the
reference's whole `state.log`, and with the guard on it produces the same
`state.log` again for every smoke case (the M0 review, finding F11). The
references of `smoke` and the other suites were recorded with the trace off and
carry no observation line; the traced recording of the eight smoke games is the
suite `smoke-trace` (§5), which holds the `trace.log` of each game and the start
of its `rng.log` (the M1 review, finding F3).

**The build identity.** The oracle's games are those of one build: Linux
x86-64, GCC 13.3.0 in the pinned CI container, glibc (GOALS D4), because the
C draws random numbers inside argument lists and leaves their order to the
compiler. `harness/identity.sh` writes the identity into every run's
`BUILD_ID`; `harness/arg-order.sh` measures the compiler's order and the
harness refuses another one unless `ALLOW_OTHER_GAMES=1`.

**The driver.** `engine/frontend/` is the oracle's headless frontend
(`-moracle`): no display, a virtual terminal, keys from a script, a declared
answer for every prompt of `game-input.h`, scripted commands in the style of
upstream's `main-test.c` (birth, generate, dump, construct a scenario), the
stop rules (a turn cap, death, a level reached, quit) and the outputs of the
run contract (`keys.log`, `messages.log`, `trace.log`, `state.log`,
`summary.json`). The C Borg is not built into the oracle.

**A replay applies the keymap.** A key in a key stream is not yet a command.
`ui-input.c:inkey_ex` runs `keymap_find(mode, key)` over every key it returns,
replayed keys included, and `textui_init()` fills the table from
`lib/customize/pref.prf` after `init_angband()` (`main.c:566-568`). The first key
of `smoke-warrior-1` is `3`; the keymap turns it into `;3`, `;` is Walk
(`ui-game.c:216`, `CMD_WALK`), and the next key arrives ten game turns later, one step to the
south-east. A driver that replays "key for key" without the table diverges at the
first key and the difference looks like an engine bug. So the effective keymap
(both modes, `original` and `roguelike`) is a **replay input** of the same rank as
the option set: it is captured in the `after-textui-init` data dump as the tables
`keymap_state` and `keymaps` (§3, VECTORS.md), it is empty at `after-store-init` and
`after-init` because `textui_init()` has not run, and a Rust driver reproduces it from
`pref.prf` and is checked against that capture.

**The option set is an input.** A recorded game was played with options that
the Borg and the frontend set through `option_set` (at least eleven for
borg-core; three around the synthetic start for the frontend), and no key
stream carries them. A case file therefore names its key script and its
option set; the driver applies the set before the first key; and the set is
hashed into the case's `REFERENCE` (the M0 review, finding F10). **The set is
the reference's own, not a list of ours** (the re-review, R10): each recorded
case's `summary.json` carries its `game_options`, and the case file copies the
options that differ from the defaults of `list-options.h`; at the pin
`option_set` returns false for options the game no longer has, which some of
the Borgs still set. In the eight smoke references the differences are
`pickup_always` in all eight and `birth_force_descend` and `birth_no_recall`
in the synthetic case. The synthetic start needs those two, so a case with
`start-depth` must declare them: the driver fails without them rather than set them
(the M1 review, finding F14). The option set is applied before any key is delivered,
a scripted one included, and a vector capture (`vec-*`) restores the random state,
the quarks and the messages it replaced, so that a case which captures and then plays
is the game that only plays (`engine/frontend/README.md`).

## 3. Parity and its evidence

**Parity** is: the same data, options, seed and key stream give the same
game. The evidence is checked at six levels, each with its own oracle output
and Rust check (`parity check <level>`):

| Level | The oracle gives | The Rust engine must | Checked from |
| --- | --- | --- | --- |
| **vector** | a function's outputs on fixed inputs (`parity/reference/<domain>/*.json`) | agree on every case | every port task |
| **data** | every static table, dumped at three named boundaries: `after-store-init` (after `store_init`, the last initialisation module that reads a data file), `after-init` (the end of `init_angband`, where `main.c` calls `textui_init`) and `after-textui-init` (a script position after `textui_init`, with the pref files' visuals, the knowledge menus and the keymap loaded: the recorded one is before birth); the options; the graphics modes | produce the same dump | M3 (the first dump, for its 39 files), M5 and M6 (the second); the third when the interface that loads the prefs exists (M10) |
| **cave** | every predicate of constructed chunks (T4.1's carry no object, no monster and no feeling mark), the light, the view, the map | agree on every grid and step | M4; the paths (`vec-path`, recorded with the cave vectors, checked by P6.12) from M6 |
| **levels** | every level of the matrix (the town; depths 1 to 10, 20, 50 and 100; 20 seeds), grid by grid with its objects, monsters and traps | generate the same levels | M7 |
| **transcript** | the observation line at every command boundary of every reference game (§4) | replay every game key for key, with its option set, to identical lines | M9, G1 |
| **saves** | a save at each scenario's checkpoints | load it and continue identically; write saves the oracle loads | M9, G1 |
| **frames** | the terminal buffers after every redraw, at every key | show the same frames in the terminal build | M10, G2 |

M3 includes the visual preference loading and reset exercised by the
upstream `parse/graphics` cases `prefs` and `defaults`. Those cases use the
loaded game data for tile preferences and default glyphs. M10 covers the
remaining preference directives, rendering and the complete
`after-textui-init` comparison. [T3.45 handover](handover/2026-12-20-T3.45-graphics-parser-suite.md)

A difference at any level is a bug or a declared divergence (§7).

**The path rule.** A milestone's exit check runs a path of the C. Every
function on that path is ported by the time the milestone ends, from the
milestone's own files or by a `file:function` claim on a later milestone's
file (PLAN.md).

## 4. The transcript contract

The normative text is `docs/TRACE-CONTRACT.md` (T1.2), which the Rust side
implements bit for bit. In summary:

- **An observation** is taken every time the game is about to ask for the
  player's next command (the command boundary), and right after a level is
  generated.
- **An observation line** holds: the turn, the depth, the digests of the
  character, the level, the monsters, the objects and the random state, and
  the text of every message since the previous observation.
- **What a digest covers** (the M0 review, finding F9): **every field the
  savefile writes** (each `wr_*` of `save.c`, which T1.2 lists: the whole
  `object` with its timeout, bonuses, dice, modifiers, elements, brands,
  slays, curses, effect, activation, notice, mimic, origin and inscription;
  the whole `monster` with its hit points, distance, flags, mimicked and held
  objects, known state, target, group and heat maps; the stores' stock; the
  artifacts' `created`, `seen` and `everseen`; the persisted chunks; the
  options; the random state), **plus the running state the savefile does not
  write but a later turn reads**: a square's light, view and seen flags, the
  command queue and its repeat count, the character's target. A difference in
  any of these would otherwise pass every observation line and surface turns
  later, in a module that did not cause it.
- **A key is read through the keymap.** The transcript's keys are the keys
  `inkey_ex` returned, before `keymap_find` expands them (§2): the observation
  after the first key of a game is the one after the *mapped* command. The
  captured keymap is what turns the one into the other.
- **The RNG draw log** (debug builds) lists every draw's bound and result in
  order. `harness/diff` and `parity check` report the first divergent
  observation, which digests differ, and with the draw logs, the first
  divergent draw and its call site.

## 5. The reference suites

Recorded on the oracle, in the CI container, each twice with identical bytes,
under `harness/reference/<suite>/<case>/` with a `REFERENCE` naming the
`BUILD_ID`:

| Suite | What it holds | Gate |
| --- | --- | --- |
| `upstream` | upstream's own end-to-end tests (`tests/trivial`, `tests/birth/*`) | G1 |
| `scenarios` | hand-written key scripts: birth for every race and class; walk, run, dig, pickup, drop, quaff, read, eat, use, throw, stairs, shop, rest, search, look, map, save, quit | G1, G2 |
| `cave` | the constructed chunks and their vectors | M4 |
| `levels` | the level matrix's dumps | M7 |
| `scenarios-rules` | constructed worlds in which the scripts fight, cast, summon, aim, open and trigger | M8, G1 |
| `smoke` | borg-reborn-rs's smoke key streams replayed: `smoke-borg-rs` and `smoke-borg-rs-defaults`, four cases each, recorded at the pin `c14fa18b` with the borg-rs core: per configuration, three games of 20,000 game turns (2,000 to 3,400 player turns) that reach maximum depth 1 at character level 3 (depth 2 with the defaults), and a synthetic start at depth 2 that dies within 2,600 turns (36 with the defaults). A regression check of birth, the town and the first two dungeon levels, no more | G1, G2, G3 |
| `smoke-trace` | the same eight games and case files as `smoke`, recorded on the trace Debug build: each case's reference holds the whole `trace.log` (the transcript level's observation lines, 12 to 5,723 lines) and the first 100,000 lines of `rng.log` with the log's draw count and SHA-256, since the whole log is 40,498 to 13.6 million draws (3 to 729 MB). Its `keys.log`, `messages.log` and `state.log` equal `smoke`'s byte for byte. `parity check --transcript smoke-trace/<case> --actual DIR` compares a candidate's complete outputs with it | G1, M9's transcript |
| `full` | borg-reborn-rs's 45-game suite, **when the owner has recorded it at the pin with the borg-rs core** (its `full-rust` reference was recorded at `42cd156ac` with the reborn core and is not a game of the pin). Asked of that repository on the owner's word: diegoami/Parametrized-Borg#1792 | G1, G3, once it exists |

The key streams of a recording made by the C Borg or the Rust Borg are input
like any other: the oracle replays them without a Borg. Every case a check
runs is reported; none is dropped (GOALS principle 8).

## 6. What the Rust code preserves

- **Integer widths and wrapping** as the C declares them (`z-type.h`'s
  `s16b`, `u16b`, `s32b`, `u32b`, `byte`, and `int` as `i32`); overflow wraps
  where the C relies on it, and nowhere else.
- **The order of every random draw**, including the right-to-left order of an
  argument list with several draws (RULES 15).
- **Format strings and their conversions** (`z-form.c`): a message's text is
  state.
- **Real numbers**: the engine computes in integers, and the port adds no
  floating point. The C's three uses are kept as they are and named in their
  modules (RULES 26): the formatter's real conversions (`z-form.c`), the
  burden on the character sheet (`ui-player.c:720`, the one real number the
  game shows) and the statistics generator (`wiz-stats.c`, which is not
  play). None of them feeds a random draw.
- **The order of iterations** over everything the C iterates in a fixed
  order (lists in file order, the arrays by index, the squares by row and
  column). `point_set` is an append-only array with a linear search
  (`z-type.c`): the same order as the C's, not a hash of our own.
- **The saved layouts**: the flag sets' sizes, the dice and random values,
  the random state, the quark indices, the object, monster and race records.

## 7. Divergences

`docs/DIVERGENCES.md` lists every intentional difference from the C: what,
why, since which milestone, its switch and its test. A divergence is
introduced only after its module's parity check passes, behind a switch whose
default keeps the C's behaviour until the owner turns it on, and it never
lands in the PR that ports the module. **A divergence needs a defect first**:
an entry in `docs/DEFECTS.md`, one per upstream defect, with the C lines and
the evidence reached (a lead from reading the source, checked in the source,
reproduced in a game), as Neo Angband's `C-BUGS.md` does (RULES 27).

## 8. The headless driver and the `Ui` seam

The game talks to its frontends through upstream's own seams: the command
queue (`cmd-core.c`), the events (`game-event.c`), the terminal abstraction
(`ui-term.c`) and the prompt family of `game-input.h` (`get_check`,
`get_dir`, `get_quantity`, `get_string`, `get_item`, `get_spell`...), which
becomes one trait, `Ui`, that every frontend implements. The **headless
driver** (`frontends/headless`, the `headless` feature) is the first
frontend: it implements `Ui` by the scripted answer or the declared policy,
takes keys from a script and its option set, runs the oracle driver's command
table, enforces the stop rules and writes the run contract's files. It is how
every transcript is replayed, and it is never a measured or shipped build.

## 9. The Borg as a consumer

The Rust Borg plays the Rust game through two seams, in M11: the key hook (a
key source that answers before the keyboard and stops at a real key) and the
read seam, a read-only view of exactly the symbols of borg-reborn-rs's
`docs/ENGINE-READS.md` and of `borg-core/src/engine.rs` at its pin, over the
game state, the data and the terminal buffers. A test lists the reads and
fails on one not declared. borg-core is vendored at a pin and never a build
input of the engine.

## 10. The gates

| Gate | Holds when |
| --- | --- |
| **G1** | every case of `upstream`, `scenarios`, `scenarios-rules` and `smoke` replays, with its option set, to identical observation lines, and saves cross-load both ways and continue identically; `full` joins when its reference at the pin exists |
| **G2** | every frame of `upstream`, `scenarios` and `smoke` is identical in the terminal build, and the owner has played it |
| **G3** | the Rust Borg's `smoke` games on the Rust engine equal borg-reborn-rs's references at the pin (key streams and observation lines), and its `full` games too when that reference exists at the pin (Parametrized-Borg#1792) |
| **G4** | the package, unpacked on a clean machine, starts and passes the workflow's headless check; `smoke` on the release commit matches the reference; the `smoke` suite (and `full`, when its reference exists) runs in no more than twice the oracle's wall time |

A gate is claimed in a milestone report with the command that was run and its
result; it is accepted at the milestone review.

## 11. What this specification does not decide

- The module and state design (ARCHITECTURE.md; the M1 review accepts it).
- The task boundaries (PLAN.md and the backlog).
- Which optional frontends are built (M12) and when a release is made (M13):
  the owner opens them.
