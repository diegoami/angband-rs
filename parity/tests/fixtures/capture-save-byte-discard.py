#!/usr/bin/env python3
"""Capture the pinned checked savefile byte-discard helper."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helper = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helper)["build_probe"]
    upstream = (build / "tree/src/savefile.c").read_text()
    definitions = ["#define rd_byte capture_rd_byte", "#define strip_bytes capture_strip_bytes"]
    for start, end in (
        ("/* Buffer bits */", "#define BUFFER_INITIAL_SIZE"),
        ("static uint8_t sf_get(", "\n\n/**"),
        ("void rd_byte(", "void rd_u16b("),
        ("void strip_bytes(", "void pad_bytes("),
    ):
        first = upstream.index(start)
        definitions.append(upstream[first:upstream.index(end, first + len(start))])
    fixture = (HERE / "save-byte-discard.c").read_text()
    source = fixture.replace("/* PINNED_DISCARD_READER */", "\n".join(definitions))
    with build_probe(build, source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
