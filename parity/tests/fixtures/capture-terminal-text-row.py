#!/usr/bin/env python3
"""Capture text-only terminal row output from the pinned C helper."""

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
    start = source.index("static void Term_fresh_row_text(int y, int x1, int x2)\n{")
    end = source.index("\n}\n", start) + len("\n}")
    fixture = HERE.joinpath("terminal-text-row.c").read_text()
    with build_probe(build, fixture.replace("/* PINNED_TEXT_ROW */", source[start:end])) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
