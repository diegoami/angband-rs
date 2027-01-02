#!/usr/bin/env python3
"""Run the oracle's exact player dump writer on a synthetic C player."""

import argparse
from contextlib import contextmanager
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile


FIXTURE = Path(__file__).resolve().with_name("player-dump.c")
ORACLE = FIXTURE.parents[4] / "engine/frontend/main-oracle.c"


def oracle_writer() -> str:
    source = ORACLE.read_text()
    ranges = (
        ("static void json_str(", "static char *path_relative_to_case("),
        ("static void dump_bits(", "static "),
        ("static void dump_player_state(", "static void dump_object_line("),
    )
    definitions = []
    for start, next_function in ranges:
        start_index = source.index(start)
        end_index = source.index("\n" + next_function, start_index + len(start))
        definitions.append(source[start_index:end_index])
    return "\n".join(definitions)


@contextmanager
def build_probe(build: Path, c_source: str):
    target = build / "CMakeFiles/oracle-test-player-calc-inventory.dir"
    flags = {
        key: shlex.split(value)
        for line in (target / "flags.make").read_text().splitlines()
        if " = " in line
        for key, value in [line.split(" = ", 1)]
    }
    options = [flag for key in ("C_DEFINES", "C_INCLUDES", "C_FLAGS") for flag in flags[key]]
    template = shlex.split((target / "link.txt").read_text())
    with tempfile.TemporaryDirectory(prefix="player-dump-oracle-") as temp:
        work = Path(temp)
        source = work / "player-dump.c"
        probe = work / "player-dump.o"
        init = work / "init.o"
        executable = work / "player-dump"
        user = work / "user"
        user.mkdir()
        source.write_text(c_source)
        compiler = template[0]
        subprocess.run([compiler, *options, "-c", source, "-o", probe], cwd=build, check=True)
        subprocess.run([compiler, *options, f'-DPRIVATE_USER_PATH="{user}"', "-c",
                        build / "tree/src/init.c", "-o", init], cwd=build, check=True)
        link = [str(probe) if arg.endswith("/tests/player/calc-inventory.c.o")
                else str(init) if arg.endswith("/src/init.c.o")
                else str(executable) if arg == "unit-tests/player/calc-inventory"
                else arg for arg in template if "oracle-test-framework.dir/" not in arg]
        subprocess.run(link, cwd=build, check=True)
        yield executable, user


def capture(build: Path) -> bytes:
    with build_probe(build, FIXTURE.read_text() + "\n" + oracle_writer()) as (executable, user):
        output = user.parent / "player.jsonl"
        subprocess.run([executable, user, output], cwd=build / "game", check=True)
        return output.read_bytes()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
