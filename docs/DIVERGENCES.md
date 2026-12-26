# Divergences

*Every intentional difference from the C at the pin (RULES 27): what, why,
since which milestone, its switch and its test. A difference that is not
here is a bug. A divergence lands only after its module's parity check
passes, never in the PR that ports the module it differs from, and its
switch's default keeps the C's behaviour until the owner turns it on.*

## Platform differences

A site where another compiler or platform's arithmetic differs from the
reference's (GOALS D4: Linux x86-64, GCC 13.3.0, glibc), recorded by RULES
26. None recorded yet.

## Declared divergences

The owner has approved no divergence switches. A divergence begins as an
entry of [DEFECTS.md](DEFECTS.md) (RULES 27).

| # | Since | What | Why | Switch | Test | Issue |
| --- | --- | --- | --- | --- | --- | --- |

## Recorded M5 presentation differences

These entries record existing Rust behavior within the owner's approved M5
evidence scope. Divergence switches are governed by RULES 27.

| # | Since | What | Why | Switch | Test | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| R1 | M5 review, T6.21 | Generated artifact descriptions use original wording and punctuation for the category and final power. | The M5 gate accepts numeric comparisons and synthetic exports. Exact generated description text will be evaluated with the full file and spoiler comparisons. | None. | `cargo test -p angband-parity --test vector_obj_randart` checks the category, allocation power, 276 numeric rows and both RNG checkpoints. The two file digests are reference metadata. | [Port parity gap R1](DEFECTS.md#port-parity-gaps) · [#428](https://github.com/diegoami/angband-rs/issues/428) · [#431](https://github.com/diegoami/angband-rs/issues/431) |
