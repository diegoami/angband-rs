#!/usr/bin/env python3
"""Capture the pinned single-trap removal outcomes, with a timeout per case."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> str:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    rows = ["mode\toutcome\tmarker\tremaining"]
    with build_probe(build, (HERE / "square-remove-trap-defect.c").read_text()) as (probe, user):
        for mode in range(5):
            args = [probe, user, str(mode)]
            try:
                rows.append(subprocess.check_output(args, cwd=build / "game", timeout=1, text=True).rstrip("\n"))
            except subprocess.TimeoutExpired:
                rows.append(f"{mode}\ttimeout")
    return "\n".join(rows) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.write(capture(parser.parse_args().build.resolve()))
