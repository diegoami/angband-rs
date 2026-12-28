#!/usr/bin/env python3
"""Write the pinned C stock player dump matrix as a TSV digest manifest."""

import argparse
import hashlib
from itertools import product
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


SEEDS = (1, 17, 101, 2026, 65535)
LEVELS = (1, 5)
HEADER = "seed\trace\tclass\tlevel\trows\tsha256"
KEYS = b"0 1 1b 0\n"
COMMANDS = b"dump-player\nset-player level 5\ngive-object light:Lantern\ndump-player\nquit\n"


def capture_player(binary: Path, keys: Path, commands: Path, work: Path,
                   seed: int, race: int, player_class: int) -> list[str]:
    with tempfile.TemporaryDirectory(prefix=f"{seed}-{race}-{player_class}-", dir=work) as temp:
        case = Path(temp)
        paths = []
        for name in ("user", "archive", "save", "panic", "scores"):
            directory = case / name
            directory.mkdir()
            paths.append(f"-d{name}={directory}")
        output = case / "capture"
        result = subprocess.run(
            [binary, "-moracle", "-n", *paths, "-uM6Fixture", "--",
             "--output", output, "--seed", str(seed), "--race", str(race),
             "--class", str(player_class), "--keys", keys, "--no-borg-init-draw",
             "--script", commands],
            cwd=binary.parent, env={**os.environ, "LC_ALL": "C.UTF-8"},
            capture_output=True, timeout=15,
        )
        if result.returncode:
            detail = result.stderr.decode("utf-8", errors="replace").strip()
            raise ValueError(f"oracle exited with status {result.returncode}: {detail}")

        summary = json.loads((output / "summary.json").read_bytes())
        expected = {
            "format": "angband-oracle-run@1",
            "status": 0,
            "seed": seed,
            "race_idx": race,
            "class_idx": player_class,
            "replay": True,
            "replayed_keys": 0,
            "borg_init_seed_draw": False,
            "commands": 5,
            "clevel": LEVELS[-1],
            "stop_reason": "quit",
        }
        for field, value in expected.items():
            if summary.get(field) != value:
                raise ValueError(f"summary {field}: expected {value!r}, got {summary.get(field)!r}")

        dumps = sorted(output.glob("player-*.jsonl"))
        if [dump.name for dump in dumps] != ["player-001.jsonl", "player-002.jsonl"]:
            raise ValueError("expected exactly two player dumps")

        manifest = []
        for level, dump in zip(LEVELS, dumps):
            contents = dump.read_bytes()
            rows = [json.loads(row) for row in contents.splitlines()]
            levels = [
                row.get("value") for row in rows
                if row.get("record") == "player" and row.get("field") == "lev"
            ]
            if levels != [level]:
                raise ValueError(f"{dump.name}: expected player level {level}, got {levels}")
            digest = hashlib.sha256(contents).hexdigest()
            manifest.append(f"{seed}\t{race}\t{player_class}\t{level}\t{len(rows)}\t{digest}")
        return manifest


def capture_matrix(binary: Path) -> bytes:
    manifest = [HEADER]
    with tempfile.TemporaryDirectory(prefix="stock-player-dumps-") as temp:
        work = Path(temp)
        keys = work / "keys.log"
        commands = work / "commands.txt"
        keys.write_bytes(KEYS)
        commands.write_bytes(COMMANDS)
        for seed, race, player_class in product(SEEDS, range(11), range(9)):
            try:
                manifest.extend(capture_player(binary, keys, commands, work, seed, race, player_class))
            except (OSError, ValueError, subprocess.TimeoutExpired) as error:
                raise ValueError(f"seed {seed}, race {race}, class {player_class}: {error}") from error
    return ("\n".join(manifest) + "\n").encode("utf-8")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("oracle", type=Path, help="stock C oracle, e.g. build/oracle/game/angband")
    binary = parser.parse_args().oracle.resolve()
    try:
        sys.stdout.buffer.write(capture_matrix(binary))
    except ValueError as error:
        parser.exit(1, f"{parser.prog}: {error}\n")


if __name__ == "__main__":
    main()
