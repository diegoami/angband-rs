#!/usr/bin/env python3
"""Capture C save file header reads and loading notices."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (build / "tree/src/savefile.c").read_text()
    fixture = (HERE / "save-headers.c").read_text()
    headers, main = fixture.split("\nstatic void header_case(", 1)
    definitions = []
    for start, end in (
        ("static const uint8_t savefile_magic", "/* Some useful types */"),
        ("struct blockheader {", "struct blockinfo {"),
        ("#define SAVEFILE_HEAD_SIZE", "/**"),
        ("static bool check_header(", "/**\n * Find the right loader"),
    ):
        begin = source.index(start)
        definitions.append(source[begin:source.index(end, begin + len(start))])
    probe_source = "\n".join([headers, *definitions, "static void header_case(" + main])
    with build_probe(build, probe_source) as (probe, user):
        return subprocess.check_output([probe, user], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
