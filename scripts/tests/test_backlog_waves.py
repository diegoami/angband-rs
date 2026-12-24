"""Wave summaries use the statuses recorded in the task files."""

import contextlib
import importlib.util
import io
from pathlib import Path
from types import SimpleNamespace
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("backlog", ROOT / "scripts/backlog.py")
BACKLOG = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BACKLOG)


class BacklogWavesTest(unittest.TestCase):
    def test_wave_report_uses_recorded_status_and_dependency_order(self):
        merged = {
            "id": "T5.0", "milestone": "M5", "lane": "process", "estimate": "1d",
            "status": "merged", "title": "Source refresh", "needs": [],
        }
        open_task = {
            "id": "T5.1", "milestone": "M5", "lane": "parity", "estimate": "3d",
            "status": "open", "title": "Record evidence", "needs": ["T5.0"],
        }
        output = io.StringIO()
        args = SimpleNamespace(milestone="M5", all=False)
        with (
            mock.patch.object(BACKLOG, "load_all", return_value=(
                {"T5.0": merged, "T5.1": open_task}, [],
            )),
            contextlib.redirect_stdout(output),
        ):
            self.assertEqual(BACKLOG.cmd_waves(args), 0)

        report = output.getvalue()
        self.assertIn("wave 1: 1 open, 3 lane-days", report)
        self.assertIn("T5.1", report)
        self.assertNotIn("T5.0", report)
