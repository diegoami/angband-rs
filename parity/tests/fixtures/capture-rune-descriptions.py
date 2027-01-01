#!/usr/bin/env python3
"""Capture rune descriptions for a synthetic table using the pinned C function."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    upstream = (build / "tree/src/obj-knowledge.c").read_text()
    start = upstream.index("const char *rune_desc(size_t i)")
    end = upstream.index("\n}\n", start) + len("\n}")
    definition = upstream[start:end].replace("*rune_desc(", "*capture_rune_desc(", 1)
    fixture = HERE.joinpath("rune-descriptions.c").read_text()
    fixture = fixture.replace("/* PINNED_RUNE_DESCRIPTION */", "static struct rune *rune_list;\n" + definition)
    with build_probe(build, fixture) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
