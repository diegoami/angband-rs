#!/usr/bin/env python3
"""Capture the pinned shield bash from a live player and monster setup."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    attack = (build / "tree/src/player-attack.c").read_text()
    start = attack.index("static bool attempt_shield_bash(")
    end = attack.index("\n}\n", start) + len("\n}")
    fixture = HERE.joinpath("player-shield-bash.c").read_text()
    fixture = fixture.replace("/* PINNED_SHIELD_BASH */", attack[start:end])
    floor = HERE.joinpath("floor_placement.c").read_text()
    source = "#define main floor_placement_fixture_main\n" + floor + "\n#undef main\n" + fixture
    with build_probe(build, source) as (probe, user):
        return subprocess.check_output([probe, user], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
