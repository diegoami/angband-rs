"""Regression tests for backlog.py coverage: lanes, kept files and directory exclusions (T2.21)."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

SOURCE_ROOT = Path(__file__).resolve().parents[2]

TASK = """---
id: {id}
kind: task
title: "{title}"
milestone: M2
lane: {lane}
estimate: 1d
status: open
issue:
pr:
needs: []
ports: [{ports}]
owns: []
verified_by: [self-check]
---
Fixture.
"""


class CoverageTest(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="angband-coverage-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        (self.root / "scripts").mkdir()
        shutil.copy2(SOURCE_ROOT / "scripts/backlog.py", self.root / "scripts/backlog.py")
        (self.root / "backlog/tasks/M2").mkdir(parents=True)
        self.engine = self.root / "engine"
        self.number = 0

    def file(self, *names):
        for name in names:
            path = self.engine / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("x\n", encoding="utf-8")

    def task(self, lane, *ports, title="Fixture"):
        self.number += 1
        tid = "T2.%d" % self.number
        text = TASK.format(id=tid, title=title, lane=lane, ports=", ".join(ports))
        (self.root / ("backlog/tasks/M2/%s-fixture.md" % tid)).write_text(text, encoding="utf-8")
        return tid

    def not_ported(self, *lines):
        (self.root / "backlog/not-ported.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")

    def coverage(self, *extra):
        return subprocess.run(
            ["python3", str(self.root / "scripts/backlog.py"), "coverage",
             "--engine-root", str(self.engine), "-v", *extra],
            cwd=self.root, capture_output=True, text=True,
        )

    def lines(self, result, kind):
        return {
            line.split()[1]: line
            for line in result.stdout.splitlines()
            if line.split()[:1] == [kind]
        }

    def test_a_reader_lane_claim_is_not_a_port(self):
        # the review's save.c: ported by a port item, read by an oracle item
        self.file("src/save.c", "src/only-read.c")
        porter = self.task("ui", "src/save.c")
        reader = self.task("oracle", "src/save.c", "src/only-read.c")
        self.not_ported()
        result = self.coverage()
        self.assertEqual(result.returncode, 0, result.stdout)
        ported = self.lines(result, "ported")["src/save.c"]
        self.assertIn(porter, ported)
        self.assertNotIn(reader, ported)
        self.assertIn(reader, self.lines(result, "read")["src/only-read.c"])
        self.assertNotIn("src/only-read.c", self.lines(result, "ported"))

    def test_the_types_lane_and_the_stubs_still_port(self):
        self.file("src/list-a.h", "src/b.h")
        self.task("types", "src/list-a.h")
        self.task("process", "src/b.h", title="Signature stubs: fixture")
        self.not_ported()
        result = self.coverage()
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(set(self.lines(result, "ported")), {"src/list-a.h", "src/b.h"})
        self.assertEqual(self.lines(result, "read"), {})

    def test_a_kept_file_of_a_claimed_directory_is_not_ported(self):
        # tests/README and tests/run-test of P9.12's directory claim
        self.file("tests/README", "tests/run-test", "tests/birth/a/input")
        self.task("parity", "tests/")
        self.task("rules", "tests/")
        self.not_ported("tests/README — kept: upstream's description", "tests/run-test — kept: the runner")
        result = self.coverage()
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(set(self.lines(result, "ported")), {"tests/birth/a/input"})
        skipped = self.lines(result, "not")
        self.assertEqual(set(skipped), {"tests/README", "tests/run-test"})
        self.assertIn("excluded from the claim tests/", skipped["tests/README"])
        self.assertIn("2 of the not-ported files are excluded from a directory claim", result.stdout)

    def test_a_directory_exclusion_leaves_the_rest_of_the_claim_standing(self):
        # T2.2's src/tests/z-virt/: mem.c is excluded, string.c keeps its function exclusions
        self.file("src/tests/z-virt/mem.c", "src/tests/z-virt/string.c")
        self.task("base", "src/tests/z-virt/")
        self.not_ported(
            "src/tests/z-virt/mem.c — replaced: tests the allocators",
            "src/tests/z-virt/string.c:test_string_make — replaced: tests string_make",
        )
        result = self.coverage()
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(set(self.lines(result, "not")), {"src/tests/z-virt/mem.c"})
        self.assertIn("(not ported: test_string_make)", self.lines(result, "ported")["src/tests/z-virt/string.c"])

    def test_a_claim_inside_a_not_ported_directory_stands(self):
        self.file("src/nds/a.c", "src/nds/b.c")
        self.task("base", "src/nds/a.c")
        self.not_ported("src/nds/ — out of scope: the DS frontend")
        result = self.coverage()
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(set(self.lines(result, "ported")), {"src/nds/a.c"})
        self.assertEqual(set(self.lines(result, "not")), {"src/nds/b.c"})
        self.assertNotIn("excluded from a directory claim", result.stdout)

    def test_the_same_path_claimed_and_not_ported_is_still_an_error(self):
        self.file("src/a.c")
        self.task("base", "src/a.c")
        self.not_ported("src/a.c — replaced: something")
        result = self.coverage()
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn("lists src/a.c, which T2.1 claims whole", result.stdout)
        reader = self.task("oracle", "src/b.c")
        self.file("src/b.c")
        self.not_ported("src/b.c — kept: read by the oracle")
        result = self.coverage()
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn("lists src/b.c, which %s claims whole" % reader, result.stdout)

    def test_an_unclaimed_file_still_fails_and_is_named(self):
        self.file("src/a.c", "src/orphan.c")
        self.task("base", "src/a.c")
        self.not_ported()
        result = self.coverage()
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn("UNCLAIMED src/orphan.c", result.stdout)

    def test_function_claims_of_a_reader_do_not_make_a_file_partial(self):
        self.file("src/a.c", "src/b.c")
        self.task("base", "src/a.c:one")
        self.task("parity", "src/b.c:two")
        self.not_ported()
        result = self.coverage()
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(set(self.lines(result, "partial")), {"src/a.c"})
        self.assertEqual(set(self.lines(result, "read")), {"src/b.c"})


class RealTreeTest(unittest.TestCase):
    """The review's three conflicts, on the tree at the pin."""

    @classmethod
    def setUpClass(cls):
        cls.result = subprocess.run(
            ["python3", str(SOURCE_ROOT / "scripts/backlog.py"), "coverage",
             "--engine-root", str(SOURCE_ROOT / "engine/angband"), "-v"],
            cwd=SOURCE_ROOT, capture_output=True, text=True,
        )

    def line(self, kind, path):
        for line in self.result.stdout.splitlines():
            if line.startswith(kind + " ") and line.split()[1] == path:
                return line
        return None

    def test_no_file_is_unclaimed(self):
        self.assertEqual(self.result.returncode, 0, self.result.stdout)
        self.assertNotIn("UNCLAIMED ", self.result.stdout)

    def test_save_is_ported_by_the_port_lane_alone(self):
        for path in ("src/save.c", "src/savefile.c"):
            line = self.line("ported", path)
            self.assertIsNotNone(line, path)
            self.assertNotIn("T1.2", line)

    def test_the_kept_end_to_end_files_are_not_ported(self):
        for path in ("tests/README", "tests/run-test"):
            self.assertIsNone(self.line("ported", path), path)
            self.assertIn("kept:", self.line("not", path))

    def test_the_z_virt_suite_is_ported_only_where_string_append_is(self):
        self.assertIsNone(self.line("ported", "src/tests/z-virt/mem.c"))
        self.assertIsNotNone(self.line("not", "src/tests/z-virt/mem.c"))
        self.assertIn("(not ported: ", self.line("ported", "src/tests/z-virt/string.c"))


if __name__ == "__main__":
    unittest.main()
