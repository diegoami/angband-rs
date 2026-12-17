"""#225: angband-rs has no dependency on Parametrized-Borg.

Owner decision (2026-12-17): Parametrized-Borg is not a build, test, setup, CI,
parity or runtime input. Whatever evidence it produced is canonical angband-rs
data (harness/suites/smoke, harness/reference/smoke/) or is imported once into
such data. These tests fail if an active path reads it again, if its pin becomes
active, or if the committed smoke corpus stops being enough on its own.

Needs no oracle binary and no network: scripts/setup.sh runs with a git that
records its calls and refuses them.
"""

import importlib.util
import json
import lzma
import os
import re
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SCRIPTS = ROOT / "scripts"

# Every way an active path could name the repository or its two selectors.
FORBIDDEN = re.compile(r"Parametrized-Borg|BORGB_REBORN_ROOT|vendor/borg-reborn-rs")
THIS_FILE = Path(__file__).resolve()

# Code and configuration that builds, tests, sets up, checks parity or runs CI.
# Documentation, backlog, handover notes and the recorded references are
# provenance, not inputs, and are not scanned.
ACTIVE_ROOTS = (
    "engine/tests", "engine/frontend", "engine/patches", "harness", "parity",
    "angband", "frontends", "scripts", "ci", ".github", "Cargo.toml",
    "rust-toolchain.toml",
)
SKIPPED_DIRS = {"reference", "suites", "out", "target", "__pycache__", "worlds"}
TEXT_SUFFIXES = {
    "", ".py", ".sh", ".rs", ".toml", ".yml", ".yaml", ".c", ".h", ".cmake",
    ".txt", ".patch", ".json", ".md",
}


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def pins():
    return json.loads((ROOT / "pins.json").read_text())["pins"]


def active_files():
    for entry in ACTIVE_ROOTS:
        start = ROOT / entry
        if start.is_file():
            yield start
            continue
        for path in sorted(start.rglob("*")):
            relative = path.relative_to(start)
            if (
                path.is_file()
                and not SKIPPED_DIRS.intersection(relative.parts[:-1])
                and path.suffix in TEXT_SUFFIXES
            ):
                yield path


class NoActivePathReadsParametrizedBorg(unittest.TestCase):
    def test_scan_reaches_the_paths_that_matter(self):
        scanned = {str(path.relative_to(ROOT)) for path in active_files()}
        for expected in (
            "engine/tests/test_frontend.py", "engine/tests/test_trace.py",
            "scripts/setup.sh", "scripts/refresh-sources.py", "harness/run.sh",
            ".github/workflows/ci.yml", "ci/run.sh",
        ):
            self.assertIn(expected, scanned)

    def test_no_active_file_names_the_repository_or_its_selectors(self):
        offenders = []
        for path in active_files():
            if path.resolve() == THIS_FILE:
                continue
            for number, line in enumerate(
                path.read_text(encoding="utf-8", errors="replace").splitlines(), 1
            ):
                if FORBIDDEN.search(line):
                    offenders.append(f"{path.relative_to(ROOT)}:{number}: {line.strip()}")
        self.assertEqual(offenders, [], "an active path names Parametrized-Borg")

    def test_the_frontend_tests_use_only_this_repositorys_corpus(self):
        frontend = load("frontend_tests", ROOT / "engine/tests/test_frontend.py")
        self.assertEqual(frontend.SMOKE_SUITE, ROOT / "harness/suites/smoke")
        self.assertEqual(frontend.SMOKE_REFERENCE, ROOT / "harness/reference/smoke")
        self.assertFalse(hasattr(frontend, "reference_root"))
        source = (ROOT / "engine/tests/test_frontend.py").read_text()
        self.assertNotIn("os.environ.get(\"BORG", source)
        self.assertNotIn("vendor/", source)


