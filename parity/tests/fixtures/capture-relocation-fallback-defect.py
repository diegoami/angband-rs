#!/usr/bin/env python3
"""Capture the pinned level relocation fallback with a one-second case limit."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    upstream = (build / "tree/src/generate.c").read_text()
    start = upstream.index("static void sanitize_player_loc(struct chunk *c, struct player *p)\n{")
    end = upstream.index("\n}\n", start) + len("\n}")
    fixture = HERE.joinpath("relocation-fallback-defect.c").read_text()
    source = fixture.replace("/* PINNED_RELOCATION_FALLBACK */", upstream[start:end])
    rows = [b"seed\tfallback_x\tfallback_y\toutcome\tplayer_x\tplayer_y\n"]
    with build_probe(build, source) as (probe, _user):
        for seed in (0, 1, 2, 4):
            args = [probe, str(seed)]
            try:
                rows.append(subprocess.check_output(args, cwd=build / "game", timeout=1))
            except subprocess.TimeoutExpired as failure:
                prefix = failure.output or b""
                if not prefix.startswith(f"{seed}\t".encode()) or not prefix.endswith(b"\t"):
                    raise RuntimeError(f"probe did not print the fallback for seed {seed}") from failure
                rows.append(prefix + b"timeout\t-\t-\n")
    return b"".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
