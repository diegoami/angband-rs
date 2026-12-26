# M5 re-review evidence

The first review applies to `1100ae94d385e9ad69f9a896065368cfac340364`.
The original [M5 report](M5-report.md) and [review comment](https://github.com/diegoami/angband-rs/pull/714#issuecomment-8099017450)
remain the record of that pin. The re-review prompt on #714 records the new
commit and its CI run.

| Finding | Change | Evidence |
| --- | --- | --- |
| F1. Object-info layout and synthetic checks | Curse text and qualifiers stay on one line. The hidden device case uses a single section break, aimed effects use a coordinated prefix, and the damage comparison marker shares the value's highlight. | [T6.22 task](../../backlog/tasks/M6/T6.22-m5-review-info.md) and [handover](../handover/2026-12-26-T6.22-m5-review-info.md). Whole synthetic character dump and spoiler outputs, visible and hidden data, damage grouping and highlighting. |
| F2. Claimed paths and Rust implementations | Verify reachable Rust stub bodies separately from source ownership, with explicit boundaries for approved deferred work. Implement direct brand and slay learning. | [T6.20 task](../../backlog/tasks/M6/T6.20-m5-review-path.md). The audit reached 1,430 C functions, with zero unclaimed. It found eight reachable Rust stubs covered by the M5 scope decision and 31 outside that path with recorded owners. CI enforces this check. |
| F3. Generated artifact description metadata | Generated records carry a description with the final category and allocation power in original generic wording. | [T6.21 task](../../backlog/tasks/M6/T6.21-m5-review-randart.md). The numeric vector still covers all 276 rows and both RNG checkpoints. |

The implementation audit detects C-cited functions whose Rust body is a single placeholder. Behavioral tests provide the evidence for implemented paths. The M5 exceptions cover only the eight open file and export functions owned by #428 and #431.

The approved M5 evidence uses numeric comparisons and synthetic exports. Exact
upstream object-info prose and complete spoiler outputs remain open under
[#431](https://github.com/diegoami/angband-rs/issues/431). This update therefore
partially addresses F1. The reusable layout and disclosure checks use synthetic
records. Full randart parser, writer and digest parity remain open under
[#428](https://github.com/diegoami/angband-rs/issues/428).
