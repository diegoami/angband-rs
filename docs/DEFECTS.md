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

None yet: nothing is ported.

| # | Evidence | Where (`file:function:lines` at the pin) | What the C does | Consequence for the player | Divergence |
| --- | --- | --- | --- | --- | --- |
