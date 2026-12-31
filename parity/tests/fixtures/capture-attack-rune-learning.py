#!/usr/bin/env python3
"""Capture combat rune discoveries and remembered bonuses through pinned C."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
CASES = (
    ("listed-missile", "listed", "-", "-", "ammo:4:-5:-"),
    ("equipped-launcher", "launcher", "-", "-", "bow:-2:6:i"),
    ("detached-missile", "detached", "-", "-", "detached:0:0:ei"),
    ("already-known-missile", "detached", "hd", "-", "detached:6:5:e"),
    ("missile-damage-first", "listed", "-", "-", "ammo:0:5:ei"),
    ("ranged-skips-weapon-launcher", "ranged", "-", "-", "weapon:7:2:e;bow:5:3:i"),
    ("ranged-standard-armor", "ranged", "-", "-", "-"),
    ("ranged-curse-order", "ranged", "-", "-", "body:-2:0:ie;back:0:0:a"),
    ("ranged-known", "ranged", "h", "-", "body:-2:0:ei"),
    ("ranged-shape", "ranged", "-", "bear", "-"),
    ("ranged-damage-only-shape", "ranged", "-", "bat", "-"),
    ("ranged-damage-bonus-only", "ranged", "-", "-", "body:-2:8:-"),
    ("melee-weapon", "melee", "-", "-", "weapon:6:-7:ie;back:0:0:a"),
    ("melee-skips-launcher", "melee", "-", "-", "bow:6:9:ei"),
    ("melee-bonuses-across-slots", "melee", "-", "-", "weapon:5:0:-;body:-2:0:e;back:0:0:a"),
    ("melee-damage-known", "melee", "d", "-", "body:-2:0:ea;back:0:0:i"),
    ("melee-curse-already-known", "melee", "e", "-", "body:-2:0:ei"),
    ("melee-already-known", "melee", "hd", "-", "weapon:6:8:ei"),
    ("melee-shape", "melee", "-", "bear", "-"),
    ("melee-damage-only-shape", "melee", "-", "bat", "-"),
)


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = HERE.joinpath("attack-rune-learning.c").read_text()
    header = ("case\tattack\tknown\tshape\tsetup\tlearned\tweapon\tbow\tbody\tback\tammo\tdetached\t"
              "update\tredraw\tnotice\tnext_rng\tmessages\n")
    outputs = [header.encode()]
    with build_probe(build, source) as (probe, user):
        for case in CASES:
            output = subprocess.check_output(
                [probe, user, *case[1:]], cwd=build / "game", timeout=15
            )
            outputs.extend(("\t".join(case).encode(), output))
    return b"".join(outputs)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="pinned CMake build with oracle-test-player-calc-inventory")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
