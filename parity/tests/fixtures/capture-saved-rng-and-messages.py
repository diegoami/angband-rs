#!/usr/bin/env python3
"""Capture the pinned C save-block RNG and message loaders."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def section(source: str, start: str, end: str) -> str:
    begin = source.index(start)
    return source[begin:source.index(end, begin + len(start))]


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    savefile = (build / "tree/src/savefile.c").read_text()
    load = (build / "tree/src/load.c").read_text()
    headers, main = (HERE / "saved-rng-and-messages.c").read_text().split("\nstatic jmp_buf", 1)
    definitions = [
        section(savefile, "/* Buffer bits */", "#define BUFFER_INITIAL_SIZE"),
        section(savefile, "static uint8_t sf_get(", "\n\n/**"),
        section(savefile, "void rd_byte(", "void strip_bytes("),
        section(load, "int rd_randomizer(", "\n\n\n/**"),
        section(load, "int rd_messages(", "\n\n/**"),
    ]
    names = ("byte", "u16b", "s16b", "u32b", "s32b", "string", "randomizer", "messages")
    aliases = [f"#define rd_{name} capture_rd_{name}" for name in names]
    source = "\n".join([headers, *aliases, *definitions, "static jmp_buf" + main])
    with build_probe(build, source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
