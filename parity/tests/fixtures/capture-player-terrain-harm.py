#!/usr/bin/env python3
"""Capture ordinary terrain damage to the character and their inventory."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    fixture = HERE.joinpath("player-terrain-harm.c").read_text()
    rows = [b"mode\tseed\thp\tdead\tcause\twands\tupdate,redraw,notice\tnext_rng\tmessages\n"]
    with build_probe(build, fixture) as (probe, user):
        for mode in range(10):
            seeds = (1, 17, 47, 123, 837, 12345) if mode in (4, 8) else (17,)
            for seed in seeds:
                rows.append(subprocess.check_output(
                    [probe, user, str(mode), str(seed)], cwd=build / "game", timeout=15
                ))
    return b"".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
