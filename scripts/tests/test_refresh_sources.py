"""Tests for scripts/refresh-sources.py on synthetic git repositories."""

import importlib.util
import io
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location(
    "refresh_sources", HERE.parent / "refresh-sources.py"
)
rs = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(rs)

ENV = dict(
    os.environ,
    GIT_AUTHOR_NAME="t",
    GIT_AUTHOR_EMAIL="t@t",
    GIT_COMMITTER_NAME="t",
    GIT_COMMITTER_EMAIL="t@t",
    GIT_CONFIG_GLOBAL="/dev/null",
    GIT_CONFIG_NOSYSTEM="1",
)


def sh(cwd, *args):
    return subprocess.run(
        args, cwd=cwd, env=ENV, capture_output=True, text=True, check=True
    ).stdout.strip()


def write(base, files):
    for relative, text in files.items():
        path = Path(base) / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)


def commit(repo, files, message):
    write(repo, files)
    sh(repo, "git", "add", "-A")
    sh(repo, "git", "commit", "-q", "-m", message)
    return sh(repo, "git", "rev-parse", "HEAD")


class RefreshTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.origin = base / "origin/src"
        self.origin.mkdir(parents=True)
        sh(self.origin, "git", "init", "-q", "-b", "main")
        self.a = commit(
            self.origin,
            {
                "records/D0001-old/report.md": "old\n",
                "harness/reference/smoke/old/keys.log": "a\n",
                "src/z-rand.c": "int rng(void) { return 1; }\n",
            },
            "A",
        )
        self.root = base / "project"
        (self.root / "vendor").mkdir(parents=True)
        for name in ("src", "angband"):
            sh(base, "git", "clone", "-q", str(self.origin), str(self.root / "vendor" / name))
            sh(self.root / "vendor" / name, "git", "checkout", "-q", "--detach", self.a)
        self.write_pins()
        self.b = commit(
            self.origin,
            {
                "records/D0002-new/report.md": "new\n",
                "records/D0002-new/build.json": json.dumps(
                    {"git_rev": "integration", "engine_upstream": self.a}
                ),
                "harness/reference/smoke/new/keys.log": "b\n",
                "src/z-rand.c": "int rng(void) { return 2; }\n",
                "src/z-new.c": "int new(void) { return 0; }\n",
            },
            "B",
        )

    def tearDown(self):
        self.tmp.cleanup()

    def write_pins(self):
        write(
            self.root,
            {
                "pins.json": json.dumps(
                    {
                        "pins": {
                            "angband": {
                                "repository": "someone/src",
                                "vendor": "angband",
                                "commit": self.a,
                                "read_on": "2026-12-14",
                            },
                            "src": {
                                "repository": "someone/src",
                                "commit": self.a,
                                "read_on": "2026-12-14",
                                "recordings": [
                                    {
                                        "path": "records",
                                        "depth": 1,
                                        "engine_file": "build.json",
                                        "engine_keys": ["engine_upstream", "git_rev"],
                                    },
                                    {"path": "harness/reference", "depth": 2},
                                ],
                            },
                        }
                    }
                )
            },
        )

    def report(self, **kwargs):
        out = io.StringIO()
        rs.report(self.root, ["angband", "src"], issues=False, out=out, **kwargs)
        return out.getvalue()

    def update(self, pins=("angband", "src"), **kwargs):
        return rs.update(self.root, list(pins), out=io.StringIO(), **kwargs)

    def test_report_lists_commits_recordings_and_engine_cost(self):
        text = self.report(fetch=True)
        self.assertEqual(text.count("**1 commits** since pin"), 2)
        self.assertIn("reference games `records`: 1 new, 0 changed, 0 removed", text)
        self.assertIn("new: D0002-new", text)
        self.assertIn(f"new recordings at engine pin {self.a[:12]}: 1/1", text)
        self.assertIn("new: smoke/new", text)
        self.assertIn("1 added files would need ownership claims", text)
        self.assertIn("src/z-new.c", text)
        self.assertIn("never moved by --update", text)

    def test_report_is_read_only(self):
        before = (self.root / "pins.json").read_bytes()
        self.report(fetch=True)
        self.assertEqual((self.root / "pins.json").read_bytes(), before)
        self.assertEqual(sh(self.root / "vendor/src", "git", "rev-parse", "HEAD"), self.a)

    def test_no_fetch_uses_existing_fetched_refs(self):
        self.assertNotIn("**1 commits**", self.report(fetch=False))

    def test_update_moves_related_pin_but_never_engine(self):
        moved = self.update(fetch=True, today="2026-12-16")
        self.assertEqual(moved, [("src", self.a, self.b)])
        pins = json.loads((self.root / "pins.json").read_text())["pins"]
        self.assertEqual(pins["src"]["commit"], self.b)
        self.assertEqual(pins["src"]["read_on"], "2026-12-16")
        self.assertEqual(pins["angband"]["commit"], self.a)
        self.assertEqual(pins["angband"]["read_on"], "2026-12-14")
        self.assertEqual(sh(self.root / "vendor/src", "git", "rev-parse", "HEAD"), self.b)
        self.assertEqual(sh(self.root / "vendor/angband", "git", "rev-parse", "HEAD"), self.a)

    def test_failed_update_restores_pins_and_checkouts(self):
        sh(self.root / "vendor/src", "git", "fetch", "-q", "origin")
        pins = json.loads((self.root / "pins.json").read_text())
        pins["pins"]["broken"] = {
            "repository": "someone/missing",
            "commit": self.a,
            "read_on": "2026-12-14",
        }
        (self.root / "pins.json").write_text(json.dumps(pins))
        before = (self.root / "pins.json").read_bytes()
        with self.assertRaises(SystemExit):
            self.update(pins=("src", "broken"), fetch=False)
        self.assertEqual((self.root / "pins.json").read_bytes(), before)
        self.assertEqual(sh(self.root / "vendor/src", "git", "rev-parse", "HEAD"), self.a)

    def test_dirty_checkout_is_not_moved(self):
        sh(self.root / "vendor/src", "git", "fetch", "-q", "origin")
        (self.root / "vendor/src/local.txt").write_text("mine\n")
        before = (self.root / "pins.json").read_bytes()
        with self.assertRaises(SystemExit):
            self.update(pins=("src",), fetch=False)
        self.assertEqual((self.root / "pins.json").read_bytes(), before)
        self.assertEqual(sh(self.root / "vendor/src", "git", "rev-parse", "HEAD"), self.a)

    def test_write_failure_restores_the_moved_checkout_and_pins(self):
        before = (self.root / "pins.json").read_bytes()
        with mock.patch.object(rs, "atomic_write", side_effect=OSError("disk full")):
            with self.assertRaises(OSError):
                self.update(fetch=True)
        self.assertEqual((self.root / "pins.json").read_bytes(), before)
        self.assertEqual(sh(self.root / "vendor/src", "git", "rev-parse", "HEAD"), self.a)
        self.assertEqual(sh(self.root / "vendor/angband", "git", "rev-parse", "HEAD"), self.a)

    def test_fetch_failure_is_reported_and_blocks_update(self):
        sh(
            self.root / "vendor/src",
            "git",
            "remote",
            "set-url",
            "origin",
            str(self.root / "nowhere"),
        )
        before = (self.root / "pins.json").read_bytes()
        self.assertIn("fetch failed; the fetched refs may be stale", self.report(fetch=True))
        with self.assertRaises(SystemExit):
            self.update(pins=("src",), fetch=True)
        self.assertEqual((self.root / "pins.json").read_bytes(), before)
        self.assertEqual(sh(self.root / "vendor/src", "git", "rev-parse", "HEAD"), self.a)

    def test_engine_cost_counts_the_real_evidence_surface(self):
        write(
            self.root,
            {
                "harness/reference/smoke/one/save/Test": "save",
                "harness/reference/smoke/one/keys.log": "a\n",
                "parity/reference/z/rng.json": json.dumps({"cases": [{}, {}]}),
                "parity/reference/data/options.jsonl": "{}\n{}\n",
            },
        )
        cost = rs.engine_cost(self.root)
        self.assertEqual(cost["cases"], 1)
        self.assertEqual(cost["artifacts"], 4)
        self.assertEqual(cost["vector_files"], 1)
        self.assertEqual(cost["vector_cases"], 2)
        self.assertEqual(cost["data_files"], 1)
        self.assertEqual(cost["data_records"], 2)
        self.assertEqual(cost["saves"], 1)


if __name__ == "__main__":
    unittest.main()
