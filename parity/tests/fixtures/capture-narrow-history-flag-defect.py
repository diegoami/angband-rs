#!/usr/bin/env python3
"""Compare the pinned history reader under two GCC stack initialization modes."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def section(source: str, start: str, end: str) -> str:
    begin = source.index(start)
    return source[begin:source.index(end, begin + len(start))]


def capture(build: Path) -> bytes:
    helper = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helper)["build_probe"]
    upstream = build / "tree/src"
    load = (upstream / "load.c").read_text()
    savefile = (upstream / "savefile.c").read_text()
    reader = section(load, "int rd_history(void)", "\n}\n") + "\n}"
    fixture = (HERE / "narrow-history-flag-defect.c").read_text()
    accessors = [
        section(savefile, "/* Buffer bits */", "#define BUFFER_INITIAL_SIZE"),
        section(savefile, "static uint8_t sf_get(", "\n\n/**"),
        section(savefile, "void rd_byte(", "void strip_bytes("),
    ]
    rows = [b"initialization\tflag_bytes\tconsumed\tchecksum\tflags\tturn\tdepth\tlevel\tartifact\ttext\n"]
    for mode in ("zero", "pattern"):
        source = "\n".join([
            *(f"#define {name} capture_{name}"
              for name in ("rd_byte", "rd_u16b", "rd_s16b", "rd_u32b", "rd_s32b", "rd_string")),
            "#define rd_history read_history",
            *accessors,
            section(load, "static uint8_t hist_size", "\n"),
            "#pragma GCC push_options",
            f'#pragma GCC optimize ("-ftrivial-auto-var-init={mode}")',
            reader,
            "#pragma GCC pop_options",
        ])
        probe_source = fixture.replace("/* PINNED_HISTORY_READER */", source)
        with build_probe(build, probe_source) as (probe, _user):
            rows.append(subprocess.check_output([probe, mode], cwd=build / "game", timeout=10))
    return b"".join(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built using GCC")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
