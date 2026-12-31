# Defects of the C, as found while porting

*One entry per upstream defect, with the evidence reached. A divergence from
the C (RULES 27) needs an entry here first; nothing else is done with an
entry until the owner says so. The method is Neo Angband's `C-BUGS.md`
(docs/SOURCES.md S4).*

## Evidence levels

| Level | Meaning |
| --- | --- |
| lead | noticed while reading the source; not checked |
| source-checked | the lines were read at the pin and the consequence traced; no game ran |
| reproduced | a scripted game or a vector on the oracle shows it |

## The register

| # | Evidence | Where (`file:function:lines` at the pin) | What the C does | Consequence for the player | Divergence |
| --- | --- | --- | --- | --- | --- |
| 1 | reproduced | `z-queue.c:q_resize:46-79`, `q_len:88-91` | Growing a wrapped circular queue without rebasing changes its logical length: T1.6's `wrapped-resize-current-c` case has three entries before resize and reports six afterward. | Consumers can observe phantom entries or abort when they are popped; no particular game outcome is claimed from this synthetic vector. | The Rust port preserves the indices and reported length. A newly added slot is zero in Rust and has unspecified contents in C. |
| 2 | source-checked | `z-bitflag.c:flag_next:70-83`, `z-bitflag.h:FLAG_OFFSET:51-54` | A search started at `FLAG_END` may read the byte before the supplied set. The existing `next-from-zero` vectors describe those individual runs. | Starting at the sentinel can stop iteration early. No in-game effect was established. | Rust starts at the first flag in the set. |
| 3 | source-checked | `z-expression.c:expression_evaluate:226-257` | Signed arithmetic that overflows is undefined by C. In particular, dividing `INT32_MIN` by `-1` cannot produce a signed 32-bit result. The reviewer observed a trap on x86-64. | A synthetic expression can leave the intended arithmetic range. No in-game effect was established. | Rust uses explicit wrapping for the signed overflow cases. |
| 4 | source-checked | `obj-init.c:finish_parse_object_property:3442-3469`, `obj-properties.c:lookup_obj_property:24-44`, `create_obj_flag_mask:55-78` | The finished property table copies `next` from the parser list. Its non-null links then point into freed parser storage. | Property lookup and flag mask construction iterate the finished array by index. | Rust stores an adjusted parser index where the C holds a stale pointer. Both dumps record the presence of the link as `freed-parser-link`. |
| 5 | source-checked | `obj-chest.c:parse_chest_trap_name:59-76`, `object.h:chest_trap:67-78` | The first chest-trap record gets `pval = 1`. Each later record doubles the previous signed `int` value. An out-of-range product has undefined behavior in C. | The seven records in the pinned `chest_trap.txt` produce values from 1 to 64. The after-init, after-store and after-textui captures contain that sequence. | Rust uses `wrapping_mul(2)` for this calculation. All seven shipped values are in range and match the C records. |
| 6 | source-checked | `obj-power.c:nonstandard_weight_power:993-996`, `z-form.c:vstrnfmt:424-436` | The optional log supplies the integer power total to `%p`. The formatter reads that argument as `void *`, which is undefined behavior in C. | The diagnostic for a nonstandard weight adjustment has no defined rendering when logging is enabled. | Rust formats the total as a signed integer. |
| 7 | reproduced | `trap.c:square_remove_trap:136-172` | The loop advances using the requested trap’s next link. The pinned vector removes the head, returns false for a non-head tail, and twice reaches a one-second timeout for the middle node of a three-trap chain. [Fixture](../parity/tests/fixtures/square-remove-trap-defect.tsv) | Removing a non-head trap from a square with several traps can fail or stall. The oracle demonstrates this on a synthetic chain. | Owner decision pending. [#1034](https://github.com/diegoami/angband-rs/issues/1034) |
| 8 | reproduced | `generate.c:sanitize_player_loc:1267-1341` | After 1,000 unsuccessful random attempts, the fallback chooses its start using ranges that include the final row and column. The scan wraps before revisiting either coordinate. On a five-by-five chunk with one vault floor, seeds 2 and 4 select those boundary coordinates and each timed out twice. The direct and interior-start cases returned. [Fixture](../parity/tests/fixtures/relocation-fallback-defect.tsv) | A player can become stuck during a level transition when the remaining accessible floor is in a vault and the fallback begins at the boundary. | Owner decision pending. [#1204](https://github.com/diegoami/angband-rs/issues/1204) |
| 9 | reproduced | `load.c:rd_history:1739-1756,1773`, `player-history.c:history_add_full:93` | The loader accepts flag widths smaller than its two-byte array and initializes only the encoded prefix. The history append copies both bytes. With identical synthetic records, GCC's zero and pattern initialization modes yield flags `0000` and `fefe` at width zero, and `0100` and `01fe` at width one. The two-byte control yields `0102` in both modes. [Fixture](../parity/tests/fixtures/narrow-history-flag-defect.tsv) | Loading a narrow history record can set flags absent from the saved bytes. The capture records the stored flags and stable history fields. | Owner decision pending. [#1457](https://github.com/diegoami/angband-rs/issues/1457) |
| 10 | reproduced | `obj-randart.c:do_randart:3165-3170,3195-3214`, `z-file.c:file_open:1004-1021`, `file_putf:1225-1236`, `file_close:1036-1044` | A directory at `randart.txt` makes the data-file open return null. The driver passes it to the artifact writer and the close function, which reads the file handle. Two pinned Linux runs terminated with signal 11 after writing the generation log. With the directory at `randart.log`, the driver reported the open error and exited with status 1. [Fixture](../parity/tests/fixtures/randart-data-open-defect.tsv) | Generating artifacts with data output enabled can terminate the game when the data destination cannot be opened. The completed diagnostic log is available from the failed run. | Owner decision pending. [#1548](https://github.com/diegoami/angband-rs/issues/1548) |

## Port parity gaps

These entries describe differences in the port from the pinned C reference.

| # | Evidence | Where at the pin | Consequence | Disposition |
| --- | --- | --- | --- | --- |
| R1 | source-checked | C `obj-randart.c:describe_artifact:2731-2738` and the success path in `design_artifact:2942-2943`. Rust `ArtifactDesigner::design_artifact`, [T6.21](../backlog/tasks/M6/T6.21-m5-review-randart.md). | The generated description uses the same category and final power, with different wording and punctuation. Object information can expose the Rust wording. A file writer using that text as-is would produce different description bytes from the oracle. | Recorded for the approved numeric and synthetic M5 gate. Exact randart file output remains in [#428](https://github.com/diegoami/angband-rs/issues/428) and full spoiler text comparison in [#431](https://github.com/diegoami/angband-rs/issues/431). [M5 re-review finding F3](https://github.com/diegoami/angband-rs/pull/714#issuecomment-8100923330) |
