#!/usr/bin/env bash
# Capture the M6 probes from an oracle built by harness/build.sh.
# Run under the shared validation lock in the pinned container.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
if (( $# != 1 )); then
    echo "usage: $0 OUTPUT_DIRECTORY" >&2
    exit 2
fi
output=$(realpath -m -- "$1")
mkdir -- "$output"
mkdir -- "$output/runs"
cd "$root"

for command in vec-state vec-monmake vec-monutil vec-mondesc vec-path; do
    recipe="$output/runs/$command.case"
    printf 'seed 1\n--\n%s\n' "$command" > "$recipe"
    if [[ $command == vec-path ]]; then
        printf 'quit\n' >> "$recipe"
    fi
    run="$output/runs/$command"
    harness/run.sh "$run" "$recipe"
    xz -T1 -6 --check=crc64 -c -- "$run/$command.json" > "$output/$command.json.xz"
done

# vec-path already has a canonical reference. Compare the entire fixture and
# its results while permitting the freshly built oracle to identify itself.
python3 - "$output/runs/vec-path/vec-path.json" parity/reference/cave/vec-path.json <<'PY'
import json
import sys
from pathlib import Path

def evidence(path):
    vector = json.loads(Path(path).read_text(encoding="utf-8"))
    del vector["build"]
    return vector

if evidence(sys.argv[1]) != evidence(sys.argv[2]):
    sys.exit("vec-path: captured evidence differs from the canonical cave fixture")
PY
