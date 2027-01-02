#!/usr/bin/env python3
"""Read command interaction policy directly from the pinned C catalogue."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (build / "tree/src/cmd-core.c").read_text()
    start = source.index("struct command_info\n{")
    table = source.index("static const struct command_info game_cmds[]", start)
    end = source.index("\n};", table) + len("\n};")
    includes = "\n".join(line for line in source[:start].splitlines()
                         if line.startswith("#include "))
    fixture = HERE.joinpath("command-dispatch-policy.c").read_text()
    probe_source = fixture.replace("/* PINNED_COMMAND_TABLE */", includes + "\n" + source[start:end])
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
