#!/usr/bin/env python3
"""Capture the pinned level generator's profile choice and prompt behavior."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (build / "tree/src/generate.c").read_text()
    definitions = []
    for signature in (
        "static const struct cave_profile *find_cave_profile(",
        "static bool labyrinth_check(",
        "static const struct cave_profile *choose_profile(",
    ):
        start = source.index(signature)
        end = source.index("\n}\n", start) + len("\n}")
        definitions.append(source[start:end])
    fixture = HERE.joinpath("generation-profiles.c").read_text()
    probe_source = fixture.replace("/* PINNED_GENERATION_PROFILES */", "\n\n".join(definitions))
    with build_probe(build, probe_source) as (probe, _user):
        game = build / "game"
        output = subprocess.check_output([probe], cwd=game, timeout=15)
        for scenario in ("missing-town", "missing-classic"):
            failure = subprocess.run([probe, scenario], cwd=game, capture_output=True, timeout=15)
            message = b"Failed to find cave profile!"
            assert failure.returncode == 1 and failure.stderr.rstrip().endswith(message), failure
            output += scenario.encode() + b"\t" + message + b"\n"
        return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
