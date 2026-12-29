# Rules

These hold for every session working on this repository, local or cloud,
whatever the model. They adapt the rules of borg-reborn-rs (docs/PROVENANCE.md)
to a port of the game.

## Owner and scope

**Early alpha** (as in the family). Move fast and accept breaking changes when
they simplify the port or help us learn faster. There is no user base to
maintain. Keep the reference corpora reproducible and use the owner review
gate at each milestone.

1. **Reviews happen at milestones.** A session works inside the milestone
   PLAN.md marks *in progress*: one task per branch and PR, merged into `main`
   when CI is green and the owner has authorized the merge (rule 1a). Merge
   the implementation PRs in dependency order as they clear their checks.
   Open the milestone review only after the implementation PRs are merged
   and the milestone exit checks pass. The exit task opens the pinned review PR `main` →
   `reviewed` (rule 6). `reviewed` is a long-lived branch at the last reviewed
   state of `main`, so the review PR's diff is exactly the milestone's work.
   The owner merges it, or tells a session to, and an annotated tag `mN` is
   recorded on the merge. The findings become issues of the next milestone.
   The next milestone starts only after that merge. CI is a gate, not a
   review.
1a. **The owner authorizes merges.** The owner may authorize one PR, a named
   queue, or the implementation PRs for a milestone. When authorization covers
   a queue or milestone, merge each ready implementation PR as it clears the
   exact-head checks and continue through the authorized scope. Opening a PR
   or passing CI alone does not grant authorization. The milestone review PR
   requires its own owner authorization under rule 6. **Once authorized:**
   1. merge `main` into the PR branch (never a rebase or a force-push);
   2. run CI's checks on the result and **commit only the intended changes**;
   3. wait for every check on that head;
   4. merge with a merge commit pinned to the head
      (`gh api -X PUT repos/diegoami/angband-rs/pulls/<n>/merge -f
      merge_method=merge -f sha=<head>`); a refusal for a reason other than a
      moved base is diagnosed, not retried;
   5. close the task issue with the PR, remove the worktree (rule 5a) and
      unsubscribe from the PR.
   For simultaneous additions to the milestone exit task’s `needs` list,
   preserve the verified additions from both branches and regenerate the
   backlog index. Coordinate this shared file through one merge queue. Report
   ambiguous conflicts to the owner.
