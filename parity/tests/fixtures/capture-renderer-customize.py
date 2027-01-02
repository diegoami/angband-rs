#!/usr/bin/env python3
"""Capture renderer lookup and customization from the pinned renderer."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def section(source: str, start: str, end: str) -> str:
    first = source.index(start)
    return source[first:source.index(end, first) + len(end)]


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / 'frontends/headless/tests/fixtures/capture-player-dump.py'
    build_probe = runpy.run_path(helpers)['build_probe']
    source = (build / 'tree/src/ui-entry-renderers.c').read_text()
    # The probe supplies the renderer table; only the fields it reads are kept.
    state = '''struct renderer_info {
    char *name;
    int *colors;
    int *label_colors;
    wchar_t *symbols;
    int ncolors;
    int nlabcolors;
    int nsym;
};
static int renderer_count = 0;
static struct renderer_info *renderers = 0;
static void convert_chars_to_attrs(const char *colors, int n, int *attr);'''
    colors = source[source.rindex('static void convert_chars_to_attrs('):]
    probe_source = (HERE.joinpath('renderer-customize.c').read_text()
        .replace('/* PINNED_RENDERER_STATE */', state)
        .replace('/* PINNED_RENDERER_LOOKUP */',
                 section(source, 'int ui_entry_renderer_lookup(', '\n}\n'))
        .replace('/* PINNED_RENDERER_CUSTOMIZE */',
                 section(source, 'int ui_entry_renderer_customize(', '\n}\n'))
        .replace('/* PINNED_RENDERER_COLORS */',
                 colors[:colors.index('\n}\n') + len('\n}')]))
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / 'game', timeout=15)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', type=Path, help='CMake build with oracle-test-player-calc-inventory built')
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
