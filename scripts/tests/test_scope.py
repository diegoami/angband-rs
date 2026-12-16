"""Regression tests for backlog.py scope with real Git pathnames."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

SOURCE_ROOT = Path(__file__).resolve().parents[2]
DOCX = "owned/Building with Visual Studio 2019.docx"
NEWLINE = "owned/a path\nwith a newline.txt"
UNOWNED = "outside/forbidden name.txt"

TASK = """---
id: T1.31
kind: task
title: Scope filenames containing whitespace
milestone: M1
lane: process
estimate: 1d
status: open
issue: 149
pr:
needs: []
ports: []
owns: [owned/, scripts/backlog.py]
verified_by: [self-check]
---
The temporary fixture exercises scope path handling.
"""


class ScopeTest(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="angband-scope-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        (self.root / "scripts").mkdir()
        shutil.copy2(SOURCE_ROOT / "scripts/backlog.py", self.root / "scripts/backlog.py")
        self.task_path = self.root / "backlog/tasks/M1/T1.31-scope-whitespace.md"
        self.task_path.parent.mkdir(parents=True)
        self.task_path.write_text(TASK, encoding="utf-8")
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Scope Test")
        self.git("config", "user.email", "scope@example.invalid")
        self.git("commit", "-q", "--allow-empty", "-m", "base")
        self.base = self.git("rev-parse", "HEAD").stdout.strip()

    def git(self, *arguments):
        return subprocess.run(
            ["git", "-C", str(self.root), *arguments],
            check=True,
            capture_output=True,
            text=True,
        )

    def scope(self, head):
        return subprocess.run(
            [
                "python3",
                str(self.root / "scripts/backlog.py"),
                "scope",
                "--task",
                "T1.31",
                "--base",
                self.base,
                "--head",
                head,
            ],
            cwd=self.root,
            capture_output=True,
            text=True,
        )

    def commit(self, paths, message):
        for name in paths:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("fixture\x00bytes\n", encoding="utf-8")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)
        return self.git("rev-parse", "HEAD").stdout.strip()

    def test_owned_paths_with_spaces_and_newlines_pass_whole(self):
        head = self.commit([DOCX, NEWLINE], "owned whitespace paths")
        result = self.scope(head)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("every changed path is owned", result.stdout)

    def test_an_unowned_whitespace_path_fails_without_being_split(self):
        head = self.commit([DOCX, UNOWNED], "unowned whitespace path")
        result = self.scope(head)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("  " + UNOWNED + "\n", result.stdout)
        self.assertNotIn("  forbidden\n", result.stdout)
        self.assertNotIn("  name.txt\n", result.stdout)


if __name__ == "__main__":
    unittest.main()
