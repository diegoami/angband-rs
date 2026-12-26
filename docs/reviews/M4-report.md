# M4 report — The cave

M4 delivers rectangular chunk storage, terrain and square queries, line of
sight, lighting, seen flags, map information, and the trap operations reached
by the cave fixtures. The cave implementation landed at
`5f32e7d9b4ccc3e734dd5397d694d33123f0b6c6`. The C engine remains pinned at
`c14fa18b0c94c29904ce834f243a5d2af1152935`.

## Gate

| Check | Result |
| --- | --- |
| [GitHub Actions at the re-reviewed commit `081177f`](https://github.com/diegoami/angband-rs/actions/runs/51339290379) | All six jobs passed with the re-recorded cave references. The Rust and parity jobs include the cave producer comparisons and the Rust scatter suite. The oracle job builds and runs upstream C tests in the CI container. |
| `python3 scripts/backlog.py path --milestone M4 --engine-root engine/angband` | 142 entries, 192 reachable functions, 187 claimed, five declared not ported, zero unclaimed. |
| `cargo test -p angband-parity --test vector_cave --test vector_cave_view --test vector_cave_mapinfo --test vector_cave_scatter --test vector_cave_distance` | Ten tests pass in CI. Each Rust producer matches the oracle with `check_vector`, and each target includes a changed-value control. |
| `cargo test -p angband --test upstream_cave_scatter` | All six cases from upstream `cave/scatter.c` pass in the workspace gate. |
| `parity check --cave --actual DIR` | The separate pinned C capture matched all six vectors. The complete Rust candidate is pending [P6.12](https://github.com/diegoami/angband-rs/issues/145). |

Rust matches **five of the six** recorded cave vectors, as required by PLAN
for M4. `vec-cave` covers 25 feature cases and every square predicate across
the fixture, including its out-of-bounds case. `vec-view` and `vec-mapinfo`
cover ten steps and 297 grids per step. `vec-scatter` checks five seeded cases
and the resulting RNG state. `vec-distance` checks ten coordinate pairs.

`parity/reference/cave/capture.case` names six vectors. The individual Rust
tests compare their produced values in memory. The directory checker requires
a separate candidate with every vector, including `vec-path`, and reports
missing or extra files as differences. The full Rust directory comparison
belongs with P6.12 in M6, as specified by [SPEC §3](../SPEC.md#3-parity-and-its-evidence).

### Cave reference provenance

T4.1 recorded the original six vectors under Debian GCC 14.2.0 and glibc
2.41. T4.26 rebuilt the C oracle from `60984b7` in the CI container with
Ubuntu GCC 13.3.0, glibc 2.39, and the December 1, 2026 archive snapshot.
Two independent runs of `parity/reference/cave/capture.case` matched byte
for byte. The six new files agree with the original captures after removing
the `build` field. The `parity` CI job checks each committed parity JSON
artifact's compiler metadata against the GCC package pin in `ci/Dockerfile`.
[Review finding F1](https://github.com/diegoami/angband-rs/pull/434#issuecomment-7975049337)

The #407 host run on GCC 15.2/glibc 2.43 reported two C harness failures in
`vec-form` and `vec-util` on real conversions. That run passed its cave harness
checks. The pinned container's oracle CI passed. [Recorded host run](https://github.com/diegoami/angband-rs/pull/407)

## Tasks and their evidence

The handovers record the commands and results for each merged task. Issue and
PR numbers point to the original evidence in this repository.

| Task | Issue | PR | Evidence |
| --- | ---: | ---: | --- |
| T4.0 | [#56](https://github.com/diegoami/angband-rs/issues/56) | [#380](https://github.com/diegoami/angband-rs/pull/380) | Source refresh and strict setup passed. `borg-zoo` moved two commits. The refresh recorded 51 upstream commits beyond the engine pin and estimated the work of re-recording references. |
| T4.1 | [#57](https://github.com/diegoami/angband-rs/issues/57) | [#397](https://github.com/diegoami/angband-rs/pull/397) | Two combined C captures and two isolated C captures of each of the six cave commands matched byte for byte. |
| T4.2 | [#58](https://github.com/diegoami/angband-rs/issues/58) | [#405](https://github.com/diegoami/angband-rs/pull/405) | `cave_chunk` passed five tests on feature names and codes, 298 grid positions, monster slots, direction pairs and zero-radius scatter. Seven cave module unit tests passed. |
| T4.3 | [#59](https://github.com/diegoami/angband-rs/issues/59) | [#406](https://github.com/diegoami/angband-rs/pull/406) | `cave_square` passed five tests spanning feature and square predicates, occupant links, wall counts, feature counts, and the boundary case. T4.4 checks the complete predicate set. |
| T4.4 | [#60](https://github.com/diegoami/angband-rs/issues/60) | [#407](https://github.com/diegoami/angband-rs/pull/407) | All five M4 Rust vectors and five changed-value controls passed. The upstream scatter port passed 6/6. The stub inventory found zero missing or invented functions, and the type audit checked constants, discriminants and ID widths. |
| T4.6 | [#62](https://github.com/diegoami/angband-rs/issues/62) | [#433](https://github.com/diegoami/angband-rs/pull/433) | Rechecked the M4 path, synchronized 24 merged task records, recorded the cave gate and prepared the M5 task files. |
| T4.7 | [#365](https://github.com/diegoami/angband-rs/issues/365) | [#381](https://github.com/diegoami/angband-rs/pull/381) | The reproducible startup recipe returned identical C captures and matched 4,202 records at each of three seeds. |
| T4.8 | [#366](https://github.com/diegoami/angband-rs/issues/366) | [#382](https://github.com/diegoami/angband-rs/pull/382) | A monster parser finish regression reproduced the diagnostic mismatch and passed after the parser name correction. |
| T4.9 | [#367](https://github.com/diegoami/angband-rs/issues/367) | [#383](https://github.com/diegoami/angband-rs/pull/383) | Three suffix tests passed for trailing space and tab. Leading and interior whitespace controls passed. |
| T4.10 | [#368](https://github.com/diegoami/angband-rs/issues/368) | [#384](https://github.com/diegoami/angband-rs/pull/384) | `data_dump` matched 4,202 records per after-store load. DEFECTS #4 records the parser-link lifetime. |
| T4.11 | [#369](https://github.com/diegoami/angband-rs/issues/369) | [#385](https://github.com/diegoami/angband-rs/pull/385) | The oracle input hashes matched the two committed source trees. The form and utility targets matched 77 recorded cases and caught changed values. |
| T4.12 | [#370](https://github.com/diegoami/angband-rs/issues/370) | [#386](https://github.com/diegoami/angband-rs/pull/386) | Verified closed issue #55 and merged PR #363, then synchronized T3.12 and regenerated the index. |
| T4.13 | [#371](https://github.com/diegoami/angband-rs/issues/371) | [#387](https://github.com/diegoami/angband-rs/pull/387) | Verified the archived M2 review against the posted comment byte for byte and linked its addendum. |
| T4.14 | [#372](https://github.com/diegoami/angband-rs/issues/372) | [#388](https://github.com/diegoami/angband-rs/pull/388) | The parser inventory counted 37 required suites and one Rust-only suite with 739 cases. Removing the graphics result failed the audit. Three focused Python tests passed. |
| T4.15 | [#373](https://github.com/diegoami/angband-rs/issues/373) | [#389](https://github.com/diegoami/angband-rs/pull/389) | M3, M4 and M7 path audits reached 772, 192 and 659 functions with zero unclaimed. Reconciled the M3 review and estimates. |
| T4.16 | [#374](https://github.com/diegoami/angband-rs/issues/374) | [#390](https://github.com/diegoami/angband-rs/pull/390) | Verified the M2 review merge and that the remote had no `m2` tag at the time of the check. |
| T4.17 | [#375](https://github.com/diegoami/angband-rs/issues/375) | [#391](https://github.com/diegoami/angband-rs/pull/391) | Accounted for all 26 raw after-store tables outside the M3 projection. The M3 test matched 4,202 records per seed. |
| T4.18 | [#376](https://github.com/diegoami/angband-rs/issues/376) | [#392](https://github.com/diegoami/angband-rs/pull/392) | The pinned graphics preferences and defaults suite passed both cases. The full text UI dump remains M10 evidence. |
| T4.19 | [#377](https://github.com/diegoami/angband-rs/issues/377) | [#393](https://github.com/diegoami/angband-rs/pull/393) | Both graphics parser cases passed with the pinned default system suffix. |
| T4.20 | [#378](https://github.com/diegoami/angband-rs/issues/378) | [#394](https://github.com/diegoami/angband-rs/pull/394) | The oversized slay error regression passed and startup matched 4,202 records at each of three seeds. Brand and curse oversized-table paths were checked in source. |
| T4.21 | [#379](https://github.com/diegoami/angband-rs/issues/379) | [#395](https://github.com/diegoami/angband-rs/pull/395) | The chest-trap test matched all seven records. Out-of-range integer behavior was checked in source and recorded in DEFECTS #5. |
| T4.22 | [#396](https://github.com/diegoami/angband-rs/issues/396) | [#398](https://github.com/diegoami/angband-rs/pull/398) | The CLI passed 13 tests, including a match, a changed value, a missing vector and an extra file. A separate C capture matched all six vectors. |
| T4.23 | [#399](https://github.com/diegoami/angband-rs/issues/399) | [#400](https://github.com/diegoami/angband-rs/pull/400) | The focused tests passed for rectangular allocation, independent chunks, invalid dimensions and terrain lookup. Rectangle and monster slot metadata matched the capture. |
| T4.24 | [#401](https://github.com/diegoami/angband-rs/issues/401) | [#402](https://github.com/diegoami/angband-rs/pull/402) | Both focused tests passed and rectangular and interior bounds matched on all 298 positions. |
| T4.25 | [#403](https://github.com/diegoami/angband-rs/issues/403) | [#404](https://github.com/diegoami/angband-rs/pull/404) | The generator and signature audit passed across 216 modules and 2,654 functions. The type audit matched 100 constants, 270 discriminants and nine ID widths. |
| T4.26 | [#435](https://github.com/diegoami/angband-rs/issues/435) | [#436](https://github.com/diegoami/angband-rs/pull/436) | Re-recorded all six C vectors under the pinned compiler, added the provenance check, and corrected the cave evidence and dependency record. |

### Author record

T4.6 and T4.26 used OpenAI Codex. The merged implementation commits use the owner's
Git identities. The authoring model families of T4.0–T4.4 and T4.7–T4.25 are
unrecorded in the handovers and commit attribution checked for this report.
The largest share is therefore unrecorded. The owner chooses the reviewer
under RULES 6.

## Limits and open work

- M4's fixtures use predetermined traps and have empty object and live monster
  lists. They carry no feeling mark. The scripted view walk leaves terrain
  fixed. Door and wall mutation, trap removal, and the occupied-grid branches
  do not have end-to-end vector coverage here.
- `cave_square.rs` and `common/cave_capture.rs` have the same tables of 19
  feature predicates and 81 square predicates. The focused `cave_square`
  field check covers 60 square predicates per grid. The vector producer
  checks all 81, including the 21 entries deferred by that field check.
- T4.25 records the frame's conflicting arena borrows. T5.2 is the M5
  signature review for the object-facing calls. T5.9 also owns the object
  cleanup passes deferred in `cave_free`.
- T7.8 owns chunk connectors and staircase terrain. P9.5 owns `wiz_light`
  and `wiz_dark`. T7.7 and P8.11 own remaining trap work. `cave_update_flow`
  and `cave_forget_flow` have declarations without definitions at the pin.
- All 26 M4 task records reflect their merged status. The underlying stale-wave
  and generated-header issues are M5 tasks T5.23 and T5.22, respectively.
  [#409](https://github.com/diegoami/angband-rs/issues/409) · [#408](https://github.com/diegoami/angband-rs/issues/408)


### Calls into unfinished code

The cave fixtures skip the occupied and feeling branches. The following
ported cave paths still contain an explicit `todo!()` or call a stub.

| Cave path | Unfinished operation | Owner |
| --- | --- | --- |
| `map_info` | `monster_is_visible` on an occupied grid | [P6.2](https://github.com/diegoami/angband-rs/issues/78) |
| `map_info` | `ignore_known_item_ok` for a remembered item | [T5.11](https://github.com/diegoami/angband-rs/issues/422) |
| `cave_light` | `monster_is_stupid`, `monster_is_smart`, and `monster_wake` on the room-lighting path | [P6.2](https://github.com/diegoami/angband-rs/issues/78) |
| `calc_lighting` via `update_view` | `monster_is_camouflaged` for a live monster | [P6.2](https://github.com/diegoami/angband-rs/issues/78) |
| `light_room` | `update_stuff` after changing the room's light | [P6.9](https://github.com/diegoami/angband-rs/issues/82) |
| `update_view` | `display_feeling` when the feeling threshold is reached | [P9.3 (M9)](https://github.com/diegoami/angband-rs/issues/111) |
| `square_note_spot` via `square_know_pile` | `object_see` and `object_touch` on an occupied grid | [T5.10](https://github.com/diegoami/angband-rs/issues/421) |
| `forget_remembered_objects` via `square_know_pile` | `pile_excise` and `object_delete` when a remembered object is gone | [T5.10](https://github.com/diegoami/angband-rs/issues/421), after [T5.9](https://github.com/diegoami/angband-rs/issues/420) |
| `square_add_trap`, `square_add_glyph`, `square_add_web` | `place_trap` | T7.7 |
| `square_unlock_door` | `square_set_door_lock` | T7.7 |
| `square_disable_trap` | `square_set_trap_timeout` | T7.7 |

P9.3 records its dependencies on the completed object, monster, and player
paths before it exercises occupied cave grids in the scenario suite. P9.4's
game loop and P9.11's headless driver already depend on P9.3.
[Command package](https://github.com/diegoami/angband-rs/issues/111)

## M5 breakdown and re-estimate

The updated M4 estimate is 17 lane-days and 28 hours across 26 tasks and 18
waves. These figures sum the task estimates. The 25
M5 tasks total 63 lane-days across 13 waves, with four independent tasks in
wave 3. PLAN's former package allowance was 43 lane-days. The new estimate
makes the separate evidence capture, signature work, shared-module claims,
dump comparison and review exit explicit. The critical dependency path is
34 lane-days at the current estimates, before review and any follow-ups.

| Work | Tasks |
| --- | --- |
| Refresh and capture | T5.0–T5.1 |
| Review object ownership signatures | T5.2 |
| Utility, source, properties, slays, chests and curses | T5.3–T5.8 |
| Piles, knowledge, ignore and the cave object branches | T5.9–T5.11 |
| Shared effect and player queries from the object-info audit | T5.12–T5.13 |
| Power, allocation, descriptions, gear, info and randarts | T5.14–T5.19 |
| Spoiler and after-init comparisons | T5.20–T5.21 |
| Backlog and stub generator follow-ups, then exit | T5.22–T5.24 |

A preliminary M5 audit traced 14 named entries through 1,152 functions. The
breakdown accounts for 1,134 claims, 18 declared exclusions and zero
unclaimed from those entries. Run the same audit with:

```sh
python3 scripts/backlog.py path --milestone M5 --engine-root engine/angband \
  --entry init_angband,make_object,make_gold,object_desc,object_flags,object_flags_known,object_power,do_randart,append_object_curse,object_info_spoil,object_info_ego,flavor_init,spoil_obj_desc,spoil_artifact
```

The [capture task](https://github.com/diegoami/angband-rs/issues/411) fixes the final entry points from actual fixtures. A broader
trace that enters gear and the unspecialized object-info routines also reaches
command, monster and player branches. T5.1 must account for the branches
exercised by the upstream suite fixtures before the affected tasks merge.
The pinned spoiler CLI exposes object and artifact modes. T5.1 also records
the oracle source and capture format for the separately specified ego, flavor
and terrain outputs. M5 starts after the owner accepts the M4 review.
