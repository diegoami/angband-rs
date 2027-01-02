#!/usr/bin/env python3
"""Capture the two pinned C level-generation feeling calculations."""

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
    source = (ROOT / "engine/angband/src/generate.c").read_text()
    start = source.index("static int calc_obj_feeling(")
    end = source.index("/**\n * Find a cave_profile by name", start)
    fixture = (HERE / "generation-feelings.c").read_text()
    fixture = fixture.replace("/* Pinned generate.c feeling routines. */", source[start:end])
    with build_probe(build, fixture) as (probe, _):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
