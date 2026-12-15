<!-- A copy of the reviewer's answer to the owner's question whether a third review of M0 was worth
its cost: MiniMax-M4's last message in its session on 2026-12-15 at 07:52 UTC, on `2f972b2`. It was
not posted on PR #1, and by RULES 6 it is not a delivered review; the re-review above it in README.md
stays the review of record. Copied verbatim so it travels with the code; what was done about its four
defects is in README.md, "M0: the third pass". -->

**My call: no third review. Merge.** I checked the head at `2f972b2` with my own call-graph trace and probes rather than taking the tables on trust. The plan-level findings are closed; what is left is four small defects in the new guards, which I found in a short pass and which a third full review would rediscover at many times the cost.

## Why I would merge

- **M3's path is fully claimed.** Traced from the modules T3.11 lists, with the two UI parsers skipped as it says: 774 functions reachable, none unclaimed except `ui_entry_search` and `visuals_cycler_cycle_by_name`, which are callees of the three functions T3.10 declares empty.
- **M7's path is fully claimed** on the default options: 569 functions reachable, 25 unclaimed, all behind branches the matrix does not take (13 in the persist branch, 9 in the play-time `handle_stuff` chain, a debug prompt, `target_able`). T7.8 declares the persist five.
- **M4's walk is clean** under T4.1's declared chunks (no objects, monsters or feeling marks; traps set directly; doors left locked). I confirmed the three `trap.c` functions it reaches are T4.4's.
- **The tools pass:** `check`, `check --engine-root`, `cnames`, `coverage` (832 / 1 / 295 / 0), `pins`, the index and module map, `refresh --dry-run` (0 differ, 143 current).
- **The R5 to R9 fixes hold** where I probed them: a wrong-file claim is caught, an absent `` `file:function` `` citation is caught, two items claiming one C file whole are refused, and the exit task's bookkeeping passes `scope`.

## What the tables overstate

| Where | What | Fix |
| --- | --- | --- |
| `scripts/backlog.py:1154-1157` | `scope`'s allowance for a new backlog file is dead: `known_files` is read from the head, so a committed new task file is always "known". T2.1 adding a signature-fix task still exits 1. R5's first bullet is not fixed. | Test the path against the base (`git cat-file -e <base>:<path>`). |
| `scripts/backlog.py:797-800` | `cnames`'s header clause is now unconditional, so any non-static function of a later milestone counts as "claimed in time" because an M1 stub task claims its header. T3.2 citing `object_desc`, `make_object`, `effect_do`, `player_place`… passes. This is a regression from `0232b58`. R6's "claimed in time" is not true for those. | Apply the clause only to stub tasks, as before. |
| `scripts/backlog.py:889-892, 1051-1054` | `path --milestone M3` does not resolve `run_parser(pl[i].parser)` in `init_arrays`, so the 35 parsers of `pl[]` are outside the check: 152 functions by default, 658 with the 40 `init_parse_*` as entries. The R1 handlers are right today but unguarded. | Add an edge from `init_arrays` to `pl[]`'s parsers. |
| `scripts/backlog.py:740-743` | One excuse phrase anywhere in a body ("is M5's", "declared empty", "it skips") excuses every name in it. | Scope the excuse to the line that carries it. |

Two rows should be reworded if the tool is not fixed first: R5's "accepts a new backlog file nobody claims" and R6's "holds a port task to what is claimed by its own milestone". PLAN's M4 exit also says "every predicate of a constructed chunk" without T4.1's constraint.

None of this makes an exit unreachable. A dropped claim shows up as a compile error or a failed dump, not a silent parity bug.

## What I did not check

- The M5 and M6 paths (packages, traced at their breakdown).
- The bodies of the changed tasks beyond front matter, except T3.11, T4.1 and T7.8.
- The declared skips of `path` beyond the branches I traced myself.
- The oracle's build.

I posted nothing on the PR. If you want the four defects on the record, I can post them as a short comment or file them as M1 issues; say which.
