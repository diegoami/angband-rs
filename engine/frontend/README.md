# The oracle headless frontend

`-moracle` is a virtual-terminal, no-display frontend for deterministic capture
and replay. It contains no C or Rust Borg. `BORG_HARNESS` names the inherited
hooks only; `USE_ORACLE` selects this frontend. `ORACLE_HARNESS=OFF` leaves the
upstream `main-test` frontend without these hooks. The engine tree remains
unmodified; patches are applied to a copy.

## Invocation

Run from the build's `game/` directory, or supply upstream's `-d` paths:

```sh
angband -moracle -n -uNAME -- \
  --output RUN_DIR --case CASE_FILE
```

The equivalent direct form is:

```sh
angband -moracle -n -uNAME -- \
  --output RUN_DIR --seed N \
  [--keys REFERENCE_KEYS_LOG] [--script COMMAND_FILE]
  [--race INDEX_OR_EXACT_NAME] [--class INDEX_OR_EXACT_NAME]
  [--turns N] [--exact-turns]
  [--stop-level N] [--stop-depth N]
  [--option NAME=BOOL]
  [--start-depth N] [--start-build FILE]
  [--start-monsters SPEC]
  [--world-root DIR] [--name PLAYER_NAME]
  [--borg-init-draw BOOL | --no-borg-init-draw]
```

`--output` is required and is created if necessary. A seed comes from `--seed`,
the case, or `ANGBAND_SEED`; otherwise startup fails. Without `--keys`, commands
come from `--script`, case inline commands, or stdin. Single-dash inherited forms
such as `-seed`, `-turns`, `-race` and `-class` are accepted.

The normal turn cap stops at the next returned key at or after the cap.
`--exact-turns` stops at the world-turn increment itself. Stop reasons are
`quit`, `turns`, `death`, `level`, `depth` and `error`. Script EOF, replay
exhaustion, or an `EVT_NONE` which falls through to a blocking real-key request
is an error, never a silently successful partial run.

## Case files

A case is UTF-8, case-sensitive, one directive per line. Blank lines and `#`
comments are allowed in the header. CRLF is rejected. `--` separates the header
from optional inline commands.

```text
seed 101
race 0                    # numeric menu index or exact name
class 0
keys reference/keys.log
turns 20000
exact-turns false
stop-level 0
stop-depth 0
option pickup_always true
option birth_force_descend true   # a start-depth case declares these two
option birth_no_recall true
start-depth 2
start-build start.build
start-monsters kobold:2:4
world-root ../worlds
name Borg
borg-init-draw true
--
# Commands use the same syntax as stdin/--script.
key space
quit
```

`keys`, `start-build` and `world-root` paths are relative to the case file;
absolute paths remain absolute. A header-only replay needs no command section.
In replay mode, inline commands are setup commands after synthetic construction
and before the first replay key; `key` and `player-birth` are rejected there.

A case with `start-depth` must declare `option birth_force_descend true` and
`option birth_no_recall true`: the synthetic start needs both and the driver no
longer sets them for it (it failed to say so before, T2.27); a case that omits or
declares either false fails with that message.

Vector commands (`vec-rng` ... `vec-message`, docs/VECTORS.md) take a copy of the
random state (`Rand_quick`, `Rand_value`, the generator), the quark table and the
message buffer with its colours, silence `messages.log`, capture, and put the copy
back, then check that it is back and fail the command if not; a case that captures
and then plays is the game that only plays, key for key and observation for
observation. Limits: `rng.log` (a trace Debug build) is a log of draws and keeps the
capture's; `vec-message` runs only before birth (its `msg()` calls reach the display,
whose `-more-` prompt would take a replay key, and in a trace build the trace's
pending message list), and in a trace build only with an empty buffer; `vec-form`
passes fewer arguments than its formats take and can crash in a running game.

Options are applied before automatic birth and again before setup/the first
replay key, and before any scripted key is delivered. Duplicate assignments, unknown option names, malformed values and
removed upstream option names fail. Booleans are exactly `true`, `false`, `1` or
`0`. A case's options are input state, not a hard-coded frontend preference.

The reference's `summary.json` supplies `game_options`; T1.8 copies the options
which differ from `list-options.h` defaults and hashes that canonical option set
into the case's `REFERENCE`. The frontend tests use the reference's own values
and check that hash, rather than inventing a list of options.

### Reference key replay

Each key record is four whitespace-separated fields:

```text
<game-turn> <event-type-decimal> <key-code-hex> <modifiers-hex>
```

Turns are nondecreasing and must equal the engine turn when consumed.
`EVT_KBRD` (`1`) requires nonzero key code. `EVT_NONE` (`0`) requires zero code
and modifiers and is preserved for nonblocking polls. A real key needed when the
replay supplies `EVT_NONE` is an error.

