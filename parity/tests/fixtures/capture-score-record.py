#!/usr/bin/env python3
"""Capture fixed-width score records from pinned C in UTC."""

import argparse
import os
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    with build_probe(build, HERE.joinpath("score-record.c").read_text()) as (probe, _):
        return subprocess.check_output(
            [probe], cwd=build / "game", env={**os.environ, "TZ": "UTC0"}, timeout=15
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
