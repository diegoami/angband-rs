#!/usr/bin/env python3
"""Capture entry housekeeping in stock towns from the pinned C engine."""

import argparse
import hashlib
from pathlib import Path
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
PROFILES = ((1, 0, 0), (17, 0, 0), (101, 2, 4), (2026, 8, 2), (65535, 10, 8))


def capture(build: Path) -> str:
    helpers = runpy.run_path(HERE / "capture-player-dump.py")
    source = (HERE / "stock-birth-dump.c").read_text()
    headers, support = (HERE / "level-entry.c").read_text().split("\n\n", 1)
    source = headers + "\n" + source.replace("int main(", support + "\nint main(")
    source = source.replace("if (argc != 6)", "if (argc != 7)")
    source = source.replace("    dump_player_command();", "    enter(atoi(argv[6]));\n    dump_player_command();")
    source += "\n" + helpers["oracle_writer"]()
    rows = ["seed\trace\tclass\tmode\tenter_result\tevents\tlast_message\tjsonl_sha256"]
    with helpers["build_probe"](build, source) as (probe, user):
        output = user / "entered.jsonl"
        for profile in PROFILES:
            for mode in range(5):
                case = (*profile, mode)
                args = [probe, user, output, *map(str, case)]
                lines = subprocess.check_output(args, cwd=build / "game", timeout=15).decode().splitlines()
                events, = [line.split("\t")[1].rstrip(",") for line in lines if line.startswith("events\t")]
                entered, = [line.split("\t")[1:] for line in lines if line.startswith("entered\t")]
                messages = [line.split("\t", 1)[1] for line in lines if line.startswith("last_message\t")]
                message = messages[0] if messages else "-"
                digest = hashlib.sha256(output.read_bytes()).hexdigest()
                rows.append("\t".join([*map(str, case), ",".join(entered), events, message, digest]))
    return "\n".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    print(capture(parser.parse_args().build.resolve()))
