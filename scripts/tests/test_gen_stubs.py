"""Focused regression tests for the M1 signature generator."""

import importlib.util
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("gen_stubs", ROOT / "scripts/gen-stubs.py")
GEN = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GEN)


class GeneratorTest(unittest.TestCase):
    def test_scanner_and_rendering_special_cases(self):
        GEN.self_test()

    def test_nested_module_roots_have_the_real_parent_and_leaf(self):
        self.assertEqual(
            GEN.module_parent("angband/src/game/cmd/mod.rs"),
            ("angband/src/game/mod.rs", "cmd"),
        )
        self.assertEqual(
            GEN.module_parent("angband/src/game/cmd/core.rs"),
            ("angband/src/game/cmd/mod.rs", "core"),
        )
        self.assertEqual(
            GEN.module_parent("angband/src/sound/mod.rs"),
            ("angband/src/lib.rs", "sound"),
        )
        self.assertIsNone(GEN.module_parent("frontends/headless/src/lib.rs"))

    def test_parser_uses_the_actual_parse_file_name(self):
        path = "src/mon-init.c"
        source = (ROOT / "engine/angband" / path).read_text()
        definitions = GEN.parse_functions(path, source)
        routes = GEN.parser_destinations(definitions, {path: source})
        self.assertEqual(routes[(path, "run_parse_pit")], "pit")
        self.assertEqual(routes[(path, "init_parse_pit")], "pit")
        self.assertEqual(routes[(path, "parse_lore_name")], "lore")
        self.assertNotIn("pits", set(routes.values()))


if __name__ == "__main__":
    unittest.main()
