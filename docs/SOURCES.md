# Sources

*What every related project is for here, at the commit it was read (pins.json).
All are read only (RULES 7). The owner's ecosystem is described from the
outside: each project keeps its own rules, and none of them schedules this
one.*

## S1. angband/angband — the game, the oracle

<https://github.com/angband/angband> at `c14fa18b0c94c29904ce834f243a5d2af1152935`
(`4.2.6-297-gc14fa18b0`: the tag `4.2.6` plus 297 commits of master), tree
`096169a136fd6f9ecfc078cbbb91696337444418`. Read on 2026-12-14 through
borg-reborn-rs's copy (`engine/angband/`, byte for byte).

- **What we port**: `src/` without `src/borg/` (164 `.c` and 168 `.h` files at
  the top level, 152 of the `.c` without the frontends' `main-*.c`; 131,000
  lines of engine, 47,000 of interface, 30,000 of frontends) and read `lib/`
  (45 gamedata files, 53,500 lines; the fonts, tiles, sounds, help, screens
  and preference files).
- **What we test with**: its own unit tests (`src/tests/`, 88 files, 41,000
  lines, run by `src/tests/run-tests`) and its end-to-end tests (`tests/`,
  run by `tests/run-test` through `main-test.c`, the "pseudo-UI for end-to-end
  testing").
- **What we read**: `docs/hacking/how-it-works.rst` (the chunk, the player,
  the static data, the Z layer, the command queue, the events, the files),
  `docs/hacking/modifying.rst` (every data file), `src/doc/monster-ai.md`,
  `src/doc/savefile-how-to.rst`, and the official manual (`docs/`), which the
  game ships.
- **Rules**: never edited, never posted to (RULES 8, 9).

## S2. borg-reborn-rs — the engine integration we copy, and the Borg that will play

> **Historical provenance only (owner decision 2026-12-17, #225).** This
> repository has no dependency on Parametrized-Borg: it is not cloned by
> `scripts/setup.sh`, not read by `scripts/refresh-sources.py`, and no build,
> test, harness, parity or CI command reads it (`pins.json` marks its pin
> `historical`; `scripts/tests/test_pb_decoupled.py` keeps it so). The smoke
> corpus it produced is canonical here (`harness/suites/smoke`,
> `harness/reference/smoke/`). Anything below that reads as a live source
> describes where material came from, or what a later task would import once
> (M11's `borg-core`, a `full` reference): imported into this repository with its
> provenance recorded in docs/PROVENANCE.md, never read in place.

<https://github.com/diegoami/Parametrized-Borg> (the repository of
borg-reborn-rs, renamed on GitHub; the address diegoami/borg-reborn-rs
redirects, and the local checkouts and these texts keep the old name) at
`5adfae90569b0194e9d7deb7383441fabf2bef6a` (read 2026-12-14, the `track-p`
checkout). Our one request there is
[Parametrized-Borg#1792](https://github.com/diegoami/Parametrized-Borg/issues/1792):
the `full` suite recorded at the pin.

- **Copied once, then ours** (docs/PROVENANCE.md): the engine integration
  (`engine/UPSTREAM`, `apply-patches.sh`, the patch series 01 to 07:
  frontend registration, turn callback, seeding, fixed date, message log, key
  log, command boundary), the headless frontend (`engine/frontend/main-borgh.c`),
  the harness scripts (`build.sh`, `run.sh`, `suite.sh`, `identity.sh`,
  `arg-order.sh`), the CI container (`ci/`), and the repository conventions
  (`AGENTS.md`, `RULES.md`, the handover notes, the review prompt, the backlog
  as issues).
- **Reference corpora**: at the same engine pin, `smoke-borg-rs` and
  `smoke-borg-rs-defaults` (four cases each: three games of 20,000 turns and
  a built scenario, under two configurations of the borg-rs core) hold key
  streams the oracle replays. Its `full-rust` (45 games) was recorded at
  `42cd156ac` with the reborn core, 27 commits before our pin, and its other
  references at earlier commits: none of them is a game of the pin (the M0
  review, finding F1).
- **The future consumer**: `borg-core/`, borg-rs's decision core vendored at a
  pin, and `docs/ENGINE-READS.md`, the list of engine symbols a Borg reads:
  the contract of M11's read seam.
- **Lessons it paid for**: the compiler decides the game (argument order);
  one worktree per task after #539; one handover file per task after #580;
  a review is posted on the PR by the named reviewer (RULES 6); a fix ships
  on (RULES 28).

## S3. borg-rs — the first Rust Borg

<https://github.com/diegoami/borg-rs> at `3b0cdb020787775e59b96e7d47c891be31e106df`.
The faithful Rust port of the C Borg (byte-identical keypress parity with the
C Borg on one engine). Historical reference and the source of `borg-core`; its
decision core is the one borg-reborn-rs ships. Its parity method (references
replayed, `harness/diff`, recorded key streams) is the ancestor of ours.

## S4. Neo Angband — the inspiration, not the method

<https://github.com/neostryder/neo-angband> (read through the owner's fork
<https://github.com/diegoami/neo-angband-tracker> at
`b4af703493d314aa35cb719604f06103aa4918f4`, and the engine checkout at
`d27ed50f9e3b650a43cceda5a0c007d03cc321df`).

A faithful TypeScript port of Angband 4.2.6 with a mod SDK: a headless core
(`packages/core`: no renderer, no input, no DOM, no filesystem) under a host
seam (`HostIo`, "the shape of `z-file.c`"), the content compiled into a pack,
and a parity ledger (`parity/ledger/*.yaml`: one file per module, the upstream
functions ported, `verified-by` checks), vectors captured from the C, and
upstream's unit tests ported as `*.upstream.test.ts`.

- **What we take**: the decomposition into a headless engine and its hosts;
  the module split by domain (`z`, `gen`, `mon`, `obj`, `player`, `combat`,
  `effects`, `world`, `store`, `save`, `score`, `session`...), which agrees
  with the C's files; the practice of porting upstream's own tests; vectors
  captured from the C; and, since the M0 review, three rules of their method:
  the ledger's rule that every "not ported" note resolves to ported, a
  declared divergence, or unreachable in upstream with a `file:line`, and
  that an unadjudicated note is open work (ours: `backlog/not-ported.txt`,
  RULES 29); the ratchets that keep "declared and never used" facts true
  (ours: `scripts/backlog.py cnames` and `coverage` in CI); and one issue per
  upstream defect with an evidence level, before any divergence is declared
  (ours: `docs/DEFECTS.md`, RULES 27). The statistics generator as a parity
  baseline (`packages/cli/baseline/c-stats-baseline.json`) is not taken.
- **What we do differently**: Rust, not TypeScript; the names follow the C
  one to one (theirs follow the C but through a designed module API); the
  data is read as text, not compiled into a pack; the yardstick is the whole
  game's transcript against recorded games, driven by the Borg ecosystem, not
  a per-module ledger and statistics baselines; no mod SDK; no bug-fix mod:
  our divergences are switches in the port.
- **Their parity notes are reading**: `parity/DEFERRALS.md` (what is not
  ported and why: `old_class.txt` is shipped and never parsed; `RSF_BR_MANA`
  is declared and unused; `OSTACK_LIST` is never passed), `parity/DIVERGENCES.md`.

## S5. The measurement and the evidence

- **borg-zoo** <https://github.com/diegoami/borg-zoo> at
  `a8cf8bc55fabf5a6d46526f710116a4b601a8ca4`: the yardstick of the Borgs
  (suites, specimens, outcome vocabulary, the adapters). M11's adapter makes
  this engine a zoo specimen. Population runs are its and the owner's.
- **borg-cemetery** <https://github.com/diegoami/borg-cemetery> at
  `e6ad554fb94e9b6b8df663543a351f06ef536a87` and the player cemetery: every
  recorded death and game, with its key stream and its saves. Their engine
  commits vary: only a recording made at the pin replays on the oracle (M1's
  source refresh lists which are at `c14fa18b`).
- **angband-recorder** <https://github.com/diegoami/angband-recorder> at
  `5146ba6ff5187ec2320b9fd310dea466820db160`: records a game's frames, keys
  and saves. Its frames are the oracle's of M10's frame check.
- **patched-borg-c** (better-borg-c) <https://github.com/diegoami/patched-borg-c>
  at `d0aefd9f0e82703af121eb6d0b2aa07cded760fe`: the C Borg with verified
  fixes and its death dossiers; a control of the zoo.
- **borg-runner** <https://github.com/diegoami/borg-runner> at
  `e55ac6f389f2e19c0b148c2b1d2ac932fbec3d83`: model agents playing upstream
  4.2.6 (`e473720`) from the screen, with every key recorded and the
  accumulated game knowledge in its manuals. Recorded games of a human-like
  player, at a release 297 commits before our pin: they do not replay on the
  oracle, and a corpus of human-like games at the pin does not exist yet.

## S6. Existing Rust ports of Angband

Not surveyed at M0 (the session had no web search). The owner's workspace
holds the two Rust Borgs (S2, S3) and no Rust engine. T1.9 searches before
the architecture is fixed and records here what exists, at which commit, and
whether any is worth reading; a port that already solved a problem we have
(saves, the terminal, the data files) is cited, never copied without its
licence in docs/PROVENANCE.md.

## S7. The owner's workspace

<https://github.com/diegoami/angband-workspace>: the umbrella of the C Borg
and Neo Angband lanes (its `AGENTS.md`, `RULES.md`, `docs/COORDINATION.md`).
This repository is not one of its components and reports to none of its
boards; it shares the machine conventions (the validation lock, the models
policy of the owner's `~/.config/opencode/AGENTS.md`) and nothing else.
