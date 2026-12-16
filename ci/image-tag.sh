#!/usr/bin/env bash
# The CI image's local tag: the first 16 hex digits of ci/Dockerfile's SHA-256.
# ci/run.sh uses it, so one Dockerfile names one local image.
set -euo pipefail
sha256sum "$(cd "$(dirname "$0")" && pwd)/Dockerfile" | cut -c1-16
