# M5 report — Objects

M5 added reusable Rust components for object tables, cave piles, gear, knowledge,
descriptions, value, power, allocation and seeded artifact generation. It also
added synthetic tests of object-info output and ordered comparisons against the
pinned C engine at `c14fa18b0c94c29904ce834f243a5d2af1152935`.

The owner approved numeric parity and synthetic export tests as the evidence
for this review. [#428](https://github.com/diegoami/angband-rs/issues/428) and
[#431](https://github.com/diegoami/angband-rs/issues/431) stay open. Their
closure and full-file parity are deferred from the M5 exit.

## Verified gate

The last implementation merge was
[`8a45103c304534d94488c3f705e6f6553c2850a9`](https://github.com/diegoami/angband-rs/commit/8a45103c304534d94488c3f705e6f6553c2850a9).
All six jobs passed on its [push run](https://github.com/diegoami/angband-rs/actions/runs/51972489814).
T5.24 reran the following checks in the CI container. The formal review PR
records the exact exit merge commit and its CI run.

| Command | Result |
| --- | --- |
| `cargo test -p angband-parity --test vector_obj_make --test vector_obj_power` | Six tests passed. Checked 1,024 ordered make attempts, 1,024 made-object power rows and 652 static-template power rows. |
| `cargo test -p angband-parity --test vector_obj_randart` | Matched 276 ordered numeric rows at two seeds and checked the recorded quick RNG checkpoints. |
| `cargo test -p angband-parity --test vector_obj_desc --test vector_obj_flags --test vector_obj_curse` | All three campaigns passed. The description sweep, 2,605 flag rows and recorded curse operations each matched their reference. |
| `cargo test -p angband-parity --test object_damage_replay` | All 142 recorded damage comparisons passed, including their statistical bounds. |
| `cargo test -p angband-parity --test after_init_objects --test references` | Fifteen tests passed. The initialized-data checks compare 1,440 ordered rows across 13 tables, including 99 rune records. The nine summaries and focused checks account for 93,453 capture rows and check three seeded flavor fingerprints. Changing a rune field produced a mismatch. Reference integrity checks include the capture inventory and the positions of the text digest records. |
| `cargo test -p angband --test upstream_object_pile --test upstream_object_util --test upstream_object_alloc --test upstream_object_slays --test upstream_object_info --test upstream_artifact_name` | 22 cases passed across the six suites. The five object-info cases use synthetic records. The written-output case checks the character dump and spoiler modes. |
| `cargo test -p angband --test floor_placement --test upstream_player_gear` | Five floor placement cases, 28 upstream gear cases and one transfer case passed. |
| `python3 scripts/backlog.py path --milestone M5 --engine-root engine/angband` | 86 entries and 1,430 reachable functions. Tasks claim 1,412. The backlog declares 18 exclusions and leaves zero functions unclaimed. |

The focused handovers explain the [generation and power comparisons](../handover/2026-12-26-T5.15-object-making.md),
[seeded randart inputs and row coverage](../handover/2026-12-26-T5.140-randart-numeric.md),
[after-init summaries](../handover/2026-12-26-T5.21-after-init-objects.md)
and [object-info replay](../handover/2026-12-26-T5.18-object-information.md).

## Limits and open work

- [#428 / T5.19](https://github.com/diegoami/angband-rs/issues/428) tracks the
  full randart parser and writer, including the `do_randart` integration.
  The two `randart.txt` byte-count and digest records are outside the numeric
  comparison. They remain in the capture as provenance.
- [#431 / T5.20](https://github.com/diegoami/angband-rs/issues/431) tracks the
  full object spoiler export comparison. The synthetic object-info suite
  verifies formatting, disclosure and output entry points. The existing
  spoiler digest entries describe the prior capture.
- The after-init summary comparisons cover the declared scalar fields and
  ordered checksums. The handover identifies which data are compared as
  complete records and which are summarized.

## Task evidence and authorship

The [task evidence index](M5-task-evidence.md) links all 141 M5 task records
to their issues, PRs and validation handovers. At the start of T5.24, 138
were merged. The remaining records were T5.19, T5.20 and the exit itself.
The file statuses were synchronized from GitHub.

T5.9, T5.10, T5.11, T5.15, T5.17, T5.18, T5.21, T5.24 and T5.140 used
OpenAI Codex. The authoring model family for the other tasks is unrecorded
for this review. That is the largest share in the author record. The owner
chooses the reviewer under RULES 6.

## M6 handoff

The 12 packages were broken down into 20 tasks. The source refresh, numeric
capture and ownership audit form the first three steps after the owner accepts
M5. The initial M6 path scan reached 3,379 functions with 216 unclaimed.
T6.2 owns resolving that inventory before dependent ports. The M6 character
birth integration retains its T5.19 dependency. The existing M6 full character
and lore gates await their own evidence and scope decision.

M5 has one exit task and the formal review left in the approved scope.
The deferred T5.19 and T5.20 estimates total eight lane-days. The M6
breakdown estimates 42 lane-days across eight waves. Its largest wave has
seven tasks.
