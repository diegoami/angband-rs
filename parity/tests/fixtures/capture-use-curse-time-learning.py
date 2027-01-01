#!/usr/bin/env python3
"""Capture item use, curse and timed equipment learning from the pinned C."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
MODES = [*range(8), 10, 11, 12, *range(20, 26)]


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    header = ("mode\tlearned_flags\tweapon_known_flags\tused_known_flags\tvulnerability\t"
              "impair_mana\tweapon_known_vulnerability\tweapon_known_impair_mana\texp\t"
              "level\taware\tknown_effect\tupdate\tredraw\tnotice\tnext_rng\tmessages\n")
    probe_source = HERE.joinpath("use-curse-time-learning.c").read_text()
    with build_probe(build, probe_source) as (probe, user):
        rows = [
            subprocess.check_output([probe, user, str(mode)], cwd=build / "game", timeout=15)
            for mode in MODES
        ]
    return header.encode() + b"".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
