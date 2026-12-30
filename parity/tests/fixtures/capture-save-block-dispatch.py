#!/usr/bin/env python3
"""Capture dispatch and diagnostics for the pinned save-block reader."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / 'frontends/headless/tests/fixtures/capture-player-dump.py'
    build_probe = runpy.run_path(helpers)['build_probe']
    definitions = []
    source = (build / 'tree/src/savefile.c').read_text()
    for start, end in (
        ('static const uint8_t savefile_magic', '/**'),
        ('static uint8_t *buffer;', '/**'),
        ('static bool check_header(', '/**\n * Skip a block'),
        ('static bool try_load(', '/* XXX this isn\'t nice'),
    ):
        begin = source.index(start)
        definitions.append(source[begin:source.index(end, begin + len(start))])
    fixture = HERE.joinpath('save-block-dispatch.c').read_text()
    probe_source = fixture.replace('/* PINNED_SAVE_DISPATCH */', '\n\n'.join(definitions))
    helpers = runpy.run_path(HERE / 'capture-save-description.py')
    block = helpers['block']
    magic = helpers['MAGIC']
    first = block(b'data', b'abc')
    second = block(b'data', b'defg', 2)
    empty = block(b'data', b'', 2)
    rejected = block(b'reject', b'lmnop')
    cases = {
        'magic-only': magic,
        'wrong-magic': b'SaveXXXX',
        'old-and-new': magic + first + second + empty,
        'case-sensitive': magic + block(b'DATA', b'abc'),
        'wrong-version': magic + block(b'data', b'abc', 3),
        'unknown-after-success': magic + second + block(b'other', b'a') + first,
        'short-header': magic + first + second[:11],
        'short-payload': magic + first + second[:-2],
        'decoder-rejected': magic + first + rejected + second,
    }
    with build_probe(build, probe_source) as (probe, user):
        paths = [user / name for name in cases]
        for path, data in zip(paths, cases.values(), strict=True):
            path.write_bytes(data)
        output = subprocess.check_output([probe, *paths], cwd=build / 'game', timeout=15)
    rows = ['case\tinput\ttrace']
    for (name, data), trace in zip(cases.items(), output.decode().splitlines(), strict=True):
        rows.append(f'{name}\t{data.hex()}\t{trace}')
    return ('\n'.join(rows) + '\n').encode()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', type=Path, help='CMake build with oracle-test-player-calc-inventory built')
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
