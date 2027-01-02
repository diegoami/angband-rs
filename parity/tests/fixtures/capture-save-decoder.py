#!/usr/bin/env python3
"""Capture C save-block byte and string reads."""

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
    fixture = (HERE / "save-decoder.c").read_text()
    headers, main = fixture.split("\nstatic jmp_buf", 1)
    definitions = []
    for start, end in (
        ("/* Buffer bits */", "#define BUFFER_INITIAL_SIZE"),
        ("static uint8_t sf_get(", "\n\n/**"),
        ("void rd_byte(", "void rd_u16b("),
        ("void rd_string(", "void strip_bytes("),
    ):
        begin = source.index(start)
        definitions.append(source[begin:source.index(end, begin + len(start))])
    aliases = "#define rd_byte capture_rd_byte\n#define rd_string capture_rd_string"
    probe_source = "\n".join([headers, aliases, *definitions, "static jmp_buf" + main])
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
