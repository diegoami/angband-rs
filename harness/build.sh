#!/usr/bin/env bash
# Build the C oracle and write its build identity.
#   harness/build.sh                    -> build/oracle/game/angband
#   BUILD_NAME=oracle-debug ANGBAND_TRACE=1 CMAKE_BUILD_TYPE=Debug \
#       harness/build.sh                -> a separate traced Debug build
# CC selects the compiler; JOBS selects parallelism. ALLOW_OTHER_GAMES=1
# explicitly permits a non-reference argument order and is recorded in BUILD_ID.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
NAME="${BUILD_NAME:-oracle}"
[[ "$NAME" =~ ^[A-Za-z0-9_.-]+$ ]] || { echo "build.sh: invalid BUILD_NAME '$NAME'" >&2; exit 2; }
TYPE="${CMAKE_BUILD_TYPE:-Release}"
TRACE="${ANGBAND_TRACE:-0}"
[ "$TRACE" = 0 ] || [ "$TRACE" = 1 ] || { echo "build.sh: ANGBAND_TRACE must be 0 or 1" >&2; exit 2; }
BUILD="$ROOT/build/$NAME"
ID="$ROOT/harness/identity.sh"
mkdir -p "$ROOT/build"
rm -f "$BUILD/BUILD_ID"

CC_BIN="${CC:-cc}"
COMPILER="$(command -v "$CC_BIN" 2>/dev/null || true) $($CC_BIN --version 2>/dev/null | head -1)"
C_FLAGS="${CFLAGS:-}"
if [ "$TRACE" = 1 ]; then C_FLAGS="${C_FLAGS:+$C_FLAGS }-DANGBAND_TRACE"; fi
EXPECTED="$ROOT/build/$NAME.config.expected"
{
    echo "compiler=$COMPILER"
    echo "build_type=$TYPE"
    echo "c_flags=$C_FLAGS"
} > "$EXPECTED"
if [ -f "$BUILD/CMakeCache.txt" ] && {
        ! grep -qx "CMAKE_HOME_DIRECTORY:INTERNAL=$ROOT/engine" "$BUILD/CMakeCache.txt" ||
        ! cmp -s "$EXPECTED" "$BUILD/config.txt"; }; then
    rm -rf "$BUILD"
fi

ARG_ORDER=$("$ROOT/harness/arg-order.sh" "$CC_BIN") || {
    echo "build.sh: cannot probe the C compiler's argument order" >&2; exit 1; }
if [ "$ARG_ORDER" != rtl ] && [ "${ALLOW_OTHER_GAMES:-0}" != 1 ]; then
    echo "build.sh: $CC_BIN evaluates call arguments $ARG_ORDER; this is not the reference game" >&2
    echo "build.sh: use GCC on x86-64, or explicitly set ALLOW_OTHER_GAMES=1" >&2
    exit 2
fi

SRC_BEFORE=$("$ID" source-hash oracle)
cmake -S "$ROOT/engine" -B "$BUILD" -DCMAKE_BUILD_TYPE="$TYPE" \
    -DCMAKE_C_FLAGS="$C_FLAGS" -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
    > "$ROOT/build/$NAME.cmake.log" 2>&1 || {
        cat "$ROOT/build/$NAME.cmake.log"; exit 1; }
mv "$EXPECTED" "$BUILD/config.txt"
JOBS="${JOBS:-$(nproc 2>/dev/null || echo 2)}"
cmake --build "$BUILD" -j"$JOBS" > "$ROOT/build/$NAME.make.log" 2>&1 || {
    tail -50 "$ROOT/build/$NAME.make.log"; exit 1; }
BIN="$BUILD/game/angband"
[ -x "$BIN" ] || { echo "build.sh: no executable at $BIN" >&2; exit 1; }
SRC_AFTER=$("$ID" source-hash oracle)
[ "$SRC_BEFORE" = "$SRC_AFTER" ] || {
    echo "build.sh: build inputs changed during the build; no BUILD_ID written" >&2; exit 1; }
{
    echo "impl=oracle"
    echo "build_name=$NAME"
    echo "git_rev=$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo unknown)"
    echo "inputs_dirty=$("$ID" inputs-dirty oracle)"
    echo "source_sha256=$SRC_AFTER"
    echo "engine_upstream=$(sed -n 's/^commit=//p' "$ROOT/engine/UPSTREAM")"
    echo "binary=build/$NAME/game/angband"
    echo "binary_sha256=$(sha256sum < "$BIN" | cut -d' ' -f1)"
    echo "platform=$(uname -s)-$(uname -m)"
    echo "libc=$(ldd --version 2>/dev/null | head -1)"
    echo "cc=$($CC_BIN --version | head -1)"
    # The effective CMAKE_C_FLAGS: CFLAGS, plus -DANGBAND_TRACE for a traced
    # build. Empty is recorded as empty (T2.33).
    echo "c_flags=$C_FLAGS"
    echo "arg_order=$ARG_ORDER"
    echo "allow_other_games=${ALLOW_OTHER_GAMES:-0}"
    echo "build_type=$TYPE"
    echo "angband_trace=$TRACE"
    echo "cmake=$(cmake --version | head -1)"
} > "$BUILD/BUILD_ID.tmp"
mv "$BUILD/BUILD_ID.tmp" "$BUILD/BUILD_ID"
echo "$BIN"
