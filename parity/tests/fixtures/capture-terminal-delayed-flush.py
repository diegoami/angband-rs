#!/usr/bin/env python3
"""Capture the pinned terminal input flush request and buffered state."""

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
    start = source.index("void flush(game_event_type unused, game_event_data *data, void *user)\n{")
    end = source.index("\n}\n", start) + len("\n}")
    fixture = HERE.joinpath("terminal-delayed-flush.c").read_text()
    flush = source[start:end].replace("void flush(", "static void probe_flush(", 1)
    with build_probe(build, fixture.replace("/* PINNED_FLUSH */", flush)) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
