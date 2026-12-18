"""Mutation tests for scripts/check-types.py (T2.29, #212).

The M1 review changed a constant, a width, a discriminant or a default of the Rust
frame and found `check-types.py` still reporting OK. Each test copies the frame
(`angband/src`), applies one such mutation and requires the checker to fail and to
name it; the unmutated copy must pass. The C side is the real pinned tree.
"""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/check-types.py"
ENGINE = ROOT / "engine/angband"

# (name, file, old text, new text, text the failure must contain)
MUTATIONS = [
    ("PY_MAX_LEVEL", "player/types.rs",
     "pub const PY_MAX_LEVEL: usize = 50;", "pub const PY_MAX_LEVEL: usize = 51;",
     "PY_MAX_LEVEL is 51, the C compiler says 50"),
    ("SQUARE_SIZE formula", "types/cave.rs",
     "pub const SQUARE_SIZE: usize = SQUARE_MAX.div_ceil(8);",
     "pub const SQUARE_SIZE: usize = SQUARE_MAX.div_ceil(2);",
     "SQUARE_SIZE is 11, the C compiler says 3"),
    ("flag_size formula", "types/misc.rs",
     "    n.div_ceil(8)\n}", "    n.div_ceil(7)\n}",
     "OF_SIZE is 6, the C compiler says 5"),
    ("ANGBAND_TERM_MAX", "ui/types.rs",
     "pub const ANGBAND_TERM_MAX: usize = 8;", "pub const ANGBAND_TERM_MAX: usize = 9;",
     "ANGBAND_TERM_MAX is 9, the C compiler says 8"),
    ("OPT_MAX formula", "types/option.rs",
     "pub const OPT_MAX: usize = OPT_COUNT;", "pub const OPT_MAX: usize = OPT_COUNT + 1;",
     "OPT_MAX is 47, the C compiler says 46"),
    ("Bitflag width", "types/misc.rs",
     "pub type Bitflag = u8;", "pub type Bitflag = u16;",
     "Bitflag is u16, but C bitflag is u8"),
    ("Errr alias", "types/misc.rs",
     "pub type Errr = i32;", "pub type Errr = i64;",
     "Errr is i64, but C errr is i32"),
    ("Quark alias", "obj/types.rs",
     "pub type Quark = usize;", "pub type Quark = u32;",
     "Quark is u32, but C quark_t is usize"),
    ("event discriminant", "types/event.rs",
     "    EVENT_STATS,\n", "    EVENT_STATS = 40,\n",
     "GameEventType::EVENT_STATS is 40, the C compiler says 1"),
    ("RandomValue.dice", "types/misc.rs",
     "    pub dice: i32,\n    pub sides: i32,", "    pub dice: i64,\n    pub sides: i32,",
     "RandomValue: fields differ"),
    ("ID width", "types/misc.rs",
     'id_type!(ObjectKindId, u32, "object_kind.kidx");',
     'id_type!(ObjectKindId, u16, "object_kind.kidx");',
     "ID ObjectKindId is u16, but the C scalar"),
    ("Player default", "player/types.rs",
     "            hitdie: 0,\n", "            hitdie: 1,\n",
     "Default for Player: hitdie starts as `1`, not the C's zero"),
    ("enum default variant", "ui/types.rs",
     "    #[default]\n    GAME_LOAD,\n    GAME_NEW,", "    GAME_LOAD,\n    #[default]\n    GAME_NEW,",
     "GameModeType's #[default] GAME_NEW is 1, not the C's zero"),
    ("UiEvent default", "ui/types.rs",
     "Self::Other(UiEventType::EVT_NONE)", "Self::Other(UiEventType::EVT_KBRD)",
     "Default for UiEvent is UiEventType::EVT_KBRD = 1, not the C's zero"),
    ("record field of a newly checked record", "ui/types.rs",
     "pub struct Keypress {\n    pub r#type: UiEventType,\n    pub code: Keycode,",
     "pub struct Keypress {\n    pub r#type: UiEventType,",
     "ui-event.h:keypress -> Keypress: fields differ"),
    ("a frame constant the C does not define", "ui/types.rs",
     "pub const ANGBAND_TERM_MAX: usize = 8;",
     "pub const ANGBAND_TERM_MAX: usize = 8;\npub const NOT_IN_THE_C: usize = 3;",
     "constant NOT_IN_THE_C is not defined by the pinned C"),
    ("an unaccounted frame type", "ui/types.rs",
     "pub const ANGBAND_TERM_MAX: usize = 8;",
     "pub const ANGBAND_TERM_MAX: usize = 8;\n\npub struct Surprise {\n    pub x: i32,\n}",
     "struct Surprise is neither a compared C record"),
    ("an enum variant the C lacks", "ui/types.rs",
     "    GAME_NEW,\n", "    GAME_NEW,\n    GAME_INVENTED,\n",
     "enum variant GAME_INVENTED is not defined by the pinned C"),
    # F23: the command identities the transcript hashes are pinned to the C's
    ("CmdCode discriminant", "types/cmd.rs",
     "    CMD_NEWGAME,\n", "    CMD_NEWGAME = 7,\n",
     "CmdCode::CMD_NEWGAME is 7, the C compiler says 2"),
    ("CmdContext discriminant", "types/cmd.rs",
     "    CTX_STORE,\n", "    CTX_STORE = 9,\n",
     "CmdContext::CTX_STORE is 9, the C compiler says 3"),
    # F23: the option constants are the one declared rename (`OPT_center_player` in C,
    # `OPT_CENTER_PLAYER` here); spelling one as the C does is a missing constant
    ("an option constant spelled as the C spells it", "list/options.rs",
     "pub const OPT_CENTER_PLAYER: i32 = 16;", "pub const OPT_center_player: i32 = 16;",
     "wrong or missing OPT_CENTER_PLAYER = 16"),
]


