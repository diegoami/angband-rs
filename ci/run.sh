#!/usr/bin/env bash
# Run a command in the CI container (ci/README.md), with this checkout mounted
# at its own path and as the calling user, so that it sees what CI sees:
#   ci/run.sh cargo test --workspace
#   ci/run.sh cmake -S engine -B build/oracle -DCMAKE_BUILD_TYPE=Release
#   ci/run.sh                     # a shell
# The image is CI's, built from ci/Dockerfile and tagged with the file's hash
# (ci/image-tag.sh): built on the first run, reused after. CI_IMAGE_BUILD=1
# always builds it; CI_IMAGE=name runs another image (a local test build). In a
# linked worktree, the repository's git directory is mounted too, at its own
# path, so that git works in the container. build/, target/ and harness/out/
# are the checkout's: a build directory configured by another compiler must be
# recreated before reuse.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
IMAGE="${CI_IMAGE:-angband-rs-ci:$("$ROOT/ci/image-tag.sh")}"
if [ -z "${CI_IMAGE:-}" ] && { [ "${CI_IMAGE_BUILD:-0}" = 1 ] || ! docker image inspect "$IMAGE" >/dev/null 2>&1; }; then
    echo "ci/run.sh: building $IMAGE from ci/Dockerfile" >&2
    docker build -t "$IMAGE" "$ROOT/ci" >&2
fi
MOUNTS=(-v "$ROOT:$ROOT")
# A linked worktree's .git is a file naming a directory under the main
# repository's .git: mount that common directory where the file says.
COMMON=$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)
case "$COMMON" in
    "" | "$ROOT"/*) ;;
    *) MOUNTS+=(-v "$COMMON:$COMMON") ;;
esac
# stdin always reaches the command (pipes, redirects); a TTY only when both
# ends are terminals.
TTY=(-i)
[ -t 0 ] && [ -t 1 ] && TTY=(-it)
[ $# -gt 0 ] || set -- bash
exec docker run --rm "${TTY[@]}" --user "$(id -u):$(id -g)" -e HOME=/tmp \
    "${MOUNTS[@]}" -w "$ROOT" "$IMAGE" "$@"
