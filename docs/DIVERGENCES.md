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
