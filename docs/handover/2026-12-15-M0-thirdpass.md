## 2026-12-15: The third pass, processed; M0 merged (M0, PR #1)

Branch `task/T0.1-foundation`, the same PR. Asked (in the reviewer's own
session) whether a third review was worth its cost, MiniMax-M4 answered in
chat on `2f972b2`: *"My call: no third review. Merge."*, with four defects in
the guards the re-review had added
([the text](../reviews/M0-THIRDPASS-MiniMax-M4.md)). It posted nothing on the
PR, so by RULES 6 it is not a delivered review: the re-review
([2026-12-15-M0-rereview.md](2026-12-15-M0-rereview.md)) stays the review of
record. The owner then said: check it, merge if it holds, with follow-ups if
necessary. Each finding and what was done is in
[docs/reviews/README.md](../reviews/README.md), *M0: the third pass*.

### What was done

- **Every defect was reproduced with the tool at `2f972b2` before it was
  fixed.**
- **RR1, `scope`.** Its allowance for a new backlog file was dead (the file
  was looked up in the head, where a committed file is always known), so a
  port task adding a signature-fix task would have failed `scope`, which
  T1.22 wires into CI. The allowance now tests the PR's base.
- **RR2, `cnames`.** The header clause had become unconditional: a port task
  citing any later milestone's non-static function passed. It holds for a
  signature-stub task's own headers only; a citation followed by `, M6's` or
  `(P6.9, …)` is the excuse it is, on that line.
- **RR3, `path`.** `init_arrays` runs the parsers as
  `run_parser(pl[i].parser)`, which the graph did not follow: M3's 36 data
  parsers were outside the check. The graph now follows a list of file
  parsers. **M3 reaches 771 functions, none unclaimed** (it reached 152; the
  reviewer's own trace reached 774). No claim had to change: the R1 claims
  were right, as the reviewer said; they are now guarded.
- **RR4, `cnames`.** An excuse excuses the names cited on its own line, no
  longer every name in the body. No body changed.
- **Found on the way**: a file parser's name string read as a call
  (`"chest_trap"`); prototypes at the left margin taken for definitions (22
  more bodies, 339 more edges; M4 and M7 unchanged); a hand-written task file
  without `pr:` failed `check` with a round-trip message.
- **The tables**: PLAN's M4 exit carries T4.1's constraint; SPEC's cave row
  says the paths are checked from M6 (P6.12); the R5 and R6 rows say what the
  pass found in them.

### Checked

- `python3 scripts/backlog.py check --engine-root <the pin's tree>`: 71 tasks
  and 72 packages in 13 milestones, OK.
- `cnames`: 0. `path`: M3 771 reached, 0 unclaimed; M4 190, 0; M7 746, 0.
- `coverage`: 832 ported, 1 partial, 295 not ported, 0 unclaimed; `pins`:
  one pin; `refresh --dry-run`: 0 differ; the index and the module map are
  current; `cargo build`, `test`, `clippy`, `fmt`: pass.
- The probes of each fix, before and after: in the review record's table.

### Not checked

- What the reviewer did not check either: the M5 and M6 paths (packages,
  traced at their breakdown), the declared skips of `path` beyond the branches
  it traced, the oracle's build (M1 brings it).
- The graph still resolves no function pointer outside the parser hooks, the
  `file_parser` and `init_module` tables and now a list of file parsers: the
  counts are lower bounds.

### What is left

- **#146** (owner): M0's exit is half met. D1 to D15 are still proposals;
  D5's parser exception decides where T1.27 puts a parser's stub, before M1's
  stub waves.
- The `full` suite has no reference at the pin (Parametrized-Borg#1792); the
  gates name it conditionally.

### For the owner

1. **#146**: declare D5's exception (the plan as written), or reject it (the
   parsers go back into their C files' modules: a task of M1, before the stub
   waves), and say whether any other of D1 to D15 changes.
2. **M1 is open** since the merge: wave 0 is T1.1 (the oracle tree) and T1.9
   (the architecture record, which merges only on your acceptance of the
   record itself).
3. **The main checkout** sits on `main` again at the merge; M0's work was
   done in it (the rule of the worktrees, 5a, was written in this PR), and
   M1's tasks start in `.worktrees/`.
