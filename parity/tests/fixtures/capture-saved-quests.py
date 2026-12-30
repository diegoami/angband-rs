#!/usr/bin/env python3
"""Capture the normal quest block loader from the pinned C build."""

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
    renamed = ("rd_byte", "rd_u16b", "rd_quests")
    definitions = [
        *(f"#define {name} capture_{name}" for name in renamed),
        section(savefile, "/* Buffer bits */", "#define BUFFER_INITIAL_SIZE"),
        section(savefile, "static uint8_t sf_get(", "\n\n/**"),
        section(savefile, "void rd_byte(", "void rd_s16b("),
        section(load, "int rd_quests(", "\n}\n") + "\n}",
    ]
    fixture = (HERE / "saved-quests.c").read_text()
    source = fixture.replace("/* PINNED_QUEST_READER */", "\n".join(definitions))
    with build_probe(build, source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
