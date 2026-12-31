#!/usr/bin/env python3
"""Capture ordered design, retry and optional base-item diagnostics from pinned C."""

import argparse
import hashlib
from pathlib import Path
import re
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
FREQUENCY_HEADER = b"\n****** BEGINNING GENERATION OF FREQUENCIES\n\n"
POWER_HEADER = b"********** Evaluating for original power ********\n"
DESIGN_START = b">>>>>>>>>>>>>>>>>>>>>>>>>> CREATING NEW ARTIFACT\n"
DESIGN_END = b"<<<<<<<<<<<<<<<<<<<<<<<<<< ARTIFACT COMPLETED\n"
MARKERS = re.compile(
    rb"(?:" + re.escape(DESIGN_START.rstrip(b"\n")) + rb"|"
    rb"Artifact \d+: power = -?\d+|--- Too powerful!  Rolling back\.|"
    rb"Power too high!|Warning! Couldn't get appropriate power level on base item\.|"
    rb"--- Supercharge is too powerful! Rolling back\.|"
    rb"Warning!  Couldn't get appropriate power level on artifact\.|"
    rb"New depths are min \d+, max \d+|Power-based alloc_prob is \d+|"
    + re.escape(DESIGN_END.rstrip(b"\n")) + rb"|Number of tries for artifact \d+ was: \d+)\n"
)

BASE_PREP = re.compile(
    rb"(?:Creating [^\n]*|Assigned basic stats, to_hit: -?\d+, to_dam: -?\d+|"
    rb"Assigned basic stats, AC bonus: -?\d+)\n"
)


def capture(build: Path, base_prep: bool) -> None:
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
            start = log.index(DESIGN_START, starts[0], starts[1])
            end = log.index(POWER_HEADER, start, starts[1])
            design = log[start:end]
            selected = b"".join(line for line in design.splitlines(keepends=True)
                                if MARKERS.fullmatch(line) or
                                (base_prep and BASE_PREP.fullmatch(line)))
            if selected.count(DESIGN_START) != design.count(DESIGN_START):
                raise ValueError(f"{seed}: missing design start markers")
            if selected.count(DESIGN_END) != design.count(DESIGN_END):
                raise ValueError(f"{seed}: missing design completion markers")
            print(seed, len(selected.splitlines()), len(selected),
                  hashlib.sha256(selected).hexdigest(), sep="\t")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    parser.add_argument("--base-prep", action="store_true", help="Include selected kinds and initial bonuses")
    args = parser.parse_args()
    capture(args.build.resolve(), args.base_prep)
