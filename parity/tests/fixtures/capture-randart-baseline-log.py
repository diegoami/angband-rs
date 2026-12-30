#!/usr/bin/env python3
"""Capture the initial, complete power baseline from pinned C randart logs."""

import argparse
import hashlib
from pathlib import Path
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
FIRST_BASELINE = b"********** Evaluating for original power ********\n"
FREQUENCIES = b"\n****** BEGINNING GENERATION OF FREQUENCIES\n"


def capture(build: Path) -> None:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    with build_probe(build, HERE.joinpath("randart-baseline-log.c").read_text()) as (probe, user):
        checkpoints = subprocess.check_output(
            [probe, user, user.parent], cwd=build / "game", timeout=60, text=True
        )
        print("seed\tlines\tbytes\tsha256\tquick_checkpoint")
        for row in checkpoints.splitlines():
            seed, quick = row.split("\t")
            output = (user.parent / f"c-{seed}.log").read_bytes()
            baseline, marker, _ = output.partition(FREQUENCIES)
            if not marker or not baseline.startswith(FIRST_BASELINE):
                raise ValueError(f"missing baseline boundary for seed {seed}")
            lines = len(baseline.splitlines())
            digest = hashlib.sha256(baseline).hexdigest()
            print(f"{seed}\t{lines}\t{len(baseline)}\t{digest}\t{quick}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