1b. **Nothing merges while a review is being written.** The review PR's head
   is `main`, so the pin holds only while nothing merges: from the moment the
   prompt is posted until the reviewer has posted, no task PR merges into
   `main`. Then the findings are fixed through task PRs into `main` (the
   review PR's head moves with them), and when the owner wants a re-review, a
   new exact pin is posted for it. The owner merges the state the last review
   accepted.
2. Scope comes from [docs/GOALS.md](docs/GOALS.md), [PLAN.md](PLAN.md) and the
   task issues of the current milestone. **Work only inside the current
   milestone.** Work outside it waits for the owner. A session that finds a
   goal, a decision or a task wrong says so in its PR or handover note (rule
   5b) and goes on with the rest.
3. The owner's decisions (GOALS.md, *Owner decisions*, once confirmed) are
   not reopened by a session. A session may report evidence against one.

## Git and GitHub

4. No AI attribution trailers in commits or PR bodies: no `Co-Authored-By`
   lines for a model and no "Generated with" footers.
5. One task issue per PR, on a branch named `task/T<n>.<m>-short-name` (the
   task's id); the PR says `Closes #N`. A branch may start from an unmerged
   one; the PR then says "stacked on #n". Mark the issue `in progress` and
   comment with the branch name when you start, so two sessions never take
   the same task. Never amend published commits, force-push `main` or
   `reviewed`, or move tags.
5a. **Every task works in its own git worktree.** Several sessions run in
   this repository at once, so the main checkout is shared: use it only to
   read and to fetch. Start a task with `git worktree add
   .worktrees/<name> -b task/<id>-<short-name> origin/main`; do every edit,
   build, commit and push there. Before each commit check
   `git branch --show-current`, and push with an explicit refspec
   (`git push origin HEAD:refs/heads/<branch>`), never a bare `git push`.
   Never switch branches, merge, reset or stash in a checkout another session
   may be using. Remove the worktree once its PR is merged.
5b. **Handover notes go in [docs/handover/](docs/handover/README.md), one
   file per task**: `docs/handover/YYYY-MM-DD-<id>-<short-name>.md`, the day
   the PR opens. Later commits of the same PR change only that file. Never
   edit another task's note. A note says what was done, what was found, what
   is left (each item an issue) and anything the owner has to decide.
6. **The owner chooses the reviewer.** The exit task writes the review
   prompt, pinned to an exact commit, and posts it on the review PR. The
   owner names the reviewer: a milestone review is done by the owner or by a
   model of a **different family** from the one that wrote most of the
   milestone; the review PR names both. A session does not pick one, and it
   does not review its own work in its own context. It may launch the
   reviewer the owner named, with the prompt as posted and nothing else from
   its context, or hand the prompt to the owner to run. **The reviewer posts
   its review on the PR itself**, as a conversation comment, never a GitHub
   review body, *approve* or *request changes* (`gh pr comment <number>
   --repo diegoami/angband-rs --body-file <file>`), headed with the reviewer
   the owner named (model and tool), the pinned commit and the head at review
   time. Findings returned only in chat are not a delivered review. Posting a
   review is not the owner's acceptance (rule 1a). Every review prompt says
   this in its first lines with the exact command, and repeats it at its end
   ([docs/templates/review-prompt.md](docs/templates/review-prompt.md)).
7. Other repositories (angband/angband, borg-reborn-rs, borg-rs, borg-zoo,
   Neo Angband, the cemeteries, the recorder) are **read only**, at pinned
   commits ([pins.json](pins.json)). Nothing is pushed or merged there. A
   session may open **issues** on the owner's repositories when this one
   needs a change there (M11's zoo adapter), following that repository's
   conventions and linking the issue in its handover. Anything else needed
   there is described in the handover for the owner to route.
8. No posts to angband/angband or any other upstream project or forum.

## The port and the evidence

9. **The engine tree is not changed.** `engine/angband/` is upstream at the
   pin, byte for byte (a test checks it). Our only changes are the declared
   patch series of `engine/patches/`, applied to a copy at build time, each
   shown not to change the game with its guard off (SPEC.md §2). The oracle
   never builds the C Borg.
10. **Determinism.** Seed, build and key stream reproduce a game's
    observation lines. Wall time never affects play. Decisions never iterate
    over unordered containers; a container whose order the C's result depends
    on keeps the C's order and the C's search (`point_set` is an append-only
    array with a linear search).
11. **The C decides.** A formula, a table, a message, a prompt or an order of
    operations is taken from `engine/angband/src/` or `lib/gamedata/` at the
    pin. Nothing is designed from memory, and nothing is improved in the
    port's PR.
12. **Every reference case is reproduced, or the difference is declared.** A
    check runs every case of its suite. A case that differs is a bug, or a
    divergence listed in `docs/DIVERGENCES.md` with its reason, its switch
    and its test. Never remove a case, narrow a seed list, shorten a turn cap
    or relax an assertion to get a green result.
13. **Every run counts.** Stalls, timeouts, crashes and harness failures are
    reported, never dropped and never relabelled.
14. **No claim of parity beyond the checks that ran.** A claim names the
    command and its result (`parity check --transcript smoke: 4/4`). A number
    given for direction says so.
15. **The order of the draws is the game.** Every draw happens where the C
    draws it, with the same bound. The C leaves the order of a call's
    arguments to the compiler; the reference is GCC on x86-64, right to
    left, so an argument list with several draws is ported as statements in
    that order, with a comment naming the C line.
    `scripts/check-draw-order.py` lists the sites.
16. **Knowledge is cited.** A ported function carries `file:function:lines`
    at the pin in its doc comment. Code copied from another project is
    recorded once in docs/PROVENANCE.md and is ours from then on.
17. Heavy local runs (builds of the oracle, suites, the level matrix) take
    the shared lock: `flock /tmp/angband-validation.lock <command>`. Watch
    and log long runs, and never kill another session's job.

## Files and machines

18. Build output, saves, raw run directories and large logs are not
    committed. The references are: they are the oracle's outputs that every
    check replays, small and recorded once per change (`harness/reference/`,
    `parity/reference/`), each with a `REFERENCE` naming the build it was
    recorded on.
19. No secrets in the repository or in run records.
20. Long suites run in CI's container or under the lock. Comparisons over
    many starts are borg-zoo's and the owner's, never a local batch.

## Moving sources

21. **Every source moves**: upstream Angband, the Borgs, the zoo, the
    recorder, Neo Angband. Each milestone starts with a source refresh
    (`python3 scripts/refresh-sources.py --update`, in its own PR): the pins
    of the related repositories move, and the report says what moved
    upstream since our pin. **The engine pin moves only on the owner's word**
    (GOALS D2), and a move re-records every reference, re-runs every level of
    evidence, and claims every file the new pin adds (rule 24) before any
    other work. Pin moves are their own PRs, never mixed with other work.

## Sharing the work

22. **One writer per path.** A task edits only the paths its backlog entry
   owns (`owns:`), its own backlog file, its own handover note, and the shared
   registries anyone may append to (`docs/PROVENANCE.md`, `docs/DEFECTS.md`,
   `docs/DIVERGENCES.md`, `backlog/not-ported.txt`, and `angband/Cargo.toml` for
   the `[[test]]` target of the upstream suite the task itself ports and nothing
   else in the manifest) or regenerate
   (`backlog/INDEX.md`, `docs/MODULES.md`). CI's `scope` check fails a PR that
   changes anything else, with what the rules ask a session to do allowed:
   a backlog file the PR's base does not have yet (rules 23 and 25); for a
   milestone's exit task, `backlog/`, `PLAN.md` and `docs/reviews/`; for M1's
   stub reviews, the generator and `docs/STUBS.md` (rule 23); and a stacked
   PR is judged against its own base. `pins.json` and the crate's pin
   (`angband/src/lib.rs`) are the source refresh tasks' own: `scope` refuses a
   change to the engine's pin in any other task (RULES 21). Two tasks or
   packages of one milestone never own the same path, and never claim the same
   C file whole, unless one needs the other (`scripts/backlog.py check`
   enforces both: which of two tasks ports which function of a file is never
   left to the body text).
23. **Types and signatures change in a task of their own**, merged before the
   tasks that need the change. A port task that finds a stub's signature
   wrong does not fix it inside its port: it files a **signature-fix task**
   (lane `types`, a task file like any other, owning the file the signature
   lives in), adds it to its own *Needs*, and the fix merges first; `scope`
   accepts the fix because the task owns the path. When the signature is in a
   file the port task itself owns, the fix is that task's first PR, stacked
   (rule 5). In M1 a stub is never edited by hand: the generator (T1.27) is
   its only writer, and a wrong stub is a fix to the generator.
24. **Every upstream file is accounted for.** A port task claims the C files
   it ports (`ports:`); a file no task or package claims, and that is not in
   `backlog/not-ported.txt` with its reason, fails `scripts/backlog.py
   coverage` in CI. The backlog is the parity map: when the pin moves, the
   new files are unclaimed until a task claims them.
25. **A task found during work is an issue.** It is filed in the current
   milestone only if the milestone cannot pass its exit without it; otherwise
   it goes in a later milestone and the handover says so.
26. **No new real numbers; the C's three kept.** The port adds no
    floating-point computation. The engine computes in integers; the C's
    three uses of reals in `src/*.c` are ported as they are and named in
    their module's doc comment: the formatter's real conversions
    (`z-form.c`), the burden on the character sheet (`ui-player.c:720`, the
    one real number the game shows) and the statistics generator
    (`wiz-stats.c`, which is not play). None of them feeds a random draw. Two
    of upstream's own test suites compute in `double` (`object/alloc.c`: a
    G-test that upstream itself calls non-deterministic; `object/info.c`:
    damage averages): they are ported as they are with a fixed seed and
    their thresholds kept, and declared statistical checks, not parity
    (rule 12 still holds: a failure is reported, never dropped).
27. **A divergence is declared before it is code.** A difference from the C
    is a defect first: an entry in `docs/DEFECTS.md` (one per upstream
    defect: the C lines at the pin, the evidence reached, a lead from reading
    the source, checked in the source, or reproduced in a game, and the human
    consequence), then an issue with the divergence's reason and its switch;
    the switch's default keeps the C's behaviour until the owner turns it on;
    the divergence is listed in `docs/DIVERGENCES.md`; and it never lands in
    the PR that ports the module it differs from.
28. **The path rule.** A milestone's exit check runs a path of the C. Every
    function on that path is ported by the time the milestone ends, from the
    milestone's own files or by a `file:function` claim on a file whose
    milestone comes later (that milestone completes the file). What the path
    does not reach stays a stub, and the task says so.
    **The check.** `python3 scripts/backlog.py path --milestone M<n>
    --engine-root engine/angband` traces a static call graph of the tree from
    the milestone's entry points (the functions its capture task records or
    its driver runs, declared in the tool) and names every function of the
    path that no task or package of that milestone or an earlier one claims.
    A milestone's exit task runs it, and a breakdown runs it for the milestone
    it breaks down. A branch the check does not take (an option off in the
    matrix, a module not yet ported) is a declared skip in the tool, with its
    reason and the milestone that ends it, never a silent one.
    **Two tasks of one milestone whose paths reach the same later file**: the
    functions become one task of the milestone that owns that module file and
    that both need (P5.13 for the chest functions), or the second adds a need
    on the first. `scripts/backlog.py cnames` keeps every C name a port task
    cites inside what is claimed in time.
29. **Every "not ported" says which of four things it is.** An entry of
    `backlog/not-ported.txt` names its kind with its evidence: *replaced* (by
    what), *out of scope* (the owner's decision), *kept* (shipped or read as
    upstream's, by whom) or *unreachable* (the file:line that makes it so).
    An entry that says none of these is open work. The rule is Neo Angband's
    ledger's (docs/SOURCES.md S4).
