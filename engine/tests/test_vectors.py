"""Run every T1.6 Z-vector capture twice and compare exact bytes.

Build first with:
  BUILD_NAME=oracle-trace-debug ANGBAND_TRACE=1 CMAKE_BUILD_TYPE=Debug \
    harness/build.sh
Then:
  python3 -m unittest discover -s engine/tests -p 'test_vectors.py' -v

ANGBAND_BIN may name another traced Debug binary. Tests never write references.
"""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
COMMANDS = (
    "vec-rng", "vec-dice", "vec-expr", "vec-bitflag", "vec-queue",
    "vec-quark", "vec-textblock", "vec-form", "vec-color", "vec-util",
    "vec-message",
)


class VectorCaptureTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        configured = os.environ.get("ANGBAND_BIN")
        cls.binary = Path(configured) if configured else ROOT / "build/oracle-trace-debug/game/angband"
        if not cls.binary.is_file():
            raise AssertionError(f"no traced Debug oracle at {cls.binary}; build it first")
        cls.binary = cls.binary.resolve()
        cls.tmp = tempfile.TemporaryDirectory(prefix="oracle-vectors-")
        cls.root = Path(cls.tmp.name)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def capture(self, command, suffix):
        case = self.root / f"{command}-{suffix}.case"
        case.write_text(f"seed 1\n--\n{command}\nquit\n")
        output = self.root / f"{command}-{suffix}"
        environment = os.environ.copy()
        environment.update({
            "ANGBAND_BIN": str(self.binary),
            "ANGBAND_VECTOR_CAPTURE": "1",
            "RUN_TIMEOUT_SECONDS": "120",
        })
        result = subprocess.run(
            [str(ROOT / "harness/run.sh"), str(output), str(case)],
            cwd=ROOT, env=environment, capture_output=True, timeout=150,
        )
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
        path = output / f"{command.removeprefix('vec-')}.json"
        self.assertTrue(path.is_file(), path)
        return path.read_bytes()

    def test_every_vector_twice_with_identical_bytes_and_valid_content(self):
        for command in COMMANDS:
            with self.subTest(command=command):
                first = self.capture(command, "a")
                second = self.capture(command, "b")
                self.assertEqual(first, second)
                value = json.loads(first)
                self.assertEqual(value["format"], "angband-rs/vector@1")
                self.assertEqual(value["name"], command)
                self.assertTrue(value["cases"])
                for key in ("engine_upstream", "source_sha256", "binary_sha256", "cc", "arg_order"):
                    self.assertTrue(value["build"].get(key), key)
                self.assertEqual(value["build"]["arg_order"], "rtl")
                if command == "vec-rng":
                    modes = [case for case in value["cases"] if case["name"] != "simple-fixed-time-and-pid"]
                    self.assertEqual(len(modes), 8)
                    self.assertTrue(all(case["draws"] == 100000 for case in modes))
                    self.assertTrue(all(case["digest_fnv1a64_le_u32"] for case in modes))
                    self.assertEqual(value["cases"][-1]["draws"], 1000)
                elif command == "vec-dice":
                    empty = next(case for case in value["cases"] if case["name"] == "<empty>")
                    self.assertFalse(empty["accepted"])
                    self.assertIn("RANDOMISE", [case["name"] for case in value["cases"]])
                elif command == "vec-expr":
                    zero = next(case for case in value["cases"] if case["name"] == "divide-zero")
                    self.assertFalse(zero["valid"])
                    self.assertEqual(zero["operation_results"], [-5])
                elif command == "vec-bitflag":
                    self.assertEqual([case["name"] for case in value["cases"]],
                        ["size-0", "size-1", "size-2", "size-3"])
                elif command == "vec-form":
                    # T2.40 (#245): the real conversions are recorded, and every case of
                    # the committed reference is exactly what the oracle captures
                    names = [case["name"] for case in value["cases"]]
                    self.assertEqual(len(names), 55)
                    real = [case for case in value["cases"] if "value_bits" in case]
                    self.assertEqual(len(real), 48)
                    for conversion in "fFeEgG":
                        self.assertTrue(
                            any(f"%" in case["format"] and conversion in case["format"] for case in real),
                            conversion,
                        )
                    self.assertTrue(any(case["name"] == "f-infinity" for case in real))
                    self.assertTrue(any(case["name"] == "f-denormal" for case in real))
                    reference = json.loads((ROOT / "parity/reference/z/form.json").read_text())
                    self.assertEqual(value["cases"], reference["cases"])
                elif command == "vec-util":
                    # utf32_to_utf8 with a limit of 0 writes nothing, not even a
                    # terminator: the 31 'a's are the buffer as the driver set it
                    # (its last byte is NUL), not the bytes beyond the array (T2.26)
                    conversion = next(
                        case for case in value["cases"] if case["name"] == "utf32-to-utf8-limits-and-invalid"
                    )
                    self.assertEqual(conversion["valid-limit-0-text"], "a" * 31)
                    self.assertIs(conversion["valid-limit-0-untouched"], True)
                    self.assertEqual(conversion["valid-limit-0-written"], 0)
                    self.assertEqual(conversion["valid-limit-0-converted"], 0)
                    # the committed reference holds exactly these cases
                    reference = json.loads((ROOT / "parity/reference/z/util.json").read_text())
                    self.assertEqual(value["cases"], reference["cases"])
                elif command == "vec-message":
                    eviction = next(case for case in value["cases"] if case["name"] == "2048-entry-eviction")
                    self.assertEqual(eviction["count"], 2048)
                    self.assertEqual(eviction["newest"], "message-2049")
                    self.assertEqual(eviction["oldest"], "message-2")


if __name__ == "__main__":
    unittest.main()
