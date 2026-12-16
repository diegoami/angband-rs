# Oracle vector format

*T1.6 defines the Z-layer capture format. These are C outputs used by the later
parity crate, not a claim that the Rust implementation exists yet.*

## File and provenance

Every `parity/reference/z/<name>.json` file is deterministic UTF-8 JSON:

```json
{
  "format": "angband-rs/vector@1",
  "name": "vec-rng",
  "build": {
    "impl": "oracle",
    "engine_upstream": "c14fa18b...",
    "source_sha256": "...",
    "binary_sha256": "...",
    "cc": "cc (Ubuntu 13.3.0-...) 13.3.0",
    "arg_order": "rtl"
  },
  "cases": [
    { "name": "quick-seed-0", "seed": 0, "draws": 100000 }
  ]
}
```

`build` contains every `key=value` line of the capturing binary's `BUILD_ID`, in
file order, as JSON strings. The example elides the other identity fields. Cases
then carry explicit inputs and outputs: numbers, booleans, strings, nulls, arrays
and hexadecimal byte strings as named. A field's order is fixed by the C capture
code. No wall time, host-dependent pointer or uninitialised byte is included.

The driver commands are `vec-rng`, `vec-dice`, `vec-expr`, `vec-bitflag`,
`vec-queue`, `vec-quark`, `vec-textblock`, `vec-form`, `vec-color`, `vec-util`
and `vec-message`. A command takes no arguments and writes `<name>.json` beneath
the run output (`vec-rng` writes `rng.json`). Existing files are not overwritten.
The normal run still writes its logs and summary, so capture failure is visible
to `harness/run.sh`.

Capture through the harness so `BUILD_ID` accompanies the run. Each committed
file must be captured twice in separate fresh directories and compare byte for
byte. `engine/tests/test_vectors.py` performs exactly that check for all eleven
commands without writing into the references:

```sh
ci/run.sh env BUILD_NAME=oracle-trace-debug ANGBAND_TRACE=1 \
  CMAKE_BUILD_TYPE=Debug harness/build.sh
ci/run.sh python3 -m unittest discover -s engine/tests -p 'test_vectors.py' -v
```

`ANGBAND_BIN` selects another traced Debug binary. The harness gives each child a
120-second limit and the test runner has an outer limit too; a timeout is a failed
capture, never an omitted case.

## RNG vectors

`rng.json` covers quick and WELL1024a modes at seeds 0, 1, 305419896 and
4294967295. Each of those eight cases performs exactly **100,000 iterations**.
The case's `rotation` array is the normative function sequence, with aspect and
level selection recorded beside it. It covers `Rand_div`, both `randint` forms,
range/spread/chance helpers, damage rolls/calculation, `m_bonus` and its aspects,
`Rand_normal`, `Rand_sample`, `random_chance_check`/`scaled`, and `randcalc` plus
its validity/variation checks.

For every result, FNV-1a 64 starts at `14695981039346656037`; each result is
hashed as four little-endian bytes, multiplying by `1099511628211` after each
byte. The file includes the resulting digest, the first and last eight results,
final `Rand_value`, `state_i`, and a digest of all 32 final `STATE` words. Thus
every draw affects the vector without storing a hundred-thousand-element array.
A wrong draw order, bound, signed conversion or state update changes the digest.

`Rand_simple` has a separate 1,000-draw case over bounds 1, 2, 17 and 1,000,000.
Its digest hashes each bound then result. At the pin this external, non-game
generator mixes time and PID into its private state. For capture only, a Debug
`ANGBAND_TRACE` build with `ANGBAND_VECTOR_CAPTURE=1` uses the equivalent of time
0 and PID 1, whose XOR contribution is one. It still logs the draw. Normal traced
and untraced games never take this substitution; it is a capture input, not a
change to the gameplay RNG.

## Other Z-layer vectors

- **dice.json**: valid, malformed and variable-bearing dice strings; accepted
  state and resolved base/dice/sides/m_bonus; evaluation at every aspect with a
  bound expression; and a fixed-state roll. The empty string and divide/operator
  failures remain cases, not skipped inputs.
- **expr.json**: operation inputs and per-call results, final values for valid
  expressions, copy equality, custom base values, negation, truncation, invalid
  operators/operands, zero division, null input/expression and operation limits.
- **bitflag.json**: sizes zero through three; raw bytes; membership/count/next,
  predicates, on/off/negate, union/intersection/difference, copy/wipe/setall and
  varargs test/set/clear/mask. Size zero deliberately uses no real flag index.
- **queue.json**: circular queue wrap, pop and resize results, then priority
  queue input priorities/payloads, peek, push-pop, resize, pop order and validity.
- **quark.json**: duplicate strings, empty and UTF-8 text, returned indices,
  duplicate reuse and every index-to-string lookup. The capture resets the quark
  package first, so unrelated initialization cannot renumber the cases.
- **textblock.json**: appended formatted/plain/coloured/pict/textblock content,
  wide-character values and attributes, plus line starts and lengths at widths
  5, 10 and 80.
- **form.json**: `strnfmt` return value and output bytes as hex, bounded
  `strnfcat` end/output bytes as hex, mixed integer/string/hex/char conversions,
  padding, precision, truncation,
  one-byte buffers, percent handling and the resizing `format` interface.
  No new floating-point computation is introduced.
- **color.json**: every colour's name, index character, character lookup, reverse
  text lookup, RGBA table, per-attribute translations and `get_color` results;
  gamma tables 128, 192, 256 and 300 include samples and a digest of all 256
  entries. The C's integer gamma algorithm is used as-is.
- **util.json**: UTF-8 length/clip/forward/backward movement, UTF-32 conversion
  limits and invalid values, DJB2 hashes, case/prefix/suffix/string searches,
  copy/append truncation, case conversion, escaping/unescaping, hex parsing,
  spaces/vowels, guarded 32/16-bit arithmetic, GCD, rational construction/product/
  sum/scaling/remainder, mean and variance. Binary output uses explicit hex.
- **message.json**: formatted `msg`/`msgt`, separated and consecutive repeats,
  types, colours, lookups and sound names; every current message's text/type/
  count/colour newest first; then 2,050 distinct additions prove the 2,048-entry
  eviction boundary by count and newest/oldest text.

The C function's actual output is recorded in every case. The milestone review
can mutate any formula, ordering, bound or representation and see the affected
field/digest change. T1.22 supplies the Rust loaders and `parity check` commands;
their absence in this task is not presented as parity.
