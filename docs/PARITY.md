# Reading parity and coverage

Coverage answers **whether every file at the engine pin has an owner**, not
whether the Rust code plays correctly. Behavioural evidence remains the six
levels and gates of [SPEC.md](SPEC.md); a fully covered stub is still a stub.

## The command

```sh
python3 scripts/backlog.py coverage --engine-root engine/angband
```

It walks every file in the pristine tree: engine C/headers, upstream unit and
end-to-end tests, gamedata, preferences, help, screens, fonts, tiles, sounds and
infrastructure. A claim comes from a task/package's `ports:` and may be:

- a whole path (`src/cave.c`);
- a directory ending in `/` (`src/borg/` is instead an exclusion);
- a `file:function` claim for only part of a file.

The total line has five columns:

| Column | Meaning |
| --- | --- |
| `ported` | A whole path/directory claim by a port item (a port lane, the `types` lane, a signature-stub task or T1.25) covers the file, and no more specific not-ported line carves it out. It says nothing about whether the implementation has landed. |
| `partial` | Only named functions are claimed. The other functions still need an owner or a declared function-level exclusion; this is not permission to ignore a path reached by a milestone. |
| `read` | Only an `oracle`, `parity`, `ci` or `process` item claims the file: it is read, checked or shipped, not ported (T2.21). |
| `not ported` | `backlog/not-ported.txt` deliberately covers the file with evidence; a line for one file of a claimed directory (`tests/README`) is an explicit exclusion from that claim. |
| `UNCLAIMED` | No task/package and no valid exclusion owns it. This fails the full check and prints the filename. |

Use `--verbose` to see the owning task(s) and function-level exclusions.
`--through M<n>` is a historical/planning view: later-milestone claims are omitted
and later unclaimed files are reported diagnostically rather than failing the
check. It is not the milestone's exit gate.

At the current pin, the full command reports **541 ported, 1 partial, 289 read,
297 not ported, 0 unclaimed** (1,128 files total; before T2.21 the same files were
counted 833 ported, 1 partial, 294 not ported, with no *read* column). These are coverage counts, not a parity
score.

## The four exclusion kinds

Every non-comment entry is `path — kind: reason`, with `file:function` allowed
for a function excluded from an otherwise ported file. RULES 29 requires one of:

| Kind | Required evidence |
| --- | --- |
| `replaced` | Name the replacement: our Cargo/CMake build, owned Rust containers, another module, or the packaging path. |
| `out of scope` | Name the owner's decision, such as GOALS D11 for an excluded frontend or D12 for the C Borg. |
| `kept` | Name who ships/reads/runs the upstream file: the oracle, the test runner, the package or the reader. |
| `unreachable` | Give the source evidence (`file:line` or the missing registration/call path) which makes the item unreachable at the pin. |

An entry with none of these is open work, not an exclusion. A function-level
entry must not hide a function reached by the current milestone: `backlog.py
cnames` and `path` complement file coverage with C-name and call-path checks.

`not-ported.txt` is not a rubbish bin for difficult code. The C Borg, excluded
frontends, upstream build systems, upstream infrastructure and the unregistered
`old_class.txt` are examples of deliberate, evidenced entries. Data files the
game reads are normally claimed by their loader task, not marked `kept` merely to
avoid writing the loader.

## Adding or removing a claim

- A new task claims its C files/functions in `ports:` and, where needed for the
  module map, `modules:`. Run `check`, `cnames`, `coverage` and regenerate the
  index/module map.
- Removing a whole-file claim while leaving a `not-ported` entry is an error:
  claim the actually ported functions individually instead.
- Removing coverage must fail with the file named. T1.24 tests this by deleting
  the sole `src/cave-square.c` claim in a disposable worktree; no assertion is
  weakened to make the probe pass.
- Two owners of one file are not automatically two implementations: needs and
  function claims decide which is ordered and which function each owns. Same-wave
  whole-file/path conflicts are rejected by `backlog.py check`.

## Moving a pin

1. `scripts/refresh-sources.py --update` refreshes related repositories in its own
   PR. The engine pin moves only on the owner's word (RULES 21).
2. Import the new upstream tree byte-for-byte with `git archive`; do not edit it
   into equivalence. `engine/UPSTREAM` and the tree test record the new identity.
3. Run full `coverage`. **A file added by the new pin is unclaimed until a task
   claims it.** Give it a real task/package, or an evidenced four-kind exclusion
   if that is genuinely correct; never add an exclusion just to make CI green.
4. Re-run `check`, `cnames`, `path` for every applicable milestone, all affected
   vectors, data/level checks, transcripts, saves and frames. A pin move
   re-records every reference and is its own PR (RULES 21).

The current count is a ratchet for review, not a target to preserve by hiding new
files. The honest response to a pin addition is a new owner and new evidence.
