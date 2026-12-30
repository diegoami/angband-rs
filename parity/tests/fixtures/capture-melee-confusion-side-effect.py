#!/usr/bin/env python3
"""Capture the pinned melee confusion side effect."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / 'frontends/headless/tests/fixtures/capture-player-dump.py'
    build_probe = runpy.run_path(helpers)['build_probe']
    source = (build / 'tree/src/player-attack.c').read_text()
    start = source.index('static void blow_side_effects(')
    end = source.index('\n}\n', start) + len('\n}')
    fixture = HERE.joinpath('melee-confusion-side-effect.c').read_text()
    probe_source = fixture.replace('/* PINNED_BLOW_SIDE_EFFECTS */', source[start:end])
    with build_probe(build, probe_source) as (probe, user):
        return subprocess.check_output([probe, user], cwd=build / 'game', timeout=15)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', type=Path, help='CMake build with oracle-test-player-calc-inventory built')
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
