#!/usr/bin/env python3
"""Capture the pinned terminal picture row and padding helpers."""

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
    definitions = []
    for signature in ("static void Term_fresh_row_pict(int y, int x1, int x2)\n{", "static int is_padding_changed(term *t, int y, int x)\n{"):
        start = source.index(signature)
        end = source.index("\n}\n", start) + len("\n}")
        definitions.append(source[start:end])
    fixture = HERE.joinpath("terminal-picture-row.c").read_text()
    probe_source = fixture.replace("/* PINNED_PICTURE_ROW */", "\n\n".join(definitions))
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
