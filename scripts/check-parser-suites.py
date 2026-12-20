#!/usr/bin/env python3
"""Verify the M3 parser suite reports in the Rust workspace test log."""

import argparse
from collections import defaultdict
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent.parent
C_SUITE = re.compile(r'^const char \*suite_name = "([^"]+)";$', re.MULTILINE)
RUST_REPORT = re.compile(r"^(\S+) finished: (\d+)/(\d+) passed$", re.MULTILINE)
DEFERRED_SUITE = "parse/ui_knowledge"
RUST_ONLY_SUITE = "parse/dungeon-templates"


def required_m3_suites(oracle_tests: Path) -> set[str]:
    names = set()
    for path in sorted(oracle_tests.glob("*.c")):
        declarations = C_SUITE.findall(path.read_text(encoding="utf-8"))
        if len(declarations) != 1 or declarations[0] in names:
            raise ValueError(f"{path.name}: expected one unique C suite name")
        names.add(declarations[0])
    if len(names) != 38 or DEFERRED_SUITE not in names:
        raise ValueError("expected 38 pinned C parser suites including parse/ui_knowledge")
    return names - {DEFERRED_SUITE}


def verify_reports(output: str, expected: set[str]) -> int:
    reports = defaultdict(list)
    for name, passed, total in RUST_REPORT.findall(output):
        reports[name].append((int(passed), int(total)))

    cases = 0
    for name in sorted(expected):
        results = reports[name]
        if len(results) != 1:
            raise ValueError(f"{name}: expected one suite report, found {len(results)}")
        passed, total = results[0]
        if not total or passed != total:
            raise ValueError(f"{name}: expected a complete nonempty suite, got {passed}/{total}")
        cases += total
    return cases


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workspace_test_log", type=Path)
    args = parser.parse_args()

    try:
        required = required_m3_suites(ROOT / "engine/angband/src/tests/parse")
        cases = verify_reports(
            args.workspace_test_log.read_text(encoding="utf-8"), required | {RUST_ONLY_SUITE}
        )
    except (OSError, ValueError) as error:
        parser.exit(1, f"M3 parser suites: {error}\n")
    print(f"M3 parser suites: {len(required)} required and 1 Rust-only, {cases} cases passed")


if __name__ == "__main__":
    main()
