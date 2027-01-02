#!/usr/bin/env python3
"""Capture ordinary monster toughness text and color attributes from pinned C."""

import argparse
from hashlib import sha256
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> str:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    with build_probe(build, HERE.joinpath("monster-lore-toughness.c").read_text()) as (probe, user):
        rows = subprocess.check_output(
            [probe, user], cwd=build / "game", timeout=15, text=True
        ).splitlines()
    if rows[0] != "race\tprofile\ttext_codepoints\tattrs" or len(rows) != 1 + 4 * 623:
        raise ValueError("unexpected stock lore catalogue")
    output = ["race\tprofile\tchars\tsha256"]
    for row in rows[1:]:
        race, profile, wide, colors = row.split("\t")
        text = bytes.fromhex(wide) if wide != "-" else b""
        attrs = bytes.fromhex(colors) if colors != "-" else b""
        if len(text) != len(attrs) * 4:
            raise ValueError(f"attribute count differs for race {race}, profile {profile}")
        output.append(f"{race}\t{profile}\t{len(attrs)}\t{sha256(text + attrs).hexdigest()}")
    return "\n".join(output) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.write(capture(parser.parse_args().build.resolve()))
