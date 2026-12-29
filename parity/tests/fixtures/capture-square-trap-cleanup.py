#!/usr/bin/env python3
"""Capture allocations left by the pinned C trap and cave cleanup."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    cave = (build / "tree/src/cave.c").read_text()
    cave_start = cave.index("void cave_connectors_free(")
    cave_end = cave.index("\n/**", cave.index("void cave_free(", cave_start))
    trap = (build / "tree/src/trap.c").read_text()
    trap_start = trap.index("void square_free_trap(")
    trap_end = trap.index("\n/**", trap_start)
    source = (HERE / "square-trap-cleanup.c").read_text()
    source = source.replace("/* CAPTURED_TRAP_C */", trap[trap_start:trap_end])
    source = source.replace("/* CAPTURED_CAVE_C */", cave[cave_start:cave_end])
    with build_probe(build, source) as (probe, _):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
