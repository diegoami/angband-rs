# Handover notes

One file per task (RULES 5b), so that two open PRs never edit the same lines.

- **Name:** `YYYY-MM-DD-<id>-<short-name>.md`: the day the PR opens, the
  task's id and its branch's short name, for example
  `2027-01-06-T2.1-z-rand.md`. File names sort by date, so
  `ls -r docs/handover/` lists the newest first.
- **Content:** a `## YYYY-MM-DD: <title> (<id>)` heading, then what was done,
  what was found, what is left (each item an issue) and anything the owner
  has to decide. Keep the evidence's details in the PR, in the vectors and
  references, or in the milestone report; the note points to them. The
  template is [../templates/handover-note.md](../templates/handover-note.md).
- **Changes:** a task changes only its own note, in later commits of the same
  PR. A later task that changes what an older note says writes its own note
  and says so there; it doesn't edit the old one.

To learn where the work stands, read the newest notes first, then
[../reviews/](../reviews/README.md) for each milestone's report.
