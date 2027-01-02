#!/usr/bin/env python3
"""Capture hitpoint and spell load block results from the pinned C routines."""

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
    helper = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helper)["build_probe"]
    savefile = (build / "tree/src/savefile.c").read_text()
    load = (build / "tree/src/load.c").read_text()
    renamed = ("rd_byte", "rd_u16b", "rd_s16b", "rd_player_hp", "rd_player_spells")
    definitions = [
        *(f"#define {name} capture_{name}" for name in renamed),
        section(savefile, "/* Buffer bits */", "#define BUFFER_INITIAL_SIZE"),
        section(savefile, "static uint8_t sf_get(", "\n\n/**"),
        section(savefile, "void rd_byte(", "void rd_u32b("),
        section(load, "int rd_player_hp(", "\nstatic int rd_gear_aux("),
    ]
    fixture = (HERE / "saved-hitpoints-and-spells.c").read_text()
    source = fixture.replace("/* PINNED_PLAYER_BLOCK_READERS */", "\n".join(definitions))
    with build_probe(build, source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
