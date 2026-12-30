#!/usr/bin/env python3
"""Capture the normal pinned C town and arena preparation paths."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
CASES = ("town-return", "persistent-night", "arena", "exhausted-retries")


def capture(build: Path) -> bytes:
    helper = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helper)["build_probe"]
    with build_probe(build, HERE.joinpath("generate-town-and-arena.c").read_text()) as (probe, user):
        return b"".join(
            subprocess.check_output([probe, user, case], cwd=build / "game", timeout=30)
            for case in CASES
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
