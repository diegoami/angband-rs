#!/usr/bin/env python3
"""Capture the pinned C tunneling terrain helpers on live and remembered squares."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def capture(build: Path) -> bytes:
    helpers = ROOT / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (ROOT / "engine/angband/src/cmd-cave.c").read_text()
    definitions = []
    for name in ("do_cmd_tunnel_test", "twall"):
        start = source.index(f"static bool {name}(")
        end = source.index("\n}\n", start) + len("\n}")
        definitions.append(source[start:end])
    fixture = HERE.joinpath("live-tunnel-terrain.c").read_text()
    probe_source = fixture.replace("/* PINNED_TUNNEL_HELPERS */", "\n\n".join(definitions))
    with build_probe(build, probe_source) as (probe, user):
        return subprocess.check_output([probe, user], cwd=build / "game", timeout=30)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
