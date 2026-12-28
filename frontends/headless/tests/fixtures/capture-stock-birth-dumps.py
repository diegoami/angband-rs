#!/usr/bin/env python3
"""Capture complete stock C player dumps immediately after birth acceptance."""

import argparse
import hashlib
import json
from pathlib import Path
import runpy
import subprocess


FIXTURE = Path(__file__).resolve().with_name("stock-birth-dump.c")
SEEDS = (1, 17, 101, 2026, 65535)


def capture(build: Path) -> None:
    helpers = runpy.run_path(FIXTURE.with_name("capture-player-dump.py"))
    source = FIXTURE.read_text() + "\n" + helpers["oracle_writer"]()
    rows = []
    with helpers["build_probe"](build, source) as (executable, user):
        output = user.parent / "player.jsonl"
        for seed in SEEDS:
            for race in range(11):
                for cls in range(9):
                    subprocess.run([executable, user, output, str(seed), str(race), str(cls)],
                                   cwd=build / "game", check=True, timeout=15)
                    content = output.read_bytes()
                    records = [json.loads(row) for row in content.splitlines()]
                    if (records[0] != {"record": "player", "field": "grid", "y": 0, "x": 0}
                            or {"record": "player", "field": "lev", "value": 1} not in records):
                        raise ValueError(f"incorrect birth snapshot for {seed}/{race}/{cls}")
                    rows.append((seed, race, cls, len(records), hashlib.sha256(content).hexdigest()))
    print("seed\trace\tclass\trows\tsha256")
    for row in rows:
        print(*row, sep="\t")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
