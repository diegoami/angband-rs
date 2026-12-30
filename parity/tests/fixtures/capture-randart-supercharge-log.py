#!/usr/bin/env python3
"""Capture the pinned C supercharge routine and its seeded generation diagnostics."""

import argparse
import hashlib
from pathlib import Path
import re
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
MARKER = re.compile(rb"(?:Supercharging [^\n]*|Adding aggravation)\n")


def capture(build: Path, part: str) -> bytes:
    helper = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helper)["build_probe"]
    if part == "direct":
        upstream = (build / "tree/src/obj-randart.c").read_text()
        start = upstream.index("static void try_supercharge(")
        end = upstream.index("\n}\n", start) + len("\n}")
        fixture = (HERE / "randart-supercharge-log.c").read_text()
        source = fixture.replace("/* PINNED_FUNCTION */", upstream[start:end])
        with build_probe(build, source) as (probe, user):
            return subprocess.check_output([probe, user.parent / "supercharge.log"],
                                           cwd=build / "game", timeout=15)

    source = (HERE / "randart-baseline-log.c").read_text()
    with build_probe(build, source) as (probe, user):
        checkpoints = subprocess.check_output([probe, user, user.parent],
                                              cwd=build / "game", timeout=60, text=True)
        rows = ["seed\tlines\tbytes\tsha256\n"]
        for row in checkpoints.splitlines():
            seed, _checkpoint = row.split("\t")
            log = (user.parent / f"c-{seed}.log").read_bytes()
            section = b"".join(line for line in log.splitlines(keepends=True)
                               if MARKER.fullmatch(line))
            rows.append(f"{seed}\t{len(section.splitlines())}\t{len(section)}\t"
                        f"{hashlib.sha256(section).hexdigest()}\n")
        return "".join(rows).encode()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    parser.add_argument("part", choices=("direct", "generation"))
    args = parser.parse_args()
    sys.stdout.buffer.write(capture(args.build.resolve(), args.part))
