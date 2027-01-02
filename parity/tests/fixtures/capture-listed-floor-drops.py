#!/usr/bin/env python3
"""Capture already listed item drops from the pinned floor fixture."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path, prefix: bytes) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    fixture = HERE.joinpath("floor_placement.c").read_text()
    with build_probe(build, fixture) as (probe, _user):
        result = subprocess.check_output([probe], cwd=build / "game", timeout=15)
    return b"".join(line for line in result.splitlines(keepends=True)
                    if line.startswith(prefix))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    parser.add_argument("--monster-death", action="store_true", help="capture monster death instead")
    args = parser.parse_args()
    prefix = b"monster-death " if args.monster_death else b"floor-placement listed-"
    sys.stdout.buffer.write(capture(args.build.resolve(), prefix))
