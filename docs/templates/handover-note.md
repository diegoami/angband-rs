## YYYY-MM-DD: <the task's title> (<T<n>.<m>>, #<issue>)

Branch `task/<id>-<short-name>` from `main` at `<commit>` (pushed as
`<branch>` if different).

### What was built

<the behaviour or the module, in terms of the C it ports: file:function at the
pin; what changed in the interfaces; the decisions taken inside the task.>

### Checked

<every check with its command and its result: the upstream suites ported, the
vector (`cargo run -p angband-parity -- check --vector <name>`: n/n), the
transcript, the level matrix, CI's commands.>

### Not checked

<what the checks do not cover; a check that could not run and why.>

### What is left

<each item an issue, with its number or "to file"; and in which milestone.>

### For the owner

<anything the owner has to decide; a rule or a decision this task found wrong
(RULES 2, 3); a divergence this task suggests (RULES 27).>
