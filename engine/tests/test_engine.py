"""The pristine engine tree and its copy/patch entry point (T1.1).

Run after committing the imported tree:
    python3 -m unittest discover -s engine/tests -p 'test_engine.py'
"""

import filecmp
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
ENGINE = ROOT / "engine"
UPSTREAM = dict(
    line.split("=", 1)
    for line in (ENGINE / "UPSTREAM").read_text().splitlines()
    if "=" in line
)


def git(*args):
    return subprocess.run(
        ["git", "-C", str(ROOT), *args], capture_output=True, text=True
    )


class EngineTreeTest(unittest.TestCase):
    def test_the_tree_is_upstreams_bytes_at_head(self):
        tree = git("rev-parse", "HEAD:engine/angband").stdout.strip()
        self.assertEqual(tree, UPSTREAM["tree"])
        dirty = git("status", "--porcelain", "--", "engine/angband").stdout.strip()
        self.assertEqual(dirty, "", "engine/angband/ has local changes")

    def test_the_recorded_tree_is_the_commits(self):
        vendor = ROOT / "vendor/angband"
        if not (vendor / ".git").exists():
            if os.environ.get("ENGINE_UPSTREAM_REQUIRED"):
                self.fail("no vendor/angband checkout; run scripts/setup.sh")
            self.skipTest("no vendor/angband checkout (scripts/setup.sh)")
        result = subprocess.run(
            [
                "git",
                "-C",
                str(vendor),
                "rev-parse",
                UPSTREAM["commit"] + "^{tree}",
            ],
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.strip(), UPSTREAM["tree"])

    def test_no_c_borg_is_a_build_input(self):
        sources = (ENGINE / "sources.cmake").read_text()
        cmake = (ENGINE / "CMakeLists.txt").read_text()
        self.assertNotIn("src/borg/", sources)
        self.assertNotIn("ALLOW_BORG", cmake)


class CopyAndPatchTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dest = Path(self.tmp.name) / "tree"
        self.applied = subprocess.run(
            [str(ENGINE / "apply-patches.sh"), str(self.dest)],
            capture_output=True,
            text=True,
        )

    def tearDown(self):
        self.tmp.cleanup()

    def test_the_series_applies_to_a_copy(self):
        self.assertEqual(self.applied.returncode, 0, self.applied.stderr)
        self.assertTrue((self.dest / "src/main.c").is_file())
        dirty = git("status", "--porcelain", "--", "engine/angband").stdout.strip()
        self.assertEqual(dirty, "", "the pristine tree was touched")

    def test_an_empty_series_copies_every_byte(self):
        if list((ENGINE / "patches").glob("*.patch")):
            self.skipTest("T1.2 adds patches; byte comparison is their guard-off test")
        comparison = filecmp.dircmp(ENGINE / "angband", self.dest, shallow=False)
        stack = [comparison]
        while stack:
            current = stack.pop()
            self.assertEqual(current.left_only, [])
            self.assertEqual(current.right_only, [])
            self.assertEqual(current.diff_files, [])
            self.assertEqual(current.funny_files, [])
            stack.extend(current.subdirs.values())

    def test_an_existing_destination_is_refused(self):
        result = subprocess.run(
            [str(ENGINE / "apply-patches.sh"), str(self.dest)],
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 2)
        self.assertIn("exists", result.stderr)


if __name__ == "__main__":
    unittest.main()