class TheCommittedSmokeCorpusIsSufficient(unittest.TestCase):
    """The eight smoke games replay from this repository's data alone."""

    @classmethod
    def setUpClass(cls):
        sys.path.insert(0, str(ROOT / "engine/tests"))
        try:
            cls.frontend = load("frontend_tests_corpus", ROOT / "engine/tests/test_frontend.py")
        finally:
            sys.path.remove(str(ROOT / "engine/tests"))

    def test_environment_and_vendor_cannot_redirect_the_corpus(self):
        with tempfile.TemporaryDirectory() as empty, mock.patch.dict(
            os.environ,
            {"BORGB_REBORN_ROOT": str(Path(empty) / "no-such-checkout")},
        ):
            cases = self.frontend.smoke_cases()
            self.assertEqual(len(cases), 8)
            self.assertEqual(sum(name.startswith("defaults-") for name in cases), 4)
            for name in cases:
                for file in ("summary.json", "keys.log.xz", "state.log.xz"):
                    self.assertTrue(self.frontend.read_reference(name, file), (name, file))
        self.assertFalse((ROOT / "vendor/Parametrized-Borg").exists())

    def test_every_case_has_its_case_file_keys_and_a_matching_reference(self):
        suite = ROOT / "harness/suites"
        rows = [
            line.split("#", 1)[0].split()
            for line in (suite / "smoke").read_text().splitlines()
            if line.split("#", 1)[0].split()
        ]
        self.assertEqual([row[0] for row in rows], self.frontend.smoke_cases())
        references = ROOT / "harness/reference/smoke"
        self.assertEqual(
            sorted(path.name for path in references.iterdir() if path.is_dir()),
            sorted(row[0] for row in rows),
        )
        for name, relative in rows:
            with self.subTest(case=name):
                case = (suite / relative).resolve()
                self.assertTrue(case.is_file(), case)
                fields = {
                    line.split(None, 1)[0]: line.split(None, 1)[1]
                    for line in case.read_text().splitlines()
                    if line.strip() and not line.startswith("#")
                }
                keys = case.parent / fields["keys"]
                summary = json.loads(self.frontend.read_reference(name, "summary.json"))
                self.assertEqual(int(fields["seed"]), summary["seed"])
                self.assertEqual(fields["race"], summary["race"])
                self.assertEqual(fields["class"], summary["class"])
                self.assertEqual(int(fields["turns"]), summary["turn_cap"])
                with lzma.open(references / name / "keys.log.xz") as stream:
                    self.assertEqual(stream.read(), keys.read_bytes())

    def test_a_replay_case_is_built_from_committed_files_alone(self):
        driver = object.__new__(self.frontend.Driver)
        with tempfile.TemporaryDirectory() as temporary, mock.patch.dict(
            os.environ, {"BORGB_REBORN_ROOT": "/nonexistent/parametrized-borg"}
        ):
            driver.root = Path(temporary)
            driver.sequence = 0
            for name in self.frontend.smoke_cases():
                with self.subTest(case=name):
                    case, summary = driver.replay_case(name, turns=1, exact=True)
                    text = case.read_text()
                    self.assertIn(f"seed {summary['seed']}\n", text)
                    self.assertNotIn("Parametrized", text)
                    keys = Path(
                        next(l for l in text.splitlines() if l.startswith("keys ")).split(" ", 1)[1]
                    )
                    self.assertEqual(
                        keys.read_bytes(), self.frontend.read_reference(name, "keys.log.xz")
                    )


class ParametrizedBorgIsAHistoricalPinOnly(unittest.TestCase):
    def historical(self):
        return {
            name: pin for name, pin in pins().items()
            if re.search(r"Parametrized-Borg|borg-reborn-rs", pin["repository"] + pin.get("formerly", ""))
        }

    def test_its_pin_is_marked_historical_and_carries_no_read_rules(self):
        found = self.historical()
        self.assertEqual(list(found), ["borg-reborn-rs"])
        pin = found["borg-reborn-rs"]
        self.assertIs(pin["historical"], True)
        for key in ("recordings", "issues", "vendor", "branch"):
            self.assertNotIn(key, pin)

    def test_engine_pin_is_untouched_by_the_decoupling(self):
        self.assertEqual(
            pins()["angband"]["commit"], "c14fa18b0c94c29904ce834f243a5d2af1152935"
        )
        self.assertNotIn("historical", pins()["angband"])

    def test_the_refresher_never_reads_a_historical_pin(self):
        refresh = load("refresh_sources_pb", SCRIPTS / "refresh-sources.py")
        data = {"pins": pins()}
        self.assertNotIn("borg-reborn-rs", refresh.active_pins(data))
        self.assertIn("angband", refresh.active_pins(data))
        with self.assertRaises(SystemExit) as raised, mock.patch("sys.stderr"):
            refresh.main(["borg-reborn-rs", "--no-fetch", "--no-issues"])
        self.assertEqual(raised.exception.code, 2)

    def test_setup_never_clones_a_historical_pin(self):
        """A fresh clone's setup.sh, with no network and no checkout of it."""
        with tempfile.TemporaryDirectory() as temporary:
            work = Path(temporary) / "fresh"
            (work / "scripts").mkdir(parents=True)
            (work / "scripts/setup.sh").write_bytes((SCRIPTS / "setup.sh").read_bytes())
            (work / "pins.json").write_text(
                json.dumps({"pins": {"borg-reborn-rs": pins()["borg-reborn-rs"]}})
            )
            shim = Path(temporary) / "bin"
            shim.mkdir()
            log = Path(temporary) / "git-calls.log"
            git = shim / "git"
            git.write_text(f'#!/bin/sh\necho "$@" >> "{log}"\nexit 1\n')
            git.chmod(git.stat().st_mode | stat.S_IEXEC)
            result = subprocess.run(
                ["bash", "scripts/setup.sh"],
                cwd=work,
                env=dict(os.environ, PATH=f"{shim}:{os.environ['PATH']}"),
                capture_output=True,
                text=True,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("historical provenance only; not cloned", result.stdout)
            self.assertFalse(log.exists(), "setup.sh ran git for a historical pin")
            self.assertEqual(sorted(p.name for p in (work / "vendor").iterdir()), [])
            named = subprocess.run(
                ["bash", "scripts/setup.sh", "--strict", "--only", "borg-reborn-rs"],
                cwd=work,
                env=dict(os.environ, PATH=f"{shim}:{os.environ['PATH']}"),
                capture_output=True,
                text=True,
            )
            self.assertEqual(named.returncode, 1, named.stdout + named.stderr)
            self.assertIn("historical pin", named.stderr)
            self.assertFalse(log.exists())


if __name__ == "__main__":
    unittest.main()
