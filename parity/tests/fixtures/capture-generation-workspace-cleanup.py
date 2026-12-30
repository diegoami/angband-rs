#!/usr/bin/env python3
"""Capture release of the pinned dungeon generation workspace."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def definition(build, file, signature):
    source = (build / 'tree/src' / file).read_text()
    start = source.index(signature)
    end = source.index('\n}\n', start) + len('\n}')
    return source[start:end]


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / 'frontends/headless/tests/fixtures/capture-player-dump.py'
    build_probe = runpy.run_path(helpers)['build_probe']
    functions = [
        '#define mem_free observed_free',
        '#define cave_connectors_free observe_connector_cleanup',
        definition(build, 'cave.c', 'void cave_connectors_free('),
        definition(build, 'generate.c', 'static void cleanup_dun_data('),
        '#undef cave_connectors_free',
        '#undef mem_free',
    ]
    fixture = HERE.joinpath('generation-workspace-cleanup.c').read_text()
    probe_source = fixture.replace('/* PINNED_GENERATION_CLEANUP */', '\n\n'.join(functions))
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / 'game', timeout=15)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', type=Path, help='CMake build with oracle-test-player-calc-inventory built')
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
