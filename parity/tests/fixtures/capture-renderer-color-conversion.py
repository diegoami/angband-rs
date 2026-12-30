#!/usr/bin/env python3
"""Capture palette character conversion from the pinned renderer."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / 'frontends/headless/tests/fixtures/capture-player-dump.py'
    build_probe = runpy.run_path(helpers)['build_probe']
    source = (build / 'tree/src/ui-entry-renderers.c').read_text()
    start = source.rindex('static void convert_chars_to_attrs(')
    end = source.index('\n}\n', start) + len('\n}')
    fixture = HERE.joinpath('renderer-color-conversion.c').read_text()
    probe_source = fixture.replace('/* PINNED_RENDERER_COLORS */', source[start:end])
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / 'game', timeout=15)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', type=Path, help='CMake build with oracle-test-player-calc-inventory built')
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
