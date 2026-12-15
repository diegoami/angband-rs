## 2026-12-14: M0, the foundation (T0.1–T0.5, this repository's first PR)

Branch `task/T0.1-foundation` from the bootstrap commit on `main`.

### What was built

The repository's structure, plan and backlog for porting the game (the
engine, the interface and the frontends, not only the Borg), after the way
borg-reborn-rs is organised:

- [docs/GOALS.md](../GOALS.md): the question (a parity port against a
  clean-room design, Neo Angband's approach and a transpiler), the
  recommendation (the C as the oracle, six levels of evidence, four gates),
  twelve principles, the non-goals, and fifteen decisions **proposed** for
  the owner (D1–D15).
- [docs/SPEC.md](../SPEC.md): the contract: the oracle, parity and its
  evidence, the transcript, the reference suites, what the Rust preserves,
  divergences, the `Ui` seam, the Borg as a consumer, the gates.
- [docs/ARCHITECTURE.md](../ARCHITECTURE.md): the direction (layers kept,
  one C file to one module, no globals, arenas and indices, upstream's own
  seams) and seven questions left for the M1 review.
- [PLAN.md](../../PLAN.md): fourteen milestones with one exit criterion each
  (M0 to M13), the gates G1 to G4, the method (a review only at a
  milestone's end), the path rule, how sessions share the work (the frame
  first, ownership, waves, lanes), the estimates (about 398 lane-days).
- [backlog/](../../backlog/README.md): **71 tasks** (M1 to M4 and M7,
  every one with its C files, the paths only it edits, its needs and its
  oracle evidence) and **72 packages** (M5, M6 and M8 to M13, to be broken
  into tasks by the milestone before). The upstream tree is accounted for
  file by file: 832 ported, 1 partially, 295 declared not ported with their
  kind and evidence ([not-ported.txt](../../backlog/not-ported.txt)), none
  unclaimed. (At the commit the review read: 66 tasks, 67 packages, 856 and
  272; the review's findings changed the structure:
  [the record](../reviews/README.md).)
- [scripts/backlog.py](../../scripts/backlog.py): `check`, `list`, `waves`,
  `index`, `modules`, `coverage`, `scope`, `labels`, `file`, `sync`, `pins`.
- [AGENTS.md](../../AGENTS.md), [RULES.md](../../RULES.md) (27 rules),
  [docs/SOURCES.md](../SOURCES.md), [docs/PROVENANCE.md](../PROVENANCE.md),
  [pins.json](../../pins.json), the templates, the CI of an empty crate.

### What was found

- The engine the family plays is `c14fa18b` (4.2.6 plus 297 commits), not
  the `4.2.6` tag Neo Angband targets; the pin is the owner's choice (D2).
  borg-reborn-rs's smoke references exist at this pin; its `full` reference
  does not (recorded at `42cd156ac`), which the review found and the
  documents now say.
- Upstream ships 88 unit test files (41,000 lines, `src/tests/`) and a
  scripted headless frontend (`main-test.c`): the port has an oracle test
  for almost every module before it writes one.
- The C Borg is 69,000 lines, a third as much again as the engine, the
  interface and the frontends together (209,000 top-level lines without it):
  not porting it removes that much work, and the Rust Borg of the family is
  its consumer instead (D12).
- **The engine computes in integers by design**: `Rand_normal` is a table
  and a binary search (`z-rand.c:268`), the colour tables are built without
  floating point (`z-color.c:316`), and the one real number the game shows is
  the burden on the character sheet (`ui-player.c:720`). So the port adds no
  floating point (RULES 26), and the oracle's identity is the compiler's
  argument order, not its libm (D4).
- **Not surveyed**: other Rust ports of Angband (the session had no web
  search). T1.9 searches before the architecture is fixed.

### Checked

- `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`,
  `cargo fmt --check`: pass on the workspace.
- `python3 scripts/backlog.py check --engine-root <the pin's tree>`: 71
  tasks and 72 packages in 13 milestones, OK (needs exist and are acyclic;
  no two items of a wave share a path; each milestone has its exit task
  needing everything else; every claimed file exists).
- `python3 scripts/backlog.py cnames --engine-root <the pin's tree>`: 0 C
  names cited outside the files their task claims.
- `python3 scripts/backlog.py coverage --engine-root <the pin's tree>`:
  832 ported, 1 partial, 295 not ported, 0 unclaimed (run against
  borg-reborn-rs's copy of the tree, the same bytes T1.1 will bring in).
- `python3 scripts/backlog.py pins`: the crate and `pins.json` name one pin.
- (After the two reviews; what the first commit said is in
  [2026-12-15-M0-review.md](2026-12-15-M0-review.md), the re-review's changes in
  [2026-12-15-M0-rereview.md](2026-12-15-M0-rereview.md).)

### Not checked

- Nothing is ported yet: the crate holds the pin it is held to.
- `backlog.py labels`, `file` and `sync` were not run (they act on GitHub;
  `file --dry-run` passes).
- The estimates of M5 to M13 are from the C's sizes, not from experience.

### What is left

- M1, the frame and the yardstick: 25 tasks, the first wave has T1.1 (the
  oracle tree) and T1.9 (the architecture record) ([backlog/INDEX.md](../../backlog/INDEX.md)).

### For the owner

1. **Confirm or amend D1–D15** in [docs/GOALS.md](../GOALS.md). D2 (the pin),
   D3 (defects reproduced, then declared), D5 (the code follows the C's
   names), D12 (the C Borg is not ported) and D13 (a review only at
   milestones) are the ones that shape everything after.
2. **Publish and file.** This PR is M0's review (there is no `reviewed`
   branch yet; it starts at this PR's merge, PLAN.md):
   ```sh
   git push origin main task/T0.1-foundation
   gh pr create --repo diegoami/angband-rs --base main --head task/T0.1-foundation \
       --title "M0. Foundation" --body-file docs/handover/2026-12-14-T0-foundation.md
   python3 scripts/backlog.py labels --apply          # the labels and the GitHub milestones
   python3 scripts/backlog.py file --dry-run          # then without --dry-run: 143 issues (71 tasks, 70 packages)
   ```
   Filing all of them at once lets sessions pick from every wave as needs close;
   `file -m M1` files one milestone at a time if you prefer.
3. **Decide** whether M10 (the Borg on the Rust engine) stays a milestone or
   is deferred (PLAN.md says "the owner may defer it"), and whether M11's
   optional frontends are wanted.
4. **The review of M0** is yours: the decisions above are the review (there
   is no code to review beyond the tooling).
