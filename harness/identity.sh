#!/usr/bin/env bash
# Build-input identity helpers for harness/build.sh and harness/suite.sh.
#   harness/identity.sh inputs oracle
#   harness/identity.sh source-hash oracle
#   harness/identity.sh inputs-dirty oracle
# The hash covers current working-tree contents, tracked or not ignored, as
# "<git blob id> <path>" lines. Committing a change does not change the hash.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

inputs_of() {
    case "$1" in
        oracle)
            echo "engine/angband engine/patches engine/frontend engine/CMakeLists.txt engine/sources.cmake engine/apply-patches.sh engine/UPSTREAM ci/Dockerfile rust-toolchain.toml"
            ;;
        *) echo "identity.sh: unknown implementation '$1' (expected oracle)" >&2; exit 2 ;;
    esac
}

list_inputs() {
    local paths
    paths=$(inputs_of "$1")
    # shellcheck disable=SC2086
    git -C "$ROOT" -c core.quotepath=off ls-files -z -c -o --exclude-standard \
        -- $paths | sort -zu | while IFS= read -r -d '' file; do
        [ -e "$ROOT/$file" ] || [ -L "$ROOT/$file" ] || continue
        printf '%s\0' "$file"
    done
}

case "${1:-}" in
    inputs)
        list_inputs "${2:-}" | tr '\0' '\n'
        ;;
    source-hash)
        IMPL="${2:-}"
        inputs_of "$IMPL" >/dev/null
        TMP=$(mktemp -d "${TMPDIR:-/tmp}/angband-input-hash.XXXXXXXX")
        trap 'rm -rf "$TMP"' EXIT
        list_inputs "$IMPL" > "$TMP/paths"
        COUNT=$(tr -cd '\0' < "$TMP/paths" | wc -c)
        [ "$COUNT" -gt 0 ] || { echo "identity.sh: no inputs for $IMPL" >&2; exit 1; }
        (cd "$ROOT" && xargs -0 git hash-object -- < "$TMP/paths") > "$TMP/blobs"
        paste -d' ' "$TMP/blobs" <(tr '\0' '\n' < "$TMP/paths") \
            | { echo "angband-rs build inputs v1 impl=$IMPL"; cat; } \
            | sha256sum | cut -d' ' -f1
        ;;
    inputs-dirty)
        # shellcheck disable=SC2046
        if [ -n "$(git -C "$ROOT" status --porcelain -- $(inputs_of "${2:-}"))" ]; then
            echo yes
        else
            echo no
        fi
        ;;
    *)
        sed -n '2,7p' "$0" >&2
        exit 2
        ;;
esac
