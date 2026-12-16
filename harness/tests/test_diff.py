"""Synthetic contract tests for harness/diff (T1.4)."""
import json
import lzma
from pathlib import Path
import subprocess
import shutil
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
DIFF = ROOT / "harness" / "diff"
PIN = "c14fa18b0c94c29904ce834f243a5d2af1152935"
TRACE = (
    "ANGBAND_TRACE 1 command 1 0 "
    "aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbb cccccccccccccccc "
    "dddddddddddddddd eeeeeeeeeeeeeeee -\n"
)
RNG = "ANGBAND_RNG 1 0 100 42 z-rand.c:randint0:100\n"


def make_case(root, name="case", turns=2):
    path = root / name
    path.mkdir(parents=True)
    keys = "".join(f"{turn} 1 20 0\n" for turn in range(1, turns + 1))
    state = "".join(f"{turn} state-{turn}\n" for turn in range(1, turns + 1))
    (path / "keys.log").write_text(keys)
    (path / "messages.log").write_text("1 1 0 text\n")
    (path / "state.log").write_text(state)
    (path / "commands.log").write_text("1 quit\n")
    (path / "trace.log").write_text(TRACE)
    (path / "rng.log").write_text(RNG)
    (path / "summary.json").write_text(json.dumps({
        "format": "angband-oracle-run@1", "status": 0, "stop_reason": "turns",
        "game_turns": turns, "keys": turns, "seed": 1,
    }))
    return path


class DiffTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="angband-diff-test-")
        self.root = Path(self.tmp.name)
        self.left = self.root / "left"
        self.right = self.root / "right"
        self.left.mkdir()
        self.right.mkdir()

    def tearDown(self):
        self.tmp.cleanup()

    def run_diff(self, *extra):
        return subprocess.run(
            [sys.executable, str(DIFF), *extra, str(self.left), str(self.right)],
            capture_output=True, text=True,
        )

    def test_identical_plain_and_compressed_runs_are_silent(self):
        make_case(self.left)
        other = make_case(self.right)
        for name in ("keys.log", "messages.log", "state.log", "commands.log", "trace.log", "rng.log"):
            path = other / name
            with lzma.open(str(path) + ".xz", "wb") as stream:
                stream.write(path.read_bytes())
            path.unlink()
        for root in (self.left, self.right):
            summary_path = root / "case" / "summary.json"
            summary = json.loads(summary_path.read_text())
            summary["trace_dir"] = str(root / "case")
            summary_path.write_text(json.dumps(summary))
        result = self.run_diff()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(result.stdout, "")
        self.assertEqual(result.stderr, "")

    def test_whole_state_log_detects_a_one_turn_change_before_an_unchanged_final_line(self):
        make_case(self.left)
        other = make_case(self.right)
        lines = (other / "state.log").read_text().splitlines()
        lines[0] = "9 changed-first-observation"
        (other / "state.log").write_text("\n".join(lines) + "\n")
        result = self.run_diff()
        self.assertEqual(result.returncode, 1)
        self.assertIn("first state.log difference at line 1, game turn A=1 B=9", result.stdout)
        self.assertIn("changed-first-observation", result.stdout)

    def test_trace_names_the_changed_digest_and_rng_names_the_first_draw(self):
        make_case(self.left)
        other = make_case(self.right)
        (other / "trace.log").write_text(TRACE.replace("aaaaaaaaaaaaaaaa", "0000000000000000"))
        (other / "rng.log").write_text(RNG.replace(" 42 ", " 43 "))
        result = self.run_diff()
        self.assertEqual(result.returncode, 1)
        self.assertIn("first observation differs at trace.log line 1", result.stdout)
        self.assertIn("player: A=aaaaaaaaaaaaaaaa B=0000000000000000", result.stdout)
        self.assertIn("first divergent draw at rng.log line 1, sequence=0", result.stdout)
        self.assertIn("result: A=42 B=43", result.stdout)
        self.assertIn("call_site=z-rand.c:randint0:100", result.stdout)

    def test_trace_separates_rng_digest_from_pending_messages(self):
        cases = [
            (
                "rng digest only",
                TRACE.replace("eeeeeeeeeeeeeeee", "0000000000000000"),
                "rng: A=eeeeeeeeeeeeeeee B=0000000000000000",
                "messages: A=<missing>",
            ),
            (
                "messages only",
                TRACE.replace(" -\n", " 7:4869\n"),
                "messages: A=- B=7:4869",
                "rng: A=eeeeeeeeeeeeeeee B=",
            ),
        ]
        for label, changed, required, forbidden in cases:
            with self.subTest(label):
                for root in (self.left, self.right):
                    if root.exists():
                        shutil.rmtree(root)
                    root.mkdir()
                make_case(self.left)
                other = make_case(self.right)
                (other / "trace.log").write_text(changed)
                result = self.run_diff()
                self.assertEqual(result.returncode, 1)
                self.assertIn(required, result.stdout)
                self.assertNotIn(forbidden, result.stdout)
                self.assertNotIn("messages: A=<missing>", result.stdout)

    def test_suite_comparison_rejects_missing_and_extra_cases(self):
        make_case(self.left, "one")
        make_case(self.left, "two")
        make_case(self.right, "one")
        make_case(self.right, "extra")
        suite = self.root / "suite"
        suite.write_text("one unused.case\ntwo unused.case\n")
        result = self.run_diff("--suite", str(suite))
        self.assertEqual(result.returncode, 1)
        self.assertIn("two: case missing from B", result.stdout)
        self.assertIn("extra: case missing from A", result.stdout)

    def test_incomplete_or_overridden_suite_output_is_refused(self):
        make_case(self.left)
        make_case(self.right)
        (self.left / "manifest").write_text(
            f"overrides=ALLOW_STALE_BUILD\nbuild_id_engine_upstream={PIN}\n"
        )
        result = self.run_diff()
        self.assertEqual(result.returncode, 1)
        self.assertIn("no DONE marker", result.stdout)
        self.assertIn("ALLOW_STALE_BUILD", result.stdout)
        (self.left / "DONE").write_text("done\n")
        result = self.run_diff()
        self.assertEqual(result.returncode, 1)
        self.assertNotIn("no DONE marker", result.stdout)
        self.assertIn("ALLOW_STALE_BUILD", result.stdout)

    def test_reference_marks_the_engine_pin_and_needs_no_done_marker(self):
        make_case(self.left)
        make_case(self.right)
        (self.left / "manifest").write_text(f"build_id_engine_upstream={PIN}\noverrides=none\n")
        (self.left / "DONE").write_text("done\n")
        (self.right / "REFERENCE").write_text(f"engine_upstream={PIN}\n")
        result = self.run_diff()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        (self.right / "REFERENCE").write_text("engine_upstream=other\n")
        result = self.run_diff()
        self.assertEqual(result.returncode, 1)
        self.assertIn("engine pins differ", result.stdout)


if __name__ == "__main__":
    unittest.main()
