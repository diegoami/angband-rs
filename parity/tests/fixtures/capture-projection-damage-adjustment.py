#!/usr/bin/env python3
"""Capture ordinary C projection damage and equipment observations."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    with build_probe(build, (HERE / "projection-damage-adjustment.c").read_text()) as (probe, user):
        rows = [subprocess.check_output([probe, user], cwd=build / "game", timeout=30)]
        for mode in range(7):
            rows.append(subprocess.check_output([probe, user, str(mode)], cwd=build / "game", timeout=30))
    return b"".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
