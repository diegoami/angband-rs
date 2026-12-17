# angband-parity

The non-engine crate which loads the oracle's committed vectors, dumps and
transcripts and checks the Rust engine against them. T1.22 added the loaders,
digests, `parity` binary and the comparators; `parity check --help` lists the
selectors (`--vector`, `--data`, `--cave`, `--levels`, `--transcript`, `--save`,
`--frames`). Each compares a separately produced Rust candidate (`--actual`) with
the committed reference, and fails closed (exit 3) while no Rust producer exists:
the crate's successful build is not a claim of parity.

References live in `parity/reference/`, each with its build identity. Raw runs
and build output stay out of version control (RULES 18).
