#!/usr/bin/env python3
"""Capture ordinary and spoiler item information from pinned C."""

import argparse
import json
from pathlib import Path
import runpy
import subprocess


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    with build_probe(build, HERE.joinpath("item-info-wording.c").read_text()) as (probe, user):
        output = user.parent / "item-info-wording.txt"
        subprocess.run([probe, user, output], cwd=build / "game", check=True, timeout=60)
        return output.read_bytes()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    output = capture(parser.parse_args().build.resolve()).decode("utf-8")
    print(json.dumps(output.splitlines(keepends=True), ensure_ascii=False, indent=2))
