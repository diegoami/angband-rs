#!/usr/bin/env bash
# Print the C compiler's call-argument evaluation order: rtl or ltr.
#   harness/arg-order.sh [CC]
# GCC on x86-64 is the reference (right to left). The engine's random draws
# inside argument lists make another order a different game (GOALS D4).
set -euo pipefail
CC_BIN="${1:-${CC:-$(command -v cc || command -v gcc)}}"
TMP=$(mktemp -d "${TMPDIR:-/tmp}/angband-arg-order.XXXXXXXX")
trap 'rm -rf "$TMP"' EXIT
cat > "$TMP/probe.c" <<'C'
#include <stdio.h>
static int calls;
__attribute__((noinline)) static int draw(void) { return ++calls; }
struct loc { int x, y; };
__attribute__((noinline)) static struct loc loc(int x, int y)
{
    struct loc value = { x, y };
    return value;
}
int main(void)
{
    struct loc value = loc(draw(), draw());
    puts(value.x == 1 ? "ltr" : "rtl");
    return 0;
}
C
"$CC_BIN" -O2 -o "$TMP/probe" "$TMP/probe.c"
"$TMP/probe"
