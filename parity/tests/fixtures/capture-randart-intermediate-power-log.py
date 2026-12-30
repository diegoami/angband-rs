#!/usr/bin/env python3
"""Capture the ordered intermediate power evaluations from pinned C."""

import argparse
import hashlib
from pathlib import Path
import re
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
DESIGN_START = b">>>>>>>>>>>>>>>>>>>>>>>>>> CREATING NEW ARTIFACT\n"
POWER_HEADER = b"********** Evaluating for original power ********\n"
EVALUATION = re.compile(
    rb"^\*{10} Evaluating (for base item power|result of supercharge|artifact attempt) \*{8}\n",
    re.M,
)
END = re.compile(rb"^FINAL POWER IS -?\d+\n", re.M)
BASE_POWER = re.compile(rb"Base item power -?\d+\n")
SCOPED = re.compile(
    rb"(?:" + re.escape(DESIGN_START.rstrip(b"\n")) + rb"|"
    rb"Artifact \d+: power = -?\d+|--- Too powerful!  Rolling back\.|"
    rb"Creating [^\n]*|Assigned basic stats, to_hit: -?\d+, to_dam: -?\d+|"
    rb"Assigned basic stats, AC bonus: -?\d+|"
    rb"Power too high!|Warning! Couldn't get appropriate power level on base item\.|"
    rb"--- Supercharge is too powerful! Rolling back\.|"
    rb"Warning!  Couldn't get appropriate power level on artifact\.|"
    rb"New depths are min \d+, max \d+|Power-based alloc_prob is \d+|"
    rb"<<<<<<<<<<<<<<<<<<<<<<<<<< ARTIFACT COMPLETED|"
    rb"Number of tries for artifact \d+ was: \d+)\n"
)


def selected(section: bytes) -> tuple[bytes, int]:
    cursor = 0
    parts = []
    evaluations = list(EVALUATION.finditer(section))
    for index, header in enumerate(evaluations):
        parts.extend(line for line in section[cursor:header.start()].splitlines(keepends=True)
                     if SCOPED.fullmatch(line))
        next_start = evaluations[index + 1].start() if index + 1 < len(evaluations) else len(section)
        last_power = list(END.finditer(section, header.end(), next_start))[-1]
        cursor = last_power.end()
        if header[1] == b"for base item power":
            base = BASE_POWER.match(section, cursor, next_start)
            if base is None:
                raise ValueError(f"missing base item power after byte {cursor}")
            cursor = base.end()
        parts.append(section[header.start():cursor])
    parts.extend(line for line in section[cursor:].splitlines(keepends=True) if SCOPED.fullmatch(line))
    return b"".join(parts), len(evaluations)


def capture(build: Path) -> None:
    helper = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helper)["build_probe"]
    source = (HERE / "randart-baseline-log.c").read_text()
    with build_probe(build, source) as (probe, user):
        checkpoints = subprocess.check_output([probe, user, user.parent],
                                              cwd=build / "game", timeout=60, text=True)
        print("seed\tevaluations\tlines\tbytes\tsha256")
        for row in checkpoints.splitlines():
            seed, _checkpoint = row.split("\t")
            log = (user.parent / f"c-{seed}.log").read_bytes()
            start = log.index(DESIGN_START)
            end = log.index(POWER_HEADER, start)
            section, count = selected(log[start:end])
            print(seed, count, section.count(b"\n"), len(section),
                  hashlib.sha256(section).hexdigest(), sep="\t")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
