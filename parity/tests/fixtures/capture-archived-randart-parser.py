#!/usr/bin/env python3
"""Capture the normal parser for an existing randart file from pinned C."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    with build_probe(build, HERE.joinpath("archived-randart-parser.c").read_text()) as (probe, user):
        missing = subprocess.run([probe, user, "missing"], cwd=build / "game", capture_output=True, timeout=15)
        message = b"Cannot open 'randart.txt'"
        if missing.returncode != 1 or message not in missing.stderr:
            raise RuntimeError(f"missing randart returned {missing.returncode}: {missing.stderr!r}")
        records = [b"missing\t" + message + b"\n"]
        for case, contents in (
            ("loaded", HERE.joinpath("archived-randart-input.txt").read_bytes()),
            ("empty", b""),
        ):
            records.append(subprocess.check_output(
                [probe, user, case], input=contents, cwd=build / "game", timeout=15
            ))
        return b"".join(records)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
