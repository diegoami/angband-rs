# angband-parity

The non-engine crate which loads the oracle's committed vectors, dumps and
transcripts and checks the Rust engine against them. T1.22 adds the loaders,
digests, `parity` binary and checks. No check exists in this skeleton yet; in
particular, the crate's successful build is not a claim of parity.

References live in `parity/reference/`, each with its build identity. Raw runs
and build output stay out of version control (RULES 18).
