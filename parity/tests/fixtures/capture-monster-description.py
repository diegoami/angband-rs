#!/usr/bin/env python3
"""Capture the pinned monster/desc calls with synthetic names for Rust replay."""

import argparse
from pathlib import Path
import re
import shlex
import subprocess
import tempfile


FIXTURE = Path(__file__).resolve().with_name("monster-description-replay.c")
TEST_SOURCE = "src/tests/monster/desc.c"
ROW_PREFIX = "MONSTER_DESC_REPLAY\t"


def instrument(source: str) -> str:
    source, count = re.subn(
        r"(static int (test_\w+)\(void \*state\) \{)",
        r'\1\n\treplay_case = "\2";',
        source,
    )
    if count != 7:
        raise ValueError(f"expected seven upstream cases, found {count}")
    for function in ("plural_aux", "get_mon_name", "monster_desc"):
        source = source.replace(f"\t{function}(buf,", f"\treplay_{function}(buf, sizeof(buf),")
    return FIXTURE.read_text() + "\n" + source


def capture(build: Path) -> None:
    target = build / "CMakeFiles/oracle-test-monster-desc.dir"
    flags = {
        key: shlex.split(value)
        for line in (target / "flags.make").read_text().splitlines()
        if " = " in line
        for key, value in [line.split(" = ", 1)]
    }
    options = [flag for key in ("C_DEFINES", "C_INCLUDES", "C_FLAGS") for flag in flags[key]]
    link = shlex.split((target / "link.txt").read_text())
    with tempfile.TemporaryDirectory(prefix="monster-desc-replay-") as temp:
        work = Path(temp)
        source = work / "description.c"
        obj = work / "description.o"
        executable = work / "description"
        source.write_text(instrument((build / "tree" / TEST_SOURCE).read_text()))
        subprocess.run([link[0], *options, "-c", source, "-o", obj], cwd=build, check=True)
        link = [str(obj) if arg.endswith(f"/{TEST_SOURCE}.o")
                else str(executable) if arg == "unit-tests/monster/desc"
                else arg for arg in link]
        subprocess.run(link, cwd=build, check=True)
        run = subprocess.run([executable], cwd=build / "game", check=True, text=True, capture_output=True)
        rows = [line.removeprefix(ROW_PREFIX) for line in run.stdout.splitlines()
                if line.startswith(ROW_PREFIX)]
        cases = {line.partition("\t")[0] for line in rows}
        if len(cases) != 7 or "7/7 passed" not in run.stdout:
            raise ValueError("capture did not pass and record all seven C cases")
        print("case\toperation\tcapacity\tmax\targument\tflags\tvisible\tin_panel\tname\tplural\texpected")
        print("\n".join(rows))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-monster-desc built")
    capture(parser.parse_args().build.resolve())
