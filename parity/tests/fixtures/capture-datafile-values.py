#!/usr/bin/env python3
"""Capture ordinary datafile serialization from the pinned C routines."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    with build_probe(build, HERE.joinpath("datafile-values.c").read_text()) as (probe, _):
        with tempfile.TemporaryDirectory() as temp_dir:
            output = Path(temp_dir) / "datafile.txt"
            subprocess.run([probe, output], cwd=build / "game", check=True, timeout=15)
            return output.read_bytes()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
