#!/usr/bin/env python3
"""Capture metadata lines from the pinned C extended spoiler routine."""

import argparse
import hashlib
from pathlib import Path
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def capture(build: Path) -> None:
    helpers = ROOT / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    oracle = ROOT.joinpath("engine/angband/src/wiz-spoil.c").read_text()
    start = oracle.index("/* Line 1: prefix, name, color, and symbol */")
    end = oracle.index("/* Normal description (with automatic line breaks) */", start)
    fixture = HERE.joinpath("monster-spoiler-headers.c").read_text()
    source = fixture.replace("/* PINNED HEADER */", oracle[start:end])
    with build_probe(build, source) as (probe, user):
        rows = subprocess.check_output([probe, user], cwd=build / "game", timeout=15)

    print("index\tbytes\tsha256")
    for row in rows.decode("ascii").splitlines():
        index, encoded = row.split("\t")
        header = bytes.fromhex(encoded)
        assert header.count(b"\n") == 2 and header.endswith(b"\n")
        print(index, len(header), hashlib.sha256(header).hexdigest(), sep="\t")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
