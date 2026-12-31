#!/usr/bin/env python3
"""Capture file creation and error outcomes from the pinned C randart driver."""

import argparse
import hashlib
from pathlib import Path
import runpy
import subprocess


HERE = Path(__file__).resolve().parent
CASES = (
    (1, "both", 0),
    (23063, "both", 0),
    (1, "no-data", 0),
    (1, "blocked-data-disabled", 0),
    (1, "blocked-log", 1),
    (1, "blocked-data", -11),
)


def file_summary(user: Path, name: str) -> tuple[str, int, int, str]:
    matches = list(user.rglob(name))
    if not matches:
        return "absent", 0, 0, "!"
    path, = matches
    if path.is_dir():
        return "directory", 0, 0, "!"
    data = path.read_bytes()
    return "file", len(data.splitlines()), len(data), hashlib.sha256(data).hexdigest()


def capture(build: Path) -> None:
    helper = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helper)["build_probe"]
    source = HERE.joinpath("randart-data-open-defect.c").read_text()
    print("seed\tcase\tstatus\tquick\tquick_state\tcomplex_index\tlog_type\tlog_lines\t"
          "log_bytes\tlog_sha256\tdata_type\tdata_lines\tdata_bytes\tdata_sha256\tmessage")
    for seed, name, status in CASES:
        with build_probe(build, source) as (probe, user):
            run = subprocess.run(
                [probe, user, str(seed), name], cwd=build / "game", timeout=60, capture_output=True,
                check=False,
            )
            if run.returncode != status:
                raise ValueError(f"{name}: expected status {status}, got {run.returncode}")
            log = file_summary(user, "randart.log")
            data = file_summary(user, "randart.txt")
            if status == 0:
                quick, quick_state, complex_index, log_exists, data_exists = (
                    run.stdout.decode().strip().split("\t")
                )
                assert quick == "0" and log_exists == "1"
                assert data_exists == ("0" if data[0] == "absent" else "1")
                message = "!"
            else:
                quick = quick_state = complex_index = "!"
                message = (run.stdout + run.stderr).decode().strip() or "!"
            print(seed, name, status, quick, quick_state, complex_index, *log, *data, message, sep="\t")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="Pinned CMake build with oracle-test-player-calc-inventory built")
    capture(parser.parse_args().build.resolve())
