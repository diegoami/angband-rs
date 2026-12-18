#!/usr/bin/env bash
# Play one oracle case into a fresh directory.
#   harness/run.sh OUTDIR CASE [-- EXTRA_ORACLE_ARGS]
# The case file supplies seed, keys/script, race/class, stops and option set.
# ANGBAND_BIN selects the binary (default build/oracle/game/angband).
# RUN_TIMEOUT_SECONDS=0 disables the optional wall timeout; any child result,
# including timeout/crash, is preserved and returned, never relabelled a game.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
[ $# -ge 2 ] || { echo "usage: harness/run.sh OUTDIR CASE [-- EXTRA_ORACLE_ARGS]" >&2; exit 2; }
OUT="$(realpath -m "$1")"
CASE="$(realpath -m "$2")"
shift 2
[ "${1:-}" != -- ] || shift
[ ! -e "$OUT" ] || { echo "run.sh: output exists; use a new directory: $OUT" >&2; exit 2; }
[ -f "$CASE" ] && [ ! -L "$CASE" ] || { echo "run.sh: case is not a regular file: $CASE" >&2; exit 2; }
BIN="$(realpath -m "${ANGBAND_BIN:-$ROOT/build/oracle/game/angband}")"
[ -x "$BIN" ] || { echo "run.sh: missing $BIN (run harness/build.sh)" >&2; exit 2; }
TIMEOUT="${RUN_TIMEOUT_SECONDS:-0}"
[[ "$TIMEOUT" =~ ^[0-9]+$ ]] || { echo "run.sh: RUN_TIMEOUT_SECONDS must be a nonnegative integer" >&2; exit 2; }

mkdir -p "$OUT/home"
BUILD_DIR="$(dirname "$(dirname "$BIN")")"
[ ! -f "$BUILD_DIR/BUILD_ID" ] || cp "$BUILD_DIR/BUILD_ID" "$OUT/BUILD_ID"
{
    echo "case_file=$(basename "$CASE")"
    echo "case_sha256=$(sha256sum < "$CASE" | cut -d' ' -f1)"
    echo "binary_sha256=$(sha256sum < "$BIN" | cut -d' ' -f1)"
    printf 'extra_args='
    printf -v EXTRA '%q ' "$@"
    printf '%s\n' "${EXTRA% }"
} > "$OUT/config.txt"

SUPERVISE=()
[ "$TIMEOUT" = 0 ] || SUPERVISE=(timeout --foreground "$TIMEOUT")
set +e
(
    cd "$(dirname "$BIN")" || exit 2
    env HOME="$OUT/home" TZ=UTC LC_ALL=C.UTF-8 ANGBAND_TRACE_DIR="$OUT" \
        "${SUPERVISE[@]}" "$BIN" -moracle -n -uTest \
        -duser="$OUT/user" -dsave="$OUT/save" -dpanic="$OUT/panic" \
        -dscores="$OUT/scores" -darchive="$OUT/archive" -- \
        --output "$OUT" --case "$CASE" "$@"
) > "$OUT/stdout.log" 2> "$OUT/stderr.log"
STATUS=$?
set -e
echo "$STATUS" > "$OUT/run_exit"
if [ "$STATUS" -ne 0 ]; then
    echo "run.sh: child exited $STATUS; partial outputs preserved in $OUT" >&2
    sed -n '1,40p' "$OUT/stderr.log" >&2
    exit "$STATUS"
fi
python3 - "$OUT" <<'PY'
import json
from pathlib import Path
import sys

out = Path(sys.argv[1])
for name in ("keys.log", "messages.log", "state.log", "commands.log"):
    if not (out / name).is_file():
        raise SystemExit(f"run.sh: missing {name}")
with (out / "summary.json").open() as stream:
    summary = json.load(stream)
if summary.get("format") != "angband-oracle-run@1" or summary.get("status") != 0:
    raise SystemExit("run.sh: missing or unsuccessful oracle summary")
if "wall_seconds" in summary:
    raise SystemExit("run.sh: wall time entered the deterministic summary")
PY
# score.c:build_score:233-245 embeds localtime(death_time) and player_uid.
# A high score is a user-account side effect, not an observation of the game;
# do not publish it as replay evidence. Failed runs return above with every
# partial output intact. Other score files, if a build ever makes them, remain.
rm -f "$OUT/scores/scores.raw"
rmdir "$OUT/scores" 2>/dev/null || true
echo "$OUT"
