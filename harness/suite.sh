#!/usr/bin/env bash
# Run every case of a suite, with no mixing of old/new output.
#   harness/suite.sh SUITE [OUTDIR]
# SUITE names harness/suites/SUITE, or is a path to a suite file. Each nonempty
# row is "NAME CASE", with CASE relative to the suite file. JOBS defaults to
# nproc. ANGBAND_BIN and RUN_TIMEOUT_SECONDS are passed to harness/run.sh.
# ALLOW_STALE_BUILD=1 and ALLOW_OTHER_GAMES=1 are explicit, recorded overrides;
# harness/diff refuses such output unless verification is deliberately waived.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
[ $# -ge 1 ] && [ $# -le 2 ] || { echo "usage: harness/suite.sh SUITE [OUTDIR]" >&2; exit 2; }
SUITE="$1"
SFILE="$ROOT/harness/suites/$SUITE"
case "$SUITE" in */*) SFILE="$(realpath -m "$SUITE")"; SUITE="$(basename "$SUITE")" ;; esac
[ -f "$SFILE" ] || { echo "suite.sh: no suite $SFILE" >&2; exit 2; }
BIN="$(realpath -m "${ANGBAND_BIN:-$ROOT/build/oracle/game/angband}")"
[ -x "$BIN" ] || { echo "suite.sh: missing $BIN (run harness/build.sh)" >&2; exit 2; }
OUT="$(realpath -m "${2:-$ROOT/harness/out/oracle/$SUITE}")"
JOBS="${JOBS:-$(nproc 2>/dev/null || echo 2)}"
[[ "$JOBS" =~ ^[1-9][0-9]*$ ]] || { echo "suite.sh: JOBS must be positive" >&2; exit 2; }
WORK="$OUT.partial.$$"
ID="$ROOT/harness/identity.sh"
BUILD_DIR="$(dirname "$(dirname "$BIN")")"
BID="$BUILD_DIR/BUILD_ID"
bid() { [ ! -f "$BID" ] || sed -n "s/^$1=//p" "$BID" | head -1; }
BIN_SHA=$(sha256sum < "$BIN" | cut -d' ' -f1)
CURRENT_SRC=$("$ID" source-hash oracle)
OVERRIDES=()
STALE=()
if [ ! -f "$BID" ]; then
    STALE+=("no BUILD_ID in $BUILD_DIR")
else
    [ "$(bid binary_sha256)" = "$BIN_SHA" ] || STALE+=("binary differs from BUILD_ID")
    [ "$(bid source_sha256)" = "$CURRENT_SRC" ] || STALE+=("source inputs differ from BUILD_ID")
fi
if [ ${#STALE[@]} -gt 0 ]; then
    if [ "${ALLOW_STALE_BUILD:-0}" != 1 ]; then
        printf 'suite.sh: %s\n' "${STALE[@]}" >&2
        echo "suite.sh: REFUSED; rebuild or explicitly set ALLOW_STALE_BUILD=1" >&2
        exit 2
    fi
    OVERRIDES+=(ALLOW_STALE_BUILD)
fi
ARG_ORDER=$(bid arg_order)
if [ -n "$ARG_ORDER" ] && [ "$ARG_ORDER" != rtl ]; then
    [ "${ALLOW_OTHER_GAMES:-0}" = 1 ] || {
        echo "suite.sh: REFUSED non-reference argument order $ARG_ORDER; set ALLOW_OTHER_GAMES=1 explicitly" >&2; exit 2; }
    OVERRIDES+=(ALLOW_OTHER_GAMES)
fi

RUNS=()
NAMES=()
lineno=0
while IFS= read -r line || [ -n "$line" ]; do
    lineno=$((lineno + 1))
    line="${line%%#*}"
    read -r -a fields <<< "$line" || true
    [ ${#fields[@]} -gt 0 ] || continue
    [ ${#fields[@]} -eq 2 ] || { echo "$SFILE:$lineno: expected NAME CASE" >&2; exit 2; }
    [[ "${fields[0]}" =~ ^[A-Za-z0-9_.-]+$ ]] || { echo "$SFILE:$lineno: invalid case name" >&2; exit 2; }
    for name in "${NAMES[@]}"; do
        [ "$name" != "${fields[0]}" ] || { echo "$SFILE:$lineno: duplicate case" >&2; exit 2; }
    done
    CASE="$(realpath -m "$(dirname "$SFILE")/${fields[1]}")"
    [ -f "$CASE" ] && [ ! -L "$CASE" ] || { echo "$SFILE:$lineno: no regular case $CASE" >&2; exit 2; }
    NAMES+=("${fields[0]}")
    RUNS+=("${fields[0]} $CASE")
done < "$SFILE"
[ ${#RUNS[@]} -gt 0 ] || { echo "suite.sh: suite has no cases" >&2; exit 2; }

rm -rf "$WORK"
mkdir -p "$WORK"
{
    echo "suite=$SUITE"
    echo "suite_file=$SFILE"
    echo "suite_sha256=$(sha256sum < "$SFILE" | cut -d' ' -f1)"
    echo "impl=oracle"
    echo "binary=$BIN"
    echo "binary_sha256=$BIN_SHA"
    echo "checkout_source_sha256=$CURRENT_SRC"
    for key in git_rev inputs_dirty source_sha256 engine_upstream platform libc cc arg_order build_type angband_trace cmake; do
        value=$(bid "$key")
        [ -z "$value" ] || echo "build_id_$key=$value"
    done
    echo "jobs=$JOBS"
    echo "run_timeout_seconds=${RUN_TIMEOUT_SECONDS:-0}"
    echo "overrides=$(IFS=,; echo "${OVERRIDES[*]:-none}")"
    echo "git_rev=$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo unknown)"
    echo "started_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
} > "$WORK/manifest"

export BIN
export RUN_TIMEOUT_SECONDS="${RUN_TIMEOUT_SECONDS:-0}"
set +e
printf '%s\n' "${RUNS[@]}" | xargs -P "$JOBS" -n 2 bash -c \
    'ANGBAND_BIN="$BIN" "$0" "$1/$2" "$3"; rc=$?; [ ! -d "$1/$2" ] || echo "$rc" > "$1/$2/run_exit"; if [ "$rc" -eq 0 ]; then echo "done $2"; else echo "FAILED $2" >&2; exit 1; fi' \
    "$ROOT/harness/run.sh" "$WORK"
XRC=$?
set -e
FAIL=0
[ "$XRC" -eq 0 ] || FAIL=1
for name in "${NAMES[@]}"; do
    [ -s "$WORK/$name/summary.json" ] || { echo "MISSING $name" >&2; FAIL=1; }
    [ -f "$WORK/$name/run_exit" ] && [ "$(cat "$WORK/$name/run_exit")" = 0 ] || FAIL=1
done
BIN_SHA_END=$(sha256sum < "$BIN" | cut -d' ' -f1)
[ "$BIN_SHA_END" = "$BIN_SHA" ] || { echo "suite.sh: binary changed during the suite" >&2; FAIL=1; }
[ "$FAIL" = 0 ] && RESULT=OK || RESULT=FAILED
{
    echo "suite=$SUITE impl=oracle jobs=$JOBS result=$RESULT"
    for name in "${NAMES[@]}"; do
        python3 -c 'import json,sys; s=json.load(open(sys.argv[1])); print(sys.argv[2], s.get("stop_reason"), "turns=%s"%s.get("game_turns"), "keys=%s"%s.get("keys"), "status=%s"%s.get("status"))' \
            "$WORK/$name/summary.json" "$name" 2>/dev/null || echo "$name MISSING/FAILED"
    done
} > "$WORK/timing.txt"
echo "binary_sha256_end=$BIN_SHA_END" >> "$WORK/manifest"
echo "finished_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ) result=$RESULT" >> "$WORK/manifest"
rm -rf "$OUT"
mv "$WORK" "$OUT"
if [ "$FAIL" = 0 ]; then
    date -u +%Y-%m-%dT%H:%M:%SZ > "$OUT/DONE"
else
    echo "suite $SUITE failed (xargs exit $XRC)" > "$OUT/FAILED"
fi
cat "$OUT/timing.txt"
exit "$FAIL"
