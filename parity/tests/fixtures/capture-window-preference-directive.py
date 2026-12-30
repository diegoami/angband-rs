#!/usr/bin/env python3
"""Capture window preference directives from the pinned C parser."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (build / "tree/src/ui-prefs.c").read_text()
    start = source.index("static enum parser_error parse_prefs_window(")
    end = source.index("\n}\n", start) + len("\n}")
    fixture = HERE.joinpath("window-preference-directive.c").read_text()
    probe_source = fixture.replace("/* PINNED_WINDOW_PARSER */", source[start:end])
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