Automatic birth uses the pinned point-based prefix and
`all_letters_nohjkl`, not the Borg's `Ctrl-Z`, `z` start sequence. The pinned Borg
initialization makes one game-RNG draw for its private seed before the first
recorded key. Replay defaults to one discarded `randint1(0x10000000)`, recorded
as `borg_init_seed_draw`; disable it for a non-Borg recording. No Borg decision
or activation code runs. The reference no-score bit and zero delay factor are
also reproduced.

## Commands

Upstream-style commands are:

```text
# arbitrary comment
key left|right|up|down|space|enter|escape|C-x|0xHEX|<single-byte>
noop
quit
verbose [0|1]              # bare verbose = on
version?
player-birth [RACE [CLASS]]
player-class?
player-race?
```

The literal birth defaults are Human and Warrior. Extensions are:

```text
gen DEPTH
dump-level
dump-data after-store-init|after-init|after-textui-init
dump-options
dump-graphics
dump-player
world NAME
place-player Y X
place-monster RACE Y X awake|asleep
place-object KIND Y X [COUNT]
place-trap KIND Y X
place-chest KIND Y X [TRAP]
set-player FIELD VALUE
give-object KIND [COUNT]
equip-object SLOT KIND
```

Object kinds accept decimal `TVAL:SVAL`, qualified `TVAL:NAME` (for example
`potion:Cure Light Wounds`), or an unambiguous exact short name. Ambiguity is an
error. Monster names are exact; there is no fuzzy fallback. Equipment requires
an existing, empty, compatible slot. Setup consumes no game turn.

`set-player` accepts:

```text
level
experience
hp | hit-points
max-hp | max-hit-points
sp | mana-points
max-sp | max-mana-points
stat:STR                    # and the other exact stat names
timed:POISONED              # and other exact timed-effect names
option:auto_more            # and other existing option names
```

`start-monsters` entries are `NAME:COUNT[:DIST]` joined by `+`; `_` represents
spaces. Counts are 1–100, distance 1–40, and failure to place any requested
monster is fatal. `place-chest` accepts a unique chest-trap code/name, `locked`
or `none`; omission uses upstream `pick_chest_traps`.

### World files

`world NAME` loads `<world-root>/NAME`. There is no default root (a default relative
to the working directory would make a case depend on where the driver was started):
without `--world-root` or a `world-root` command the `world` command fails. Names
cannot contain slashes, backslashes or `..`.

```text
world 1
legend # PERM
legend . FLOOR
legend @ FLOOR player
map
#####
#...#
#.@.#
#...#
#####
end
```

`legend GLYPH TERRAIN [player|marked|plain]` assigns one ASCII byte per glyph;
every map byte needs a legend. Maps are rectangular, 3–255 rows and columns, with
exactly one interior player marker. `marked` sets `SQUARE_MARK` and the known
feature. Persistent-level world replacement is rejected rather than silently
mishandled.

## Outputs and dumps

A normal run writes:

- `keys.log`: the four-field replay format; automatic birth keys are excluded,
  returned `EVT_NONE` records included;
- `messages.log`: `<keys-so-far> <turn> <type> <text>`, with control bytes, DEL
  and backslash as `\xNN`;
- `state.log`: the inherited per-key position/vitals/timed/gear/rune-hash format;
- `commands.log`: `<source-line> <original-command>`, including comments/quit and
  excluding blank lines;
- `summary.json`: requested and effective options, stop reason, counts,
  character/synthetic state and final RNG state. No wall-clock field is emitted.

`ANGBAND_TRACE_DIR` is honored; if unset, the driver sets it to `--output`.
`trace.log` follows `docs/TRACE-CONTRACT.md` and exists even for a traced quit
with zero observations. A Debug traced build also writes sequential `rng.log`.

Dumps are `options.jsonl`, `graphics.jsonl`, `data-after-store-init.jsonl`,
`data-after-init.jsonl`, `data-after-textui-init.jsonl`, `level-001.jsonl`, ... and
`player-001.jsonl`, ... . `after-store-init` and `after-init` (the end of `init_angband`,
captured at the first status event of `textui_init`) are taken at their boundary wherever
the script names them; `after-textui-init` is taken where its command stands.
Fixed-name dumps refuse accidental overwrite; level/player sequences are
independent. The current data files use `oracle-data-index@1`; T1.7 supplies the
exhaustive all-field static-table serializer. The final exhaustive level/player
canonical forms belong to T7.1/P6.1. Do not treat an initial JSONL format as a
completed parity vector.

**Resolved (T1.30, #157; T1.29, #154):** a stale object pointer in an unused
command-ring slot crashed a long traced replay. T1.30 fixed it and T1.29's full
trace gate passed (14/14, no skips; see `docs/reviews/M1-report.md`). Untraced
replay was never affected.
