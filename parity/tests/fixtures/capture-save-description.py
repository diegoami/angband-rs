#!/usr/bin/env python3
"""Capture the normal saved-game preview against synthetic savefiles."""

import argparse
from pathlib import Path
import runpy
import struct
import subprocess
import sys


HERE = Path(__file__).resolve().parent
MAGIC = b"SaveVNLA"


def block(name: bytes, data: bytes, version: int = 1) -> bytes:
    header = struct.pack("<16sIII", name, version, len(data), 0)
    return header + data + bytes(-len(data) % 4)


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    preview = block(b"description", b"First preview\0")
    cases = {
        "missing-file": None,
        "short-magic": b"Save",
        "invalid-magic": b"SaveXXXX",
        "magic-only": MAGIC,
        "only-other-block": MAGIC + block(b"other", b"xyz"),
        "first-block": MAGIC + preview,
        "after-odd-block": MAGIC + block(b"other", b"xyz") + preview,
        "first-description-wins": MAGIC + preview + block(b"description", b"Second\0"),
        "description-version": MAGIC + block(b"description", b"Version five\0", version=5),
        "description-limit": MAGIC + block(b"description", b"q" * 140 + b"\0"),
        "description-empty": MAGIC + block(b"description", b"\0"),
        "partial-header": MAGIC + preview[:12],
        "partial-payload": MAGIC + preview[:-3],
    }
    with build_probe(build, HERE.joinpath("save-description.c").read_text()) as (probe, user):
        paths = [Path(user) / name for name in cases]
        for path, data in zip(paths, cases.values(), strict=True):
            if data is not None:
                path.write_bytes(data)
        captured = subprocess.check_output([probe, *paths], cwd=build / "game", timeout=15)
    rows = ["case\tinput\tpreview"]
    for (name, data), description in zip(cases.items(), captured.decode("ascii").splitlines(), strict=True):
        encoded = "missing" if data is None else data.hex()
        rows.append(f"{name}\t{encoded}\t{description}")
    return ("\n".join(rows) + "\n").encode("ascii")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
