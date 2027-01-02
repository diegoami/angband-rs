#!/usr/bin/env python3
"""Capture ordinary C elemental gear damage, messages, and RNG continuation."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    rows = [b"mode\tchance\tdestroyed\tupdate\tredraw\tnotice\tweight\tnext_rng\tobject\tmessages\n"]
    with build_probe(build, (HERE / "inventory-elemental-damage.c").read_text()) as (probe, user):
        for mode in range(8):
            chances = (-1, 0, 300, 3000, 8900)
            if mode in (0, 7):
                chances += (10000,)
            for chance in chances:
                rows.append(subprocess.check_output(
                    [probe, user, str(mode), str(chance)], cwd=build / "game", timeout=15
                ))
    return b"".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
