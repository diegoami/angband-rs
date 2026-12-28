#!/usr/bin/env python3
"""Emit the controlled store birth fixture from a built pinned C test core."""

import argparse
from pathlib import Path
import shlex
import subprocess
import tempfile


def capture(build: Path) -> None:
    target = build / "CMakeFiles/oracle-test-player-calc-inventory.dir"
    flags = {
        key: shlex.split(value)
        for line in (target / "flags.make").read_text().splitlines()
        if " = " in line
        for key, value in [line.split(" = ", 1)]
    }
    compile_flags = [flag for key in ("C_DEFINES", "C_INCLUDES", "C_FLAGS") for flag in flags[key]]
    template = shlex.split((target / "link.txt").read_text())
    source = Path(__file__).with_name("player-birth-controlled-store.c").resolve()

    with tempfile.TemporaryDirectory(prefix="m6-birth-") as directory:
        work = Path(directory)
        probe = work / "capture.o"
        init = work / "init.o"
        exe = work / "capture"
        user = work / "user-base"
        user.mkdir()
        compiler = template[0]
        subprocess.run(
            [compiler, *compile_flags, "-c", source, "-o", probe], cwd=build, check=True
        )
        subprocess.run(
            [compiler, *compile_flags, f'-DPRIVATE_USER_PATH="{user}"',
             "-c", build / "tree/src/init.c", "-o", init],
            cwd=build, check=True,
        )
        link = [str(probe) if arg.endswith("/tests/player/calc-inventory.c.o")
                else str(init) if arg.endswith("/src/init.c.o")
                else str(exe) if arg == "unit-tests/player/calc-inventory"
                else arg for arg in template if "oracle-test-framework.dir/" not in arg]
        subprocess.run([*link, "-Wl,--wrap=store_reset"], cwd=build, check=True)
        subprocess.run([exe, user], cwd=build / "game", check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
