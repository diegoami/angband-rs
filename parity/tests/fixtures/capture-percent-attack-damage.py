#!/usr/bin/env python3
"""Capture the pinned O-combat damage rolls and message types."""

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
    signatures = (
        'static bool is_debuffed(',
        'static int o_critical_shot(',
        'static int o_critical_melee(',
        'static int o_melee_damage(',
        'static int o_ranged_damage(',
    )
    definitions = []
    for signature in signatures:
        start = source.index(signature)
        end = source.index('\n}\n', start) + len('\n}')
        definitions.append(source[start:end])
    fixture = HERE.joinpath('percent-attack-damage.c').read_text()
    probe_source = fixture.replace('/* PINNED_PERCENT_DAMAGE */', '\n\n'.join(definitions))
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / 'game', timeout=15)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', type=Path, help='CMake build with oracle-test-player-calc-inventory built')
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
