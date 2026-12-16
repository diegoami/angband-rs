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
| 1 | reproduced | `z-queue.c:q_resize:46-79`, `q_len:88-91` | Growing a wrapped circular queue without rebasing changes its logical length: T1.6's `wrapped-resize-current-c` case has three entries before resize and reports six afterward. | Consumers can observe phantom entries or abort when they are popped; no particular game outcome is claimed from this synthetic vector. | None; the port keeps the C behavior unless the owner declares one. |
