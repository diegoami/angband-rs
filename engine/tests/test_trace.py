"""Static and guard-off checks for the trace patch series (T1.2).

T1.30 adds focused stale-command-pointer and traced 1,000-turn regressions when
ORACLE_TRACE_BIN names a Debug ANGBAND_TRACE build. The full eight-case
replay/determinism/mutation checks remain T1.29 (#154), after T1.4/T1.8 provide
the harness and references. No replay is skipped from that later task. This
module never writes into engine/angband.

Run: python3 -m unittest discover -s engine/tests -p 'test_trace.py'
"""

import hashlib
import os
from pathlib import Path
import re
import subprocess
import tempfile
import unittest
from unittest import mock

import test_frontend as frontend

ROOT = Path(__file__).resolve().parents[2]
ENGINE = ROOT / "engine"
PATCHES = ENGINE / "patches"
CONTRACT = (ROOT / "docs/TRACE-CONTRACT.md").read_text()

INHERITED_HASHES = {
    "01-frontend-registration.patch": "1a4986d472b0b82a9bc36ecd29f5b079abe38c4fa05856f59368d25bbdcc3dfa",
    "02-turn-callback.patch": "f506dc45c1cc974ab6a3b2aaaf7d2b51a657bff8540794dcb105b0921d01c5fb",
    "03-seeding.patch": "d3b5519d7ca2992646eccbfc2d3a87644b732098eb20d869aa777638ac38d4e9",
    "04-fixed-date.patch": "7f29c06854d6b015293fb0cd7b1bc0d4deba219411eaaac53ca6760136c117e1",
    "05-message-log.patch": "f2c74bae5a53403941df783a9baf65589c9935579007ab3799f2b711313fa7f3",
    "06-key-log.patch": "c2f137123ee618b851744b5027e157a687554768dbcc1d514cea388142e1d9dc",
    "07-command-boundary.patch": "cc5b859fc0cbc53c4291c1de1b1b82fbb11c50ed4957a42041ba85f92e8d7643",
}


def git(*args):
    return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True)


def without_observation_guards(text):
    """Blank BORG_HARNESS/USE_BORGH/ANGBAND_TRACE regions, preserving lines."""
    guards = ("BORG_HARNESS", "USE_BORGH", "ANGBAND_TRACE")
    frames = []
    active = True
    output = []
    for line in text.splitlines():
        stripped = line.strip()
        conditional = re.match(r"#\s*(if|ifdef|ifndef)\b(.*)", stripped)
        if conditional:
            kind, expression = conditional.groups()
            target = any(re.search(rf"\b{guard}\b", expression) for guard in guards)
            if target:
                if kind == "ifndef" and re.fullmatch(r"\s*(?:BORG_HARNESS|USE_BORGH|ANGBAND_TRACE)\s*", expression):
                    selected = True
                else:
                    # All three observation guards are undefined here. Any
                    # `defined(GUARD)`/#ifdef/#if expression using one is false.
                    selected = False
                frames.append({"target": True, "parent": active, "selected": selected})
                active = active and selected
                output.append("")
            else:
                frames.append({"target": False})
                output.append(line)
        elif re.match(r"#\s*else\b", stripped):
            if frames and frames[-1]["target"]:
                frame = frames[-1]
                frame["selected"] = not frame["selected"]
                active = frame["parent"] and frame["selected"]
                output.append("")
            else:
                output.append(line)
        elif re.match(r"#\s*elif\b", stripped):
            if frames and frames[-1]["target"]:
                raise AssertionError("a guarded #elif needs an explicit test rule")
            output.append(line)
        elif re.match(r"#\s*endif\b", stripped):
            if not frames:
                raise AssertionError("unmatched #endif in guarded source")
            frame = frames.pop()
            if frame["target"]:
                active = frame["parent"]
                output.append("")
            else:
                output.append(line)
        else:
            output.append(line if active else "")
    if frames:
        raise AssertionError("unclosed conditional in guarded source")
    return "\n".join(output) + "\n"


def canonical_c(text):
    """Canonical C token spacing, preserving strings, chars and token boundaries."""
    out = []
    i = 0
    state = "code"
    pending_space = False
    while i < len(text):
        c = text[i]
        if state == "code":
            if c.isspace():
                pending_space = True
                i += 1
                continue
            if pending_space and out and (out[-1].isalnum() or out[-1] == "_") and (c.isalnum() or c == "_"):
                out.append(" ")
            pending_space = False
            out.append(c)
            if c == '"':
                state = "string"
            elif c == "'":
                state = "char"
        else:
            out.append(c)
            quote = '"' if state == "string" else "'"
            if c == "\\" and i + 1 < len(text):
                i += 1
                out.append(text[i])
            elif c == quote:
                state = "code"
        i += 1
    return "".join(out).strip()


def c_functions(path, prefix):
    return {
        match.group(1): match.start()
        for match in re.finditer(
            rf"(?m)^(?:static\s+)?void\s+({prefix}[a-z0-9_]+)\s*\(", path.read_text()
        )
    }


