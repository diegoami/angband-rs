#!/usr/bin/env python3
"""Capture rune autoinscription and death knowledge from the pinned C."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
MODES = [*range(8), *range(10, 15)]


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    probe_source = HERE.joinpath("rune-death-knowledge.c").read_text()
    with build_probe(build, probe_source) as (probe, user):
        rows = [
            subprocess.check_output([probe, user, str(mode)], cwd=build / "game", timeout=15)
            for mode in MODES
        ]
    return b"".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
