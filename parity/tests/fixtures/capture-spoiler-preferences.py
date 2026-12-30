#!/usr/bin/env python3
"""Verify stock preference exports and capture changed glyph file digests from pinned C."""

import argparse
import hashlib
import json
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def capture(build: Path) -> str:
    helpers = ROOT / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = HERE.joinpath("spoiler-preferences.c").read_text()
    commands = HERE / "spoiler-preference-overrides.prf"
    cases = json.loads((ROOT / "parity/reference/spoilers/vec-spoilers.json").read_text())["cases"]
    rows = ["output\tbytes\tsha256\n"]
    with build_probe(build, source) as (probe, user):
        subprocess.run([probe, user, commands], cwd=build / "game", check=True, timeout=30)
        for case in cases[3:5]:
            stock, = user.rglob(case["output"])
            stock_bytes = stock.read_bytes()
            if (len(stock_bytes), hashlib.sha256(stock_bytes).hexdigest()) != (
                case["bytes"], case["sha256"]
            ):
                raise ValueError(f"the stock C {stock.name} differs from the committed vector")
            changed, = user.rglob(f"changed-{stock.name}")
            changed_bytes = changed.read_bytes()
            if changed_bytes == stock_bytes:
                raise ValueError(f"the visual preferences did not change {stock.name}")
            rows.append(f"{changed.name}\t{len(changed_bytes)}\t{hashlib.sha256(changed_bytes).hexdigest()}\n")
    return "".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="pinned CMake build with oracle-test-player-calc-inventory")
    sys.stdout.write(capture(parser.parse_args().build.resolve()))
