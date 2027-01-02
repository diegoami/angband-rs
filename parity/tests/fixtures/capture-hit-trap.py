#!/usr/bin/env python3
"""Capture trap activation, for every trap kind, from the pinned C."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / 'frontends/headless/tests/fixtures/capture-player-dump.py'
    build_probe = runpy.run_path(helpers)['build_probe']
    probe_source = HERE.joinpath('hit-trap.c').read_text()
    with build_probe(build, probe_source) as (probe, user):
        rows = [
            subprocess.check_output(
                [probe, user, str(kind), str(case)], cwd=build / 'game', timeout=30)
            for kind in range(1, 40)
            for case in range(1, 6)
        ]
    return b''.join(rows)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', type=Path, help='CMake build with oracle-test-player-calc-inventory built')
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
