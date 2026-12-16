#!/usr/bin/env bash
# The shell of CI's run steps (ci.yml: shell: bash ci/gha-shell.sh {0}): runs
# the step's script with `bash -e` (the runner's own default: no pipefail) in
# container `ci`, started by .github/actions/ci-container, in the step's
# directory. The workspace and the runner's temp directory are mounted at the
# same paths. Every variable the step sees is passed on by name (GitHub's, the
# job's and step's env:, GITHUB_ENV's, CARGO_* and the harness variables),
# except the host's PATH, HOME, user, shell and Rust toolchain location, so
# that the image's apply.
set -euo pipefail
pass=()
while IFS= read -r name; do
    pass+=(-e "$name")
done < <(compgen -e | grep -vxE 'PATH|HOME|USER|LOGNAME|SHELL|HOSTNAME|PWD|OLDPWD|SHLVL|_|TERM|TMPDIR|LD_LIBRARY_PATH|CARGO_HOME|RUSTUP_.*|XDG_.*' || true)
exec docker exec -w "$PWD" "${pass[@]}" ci bash -e "$1"
