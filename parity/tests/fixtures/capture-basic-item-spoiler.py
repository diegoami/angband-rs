#!/usr/bin/env python3
"""Check the seeded stock digest and capture C food ordering and RNG continuation."""

import argparse
import hashlib
import json
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def capture(build: Path) -> bytes:
    helpers = ROOT / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = HERE.joinpath("basic-item-spoiler.c").read_text()
    with build_probe(build, source) as (probe, user):
        checkpoints = subprocess.check_output([probe, user], cwd=build / "game", timeout=30)
        stock, = user.rglob("objects.txt")
        stock_bytes = stock.read_bytes()
        reference = ROOT / "parity/reference/spoilers/vec-spoilers.json"
        expected = json.loads(reference.read_text())["cases"][0]
        if (len(stock_bytes), hashlib.sha256(stock_bytes).hexdigest()) != (
            expected["bytes"], expected["sha256"]
        ):
            raise ValueError("the stock C catalogue differs from the committed vector")

        control, = user.rglob("control.txt")
        food = control.read_bytes().split(b"\n\nFood\n\n", 1)[1]
        food = food.split(b"\n\nMushrooms\n\n", 1)[0]
        return checkpoints + food


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="pinned CMake build with oracle-test-player-calc-inventory")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
