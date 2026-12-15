#!/usr/bin/env bash
# Copy the pristine upstream tree and apply our patch series to the copy.
#   engine/apply-patches.sh DEST
# DEST must not exist. engine/angband/ itself is never changed (RULES 9).
# The patches apply in name order. No patches is a valid M1 starting state.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
[ "$#" -eq 1 ] || { echo "usage: engine/apply-patches.sh DEST" >&2; exit 2; }
DEST="$1"
[ ! -e "$DEST" ] || { echo "apply-patches: $DEST exists" >&2; exit 2; }
mkdir -p "$(dirname "$DEST")"
cp -a "$ROOT/engine/angband" "$DEST"
shopt -s nullglob
patches=("$ROOT"/engine/patches/*.patch)
for p in "${patches[@]}"; do
    patch -s -p1 -d "$DEST" --forward --no-backup-if-mismatch < "$p" || {
        echo "apply-patches: $(basename "$p") does not apply" >&2
        exit 1
    }
done
