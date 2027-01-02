#!/usr/bin/env python3
"""Capture C subwindow event deliveries with two registered terminals."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent


def capture(build: Path) -> bytes:
    helpers = HERE.parents[2] / "frontends/headless/tests/fixtures/capture-player-dump.py"
    build_probe = runpy.run_path(helpers)["build_probe"]
    source = (build / "tree/src/ui-display.c").read_text()
    events = source.index("static game_event_type player_events[]")
    status = source.index("static game_event_type statusline_events[]", events)
    end_events = source.index("\n};", status) + len("\n};")
    begin = source.index("static void subwindow_flag_changed(")
    end = source.index("\n}\n", begin) + len("\n}")
    fixture = HERE.joinpath("subwindow-event-subscriptions.c").read_text()
    probe_source = fixture.replace(
        "/* PINNED_WINDOW_SUBSCRIPTIONS */", source[events:end_events] + "\n\n" + source[begin:end])
    with build_probe(build, probe_source) as (probe, _user):
        return subprocess.check_output([probe], cwd=build / "game", timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
