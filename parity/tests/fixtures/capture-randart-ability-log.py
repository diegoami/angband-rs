#!/usr/bin/env python3
"""Capture cumulative ability tables and choice ordinals from pinned C."""

import argparse
import hashlib
from pathlib import Path
import re
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
DESIGN_HEADER = b">>>>>>>>>>>>>>>>>>>>>>>>>> CREATING NEW ARTIFACT\n"
POWER_HEADER = b"********** Evaluating for original power ********\n"
DIAGNOSTIC = re.compile(
    rb"(?:Cumulative frequency of ability \d+ is: -?\d+|Ability chosen was number: \d+)\n"
)


def selected_lines(log: bytes) -> bytes:
    start = log.index(DESIGN_HEADER)
    end = log.index(POWER_HEADER, start)
    return b"".join(line for line in log[start:end].splitlines(keepends=True)
                    if DIAGNOSTIC.fullmatch(line))


def capture(build: Path) -> None:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = HERE.joinpath("randart-baseline-log.c").read_text()
    with build_probe(build, source) as (probe, user):
        checkpoints = subprocess.check_output(
            [probe, user, user.parent], cwd=build / "game", timeout=60, text=True,
        )
        print("seed\tlines\tbytes\tsha256")
        for row in checkpoints.splitlines():
            seed, _ = row.split("\t")
            log = (user.parent / f"c-{seed}.log").read_bytes()
            selected = selected_lines(log)
            print(seed, len(selected.splitlines()), len(selected),
                  hashlib.sha256(selected).hexdigest(), sep="\t")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
