#!/usr/bin/env python3
"""Capture the complete generated artifact power pass from pinned C."""

import argparse
import hashlib
from pathlib import Path
import re
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
FREQUENCY_HEADER = b"\n****** BEGINNING GENERATION OF FREQUENCIES\n\n"
POWER_HEADER = b"********** Evaluating for original power ********\n"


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
            starts = [match.start() for match in re.finditer(re.escape(FREQUENCY_HEADER), log)]
            if len(starts) != 2:
                raise ValueError(f"{seed}: expected two frequency sections")
            original_frequency, generated_frequency = starts
            power_start = log.index(POWER_HEADER, original_frequency, generated_frequency)
            section = log[power_start:generated_frequency]
            if section.count(POWER_HEADER) != log[:original_frequency].count(POWER_HEADER):
                raise ValueError(f"{seed}: expected both power passes to cover the same records")
            print(seed, len(section.splitlines()), len(section),
                  hashlib.sha256(section).hexdigest(), sep="\t")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
