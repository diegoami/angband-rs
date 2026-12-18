## 2026-12-16: M1 review merge and M2 review-task filing

Process branch `process/m2-review-tasks` from `origin/main` at `fdb3883`.

### Review completion

- PR #196 merged into `reviewed` on the owner's explicit merge direction at
  `cd0ad7b09d8144edbd9c244404fb15e95b71a076`.
- Annotated tag `m1` points to that merge. The remote tag object is
  `341a784c61bad9069d6d350ddc9cfe7c5d061869`.
- MiniMax-M4's posted review is copied unchanged to
  `docs/reviews/M1-REVIEW-MiniMax-M4.md`; reviews/README records the pin, review,
  issue map, merge and tag.

### M2 task filing

- Converted all 23 findings into task files **T2.14–T2.36**, linked to the existing
  issues **#197–#219**; no duplicate issue was created. Each issue retains its
  review/type/lane labels and now also has `task`; the exact review text and
  acceptance criteria remain in its generated body.
- Added each new task to T2.13's needs. Added the reviewed generator/type/breakdown
  prerequisites to existing implementation tasks so those fixes land before
  affected ports. Shared backlog/harness/frontend/parity paths have explicit
  ordering rather than concurrent ownership.
- The graph passes with **104 tasks and 72 packages**. M2 now has 57 open
  lane-days in 12 waves, including all review corrections; PLAN's overall estimate
  is 468 lane-days. M1 is marked merged and M2 in progress on the owner's explicit
  word, with T2.0 first.
- Regenerated INDEX; MODULES remains current. No C engine source, reference, game
  rule or implementation is changed by this filing PR.

### Checked

- `backlog.py check --engine-root engine/angband`: 104/72, OK.
- `cnames`, coverage, pins and `path --milestone M2` pass; the last still reports
  270 functions from 265 entries with zero unclaimed after the review tasks are
  added. This is not a claim that the review findings are already fixed.
- All issue bodies were refreshed from their task files. F21/#217 retains `owner`
  for the setuid scope decision.

### What is left

Merge this process PR when its CI is green, then start **T2.0** (the source
refresher) in its own task worktree. Review correction tasks follow their recorded
needs; no other M2 implementation starts before that source refresh.
