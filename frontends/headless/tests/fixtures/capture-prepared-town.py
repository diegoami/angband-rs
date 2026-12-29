#!/usr/bin/env python3
"""Capture the first pinned C town at the end of level preparation."""

import argparse
import hashlib
from pathlib import Path
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
PROFILES = ((1, 0, 0), (17, 0, 0), (101, 2, 4), (2026, 8, 2), (65535, 10, 8))


def fields(record: bytes) -> list[str]:
    return record.rstrip(b"\n").decode("ascii").split("\t")[1:]


def capture(build: Path) -> str:
    build_probe = runpy.run_path(HERE / "capture-player-dump.py")["build_probe"]
    header = "seed\trace\tclass\tmap_sha256\tstate_fields\tconnector_fields\tnext_rng"
    rows = [header]
    with build_probe(build, HERE.joinpath("prepared-town.c").read_text()) as (probe, user):
        for profile in PROFILES:
            args = [probe, user, *map(str, profile)]
            records = subprocess.check_output(args, cwd=build / "game", timeout=15).splitlines(keepends=True)
            tiles = [row for row in records if row.startswith(b"tile\t")]
            states = [row for row in records if row.startswith(b"state\t")]
            joins = [row for row in records if row.startswith(b"join\t")]
            random = [row for row in records if row.startswith(b"rng\t")]
            if len(tiles) != 2904 or len(states) != 1 or len(random) != 1 or not joins:
                raise ValueError(f"unexpected prepared town framing for {profile}")
            rows.append("\t".join([
                *map(str, profile),
                hashlib.sha256(b"".join(tiles)).hexdigest(),
                ",".join(fields(states[0])),
                ";".join(",".join(fields(join)) for join in joins),
                fields(random[0])[0],
            ]))
    return "\n".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    print(capture(parser.parse_args().build.resolve()))