def function_body(path, position):
    text = path.read_text()
    opening = text.find("{", position)
    if opening < 0:
        raise AssertionError(f"no function body in {path} at {position}")
    depth = 0
    for i in range(opening, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return text[opening + 1:i]
    raise AssertionError(f"unclosed function body in {path}")


class PatchSeriesTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.dest = Path(cls.tmp.name) / "tree"
        cls.applied = subprocess.run(
            [str(ENGINE / "apply-patches.sh"), str(cls.dest)],
            capture_output=True,
            text=True,
        )

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_inherited_patches_are_the_exact_pinned_bytes(self):
        for name, expected in INHERITED_HASHES.items():
            actual = hashlib.sha256((PATCHES / name).read_bytes()).hexdigest()
            self.assertEqual(actual, expected, name)

    def test_every_patch_declares_its_guard(self):
        patches = sorted(PATCHES.glob("*.patch"))
        expected = set(INHERITED_HASHES) | {
            "08-trace.patch", "09-rng-trace.patch",
            "10-oracle-registration.patch", "11-synthetic-start.patch",
        }
        self.assertEqual({patch.name for patch in patches}, expected)
        for patch in patches:
            header = patch.read_text().split("--- a/", 1)[0]
            self.assertIn("Guarded by", header, patch.name)

    def test_series_applies_without_touching_the_pristine_tree(self):
        self.assertEqual(self.applied.returncode, 0, self.applied.stderr)
        dirty = git("status", "--porcelain", "--", "engine/angband").stdout.strip()
        self.assertEqual(dirty, "", dirty)

    def test_guard_off_changed_sources_are_preprocessor_equivalent(self):
        """Compile the token streams, rather than using a fragile regex stripper."""
        changed = set()
        for patch in PATCHES.glob("*.patch"):
            changed.update(re.findall(r"(?m)^\+\+\+ b/(\S+\.c)$", patch.read_text()))
        self.assertTrue(changed)
        cc = os.environ.get("CC", "cc")
        for relative in sorted(changed):
            outputs = []
            for tree in (ENGINE / "angband", self.dest):
                source = tree / relative
                text = source.read_text()
                if tree == self.dest:
                    text = without_observation_guards(text)
                    if relative == "src/mon-make.c":
                        # Patch 04 splits declaration from initialisation solely to
                        # put its guarded assignment in between. Restore only that
                        # exact declared transformation (and require one match).
                        text, replacements = re.subn(
                            r"\tstruct tm \*date;\n(?:[ \t]*\n)*\tdate = localtime\(&cur_time\);",
                            "\tstruct tm *date = localtime(&cur_time);",
                            text,
                        )
                        self.assertEqual(replacements, 1, "patch 04's declared split is missing")
                result = subprocess.run(
                    [cc, "-E", "-P", "-Wno-builtin-macro-redefined", "-D__LINE__=0", "-x", "c", "-I", "src", "-"],
                    input=text,
                    cwd=tree,
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(result.returncode, 0, f"{relative}: {result.stderr}")
                # __LINE__ is fixed because guarded additions move source lines.
                # Other C tokens, including string/char contents and statement
                # boundaries, remain ordered and exact.
                outputs.append(canonical_c(result.stdout))
            self.assertEqual(outputs[0], outputs[1], f"{relative}: guard-off C differs")

    def test_no_build_output_is_written_into_the_pristine_tree(self):
        self.assertEqual(git("status", "--porcelain", "--", "engine/angband").stdout.strip(), "")


class ContractTest(unittest.TestCase):
    def test_every_writer_definition_is_named(self):
        writers = {}
        for name in ("save.c", "savefile.c"):
            writers.update(c_functions(ENGINE / "angband/src" / name, "wr_"))
        expected = {
            "wr_description", "wr_item", "wr_monster", "wr_trap",
            "wr_randomizer", "wr_options", "wr_messages", "wr_monster_memory",
            "wr_object_memory", "wr_quests", "wr_player", "wr_ignore", "wr_misc",
            "wr_artifacts", "wr_player_hp", "wr_player_spells", "wr_gear_aux",
            "wr_gear", "wr_stores", "wr_dungeon_aux", "wr_objects_aux",
            "wr_monsters_aux", "wr_traps_aux", "wr_dungeon", "wr_objects",
            "wr_monsters", "wr_traps", "wr_chunks", "wr_history",
            "wr_byte", "wr_u16b", "wr_s16b", "wr_u32b", "wr_s32b", "wr_string",
        }
        self.assertEqual(set(writers), expected)
        for writer in writers:
            self.assertIn(f"`{writer}`", CONTRACT, writer)

    def test_every_saver_table_writer_is_named(self):
        text = (ENGINE / "angband/src/savefile.c").read_text()
        table = text.split("} savers[] = {", 1)[1].split("};", 1)[0]
        saver_writers = re.findall(r'\{\s*"[^"]+",\s*(wr_[a-z_]+)\s*,', table)
        self.assertEqual(len(saver_writers), 21)
        self.assertEqual(len(set(saver_writers)), 21)
        for writer in saver_writers:
            self.assertIn(f"`{writer}`", CONTRACT, writer)

    def test_stale_writer_declarations_are_not_invented_as_writers(self):
        for writer in ("wr_randarts", "wr_ghost", "wr_monster_groups", "rd_monster_groups"):
            self.assertIn(f"`{writer}`", CONTRACT)
        self.assertNotIn("void wr_randarts(", (ENGINE / "angband/src/save.c").read_text())

    def test_writer_field_inventory_is_present(self):
        """Every field passed to a wr_* call occurs in its writer's contract row/section."""
        path = ENGINE / "angband/src/save.c"
        missing = []
        for writer, position in c_functions(path, "wr_").items():
            body = function_body(path, position)
            fields = set()
            for statement in body.split(";"):
                if not re.search(r"\bwr_(?:byte|u16b|s16b|u32b|s32b|string)\s*\(", statement):
                    continue
                for expression in re.findall(r"\b([A-Za-z_]\w*(?:->|\.)[A-Za-z_]\w*(?:\[[^]]+\])?(?:(?:->|\.)[A-Za-z_]\w*(?:\[[^]]+\])?)*)", statement):
                    for field in re.findall(r"(?:->|\.)([A-Za-z_]\w*)", expression):
                        fields.add(field)
            for field in fields:
                if not re.search(rf"\b{re.escape(field)}\b", CONTRACT):
                    missing.append(f"{writer}: {field}")
        self.assertEqual(missing, [])

    def test_normative_line_formats_and_coverage_rules_are_present(self):
        for text in (
            "ANGBAND_TRACE 1 <point> <turn> <depth>",
            "ANGBAND_RNG 1 <sequence> <bound> <result>",
            "message_add", "light", "view/seen", "Command queue", "persisted chunks",
            "Pointer liveness", "[cmd_tail, cmd_head)", "repeat_allowed", "never dereferenced",
            "Target", "real and known", "savefile.c:savers:103-129",
        ):
            self.assertIn(text, CONTRACT)


class TraceReplayTest(unittest.TestCase):
    """Focused T1.30 regressions; T1.29 owns the complete replay matrix."""

    def setUp(self):
        binary = os.environ.get("ORACLE_TRACE_BIN")
        if not binary:
            self.skipTest("set ORACLE_TRACE_BIN to a Debug ANGBAND_TRACE build")
        with mock.patch.dict(os.environ, {"ORACLE_BIN": binary}):
            self.driver = frontend.Driver()

    def tearDown(self):
        self.driver.close()

    def assert_success(self, result, output, reason):
        self.assertEqual(
            result.returncode, 0,
            f"stdout={result.stdout!r}\nstderr={result.stderr!r}",
        )
        value = frontend.summary(output)
        self.assertEqual(value["status"], 0)
        self.assertEqual(value["stop_reason"], reason)
        for name in ("keys.log", "messages.log", "state.log", "commands.log", "trace.log"):
            self.assertTrue((output / name).is_file(), name)
        self.assertGreater((output / "trace.log").stat().st_size, 0)
        return value

    def test_unused_slot_never_dereferences_a_stale_item(self):
        case, _ = self.driver.replay_case(
            "smoke-borg-rs", "smoke-warrior-1", turns=1, exact=True
        )
        with mock.patch.dict(os.environ, {"ANGBAND_TRACE_TEST_STALE_COMMAND": "1"}):
            result, output = self.driver.run(case=case, timeout=120)
        self.assert_success(result, output, "turns")
        # The marker proves the opt-in hook really copied an unused slot and
        # passed its deliberately invalid pointer through the non-live encoder.
        self.assertIn(b"ANGBAND_TRACE_TEST_STALE_COMMAND slot=", result.stderr)

    def test_traced_1000_turn_walk_matches_keys_state_and_summary(self):
        case, _ = self.driver.replay_case(
            "smoke-borg-rs", "smoke-warrior-1", turns=1000, exact=True
        )
        result, output = self.driver.run(case=case, timeout=120)
        value = self.assert_success(result, output, "turns")
        self.assertEqual(value["game_turns"], 1000)
        self.assertEqual(value["keys"], 408)
        expected_keys = frontend.read_reference(
            "smoke-borg-rs", "smoke-warrior-1", "keys.log.xz"
        ).splitlines(keepends=True)
        expected_state = frontend.read_reference(
            "smoke-borg-rs", "smoke-warrior-1", "state.log.xz"
        ).splitlines(keepends=True)
        self.assertEqual((output / "keys.log").read_bytes(), b"".join(expected_keys[:408]))
        self.assertEqual((output / "state.log").read_bytes(), b"".join(expected_state[:408]))
        for line in (output / "trace.log").read_text().splitlines():
            self.assertTrue(line.startswith("ANGBAND_TRACE 1 "), line)


if __name__ == "__main__":
    unittest.main()
