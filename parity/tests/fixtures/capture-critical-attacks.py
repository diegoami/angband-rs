#!/usr/bin/env python3
"""Capture target hit scores and critical rolls from the pinned C engine."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    upstream = (build / "tree/src/player-attack.c").read_text()
    names = ("chance_of_melee_hit", "chance_of_missile_hit", "is_debuffed", "critical_shot",
             "o_critical_shot", "critical_melee", "o_critical_melee")
    definitions = []
    for name in names:
        start = upstream.index(f" {name}(")
        start = upstream.rindex("\n", 0, start) + 1
        end = upstream.index("\n}", start) + len("\n}")
        definitions.append(upstream[start:end])
    fixture = HERE.joinpath("critical-attacks.c").read_text()
    source = fixture.replace("/* PINNED ATTACK QUERIES */", "\n\n".join(definitions))
    with build_probe(build, source) as (probe, user):
        return subprocess.check_output([probe, user], cwd=build / "game", timeout=30)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
