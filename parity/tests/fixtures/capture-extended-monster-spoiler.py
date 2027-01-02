#!/usr/bin/env python3
"""Capture the pinned C extended monster spoiler and print byte digests."""

import argparse
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


RECORD_HEADER = re.compile(rb"(?m)^[^\n]+\n=== Num:(\d+)  Lev:")


def capture(binary: Path) -> bytes:
    with tempfile.TemporaryDirectory(prefix="extended-monster-spoiler-") as temp:
        work = Path(temp)
        paths = []
        for name in ("user", "archive", "save", "panic", "scores"):
            directory = work / name
            directory.mkdir()
            paths.append(f"-d{name}={directory}")
        result = subprocess.run(
            [binary, "-mspoil", *paths, "--", "-M", "monsters.txt"],
            cwd=binary.parent, env={**os.environ, "LC_ALL": "C.UTF-8"},
            capture_output=True, timeout=30,
        )
        if result.returncode:
            detail = (result.stdout + result.stderr).decode("utf-8", errors="replace").strip()
            raise ValueError(f"spoiler exited with status {result.returncode}: {detail}")
        return (work / "user" / "monsters.txt").read_bytes()


def manifest(contents: bytes) -> str:
    contents.decode("utf-8")
    if not contents.startswith(b"Monster Spoilers for ") or not contents.endswith(b"\n"):
        raise ValueError("unexpected extended monster spoiler framing")
    headers = list(RECORD_HEADER.finditer(contents))
    race_ids = [int(header[1]) for header in headers]
    if len(race_ids) != 623 or len(set(race_ids)) != len(race_ids) or 0 in race_ids:
        raise ValueError("expected 623 distinct, nonzero monster race IDs")

    records = [("file", "", contents), ("preamble", "", contents[:headers[0].start()])]
    ends = [header.start() for header in headers[1:]] + [len(contents)]
    records.extend(
        ("race", str(race_id), contents[header.start():end])
        for race_id, header, end in zip(race_ids, headers, ends)
    )
    lines = ["record\trace_id\tbytes\tsha256"]
    for kind, race_id, data in records:
        lines.append(f"{kind}\t{race_id}\t{len(data)}\t{hashlib.sha256(data).hexdigest()}")
    return "\n".join(lines) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("oracle", type=Path, help="pinned C Angband binary built with USE_SPOIL")
    args = parser.parse_args()
    try:
        sys.stdout.write(manifest(capture(args.oracle.resolve())))
    except (OSError, ValueError, subprocess.TimeoutExpired) as error:
        parser.exit(1, f"{parser.prog}: {error}\n")


if __name__ == "__main__":
    main()
