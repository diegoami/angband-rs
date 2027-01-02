#!/usr/bin/env python3
"""Capture ordinary fresh and saved towns from the pinned C generator."""

import argparse
import hashlib
from itertools import product
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SEEDS = (1, 17, 101, 2026, 65535)
HEADER = (
    "seed\tdaytime\troute\twidth\theight\tplayer_x\tplayer_y\tupdate\tredraw\t"
    "residents\tnext_rng\ttile_sha256\tresident_fields"
)


def capture(build: Path) -> str:
    helpers = ROOT / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    profiles = (build / "tree/lib/gamedata/dungeon_profile.txt").read_text()
    town = profiles.split("\nname:town\n", 1)[1].split("\nname:", 1)[0]
    streamer = next(line for line in town.splitlines() if line.startswith("streamer:"))
    _, density, distance, *_ = streamer.split(":")
    rows = [HEADER]
    with build_probe(build, (HERE / "town-generation.c").read_text()) as (probe, user):
        for seed, daytime, route in product(SEEDS, ("day", "night"), ("fresh", "saved")):
            case = user / f"{seed}-{daytime}-{route}"
            case.mkdir()
            output = subprocess.check_output(
                [probe, case, str(seed), daytime, route, density, distance],
                cwd=build / "game", timeout=15,
            ).splitlines(keepends=True)
            kind, *fields = output[0].decode("ascii").strip().split("\t")
            width, height, _, _, _, _, count, _ = map(int, fields)
            tiles = output[1:1 + width * height]
            residents = output[1 + width * height:]
            if (kind != "town" or len(tiles) != width * height or len(residents) != count
                    or not all(tile.startswith(b"tile\t") for tile in tiles)
                    or not all(monster.startswith(b"resident\t") for monster in residents)):
                raise ValueError(f"unexpected capture framing for {seed} {daytime} {route}")
            digest = hashlib.sha256(b"".join(tiles)).hexdigest()
            details = ";".join(
                ",".join(monster.decode("ascii").strip().split("\t")[1:])
                for monster in residents
            )
            rows.append("\t".join([str(seed), daytime, route, *fields, digest, details]))
    return "\n".join(rows) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.write(capture(parser.parse_args().build.resolve()))
