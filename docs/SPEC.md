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
trace (§4) and the RNG draw log. Each patch sits under its own guard, off by
default, and is shown not to change the game with the guard off: the oracle
replays a reference key stream to the reference's final state.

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

## 3. Parity and its evidence

**Parity** is: the same data, options, seed and key stream give the same
game. The evidence is checked at six levels, each with its own oracle output
and Rust check (`parity check <level>`):

| Level | The oracle gives | The Rust engine must | Checked from |
| --- | --- | --- | --- |
| **vector** | a function's outputs on fixed inputs (`parity/reference/<domain>/*.json`) | agree on every case | every port task |
| **data** | every static table after the data files are read, for given seeds; the options; the graphics modes | produce the same dump | M3 |
| **levels** | every level of the matrix (the town; depths 1 to 10, 20, 50 and 100; 20 seeds), grid by grid with its objects, monsters and traps | generate the same levels | M4 |
| **transcript** | the observation line at every command boundary of every reference game (§4) | replay every game key for key with identical lines | M8, G1 |
| **saves** | a save at each scenario's checkpoints | load it and continue identically; write saves the oracle loads | M8, G1 |
| **frames** | the terminal buffers after every redraw, at every key | show the same frames in the terminal build | M9, G2 |

A difference at any level is a bug or a declared divergence (§7).

## 4. The transcript contract

The normative text is `docs/TRACE-CONTRACT.md` (T1.2), which the Rust side
implements bit for bit. In summary:

- **An observation** is taken every time the game is about to ask for the
  player's next command (the command boundary), and right after a level is
  generated.
- **An observation line** holds: the turn, the depth, the digests of the
  character (every field: position, hit points and their fraction, mana,
  experience, gold, the timed effects, the stats, the gear in its order, the
  spell and knowledge state), of the level (every grid's feature, flags and
  indices; the remembered map), of the monsters (each live monster's race,
  position, hit points, speed, energy and timed effects), of the objects
  (each object's kind, ego, artifact, pval, count, the flags real and known,
  its pile position), of the random state (the generator's fields), and the
  text of every message since the previous observation.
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
| `levels` | the level matrix's dumps | M4 |
| `scenarios-rules` | constructed worlds in which the scripts fight, cast, summon, aim, open and trigger | M7, G1 |
| `smoke` | borg-reborn-rs's smoke key streams replayed (three games of 20,000 turns and its built scenario) | G1, G2, G3 |
| `full` | borg-reborn-rs's 45-game suite replayed | G1, G3 |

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
  column) and the C's own hash and probe where its result depends on them
  (`point_set`, the flow).
- **The saved layouts**: the flag sets' sizes, the dice and random values,
  the random state, the quark indices, the object, monster and race records.

## 7. Divergences

`docs/DIVERGENCES.md` lists every intentional difference from the C: what,
why, since which milestone, its switch and its test. A divergence is
introduced only after its module's parity check passes, behind a switch whose
default keeps the C's behaviour until the owner turns it on, and it never
lands in the PR that ports the module.

## 8. The headless driver and the `Ui` seam

The game talks to its frontends through upstream's own seams: the command
queue (`cmd-core.c`), the events (`game-event.c`), the terminal abstraction
(`ui-term.c`) and the prompt family of `game-input.h` (`get_check`,
`get_dir`, `get_quantity`, `get_string`, `get_item`, `get_spell`...), which
becomes one trait, `Ui`, that every frontend implements. The **headless
driver** (`frontends/headless`, the `headless` feature) is the first
frontend: it implements `Ui` by the scripted answer or the declared policy,
takes keys from a script, runs the oracle driver's command table, enforces
the stop rules and writes the run contract's files. It is how every transcript
is replayed, and it is never a measured or shipped build.

## 9. The Borg as a consumer

The Rust Borg plays the Rust game through two seams, in M10: the key hook (a
key source that answers before the keyboard and stops at a real key) and the
read seam, a read-only view of exactly the symbols of borg-reborn-rs's
`docs/ENGINE-READS.md` and of `borg-core/src/engine.rs` at its pin, over the
game state, the data and the terminal buffers. A test lists the reads and
fails on one not declared. borg-core is vendored at a pin and never a build
input of the engine.

## 10. The gates

| Gate | Holds when |
| --- | --- |
| **G1** | every case of `upstream`, `scenarios`, `scenarios-rules`, `smoke` and `full` replays with identical observation lines, and saves cross-load both ways and continue identically |
| **G2** | every frame of `upstream`, `scenarios` and `smoke` is identical in the terminal build, and the owner has played it |
| **G3** | the Rust Borg's `smoke` and `full` games on the Rust engine equal borg-reborn-rs's references at the pin (key streams and observation lines) |
| **G4** | the package, unpacked on a clean machine, starts and passes the workflow's headless check; `smoke` on the release commit matches the reference; the `full` suite runs in no more than twice the oracle's wall time |

A gate is claimed in a milestone report with the command that was run and its
result; it is accepted at the milestone review.

## 11. What this specification does not decide

- The module and state design (ARCHITECTURE.md; the M1 review accepts it).
- The task boundaries (PLAN.md and the backlog).
- Which optional frontends are built (M11) and when a release is made (M12):
  the owner opens them.
