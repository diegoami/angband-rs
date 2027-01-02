#!/usr/bin/env python3
"""Capture the pinned C monster drop lore and per-profile RNG continuation."""

import argparse
import hashlib
from itertools import groupby
from pathlib import Path
import runpy
import subprocess


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> str:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    with build_probe(build, HERE.joinpath("monster-drop-lore.c").read_text()) as (probe, user):
        output = subprocess.check_output([probe, user], cwd=build / "game", timeout=15)
    rows = ["profile\traces\tsha256"]
    for profile, group in groupby(output.splitlines(keepends=True), key=lambda row: row.split(b"\t")[0]):
        records = list(group)
        digest = hashlib.sha256(b"".join(records)).hexdigest()
        rows.append(f"{profile.decode('ascii')}\t{len(records)}\t{digest}")
    return "\n".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    print(capture(parser.parse_args().build.resolve()))
