#!/usr/bin/env python3
"""Capture the pinned picture row that redraws double-height overlap."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (build / "tree/src/ui-term.c").read_text()
    start = source.index("static void Term_fresh_row_pict_dblh(int y, int x1, int x2, int *pr_drw)\n{")
    end = source.index("\n}\n", start) + len("\n}")
    fixture = HERE.joinpath("terminal-double-height-picture.c").read_text()
    with build_probe(build, fixture.replace("/* PINNED_DOUBLE_HEIGHT_ROW */", source[start:end])) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
