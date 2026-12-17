"""T1.7 exhaustive data/options/graphics capture checks.

Build with harness/build.sh, then run:
  python3 -m unittest discover -s engine/tests -p 'test_data_dump.py' -v

ANGBAND_BIN may select another oracle build. References are never overwritten.
"""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
OUTPUTS = (
    "data-after-store-init.jsonl", "data-after-init.jsonl", "data-after-textui-init.jsonl",
    "options.jsonl", "graphics.jsonl",
)
# What textui_init() adds to the end of init_angband(): the pref files' visuals, the
# knowledge menus and the keymap (T2.35, the M1 review's finding F22).
TEXTUI_TABLES = {
    "visual_monsters", "visual_objects", "visual_features", "visual_traps",
    "visual_flavors", "ui_knowledge_state", "keymap_state",
}
TEXTUI_ONLY = {"keymaps", "ui_monster_categories"}


class DataDumpTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        configured = os.environ.get("ANGBAND_BIN")
        cls.binary = Path(configured) if configured else ROOT / "build/oracle/game/angband"
        if not cls.binary.is_file():
            raise AssertionError(f"no oracle binary at {cls.binary}; build it first")
        cls.binary = cls.binary.resolve()
        cls.tmp = tempfile.TemporaryDirectory(prefix="oracle-data-dump-")
        cls.root = Path(cls.tmp.name)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def capture(self, suffix):
        case = self.root / f"data-{suffix}.case"
        case.write_text(
            "seed 1\n--\n"
            "dump-data after-store-init\n"
            "dump-data after-init\n"
            "dump-data after-textui-init\n"
            "dump-options\ndump-graphics\nquit\n"
        )
        output = self.root / suffix
        environment = os.environ.copy()
        environment.update({"ANGBAND_BIN": str(self.binary), "RUN_TIMEOUT_SECONDS": "120"})
        result = subprocess.run(
            [str(ROOT / "harness/run.sh"), str(output), str(case)],
            cwd=ROOT, env=environment, capture_output=True, timeout=150,
        )
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
        return {name: (output / name).read_bytes() for name in OUTPUTS}

    @staticmethod
    def jsonl(data):
        return [json.loads(line) for line in data.decode("utf-8").splitlines()]

    def check_data(self, data, boundary):
        self.assertNotIn("partial-table-access", data.decode("utf-8"))
        rows = self.jsonl(data)
        self.assertTrue(rows)
        header = rows[0]
        self.assertEqual(header["record"], "header")
        self.assertEqual(header["format"], "angband-rs/data-dump@1")
        self.assertEqual(header["boundary"], boundary)
        for key in ("engine_upstream", "source_sha256", "binary_sha256", "cc", "arg_order"):
            self.assertTrue(header["build"].get(key), key)
        self.assertEqual(header["build"]["arg_order"], "rtl")
        tables = {row["table"]: row["count"] for row in rows if row.get("record") == "table"}
        required = {
            "objects", "object_bases", "artifacts", "egos", "flavors", "activations",
            "slays", "brands", "curses", "monsters", "monster_bases", "monster_spells",
            "blow_methods", "blow_effects", "pain_messages", "pits", "lore", "features",
            "traps", "projections", "player_races", "player_classes", "bodies", "shapes",
            "realms", "history_charts", "quests", "timed_effects", "player_properties",
            "stores", "z_info", "cave_profiles", "ui_entries", "ui_entry_renderers",
            "ui_knowledge_state", "visuals_cyclers", "visuals_flickers",
            "visuals_race_cycles", "alloc_race_table", "alloc_ego_table", "money_type",
            "obj_alloc", "obj_alloc_great", "obj_total_tval", "obj_total_tval_great",
        }
        self.assertTrue(required <= tables.keys(), sorted(required - tables.keys()))
        self.assertGreaterEqual(len(tables), 60)
        self.assertTrue(all(count > 0 for count in tables.values()))
        ui_state = next(row for row in rows if row.get("record") == "entry" and row.get("table") == "ui_knowledge_state")
        keymap_state = next(row for row in rows if row.get("record") == "entry" and row.get("table") == "keymap_state")
        if boundary == "after-textui-init":
            self.assertTrue(ui_state["fields"]["initialized"])
            self.assertIn("ui_monster_categories", tables)
            self.assertGreater(tables["ui_monster_categories"], 0)
            self.assertTrue(keymap_state["fields"]["initialized"])
            self.assertEqual(tables["keymaps"], 259)
        else:
            # textui_init() has not run: no knowledge menus, no keymap
            self.assertFalse(ui_state["fields"]["initialized"])
            self.assertNotIn("ui_monster_categories", tables)
            self.assertFalse(keymap_state["fields"]["initialized"])
            self.assertNotIn("keymaps", tables)
        for table, count in tables.items():
            entries = [row for row in rows if row.get("record") == "entry" and row.get("table") == table]
            self.assertEqual(len(entries), count, table)
            self.assertEqual([entry["index"] for entry in entries], list(range(count)), table)
            self.assertTrue(all(isinstance(entry.get("fields"), dict) for entry in entries), table)
        z_info = next(row["fields"] for row in rows
            if row.get("record") == "entry" and row.get("table") == "z_info")
        for table, field in (
            ("objects", "k_max"), ("artifacts", "a_max"), ("egos", "e_max"),
            ("monsters", "r_max"), ("traps", "trap_max"), ("curses", "curse_max"),
            ("slays", "slay_max"), ("brands", "brand_max"), ("activations", "act_max"),
            ("projections", "projection_max"), ("object_properties", "property_max"),
            ("shapes", "shape_max"), ("pits", "pit_max"),
        ):
            self.assertEqual(tables[table], z_info[field], (table, field))

    def entries(self, data):
        tables = {}
        for row in self.jsonl(data)[1:]:
            if row.get("record") == "entry":
                tables.setdefault(row["table"], []).append(row["fields"])
        return tables

    def check_boundaries_relate(self, outputs):
        """What each boundary adds to the one before it, at the pin."""
        store = self.entries(outputs["data-after-store-init.jsonl"])
        init = self.entries(outputs["data-after-init.jsonl"])
        textui = self.entries(outputs["data-after-textui-init.jsonl"])
        # nothing between store_init and the end of init_angband changes a dumped table
        self.assertEqual(init, store)
        # textui_init() adds the knowledge menus and the keymap and rewrites the visuals
        self.assertEqual(set(textui) - set(init), TEXTUI_ONLY)
        self.assertEqual(set(init) - set(textui), set())
        changed = {table for table in init if init[table] != textui[table]}
        self.assertEqual(changed, TEXTUI_TABLES)

    def test_the_true_init_boundary_is_where_main_c_calls_textui_init(self):
        """The after-init hook is the first status event of textui_init(); this fails if
        upstream's order, or that first message, ever changes."""
        main = (ROOT / "engine/angband/src/main.c").read_text()
        self.assertRegex(main, r"init_angband\(\);\s*textui_init\(\);")
        init = (ROOT / "engine/angband/src/ui-init.c").read_text()
        body = init[init.index("void textui_init(void)"):]
        first_event = body[body.index("event_signal_message"):]
        self.assertTrue(
            first_event.startswith('event_signal_message(EVENT_INITSTATUS, 0, "Loading basic pref file...")'),
            first_event[:120],
        )
        source = (ROOT / "engine/frontend/main-oracle.c").read_text()
        self.assertIn('#define ORACLE_TEXTUI_FIRST_STATUS "Loading basic pref file..."', source)

    def test_both_boundaries_twice_and_options_graphics(self):
        first = self.capture("a")
        second = self.capture("b")
        self.assertEqual(first, second)
        self.check_data(first["data-after-store-init.jsonl"], "after-store-init")
        self.check_data(first["data-after-init.jsonl"], "after-init")
        self.check_data(first["data-after-textui-init.jsonl"], "after-textui-init")
        self.check_boundaries_relate(first)
        options = self.jsonl(first["options.jsonl"])
        self.assertTrue(options)
        self.assertTrue(all(row["record"] == "option" for row in options))
        self.assertEqual(len({row["name"] for row in options}), len(options))
        for row in options:
            self.assertIsInstance(row["default"], bool)
            self.assertIsInstance(row["page"], int)
            self.assertIn("description", row)
            self.assertIn("kind", row)
        graphics = self.jsonl(first["graphics.jsonl"])
        self.assertTrue(graphics)
        self.assertTrue(all(row["record"] == "graphics" for row in graphics))
        for row in graphics:
            self.assertIn("menuname", row)
            self.assertIn("path", row)
            self.assertIn("pref", row)


if __name__ == "__main__":
    unittest.main()
