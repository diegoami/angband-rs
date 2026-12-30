#!/usr/bin/env python3
"""Capture player names, buffer bytes and RNG continuation from pinned C."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = HERE.joinpath("player-random-name.c").read_text()
    with build_probe(build, source) as (probe, user):
        return subprocess.check_output([probe, user], cwd=build / "game", timeout=30)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="pinned CMake build with oracle-test-player-calc-inventory")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
