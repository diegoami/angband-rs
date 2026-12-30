#!/usr/bin/env python3
"""Capture saved options using the pinned C decoder and option table."""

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
    root = HERE.parents[2]
    helper = root / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helper)["build_probe"]
    pinned = root / "engine/angband/src"
    savefile = pinned.joinpath("savefile.c").read_text()
    load = pinned.joinpath("load.c").read_text()
    headers, main = HERE.joinpath("saved-options.c").read_text().split("\nstatic jmp_buf", 1)
    definitions = [
        section(savefile, "/* Buffer bits */", "#define BUFFER_INITIAL_SIZE"),
        section(savefile, "static uint8_t sf_get(", "\n\n/**"),
        section(savefile, "void rd_byte(", "void rd_u16b("),
        section(savefile, "void rd_string(", "void pad_bytes("),
        section(load, "int rd_options(", "\n\n/**"),
    ]
    names = ("rd_byte", "rd_string", "strip_bytes", "rd_options")
    aliases = [f"#define {name} capture_{name}" for name in names]
    source = "\n".join([headers, *aliases, *definitions, "static jmp_buf" + main])
    with build_probe(build, source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
