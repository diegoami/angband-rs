#!/usr/bin/env python3
"""Capture the ordinary first-town layout from the pinned C routines."""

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
    engine = ROOT / "engine/angband"
    oracle = engine.joinpath("src/gen-cave.c").read_text()
    definitions = []
    for signature in (
        "static void build_streamer(",
        "static void get_lot_bounds(",
        "static bool lot_is_clear(",
        "static bool lot_has_shop(",
        "static void build_store(",
        "static void build_ruin(",
        "static void town_gen_layout(",
    ):
        start = oracle.index(signature)
        end = oracle.index("\n}\n", start) + 2
        definitions.append(oracle[start:end])

    profiles = engine.joinpath("lib/gamedata/dungeon_profile.txt").read_text()
    town = profiles.split("\nname:town\n", 1)[1].split("\nname:", 1)[0]
    streamer = next(line for line in town.splitlines() if line.startswith("streamer:"))
    _, density, distance, *_ = streamer.split(":")
    source = HERE.joinpath("town-layout.c").read_text().replace(
        "/* PINNED_TOWN_ROUTINES */",
        f"#define FIXTURE_STREAMER_DEN {int(density)}\n"
        f"#define FIXTURE_STREAMER_RANGE {int(distance)}\n"
        + "\n\n".join(definitions),
    )
    with build_probe(build, source) as (probe, user):
        return subprocess.check_output([probe, user], cwd=build / "game", timeout=30)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
