import importlib.util
from pathlib import Path
import unittest

SCRIPTS = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("check_parser_suites", SCRIPTS / "check-parser-suites.py")
audit = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(audit)


class ParserSuiteInventoryTest(unittest.TestCase):
    def test_inventory_uses_the_pinned_names(self):
        required = audit.required_m3_suites(audit.ROOT / "engine/angband/src/tests/parse")
        self.assertEqual(len(required), 37)
        self.assertIn("parser/shape", required)
        self.assertIn("parse/graphics", required)
        self.assertNotIn("parse/ui_knowledge", required)
        self.assertNotIn(audit.RUST_ONLY_SUITE, required)

    def test_counts_only_the_requested_suites(self):
        output = "parse/example finished: 5/5 passed\nother/suite finished: 1/1 passed\n"
        self.assertEqual(audit.verify_reports(output, {"parse/example"}), 5)

    def test_rejects_missing_duplicate_empty_and_failed_suites(self):
        passed = "parse/example finished: 5/5 passed\n"
        for output, error in (
            ("", "found 0"),
            (passed * 2, "found 2"),
            ("parse/example finished: 0/0 passed\n", "0/0"),
            ("parse/example finished: 4/5 passed\n", "4/5"),
        ):
            with self.subTest(output=output), self.assertRaisesRegex(ValueError, error):
                audit.verify_reports(output, {"parse/example"})
