#!/usr/bin/env python3
"""Capture pinned C starburst terrain, grid flags and next RNG draws."""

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
    source = HERE.joinpath("starburst-terrain.c").read_text()
    with build_probe(build, source) as (probe, user):
        return subprocess.check_output([probe, user], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
