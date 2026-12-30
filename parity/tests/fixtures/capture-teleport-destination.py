#!/usr/bin/env python3
"""Capture the pinned C teleport destination predicate for both movers."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def capture(build: Path) -> bytes:
    helpers = ROOT / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (ROOT / "engine/angband/src/effect-handler-general.c").read_text()
    start = source.index("static bool has_teleport_destination_prereqs(")
    end = source.index("\n}\n", start) + len("\n}")
    fixture = HERE.joinpath("teleport-destination.c").read_text()
    with build_probe(build, fixture.replace("/* PINNED_TELEPORT_DESTINATION */", source[start:end])) as (probe, user):
        return subprocess.check_output([probe, user], cwd=build / "game", timeout=30)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
