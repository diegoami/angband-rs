#!/usr/bin/env python3
"""Capture connector slots retained by the pinned C cleanup entry points."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    cave = (build / "tree/src/cave.c").read_text()
    start = cave.index("void cave_connectors_free(")
    end = cave.index("\n/**", cave.index("void cave_free(", start))
    source = (HERE / "cave-connectors.c").read_text().replace("/* CAPTURED_CAVE_C */", cave[start:end])
    with build_probe(build, source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
