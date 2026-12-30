#!/usr/bin/env python3
"""Capture the pinned C target-selection and melee dispatch boundary."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (build / "tree/src/player-util.c").read_text()
    start = source.index("bool player_attack_random_monster(")
    end = source.index("\n}\n", start) + len("\n}")
    selection = source[start:end].replace(
        "bool player_attack_random_monster(", "static bool probe_random_adjacent_attack(", 1
    ).replace("py_attack(p, grid);", "record_melee(p, grid);")
    fixture = HERE.joinpath("random-adjacent-attack.c").read_text()
    probe_source = fixture.replace("/* PINNED_ADJACENT_ATTACK */", selection)
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
