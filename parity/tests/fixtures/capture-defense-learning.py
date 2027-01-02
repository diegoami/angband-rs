#!/usr/bin/env python3
"""Capture hit checks and defending-equipment knowledge from the pinned C."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    header = ("mode\thit_score\tarmor\thit\tlearned_armor\tweapon_known_armor\t"
              "body_known_armor\tvulnerability\tenveloping\tupdate\tredraw\tnotice\tnext_rng\tmessages\n")
    with build_probe(build, HERE.joinpath("defense-learning.c").read_text()) as (probe, user):
        rows = [
            subprocess.check_output([probe, user, str(mode), str(score), str(armor)], cwd=build / "game", timeout=15)
            for mode in range(10)
            for score, armor in [(0, 0), (12, 72), (80, 5), (230, 101)]
        ]
    return header.encode() + b"".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
