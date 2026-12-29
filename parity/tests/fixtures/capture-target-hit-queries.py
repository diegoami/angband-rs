#!/usr/bin/env python3
"""Capture pinned C target accuracy, debuff, and damage bonus calculations."""

import argparse
from pathlib import Path
import re
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (build / "tree/src/player-attack.c").read_text()
    fixture = (HERE / "target-hit-queries.c").read_text()
    headers, main = fixture.split("\nint main(", 1)
    definitions = []
    for name in (
        "chance_of_melee_hit", "chance_of_missile_hit", "is_debuffed", "player_damage_bonus"
    ):
        matches = re.findall(rf"^static (?:bool|int) {name}\(.*?^}}", source, re.M | re.S)
        if len(matches) != 1:
            raise ValueError(f"expected one pinned definition of {name}")
        definitions.extend(matches)
    probe_source = "\n".join([headers, *definitions, "int main(" + main])
    with build_probe(build, probe_source) as (probe, _):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
