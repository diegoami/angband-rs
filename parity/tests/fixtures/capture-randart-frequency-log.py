#!/usr/bin/env python3
"""Capture the two complete frequency analyses from the pinned C randart log."""

import argparse
import hashlib
from pathlib import Path
import re
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
HEADER = b"\n****** BEGINNING GENERATION OF FREQUENCIES\n\n"
CUMULATIVE = re.compile(rb"(?m)^(?:Cumulative frequency of [^\n]* is: -?[0-9]+\n)+")


def capture(build: Path) -> None:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = HERE.joinpath("randart-baseline-log.c").read_text()
    with build_probe(build, source) as (probe, user):
        checkpoints = subprocess.check_output(
            [probe, user, user.parent], cwd=build / "game", timeout=60, text=True,
        )
        print("seed\tphase\tlines\tbytes\tsha256")
        for row in checkpoints.splitlines():
            seed, _ = row.split("\t")
            log = (user.parent / f"c-{seed}.log").read_bytes()
            starts = [match.start() for match in re.finditer(re.escape(HEADER), log)]
            if len(starts) != 2:
                raise ValueError(f"{seed}: expected two frequency sections")
            for phase, start in zip(("original", "generated"), starts, strict=True):
                table = CUMULATIVE.search(log, start)
                if table is None:
                    raise ValueError(f"{seed}: missing cumulative type table for {phase}")
                section = log[start:table.end()]
                print(seed, phase, len(section.splitlines()), len(section),
                      hashlib.sha256(section).hexdigest(), sep="\t")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