def run_checker(rust_root):
    return subprocess.run(
        ["python3", str(SCRIPT), "--engine-root", str(ENGINE), "--rust-root", str(rust_root)],
        capture_output=True, text=True,
    )


class MutationTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory(prefix="check-types-")
        cls.base = Path(cls.tmp.name)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def frame(self, name):
        target = self.base / name
        shutil.copytree(ROOT / "angband/src", target)
        return target

    def test_the_unmutated_frame_passes_and_reports_what_it_compared(self):
        result = run_checker(self.frame("clean"))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertRegex(result.stdout, r"C-compiler values: \d+ constants, \d+ enum discriminants")
        self.assertRegex(result.stdout, r"\b13\d C records")

    def test_every_reported_mutation_fails_and_is_named(self):
        for index, (name, relative, old, new, expected) in enumerate(MUTATIONS):
            with self.subTest(mutation=name):
                frame = self.frame(f"mutation-{index}")
                path = frame / relative
                text = path.read_text()
                self.assertIn(old, text, f"the mutation `{name}` no longer applies")
                path.write_text(text.replace(old, new, 1))
                result = run_checker(frame)
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn(expected, result.stderr)
                shutil.rmtree(frame)


class ExplicitTablesTest(unittest.TestCase):
    """An exclusion needs evidence, and an unused one is an error."""

    def load(self):
        import importlib.util
        spec = importlib.util.spec_from_file_location("check_types", SCRIPT)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def test_every_exclusion_and_exception_carries_its_evidence(self):
        module = self.load()
        for table in (module.FRAME_EXCLUSIONS, module.DEFAULT_EXCEPTIONS, module.RUST_ONLY_CONSTANTS):
            for key, evidence in table.items():
                self.assertGreater(len(evidence.strip()), 20, key)
        for name, (_, narrowed) in module.ID_WIDTHS.items():
            self.assertTrue(narrowed is None or len(narrowed) > 20, name)

    def test_a_stale_exclusion_is_an_error(self):
        module = self.load()
        module.FRAME_EXCLUSIONS["NoSuchType"] = "an exclusion whose type no longer exists in the frame"
        errors = []
        module.check_frame_coverage(ENGINE, ROOT / "angband/src", errors)
        self.assertTrue(any("NoSuchType" in e for e in errors), errors)


if __name__ == "__main__":
    unittest.main()


class ConstantNameTest(unittest.TestCase):
    """F23: `constant_token` renames a lower-case entry for the options list only."""

    @classmethod
    def setUpClass(cls):
        import importlib.util
        spec = importlib.util.spec_from_file_location("check_types", SCRIPT)
        cls.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.module)

    def test_the_options_list_is_upper_cased_by_declaration(self):
        token = self.module.constant_token
        self.assertEqual(token("center_player, \"Center the map\", INTERFACE, false", "options"), "CENTER_PLAYER")
        self.assertEqual(token("none, \"\", SPECIAL, false", "options"), "NONE")

    def test_any_other_lower_case_constant_is_an_error_not_a_pass(self):
        token = self.module.constant_token
        for slug in ("effects", "stats", "tvals", None):
            with self.subTest(slug=slug):
                with self.assertRaisesRegex(ValueError, "not upper case"):
                    token("center_player, x", slug)
        self.assertEqual(token("STR, 0", "stats"), "STR")
        self.assertEqual(token('"name", BIG', "tvals"), "BIG")
        with self.assertRaises(ValueError):
            token('"name", Big', "tvals")
