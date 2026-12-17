<!-- The exit task fills this in, pins it to the exact head of `main` and
     posts it as a comment on the review PR (RULES 6). The owner then names
     the reviewer. -->

# Review prompt: milestone <N>, <title>

**Pinned commit:** `<full sha of main, the head of this PR>`. **Review PR:**
#<number> (`main` → `reviewed`). **Reviewer:** the owner names it (RULES 6):
the owner, or a model of another family from the one that wrote most of the
milestone.

**Who wrote the milestone** (fill in from the handover notes, the task PRs and
the owner; one row per model family and tool, with the tasks it wrote; a
family nobody recorded is a row that says **unrecorded** with its tasks, and
is never guessed):

| Family and tool | Tasks (or share of the milestone) | Where recorded |
| --- | --- | --- |
| <e.g. "Kimi K3.1 Pro in OpenCode"> | <task ids> | <handover note, PR or the owner's word> |
| unrecorded (when any) | <task ids> | none |

**Written mostly by:** <the family of the largest row, or "unrecorded" when
the unrecorded rows are the largest or the table cannot say>. The
different-family rule (RULES 6) can be applied only to the recorded rows: when
**unrecorded** is the largest, the prompt says so, and the owner names the
reviewer knowing that the rule cannot be shown to hold from the PR.

**To the reviewer.** Post your review on this PR yourself, however you were
launched: a **conversation comment**, never a GitHub review body, *approve*
or *request changes*. Head it with the reviewer the owner named (model and
tool), where the owner named it, this pinned commit and the head at review
time (and which of the two the findings cover, when they differ), and answer
with the comment's URL:

```sh
gh pr comment <number> --repo diegoami/angband-rs --body-file <your-review-file>
```

Other write paths serve as well: a connected GitHub App or connector, or an
MCP GitHub server. Findings returned only in chat are not a delivered review.
Only if you have no write path at all, say so in the first line of your
answer and give the full review; the session then posts it unedited, saying
it relays your review. Posting it is not the owner's acceptance (RULES 1a).

## What this milestone delivers

<the PLAN.md row; the report: docs/reviews/M<n>-report.md.>

## The tasks, and what each verified

<the list from the report: task, issue, PR, the command and its result.>

## What was not checked, and the open questions

<from the report.>

## What to read

1. `PLAN.md` (the milestone's exit criterion) and `docs/reviews/M<n>-report.md`;
2. `docs/SPEC.md` and the level of evidence this milestone is held to;
3. the diff of this PR, by task (`git log reviewed..main`);
4. for a port: the C at the pin beside the Rust, for the files the report names.

## What a finding becomes

An issue of milestone <N+1> (RULES 25), fixed through task PRs into `main`;
a new exact pin is then recorded for the re-review (RULES 1b). The owner
merges the review PR, or tells a session to; tag `m<n>` is recorded on the
merge.

Post your review on this PR as a conversation comment:

```sh
gh pr comment <number> --repo diegoami/angband-rs --body-file <your-review-file>
```
