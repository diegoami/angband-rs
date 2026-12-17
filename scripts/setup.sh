#!/usr/bin/env bash
# Check the required tools and the pinned, read-only source checkouts in vendor/.
# A pin marked "historical" in pins.json is provenance only (#225): it is never
# cloned, and a fresh clone builds and tests without it. Safe to rerun. An
# existing checkout is moved only by --checkout when clean.
#
#   scripts/setup.sh                       report; exit 0 unless an operation fails
#   scripts/setup.sh --strict              any problem is a failure
#   scripts/setup.sh --checkout            move clean checkouts to their pins
#   scripts/setup.sh --only angband ...    operate on one pins.json entry
set -uo pipefail
cd "$(dirname "$0")/.."
strict=0
move=0
only=
while [ "$#" -gt 0 ]; do
    case "$1" in
        --strict) strict=1 ;;
        --checkout) move=1 ;;
        --only)
            shift
            [ "$#" -gt 0 ] || { echo "setup: --only needs a pin name" >&2; exit 2; }
            only="$1"
            ;;
        *) echo "setup: unknown argument $1" >&2; exit 2 ;;
    esac
    shift
done
problems=0
say() { printf 'setup: %s\n' "$*"; }

for tool in git cargo python3 cmake cc; do
    command -v "$tool" >/dev/null 2>&1 || {
        say "missing tool: $tool"
        problems=1
    }
done

if command -v python3 >/dev/null 2>&1 && command -v git >/dev/null 2>&1; then
    mkdir -p vendor
    SETUP_MOVE=$move SETUP_STRICT=$strict SETUP_ONLY=$only python3 - <<'PY' || problems=1
import json
import os
from pathlib import Path
import subprocess
import sys

move = os.environ.get("SETUP_MOVE") == "1"
strict = os.environ.get("SETUP_STRICT") == "1"
only = os.environ.get("SETUP_ONLY") or None
pins = json.loads(Path("pins.json").read_text())["pins"]
if only is not None and only not in pins:
    print(f"setup: no pin named {only!r}", file=sys.stderr)
    sys.exit(2)
if only is not None and pins[only].get("historical"):
    print(f"setup: {only!r} is a historical pin (provenance only); nothing to set up", file=sys.stderr)
    sys.exit(2)


def git(dest, *args):
    return subprocess.run(
        ["git", "-C", str(dest), *args], capture_output=True, text=True
    )


def have(dest, commit):
    return git(dest, "cat-file", "-e", commit + "^{commit}").returncode == 0


def sync(name, repo, dest, commit):
    fresh = not dest.exists()
    if fresh:
        print(f"setup: cloning {repo}", flush=True)
        result = subprocess.run(
            [
                "git",
                "clone",
                "-q",
                "--filter=blob:none",
                "--no-checkout",
                f"https://github.com/{repo}.git",
                str(dest),
            ]
        )
        if result.returncode != 0:
            print(f"setup: {name} clone failed")
            return False
    if not (dest / ".git").exists():
        print(f"setup: {name} {dest} is not a git checkout")
        return False
    if not have(dest, commit):
        git(dest, "fetch", "-q", "origin", commit)
    if not have(dest, commit):
        print(f"setup: {name} {commit[:12]} MISSING")
        return False

    head = git(dest, "rev-parse", "HEAD").stdout.strip()
    never_checked_out = git(dest, "ls-files").stdout == ""
    dirty = not never_checked_out and git(dest, "status", "--porcelain").stdout != ""
    if head == commit and not never_checked_out and not dirty:
        print(f"setup: {name} at pin {commit[:12]} ok")
        return True
    if head == commit and dirty:
        print(f"setup: {name} at pin {commit[:12]} but has local changes")
        return False
    if fresh or never_checked_out or (move and not dirty):
        result = git(dest, "checkout", "-q", "--detach", commit)
        if result.returncode == 0:
            print(f"setup: {name} checked out at pin {commit[:12]}")
            return True
        print(f"setup: {name} checkout failed: {result.stderr.strip()}")
        return False
    why = "local changes" if dirty else "rerun with --checkout to move it"
    print(
        f"setup: {name} WRONG REVISION: at {head[:12]}, "
        f"pin {commit[:12]} ({why})"
    )
    return False


ok = True
for name, pin in sorted(pins.items()):
    if only is not None and name != only:
        continue
    if pin.get("historical"):
        print(f"setup: {name} is historical provenance only; not cloned")
        continue
    dest = Path("vendor") / pin.get("vendor", pin["repository"].split("/")[1])
    ok = sync(name, pin["repository"], dest, pin["commit"]) and ok
sys.exit(0 if ok else 1)
PY
fi

if [ "$problems" -ne 0 ]; then
    say "finished with problems (see above)"
    [ "$strict" -eq 1 ] && exit 1
else
    say "ready"
fi
exit 0
