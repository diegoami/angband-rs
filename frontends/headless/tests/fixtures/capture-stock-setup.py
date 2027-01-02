#!/usr/bin/env python3
"""Capture level and inventory setup on fresh characters before town generation."""

import argparse
import hashlib
import json
from pathlib import Path
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
PROFILES = ((1, 0, 0), (17, 0, 1), (101, 5, 2), (2026, 8, 4), (65535, 10, 8))


def probe_source(oracle: Path, writer: str) -> str:
    source = oracle.read_text()
    functions = []
    for declaration in (
        "static long parse_long(",
        "static int parse_bool(",
        "static struct object_kind *exact_kind(",
        "static struct object *new_scenario_object(",
        "static void set_player_field(",
    ):
        start = source.index(declaration)
        end = source.index("\n}", start) + len("\n}")
        functions.append(source[start:end])

    birth = HERE.joinpath("stock-birth-dump.c").read_text()
    birth = birth.replace(
        '#include "angband.h"',
        '#include "angband.h"\n#include "obj-make.h"\n#include "obj-pile.h"\n#include "obj-tval.h"\n#include "obj-util.h"',
    ).replace(
        "const char *message) { quit(message); }",
        "const char *message, ...) { quit(message); }",
    ).replace(
        "int main(int argc, char **argv) {",
        "\n\n".join(functions) + "\n\nint main(int argc, char **argv) {",
    ).replace(
        "    dump_player_command();",
        """    set_player_field("level", "5");
    struct object *obj = new_scenario_object("light:Lantern", -1);
    if (inven_carry_num(player, obj) != obj->number) return 4;
    inven_carry(player, obj, true, false);
    dump_player_command();""",
    )
    return birth + "\n" + writer


def capture(build: Path) -> None:
    helpers = runpy.run_path(HERE / "capture-player-dump.py")
    source = probe_source(helpers["ORACLE"], helpers["oracle_writer"]())
    with helpers["build_probe"](build, source) as (probe, user):
        print("seed\trace\tclass\trows\tsha256")
        output = user.parent / "player.jsonl"
        for seed, race, player_class in PROFILES:
            subprocess.run(
                [probe, user, output, str(seed), str(race), str(player_class)],
                cwd=build / "game",
                check=True,
                timeout=15,
            )
            content = output.read_bytes()
            rows = [json.loads(row) for row in content.splitlines()]
            level = {"record": "player", "field": "lev", "value": 5}
            grid = {"record": "player", "field": "grid", "y": 0, "x": 0}
            if level not in rows or rows[0] != grid:
                raise ValueError(f"incorrect setup snapshot for {seed}/{race}/{player_class}")
            print(seed, race, player_class, len(rows), hashlib.sha256(content).hexdigest(), sep="\t")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
