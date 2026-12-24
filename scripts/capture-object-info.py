#!/usr/bin/env python3
"""Capture and replay the pinned upstream object/info statistical comparisons."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[1]
TEST = Path("src/tests/object/info.c")
TARGET = "oracle-test-object-info"
SUITE = "object/info"
CASE_COUNT = 142
RNG_WORDS = 32


def unique(source, anchor):
    if source.count(anchor) != 1:
        raise ValueError(f"expected one upstream anchor: {anchor.strip()!r}")
    return source.index(anchor)


def instrument(source):
    # Keep upstream __LINE__ values after each insertion. Capture the two sides
    # of each comparison without changing the order of the original assertions.
    compare = "\t\tdouble dev = 0.1 * oi - mca;"
    unique(source, compare)
    source = source.replace(compare, compare + " check_prediction(__func__, __LINE__, oi);")
    include = '#include "z-virt.h"\n'
    init = "\tset_file_paths();\n"
    sample = "\tstruct my_rational favg, fvar;\n"
    finish = "\tupdate_stuff(p);\n}\n\nstatic int test_melee_weapon_damage_info"
    insertions = (
        (unique(source, include) + len(include), '#include "object-info-tape.c"\n'),
        (unique(source, init) + len(init), "\topen_tape();\n"),
        (unique(source, sample) + len(sample),
         "\tif (replay_samples) {\n\t\treplay_sample(avg, avg_var);\n\t\treturn;\n\t}\n"),
        (unique(source, finish) + len("\tupdate_stuff(p);\n"),
         "\trecord_sample(*avg, *avg_var);\n"),
    )
    for position, addition in sorted(insertions, reverse=True):
        line = source.count("\n", 0, position) + 1
        source = source[:position] + addition + f'#line {line} "{TEST}"\n' + source[position:]
    return source


def build_probe(build, output):
    copied_source = build / "tree" / TEST
    original = (ROOT / "engine/angband" / TEST).read_bytes()
    if copied_source.read_bytes() != original:
        raise ValueError("CMake's object/info source differs from the engine pin")
    cache = (build / "CMakeCache.txt").read_text()
    if "CMAKE_BUILD_TYPE:STRING=Release" not in cache.splitlines():
        raise ValueError("expected a Release upstream-test build")

    records = json.loads((build / "compile_commands.json").read_text())
    record, = (entry for entry in records if Path(entry["file"]) == copied_source)
    compile_argv = shlex.split(record["command"])
    object_arg = compile_argv.index("-o") + 1
    source_arg = compile_argv.index(str(copied_source))
    original_object = compile_argv[object_arg]
    compiler = subprocess.check_output([compile_argv[0], "--version"], text=True).splitlines()[0]
    package, = re.findall(r"^ARG GCC_PACKAGE_VERSION=(.+)$", (ROOT / "ci/Dockerfile").read_text(), re.M)
    if f"(Ubuntu {package})" not in compiler:
        raise ValueError(f"expected pinned GCC package {package}, got {compiler}")

    scratch_source = output / TEST.name
    scratch_source.write_text(f'#line 1 "{TEST}"\n' + instrument(original.decode()))
    scratch_object = output / "info.o"
    compile_argv[source_arg] = str(scratch_source)
    compile_argv[object_arg] = str(scratch_object)
    compile_argv.extend(["-I", str(ROOT / "scripts")])
    subprocess.run(compile_argv, cwd=record["directory"], check=True)

    link = build / "CMakeFiles" / f"{TARGET}.dir" / "link.txt"
    link_argv = shlex.split(link.read_text())
    if link_argv.count(original_object) != 1:
        raise ValueError("upstream link command does not name one object/info test object")
    probe = output / "object-info-probe"
    link_argv[link_argv.index(original_object)] = str(scratch_object)
    link_argv[link_argv.index("-o") + 1] = str(probe)
    subprocess.run(link_argv, cwd=record["directory"], check=True)

    pin = dict(line.split("=", 1) for line in (ROOT / "engine/UPSTREAM").read_text().splitlines())
    return probe, {"cc": compiler, "build_type": "Release", "engine_upstream": pin["commit"],
                   "suite_sha256": hashlib.sha256(original).hexdigest()}


def run_suite(probe, game_lib, output, mode, tape):
    run = output / mode
    run.mkdir()
    # The upstream test can write birth data. Each run owns its data and home.
    shutil.copytree(game_lib, run / "lib")
    log = run / "suite.log"
    with log.open("wb") as stream:
        result = subprocess.run(
            [probe, "-v"], cwd=run, stdout=stream, stderr=subprocess.STDOUT, timeout=180,
            env={"HOME": str(run), "LC_ALL": "C", "TZ": "UTC",
                 "ANGBAND_OBJECT_INFO_TAPE": str(tape), "ANGBAND_OBJECT_INFO_TAPE_MODE": mode},
        )
    if result.returncode or f"{SUITE} finished: 3/3 passed" not in log.read_text():
        raise ValueError(f"{mode} failed or did not run all three suites, see {log}")


def read_tape(tape):
    lines = tape.read_text().splitlines()
    if len(lines) != 2 * CASE_COUNT:
        raise ValueError(f"expected {CASE_COUNT} sample and assertion pairs, found {len(lines)} lines")
    cases = []
    for sample, check in zip(lines[::2], lines[1::2], strict=True):
        sample_tag, mean_bits, variance_bits, quick, value, index, *words = sample.split()
        check_tag, group, line, prediction = check.split()
        if sample_tag != "sample" or check_tag != "check" or len(words) != RNG_WORDS:
            raise ValueError("tape is missing a sample, checkpoint, or assertion")
        cases.append({
            "group": group, "line": int(line), "prediction_tenths": int(prediction),
            "mean_bits": mean_bits, "variance_bits": variance_bits,
            "rng_after_sample": {"quick": bool(int(quick)), "value": int(value),
                                 "index": int(index), "words": [int(word) for word in words]},
        })
    return cases


def write_tape(tape, cases):
    with tape.open("x") as stream:
        for case in cases:
            rng = case["rng_after_sample"]
            print("sample", case["mean_bits"], case["variance_bits"], int(rng["quick"]),
                  rng["value"], rng["index"], *rng["words"], file=stream)
            print("check", case["group"], case["line"], case["prediction_tenths"], file=stream)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake upstream-test build with exported compile commands")
    parser.add_argument("output", type=Path, help="new scratch directory for the tape, reference and logs")
    args = parser.parse_args()
    build, output = args.build.resolve(), args.output.resolve()
    output.mkdir()
    probe, identity = build_probe(build, output)
    tape = output / "samples.tape"
    run_suite(probe, build / "game/lib", output, "record", tape)
    cases = read_tape(tape)
    reference = output / "object-info.jsonl"
    header = {"format": "angband-rs/object-info-samples@1", "build": identity,
              "suite": SUITE, "seed": 1, "hits_per_sample": 10_000, "cases": CASE_COUNT}
    with reference.open("x") as stream:
        for entry in [header, *cases]:
            print(json.dumps(entry, separators=(",", ":")), file=stream)

    # Replay from the JSON interchange rather than the C capture file.
    replay_tape = output / "replay.tape"
    write_tape(replay_tape, [json.loads(row) for row in reference.read_text().splitlines()[1:]])
    if replay_tape.read_bytes() != tape.read_bytes():
        raise ValueError("JSON reference did not preserve the C tape")
    run_suite(probe, build / "game/lib", output, "replay", replay_tape)
    print(f"{SUITE}: {len(cases)} captured comparisons verified in replay: {reference}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(f"capture-object-info: {error}")
