#!/usr/bin/env python3
"""Capture the pinned mimic disguise move with the normal floor routines."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (build / "tree/src/mon-util.c").read_text()
    start = source.index("static void move_mimicked_object(")
    end = source.index("\n}\n", start) + len("\n}")
    common = HERE.joinpath("floor_placement.c").read_text()
    fixture = HERE.joinpath("move-mimic-disguise.c").read_text()
    fixture = fixture.replace("/* PINNED_MIMIC_MOVE */", source[start:end])
    fixture = "#define main floor_placement_fixture_main\n" + common + "\n#undef main\n" + fixture
    with build_probe(build, fixture) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
