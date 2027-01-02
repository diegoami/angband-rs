#!/usr/bin/env python3
"""Capture the floor effects of projections from the pinned C."""

import argparse
from pathlib import Path
import re
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
VIEW, SEEN, BLIND, LIT = 1, 2, 4, 8


def features(build: Path) -> dict:
    source = (build / 'tree/src/list-terrain.h').read_text()
    names = re.findall(r'^FEAT\((\w+)\)', source, re.MULTILINE)
    return {name: index for index, name in enumerate(names)}


def cases(feat: dict):
    """(type, feature, trap, object, damage, seed, depth, flags)"""
    seen = VIEW | SEEN
    for flags in (0, seen, seen | BLIND):
        yield 'LIGHT_WEAK', feat['FLOOR'], 0, 0, 0, 1, 1, flags
    yield 'LIGHT', feat['FLOOR'], 0, 0, 30, 1, 1, seen
    for depth, flags in ((1, LIT), (1, seen | LIT), (0, seen | LIT), (1, seen | BLIND | LIT)):
        yield 'DARK_WEAK', feat['FLOOR'], 0, 0, 0, 1, depth, flags
    yield 'DARK', feat['FLOOR'], 0, 0, 30, 1, 1, seen | LIT
    for name in ('FLOOR', 'PERM', 'GRANITE', 'MAGMA', 'QUARTZ', 'MAGMA_K',
                 'QUARTZ_K', 'CLOSED', 'SECRET', 'RUBBLE', 'PASS_RUBBLE'):
        yield 'KILL_WALL', feat[name], 0, 0, 0, 1, 1, seen
    for name in ('GRANITE', 'MAGMA_K', 'CLOSED', 'RUBBLE'):
        yield 'KILL_WALL', feat[name], 0, 0, 0, 1, 0, 0
    for seed in range(2, 42):
        yield 'KILL_WALL', feat['RUBBLE'], 0, 0, 0, seed, 5, seen
    for name in ('CLOSED', 'SECRET', 'OPEN', 'FLOOR'):
        yield 'KILL_DOOR', feat[name], 0, 0, 0, 1, 1, seen
    yield 'KILL_DOOR', feat['CLOSED'], 0, 0, 0, 1, 0, 0
    for name in ('SECRET', 'CLOSED', 'FLOOR'):
        for flags in (0, seen):
            yield 'KILL_TRAP', feat[name], 0, 0, 0, 1, 1, flags
    for flags in (0, seen):
        yield 'KILL_TRAP', feat['FLOOR'], 2, 0, 0, 1, 1, flags
        yield 'KILL_TRAP', feat['FLOOR'], 3, 0, 0, 1, 1, flags
        yield 'KILL_TRAP', feat['CLOSED'], 4, 0, 0, 1, 1, flags
    yield 'KILL_TRAP', feat['CLOSED'], 4, 0, 0, 1, 1, VIEW
    for name, obj in (('FLOOR', 0), ('FLOOR', 1), ('RUBBLE', 0)):
        yield 'MAKE_DOOR', feat[name], 0, obj, 0, 1, 1, seen
    for seed in range(1, 13):
        yield 'MAKE_TRAP', feat['FLOOR'], 0, 0, 0, seed, 5, seen
    yield 'MAKE_TRAP', feat['GRANITE'], 0, 0, 0, 1, 5, seen
    yield 'MAKE_TRAP', feat['FLOOR'], 2, 0, 0, 1, 5, seen
    for name in ('ACID', 'ELEC', 'POIS', 'SOUND', 'SHARD', 'NEXUS', 'NETHER',
                 'CHAOS', 'DISEN', 'WATER', 'GRAVITY', 'INERTIA', 'FORCE',
                 'TIME', 'METEOR', 'MISSILE', 'MANA', 'HOLY_ORB', 'ARROW'):
        yield name, feat['FLOOR'], 0, 0, 30, 1, 1, seen
    yield 'ACID', feat['FLOOR'], 0, 0, 30, 1, 1, seen | BLIND
    for name in ('AWAY_ALL', 'MON_CLONE', 'MON_CRUSH', 'SLEEP_ALL'):
        yield name, feat['FLOOR'], 0, 0, 30, 1, 1, seen
    yield 'FIRE', feat['FLOOR'], 1, 0, 30, 1, 1, seen
    for seed in range(1, 5):
        yield 'FIRE', feat['FLOOR'], 0, seed % 2, 10000, seed, 1, seen
        yield 'PLASMA', feat['FLOOR'], 0, seed % 2, 10000, seed, seed % 2, 0
    yield 'FIRE', feat['GRANITE'], 0, 0, 10000, 1, 1, seen
    for name in ('COLD', 'ICE'):
        yield name, feat['LAVA'], 0, 0, 30, 1, 1, seen
        for seed in range(1, 9):
            yield name, feat['LAVA'], 0, 0, 10000, seed, seed % 2, seen


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / 'frontends/headless/tests/fixtures/capture-player-dump.py'
    build_probe = runpy.run_path(helpers)['build_probe']
    probe_source = HERE.joinpath('project-feat.c').read_text()
    with build_probe(build, probe_source) as (probe, user):
        rows = [
            subprocess.check_output([probe, user, *map(str, case)], cwd=build / 'game', timeout=15)
            for case in cases(features(build))
        ]
    return b''.join(rows)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', type=Path, help='CMake build with oracle-test-player-calc-inventory built')
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
