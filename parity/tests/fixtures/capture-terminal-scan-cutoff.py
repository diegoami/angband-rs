#!/usr/bin/env python3
"""Capture the terminal input scan helper from pinned C."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (build / "tree/src/ui-input.c").read_text()
    start = source.index("static ui_event inkey_aux(")
    end = source.index("\n}\n", start) + len("\n}")
    fixture = HERE.joinpath("terminal-scan-cutoff.c").read_text()
    probe_source = fixture.replace("/* PINNED_SCAN_HELPER */", source[start:end])
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
