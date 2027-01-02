# M6 numeric and synthetic evidence

The four compressed vectors use the pinned C compiler and engine. Every
probe starts a fresh process. Character and monster probes run after engine
initialization, before the text UI loads. Each seeded row starts from a
reset RNG and captures the resulting checkpoint, including the 32-word
complex state.

| Vector | Cases | Fixture and outputs |
| --- | ---: | --- |
| `vec-state` | 495 | Five seeds, all 11 race IDs and nine class IDs in parser-list order. Numeric `player_generate` outputs use a fixture that skips history rolls. Each case then runs the bonus calculator with the same fixed base stats at level one unarmed and at level five carrying a synthetic 120-weight weapon. Combat arrays order base armor, armor bonus, hit bonus and damage bonus. |
| `vec-monmake` | 40 | Five seeds at depths 0, 5, 20 and 45, awake then sleep-enabled. The public selection and placement code runs on an 11-by-11 synthetic floor with an impassable border. Object drops are disabled. The result lists occupied monster slots in ascending order, with race IDs, position, health, sleep, speed, energy and group membership. |
| `vec-monutil` | 32 | Synthetic flags cover every combination of undead, nonliving, invisible, wall-passing and unique traits. The lowest two mask bits also set visibility and camouflage. Predicate values are ordered as undead, nonliving, living, invisible, wall-passing, unique, visible and obvious. |
| `vec-mondesc` | 20 | Ten modes for a synthetic monster, hidden then visible. The vector records lengths, name visibility, capitalization and punctuation indicators. The lore check records length and presence of the supplied synthetic sentence. |

The recipe also runs `vec-path` and compares its fixture and results to the
[M4 path reference](../cave/vec-path.json), ignoring only its build metadata.
That file stays canonical.

From the pinned CI container, run the oracle build and then capture twice
under the shared validation lock:

```sh
flock /tmp/angband-validation.lock harness/build.sh
flock /tmp/angband-validation.lock parity/reference/character/capture.sh build/character-a
flock /tmp/angband-validation.lock parity/reference/character/capture.sh build/character-b
for name in vec-state vec-monmake vec-monutil vec-mondesc vec-path; do
    cmp "build/character-a/$name.json.xz" "build/character-b/$name.json.xz"
done
```

The character cases cover generation and calculations with explicit fixture
inputs. The full birth workflow, complete character dumps and lore spoilers
remain part of the [M6 gate in PLAN](../../../PLAN.md) and require their own
evidence and scope decision.
