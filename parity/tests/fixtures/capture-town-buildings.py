#!/usr/bin/env python3
"""Capture the pinned C store and ruin helpers on clear and bordered lots."""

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
    oracle = ROOT.joinpath("engine/angband/src/gen-cave.c").read_text()
    bounds_start = oracle.index("static void get_lot_bounds(")
    bounds_end = oracle.index("\n}\n", bounds_start) + 2
    buildings_start = oracle.index("static void build_store(")
    buildings_end = oracle.index("\n/**", oracle.index("static void build_ruin(", buildings_start))
    fixture = HERE.joinpath("town-buildings.c").read_text()
    source = fixture.replace("#define WIDTH", oracle[bounds_start:bounds_end] + "\n" +
                             oracle[buildings_start:buildings_end] + "\n#define WIDTH", 1)
    with build_probe(build, source) as (probe, user):
        return subprocess.check_output([probe, user], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
