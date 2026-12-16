#!/usr/bin/env bash
# Run every upstream C suite and the ported Rust tests in the one pinned image.
# Host-side entry point: take the shared lock before entering Docker. CI's oracle
# job invokes the same alltests target directly inside its running container.
#   scripts/run-upstream-tests.sh
# JOBS selects build parallelism; BUILD_DIR defaults to build/upstream-tests.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
[ "$ROOT" = / ] && { echo "run-upstream-tests.sh: invalid repository root" >&2; exit 2; }
BUILD="${BUILD_DIR:-$ROOT/build/upstream-tests}"
case "$BUILD" in /*) ;; *) BUILD="$ROOT/$BUILD" ;; esac
JOBS="${JOBS:-2}"
[[ "$JOBS" =~ ^[1-9][0-9]*$ ]] || { echo "run-upstream-tests.sh: JOBS must be positive" >&2; exit 2; }
[ $# -eq 0 ] || { echo "usage: scripts/run-upstream-tests.sh" >&2; exit 2; }

flock /tmp/angband-validation.lock bash -e -o pipefail -c '
    root="$1"; build="$2"; jobs="$3"
    cd "$root"
    echo "== Oracle: every upstream unit and test-frontend suite =="
    ci/run.sh cmake -S engine -B "$build" \
        -DCMAKE_BUILD_TYPE=Release -DORACLE_UPSTREAM_TESTS=ON
    ci/run.sh cmake --build "$build" --target alltests -j"$jobs" | tee "$build/oracle-tests.log"
    python3 - "$build/oracle-tests.log" <<'"'"'PY'"'"'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
text = re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", text)
totals = re.findall(r"Total:\s*(\d+)/(\d+)", text)
if len(totals) != 2 or any(passed != total for passed, total in totals):
    raise SystemExit(f"Oracle totals are incomplete or failing: {totals}")
print("Oracle totals verified: " + ", ".join(f"{p}/{t}" for p, t in totals))
PY
    echo "== Rust: the engine and every ported upstream suite =="
    ci/run.sh cargo test -p angband | tee "$build/rust-tests.log"
    python3 - "$build/rust-tests.log" <<'"'"'PY'"'"'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
reports = re.findall(r"^(\S+) finished: (\d+)/(\d+) passed$", text, re.MULTILINE)
if not reports or any(passed != total for _, passed, total in reports):
    raise SystemExit(f"Rust upstream-suite totals are missing or failing: {reports}")
print("Rust upstream-suite totals verified: " + ", ".join(
    f"{name} {passed}/{total}" for name, passed, total in reports))
PY
' _ "$ROOT" "$BUILD" "$JOBS"
