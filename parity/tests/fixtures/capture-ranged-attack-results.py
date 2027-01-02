#!/usr/bin/env python3
"""Capture the pinned shot and throw result callbacks on loaded game data."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
PERCENT, FLOOR, THROW, FLASK, NO_EXPLOSION, UNSEEN, CAMOUFLAGE, LOW_HIT = (
    1 << bit for bit in range(8)
)
CRITICAL, NO_MODIFIERS, FIRE_HOUND, KNOWN, PLAIN, DEBUFF, SLAY_MISSILE = (
    1 << bit for bit in range(8, 15)
)
CASES = (
    ("shot-standard-gear", 0, 5),
    ("shot-standard-floor", FLOOR, 13),
    ("shot-percent-gear", PERCENT, 21),
    ("shot-percent-floor", PERCENT | FLOOR, 5),
    ("shot-standard-minimum-chance-hit", LOW_HIT, 5),
    ("shot-percent-floor-minimum-chance-hit", PERCENT | FLOOR | LOW_HIT, 5),
    ("shot-standard-miss", LOW_HIT, 13),
    ("shot-percent-floor-miss", PERCENT | FLOOR | LOW_HIT, 13),
    ("shot-unseen-miss", UNSEEN, 13),
    ("shot-unseen-hit", UNSEEN, 5),
    ("shot-percent-camouflaged", PERCENT | CAMOUFLAGE, 5),
    ("shot-standard-critical", CRITICAL | DEBUFF, 13),
    ("shot-percent-critical", PERCENT | CRITICAL | DEBUFF, 21),
    ("shot-known-runes", FLOOR | KNOWN, 13),
    ("shot-fire-immune-unknown", FIRE_HOUND, 5),
    ("shot-fire-immune-known", FIRE_HOUND | KNOWN, 5),
    ("shot-slay-selects-verb", SLAY_MISSILE | FLOOR, 13),
    ("throw-standard-gear", THROW, 13),
    ("throw-percent-floor", THROW | PERCENT | FLOOR, 13),
    ("throw-standard-floor-minimum-chance-hit", THROW | FLOOR | LOW_HIT, 5),
    ("throw-percent-gear-minimum-chance-hit", THROW | PERCENT | LOW_HIT, 5),
    ("throw-standard-floor-miss", THROW | FLOOR | LOW_HIT, 13),
    ("throw-percent-gear-miss", THROW | PERCENT | LOW_HIT, 13),
    ("throw-unseen-hit", THROW | UNSEEN, 5),
    ("throw-slay-selects-verb", THROW | PERCENT | SLAY_MISSILE, 13),
    ("throw-standard-critical", THROW | CRITICAL | DEBUFF, 13),
    ("throw-percent-critical", THROW | PERCENT | CRITICAL | DEBUFF, 21),
    ("throw-percent-plain", THROW | PLAIN | PERCENT | NO_MODIFIERS, 13),
    ("throw-standard-flask", THROW | FLOOR | FLASK | NO_MODIFIERS, 13),
    ("throw-standard-flask-control", THROW | FLOOR | FLASK | NO_MODIFIERS | NO_EXPLOSION, 13),
    ("throw-percent-flask", THROW | PERCENT | FLASK | NO_MODIFIERS, 13),
    ("throw-percent-flask-control", THROW | PERCENT | FLASK | NO_MODIFIERS | NO_EXPLOSION, 13),
)


def capture(build: Path) -> bytes:
    helper = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helper)["build_probe"]
    source = (HERE / "ranged-attack-results.c").read_text()
    outputs = [
        b"case\tprofile\tseed\tresult\tplayer\tlauncher\tmissile\tlore\tredraw\t"
        b"notice\tupdate\tnext_rng\tmessages\tevents\n"
    ]
    with build_probe(build, source) as (probe, user):
        for name, profile, seed in CASES:
            row = subprocess.check_output(
                [probe, user, str(profile), str(seed)], cwd=build / "game", timeout=15
            )
            outputs.extend((f"{name}\t{profile}\t{seed}\t".encode(), row))
    return b"".join(outputs)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
