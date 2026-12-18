"""Synthetic contract tests for harness/diff (T1.4)."""
import json
import os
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


BUILD_ID = {
    "impl": "oracle",
    "build_name": "oracle",
    "git_rev": "old-checkout",
    "inputs_dirty": "no",
    "source_sha256": "old-source",
    "engine_upstream": PIN,
    "binary_sha256": "old-binary",
    "platform": "Linux-x86_64",
    "libc": "glibc-2.39",
    "cc": "GCC 13.3.0",
    "arg_order": "rtl",
    "allow_other_games": "0",
    "build_type": "Release",
    "angband_trace": "0",
    "cmake": "3.28.3",
}
CONFIG = {
    "case_file": "case.case",
    "case_sha256": "case-hash",
    "binary_sha256": "old-binary",
    "extra_args": "''",
}


def write_fields(path, fields):
    path.write_text("".join(f"{key}={value}\n" for key, value in fields.items()))


def add_provenance(root):
    case = root / "case"
    write_fields(case / "BUILD_ID", BUILD_ID)
    write_fields(case / "config.txt", CONFIG)


def change_field(path, key, value):
    fields = dict(line.split("=", 1) for line in path.read_text().splitlines())
    fields[key] = value
    write_fields(path, fields)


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

    def test_generated_build_provenance_is_informational(self):
        make_case(self.left)
        make_case(self.right)
        add_provenance(self.left)
        add_provenance(self.right)
        change_field(self.right / "case/BUILD_ID", "git_rev", "new-checkout")
        change_field(self.right / "case/BUILD_ID", "source_sha256", "new-source")
        change_field(self.right / "case/BUILD_ID", "binary_sha256", "new-binary")
        change_field(self.right / "case/config.txt", "binary_sha256", "new-binary")
        result = self.run_diff()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(result.stdout.count("informational"), 4)
        self.assertIn("git_rev differs (informational): A=old-checkout B=new-checkout", result.stdout)
        self.assertIn("source_sha256 differs (informational): A=old-source B=new-source", result.stdout)
        self.assertIn("config.txt binary_sha256 differs (informational)", result.stdout)
        self.assertNotIn("identity field", result.stdout)

    def test_build_identity_case_and_option_contracts_remain_strict(self):
        changes = [
            ("BUILD_ID", "engine_upstream", "other"),
            ("BUILD_ID", "cc", "other-compiler"),
            ("BUILD_ID", "platform", "other-platform"),
            ("BUILD_ID", "libc", "other-libc"),
            ("BUILD_ID", "build_type", "Debug"),
            ("BUILD_ID", "angband_trace", "1"),
            ("BUILD_ID", "arg_order", "ltr"),
            ("BUILD_ID", "inputs_dirty", "yes"),
            ("BUILD_ID", "allow_other_games", "1"),
            ("config.txt", "case_file", "another.case"),
            ("config.txt", "case_sha256", "another-case"),
            ("config.txt", "extra_args", "--other"),
        ]
        for filename, key, value in changes:
            with self.subTest(filename=filename, key=key):
                for root in (self.left, self.right):
                    shutil.rmtree(root)
                    root.mkdir()
                    make_case(root)
                    add_provenance(root)
                change_field(self.right / "case" / filename, key, value)
                result = self.run_diff()
                self.assertEqual(result.returncode, 1, filename + "/" + key)
                self.assertIn(f"{filename} identity field {key}", result.stdout)

        for root in (self.left, self.right):
            shutil.rmtree(root)
            root.mkdir()
            case = make_case(root)
            add_provenance(root)
            summary = json.loads((case / "summary.json").read_text())
            summary["options"] = {"pickup_always": root == self.left}
            (case / "summary.json").write_text(json.dumps(summary))
        result = self.run_diff()
        self.assertEqual(result.returncode, 1)
        self.assertIn("summary options", result.stdout)

    def test_c_flags_are_identity_and_a_legacy_build_id_means_empty(self):
        legacy = dict(BUILD_ID)
        modern = dict(BUILD_ID, c_flags="")
        cases = [
            # (left, right, passes)
            (legacy, modern, True),  # absent is empty
            (modern, legacy, True),
            (modern, dict(modern), True),
            (legacy, dict(modern, c_flags="-DOTHER"), False),
            (dict(modern, c_flags="-O0"), dict(modern, c_flags="-O2"), False),
            (dict(modern, c_flags="-DANGBAND_TRACE"), modern, False),
        ]
        for left, right, passes in cases:
            with self.subTest(left=left.get("c_flags"), right=right.get("c_flags")):
                for root, fields in ((self.left, left), (self.right, right)):
                    shutil.rmtree(root)
                    root.mkdir()
                    make_case(root)
                    add_provenance(root)
                    write_fields(root / "case/BUILD_ID", fields)
                result = self.run_diff()
                self.assertEqual(result.returncode, 0 if passes else 1, result.stdout)
                self.assertEqual("identity field c_flags" in result.stdout, not passes, result.stdout)

    def test_build_sh_records_the_effective_c_flags(self):
        """Two real builds that differ only in CFLAGS differ in BUILD_ID; the rest is identical."""
        root = Path(__file__).resolve().parents[2]
        ids = {}
        for label, flags in (("none", ""), ("flag", "-DT233_FLAG_PROBE=1")):
            name = f"t233-{label}-{os.getpid()}"
            build = root / "build" / name
            environment = dict(os.environ, BUILD_NAME=name, CFLAGS=flags)
            try:
                result = subprocess.run(
                    [str(root / "harness/build.sh")], cwd=root, env=environment,
                    capture_output=True, text=True, timeout=600,
                )
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                text = (build / "BUILD_ID").read_text()
                ids[label] = dict(line.split("=", 1) for line in text.splitlines())
                self.assertEqual(
                    ids[label]["c_flags"], flags,
                    f"BUILD_ID {text!r}",
                )
                # config.txt (the cache key) and BUILD_ID agree
                self.assertIn(f"c_flags={flags}\n", (build / "config.txt").read_text())
            finally:
                shutil.rmtree(build, ignore_errors=True)
                for suffix in (".cmake.log", ".make.log", ".config.expected"):
                    (root / "build" / (name + suffix)).unlink(missing_ok=True)
        self.assertEqual(ids["none"]["c_flags"], "")
        differing = {
            key for key in ids["none"]
            if ids["none"][key] != ids["flag"].get(key)
        }
        self.assertIn("c_flags", differing)
        self.assertLessEqual(differing, {"build_name", "binary", "binary_sha256", "c_flags"})

    def test_provenance_cannot_hide_missing_identity_or_malformed_input(self):
        make_case(self.left)
        make_case(self.right)
        add_provenance(self.left)
        add_provenance(self.right)
        lines = (self.right / "case/BUILD_ID").read_text().splitlines()
        (self.right / "case/BUILD_ID").write_text("\n".join(line for line in lines if not line.startswith("cc=")) + "\n")
        result = self.run_diff()
        self.assertEqual(result.returncode, 1)
        self.assertIn("BUILD_ID identity field cc", result.stdout)
        self.assertIn("B=<absent>", result.stdout)

        write_fields(self.right / "case/BUILD_ID", BUILD_ID)
        with (self.right / "case/BUILD_ID").open("a") as stream:
            stream.write("git_rev=duplicate\n")
        result = self.run_diff()
        self.assertEqual(result.returncode, 1)
        self.assertIn("invalid BUILD_ID", result.stdout)
        self.assertIn("duplicate", result.stdout)

    def test_other_auxiliary_bytes_remain_strict(self):
        make_case(self.left)
        other = make_case(self.right)
        (other / "save").mkdir()
        (other / "save/Test").write_bytes(b"different-save")
        result = self.run_diff()
        self.assertEqual(result.returncode, 1)
        self.assertIn("missing auxiliary output save/Test", result.stdout)
        (self.left / "case/save").mkdir()
        (self.left / "case/save/Test").write_bytes(b"original-save")
        (other / "save/Test").write_bytes(b"original-save")
        self.assertEqual(self.run_diff().returncode, 0)
        (other / "save/Test").write_bytes(b"changed-save")
        result = self.run_diff()
        self.assertEqual(result.returncode, 1)
        self.assertIn("auxiliary output save/Test differs", result.stdout)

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
