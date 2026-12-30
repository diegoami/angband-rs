#!/usr/bin/env python3
"""Capture the normal artifact catalogue and next RNG draw from pinned C."""

import argparse
import hashlib
from pathlib import Path
import runpy
import subprocess


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> None:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = HERE.joinpath("artifact-spoiler.c").read_text()
    print("case\tseed\tbytes\tsha256\tnext_rng")
    for case, seed in (("stock", 0), ("randart-metadata", 54723), ("randart-null-text", 54723)):
        with build_probe(build, source) as (probe, user):
            output = subprocess.check_output([probe, user, case], cwd=build / "game", timeout=60)
            catalogue, = user.rglob("artifacts.txt")
            data = catalogue.read_bytes()
        draw, = (
            line.removeprefix(b"next_draw\t").decode()
            for line in output.splitlines()
            if line.startswith(b"next_draw\t")
        )
        print(case, seed, len(data), hashlib.sha256(data).hexdigest(), draw, sep="\t")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
