#!/usr/bin/env bash
# Capture from the oracle built by harness/build.sh. Run this in the pinned
# container under the shared validation lock. Each probe gets a fresh process.
set -euo pipefail
root=$(cd "$(dirname "$0")/../../.." && pwd)
if (( $# != 1 )); then
    echo "usage: $0 OUTPUT_DIRECTORY" >&2
    exit 2
fi
output=$(realpath -m -- "$1")
mkdir -- "$output"
mkdir -- "$output/objects" "$output/spoilers" "$output/runs"
cd "$root"

for command in vec-make vec-objdesc vec-flags vec-power vec-randart vec-curse vec-spoilers; do
    recipe="$output/runs/$command.case"
    printf 'seed 1\n--\n%s\n' "$command" > "$recipe"
    run="$output/runs/$command"
    harness/run.sh "$run" "$recipe"
    if [[ $command == vec-spoilers ]]; then
        cp -- "$run/$command.json" "$output/spoilers/$command.json"
    else
        xz -T1 -6 --check=crc64 -c -- "$run/$command.json" > "$output/objects/$command.json.xz"
    fi
done
