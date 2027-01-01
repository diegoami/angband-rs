#!/usr/bin/env python3
"""Capture projections onto the player from the pinned C."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
# The projection list's order: 25 elements, then LIGHT_WEAK and DARK_WEAK.
ELEMENTS = range(27)
FORCE = 17
NEXUS = 9
TIME = 18


def cases():
    for typ in ELEMENTS:
        # FORCE thrusts the player, which is ported with the monster effects.
        if typ == FORCE:
            continue
        seeds = range(1, 13) if typ in (NEXUS, TIME) else (1, 2, 3)
        for seed in seeds:
            for variant in (0, 2):
                yield typ, variant, seed
        for variant in (1, 3, 4):
            yield typ, variant, 1
    for variant in range(5, 12):
        for typ in (0, 2):
            yield typ, variant, 1


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / 'frontends/headless/tests/fixtures/capture-player-dump.py'
    build_probe = runpy.run_path(helpers)['build_probe']
    probe_source = HERE.joinpath('project-player.c').read_text()
    with build_probe(build, probe_source) as (probe, user):
        rows = [
            subprocess.check_output([probe, user, *map(str, case)], cwd=build / 'game', timeout=15)
            for case in cases()
        ]
    return b''.join(rows)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', type=Path, help='CMake build with oracle-test-player-calc-inventory built')
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
