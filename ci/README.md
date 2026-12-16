# ci/

*The one pinned Linux image for CI, local reproduction and every oracle
reference. The build identity is GOALS D4: Linux x86-64, GCC 13.3.0 and glibc.*

## One GCC, one Rust

| What | Version | Where it is pinned |
| --- | --- | --- |
| GCC (`cc`, `gcc`, `g++`, `cpp`) | 13.3.0, package `13.3.0-6ubuntu2~24.04.1` | `GCC_PACKAGE_VERSION` in `ci/Dockerfile` |
| Rust (`rustc`, `cargo`, `rustfmt`, `clippy`) | 1.100.0 | `channel` in `rust-toolchain.toml` and `RUST_VERSION` in `ci/Dockerfile` |

`ci/check-toolchain.sh` fails when the two Rust pins disagree. With `--tools`
it also fails unless the `cc` and `rustc` on `PATH` are exactly these versions.
It must pass inside the image. On a host with another compiler its failure is
the expected guard against recording or validating a different game.

The compiler decides the game: upstream C draws random numbers inside function
arguments, and the reference is GCC on x86-64, which evaluates those arguments
right to left. Another compiler is not an alternative reference. The harness
refuses another build identity unless its explicit escape hatch is used; that
does not make the result a reference (GOALS D4, SPEC §2).

## The rest of the image

| What | Version | Pinned by |
| --- | --- | --- |
| Ubuntu | 24.04 | the base image's SHA-256 digest |
| Ubuntu packages (CMake, Python 3, OpenSSL, Git, xz, bc, gawk and the other build/harness tools) | the archive's packages at 2026-12-01 | `APT_SNAPSHOT` (`snapshot.ubuntu.com`) |
| rustup | 1.29.3 | `RUSTUP_VERSION`; the downloaded installer is checksum-checked |

The distribution's default `gcc` package is deliberately absent: unversioned
`cc`, `gcc`, `g++` and `cpp` all select GCC 13.3.0. The image records its actual
tools and apt source. To inspect them:

```sh
ci/run.sh cat /etc/angband-rs-ci-toolchain
ci/run.sh cat /etc/angband-rs-ci-apt-source
```

There is no C or Rust Borg and no bindgen toolchain in this image.

## Reproducing CI locally

On an x86-64 machine with Docker:

```sh
ci/run.sh ci/check-toolchain.sh --tools
ci/run.sh cargo fmt --all --check
ci/run.sh cargo clippy --workspace --all-targets -- -D warnings
ci/run.sh cargo test --workspace
ci/run.sh cmake -S engine -B build/oracle -DCMAKE_BUILD_TYPE=Release
ci/run.sh cmake --build build/oracle --clean-first
ci/run.sh                 # a shell in the same image
```

`ci/run.sh` mounts the checkout at its own path and runs as the calling user.
It builds the image on its first run, tagged `angband-rs-ci:<tag>`, where the
tag is the first 16 hexadecimal digits of the Dockerfile's SHA-256
(`ci/image-tag.sh`), and reuses it afterwards. `CI_IMAGE_BUILD=1` forces a
rebuild; `CI_IMAGE=<name>` selects an explicitly named test image instead.

`build/`, `target/` and `harness/out/` belong to the checkout and are shared
with the host. Do not reuse a CMake build directory configured by another
compiler: remove it or use a fresh build directory. For a clean reproduction,
use a fresh worktree. A linked worktree's common Git directory is mounted at
its original path as well, so Git and build-identity checks work inside:

```sh
git worktree add .worktrees/ci HEAD
.worktrees/ci/ci/run.sh ci/check-toolchain.sh --tools
```

Heavy local builds and suites still take `/tmp/angband-validation.lock`, as
RULES 17 requires; the container does not replace that lock.

## How CI uses it

T1.23 wires the workflow's Linux jobs to this image. The composite action in
`.github/actions/ci-container` builds it with the Actions layer cache and
starts it as container `ci`, with the runner's work directory mounted at the
same path. There is no registry and no write permission is needed: a fork's
pull request builds its own Dockerfile in the same way.

The jobs' run steps use `ci/gha-shell.sh`, which executes each step in the
container with the runner's default `bash -e` (no `pipefail`) and working
directory. It passes GitHub, job, step and harness environment variables by
name, but excludes the host's `PATH`, `HOME`, user, shell and Rust installation
so the image's toolchain applies. Actions (`uses:`) still run on the runner on
the same checkout. The action mounts Cargo's download cache from the runner;
the Rust toolchain itself remains the image's.

## Moving a pin

GCC is part of the oracle's identity. Do not move it without the owner's
decision and the required reference re-recording. Rust moves in one PR by
changing both `rust-toolchain.toml` and `RUST_VERSION`; the check fails if only
one changes. Other pins are the `ARG` values or base digest in
`ci/Dockerfile`; changing the file changes the image tag automatically.

Useful upstream locations for inspecting pins:

- Ubuntu digest: `docker pull ubuntu:24.04`, then
  `docker inspect --format '{{json .RepoDigests}}' ubuntu:24.04`;
- snapshot: an instant such as `20261201T000000Z`, followed by
  `apt-get update --snapshot <instant>` and `apt-cache policy gcc-13`;
- Rust: `https://static.rust-lang.org/dist/channel-rust-stable.toml`;
- rustup: `https://static.rust-lang.org/rustup/release-stable.toml`.

A toolchain PR runs the full CI in the new image. If a reference differs, the
new toolchain plays another game: report it rather than accepting or silently
re-recording the reference.

## When the snapshot is down

The image build tries the snapshot three times, then falls back to the regular
Ubuntu archive and prints `SNAPSHOT UNREACHABLE`. The exact GCC package is
still required and `check-toolchain.sh --tools` still checks it, but the other
packages are then the archive's packages of the day rather than the snapshot's.
`/etc/angband-rs-ci-apt-source` records which source was used. Such a build is
not represented as fully snapshot-pinned. Once the layers are cached, the
build need not contact the archive again until `ci/Dockerfile` changes.
