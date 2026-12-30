#!/usr/bin/env python3
"""Capture pinned C command processing with recording command and melee handlers."""

import argparse
from pathlib import Path
import re
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def function(source: str, declaration: str) -> str:
    start = source.index(declaration)
    return source[start:source.index("\n}\n", start) + len("\n}")]


def capture(build: Path) -> bytes:
    root = HERE.parents[2]
    helpers = root / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    pinned = root / "engine/angband/src"
    source = pinned.joinpath("cmd-core.c").read_text()
    start = source.index("struct command_info\n{")
    end = source.index("\n};", source.index("static const struct command_info game_cmds[]"))
    includes = "\n".join(line for line in source[:start].splitlines()
                         if line.startswith("#include "))
    table = source[start:end + len("\n};")]
    for action in ("walk", "open", "go_up", "choose_name", "mon_command"):
        table, count = re.subn(rf"\bdo_cmd_{action}\b", f"record_{action}", table)
        if count != 1:
            raise ValueError(f"expected a single command handler for {action}")

    start = source.index("#define CMD_QUEUE_SIZE")
    repeat_declaration = "static bool repeating = false;"
    end = source.index(repeat_declaration, start) + len(repeat_declaration)
    queue = source[start:end].replace("int last_command_idx", "static int last_command_idx")
    start = queue.index("static struct command last_command =")
    end = queue.index("\n};", start) + len("\n};")
    queue = queue[:start] + queue[end:]
    declarations = ("static int cmd_idx(", "void cmdq_flush(", "void cmd_set_repeat(",
                    "int cmd_get_nrepeats(", "void cmd_disable_repeat(",
                    "static void process_command(", "bool cmdq_pop(")
    functions = "\n\n".join(function(source, name) for name in declarations)
    for name in ("cmdq_flush", "cmd_set_repeat", "cmd_get_nrepeats", "cmd_disable_repeat",
                 "cmdq_pop"):
        functions = re.sub(rf"\b{name}\b", f"probe_{name}", functions)
    functions = functions.replace("player_attack_random_monster(player)",
                                  "probe_random_adjacent_attack(player)")

    player_source = pinned.joinpath("player-util.c").read_text()
    attack = function(player_source, "bool player_attack_random_monster(")
    attack = attack.replace("bool player_attack_random_monster(",
                            "static bool probe_random_adjacent_attack(", 1)
    attack = attack.replace("py_attack(p, grid);", "record_melee(p, grid);")

    fixture = HERE.joinpath("live-command-processing.c").read_text()
    probe_source = fixture.replace("/* PINNED_COMMAND_INCLUDES */", includes)
    probe_source = probe_source.replace("/* PINNED_COMMAND_POLICY */", table)
    probe_source = probe_source.replace("/* PINNED_COMMAND_QUEUE */", queue)
    probe_source = probe_source.replace("/* PINNED_ADJACENT_ATTACK */", attack)
    probe_source = probe_source.replace("/* PINNED_COMMAND_FUNCTIONS */", functions)
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
