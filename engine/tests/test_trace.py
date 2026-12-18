"""Static and guard-off checks for the trace patch series (T1.2).

T1.30 adds focused stale-command-pointer and traced 1,000-turn regressions when
ORACLE_TRACE_BIN names a Debug ANGBAND_TRACE build. The full eight-case
replay/determinism/mutation checks remain T1.29 (#154), after T1.4/T1.8 provide
the harness and references. No replay is skipped from that later task. This
module never writes into engine/angband.

Run: python3 -m unittest discover -s engine/tests -p 'test_trace.py'
"""

import concurrent.futures
import hashlib
import json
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
        case, _ = self.driver.replay_case("smoke-warrior-1", turns=1, exact=True)
        with mock.patch.dict(os.environ, {"ANGBAND_TRACE_TEST_STALE_COMMAND": "1"}):
            result, output = self.driver.run(case=case, timeout=120)
        self.assert_success(result, output, "turns")
        # The marker proves the opt-in hook really copied an unused slot and
        # passed its deliberately invalid pointer through the non-live encoder.
        self.assertIn(b"ANGBAND_TRACE_TEST_STALE_COMMAND slot=", result.stderr)

    def test_traced_1000_turn_walk_matches_keys_state_and_summary(self):
        case, _ = self.driver.replay_case("smoke-warrior-1", turns=1000, exact=True)
        result, output = self.driver.run(case=case, timeout=120)
        value = self.assert_success(result, output, "turns")
        self.assertEqual(value["game_turns"], 1000)
        self.assertEqual(value["keys"], 408)
        expected_keys = frontend.read_reference(
            "smoke-warrior-1", "keys.log.xz"
        ).splitlines(keepends=True)
        expected_state = frontend.read_reference(
            "smoke-warrior-1", "state.log.xz"
        ).splitlines(keepends=True)
        self.assertEqual((output / "keys.log").read_bytes(), b"".join(expected_keys[:408]))
        self.assertEqual((output / "state.log").read_bytes(), b"".join(expected_state[:408]))
        for line in (output / "trace.log").read_text().splitlines():
            self.assertTrue(line.startswith("ANGBAND_TRACE 1 "), line)


class ConfiguredDriver(frontend.Driver):
    """A Driver with an explicit binary, avoiding process-global ORACLE_BIN."""

    def __init__(self, binary):
        super().__init__(binary=binary)


def result_error(label, result):
    stdout = result.stdout.decode("utf-8", "replace")
    stderr = result.stderr.decode("utf-8", "replace")
    return (
        f"{label}: process status {result.returncode}; "
        f"stdout={stdout!r}\nstderr={stderr!r}"
    )


def validate_run(label, result, output, reference, traced, complete_reference=True):
    if result.returncode != 0:
        raise AssertionError(result_error(label, result))
    value = frontend.summary(output)
    if value["status"] != 0 or value["stop_reason"] != reference["stop_reason"]:
        raise AssertionError(f"{label}: unsuccessful summary {value}")
    for name in ("keys.log", "messages.log", "state.log", "commands.log"):
        if not (output / name).is_file():
            raise AssertionError(f"{label}: missing {name}")
    if traced:
        for name in ("trace.log", "rng.log"):
            if not (output / name).is_file() or (output / name).stat().st_size == 0:
                raise AssertionError(f"{label}: missing or empty {name}")
    keys = ("game_turns", "keys", "game_rng", "game_options") if complete_reference else ("game_options",)
    for key in keys:
        if value[key] != reference[key]:
            raise AssertionError(f"{label}: {key} differs from the pinned reference")
    return value


def assert_same_bytes(label, first, second, names):
    for name in names:
        left = first / name
        right = second / name
        if not left.is_file() or not right.is_file():
            raise AssertionError(f"{label}: missing {name}")
        if left.read_bytes() != right.read_bytes():
            raise AssertionError(f"{label}: {name} differs")


def compare_without_trace_provenance(label, off, traced):
    assert_same_bytes(
        label,
        off,
        traced,
        ("keys.log", "messages.log", "state.log", "commands.log"),
    )
    left = frontend.summary(off)
    right = frontend.summary(traced)
    keys = (set(left) | set(right)) - {"trace", "trace_dir", "wall_seconds"}
    for key in sorted(keys):
        if left.get(key) != right.get(key):
            raise AssertionError(f"{label}: summary field {key} changed with tracing")


class CompleteTraceMatrixTest(unittest.TestCase):
    """The complete T1.29 gate. No case is skipped when this class is enabled."""

    @classmethod
    def setUpClass(cls):
        if os.environ.get("ANGBAND_TRACE_FULL") != "1":
            raise unittest.SkipTest(
                "set ANGBAND_TRACE_FULL=1 for the complete eight-case T1.29 gate"
            )
        cls.off_binary = Path(
            os.environ.get("ORACLE_TRACE_OFF_BIN", str(ROOT / "build/oracle/game/angband"))
        ).resolve()
        cls.debug_binary = Path(
            os.environ.get(
                "ORACLE_TRACE_DEBUG_BIN",
                os.environ.get(
                    "ORACLE_TRACE_BIN", str(ROOT / "build/oracle-trace-debug/game/angband")
                ),
            )
        ).resolve()
        for binary in (cls.off_binary, cls.debug_binary):
            if not binary.is_file():
                raise AssertionError(f"complete trace gate requires {binary}")

    def run_case(self, name):
        label = name
        off_driver = ConfiguredDriver(self.off_binary)
        debug_driver = ConfiguredDriver(self.debug_binary)
        try:
            reference = json.loads(frontend.read_reference(name, "summary.json"))
            case, _ = off_driver.replay_case(
                name, turns=reference["game_turns"], exact=False
            )
            off_result, off_output = off_driver.run(case=case, timeout=1200)
            validate_run(label + " trace-off", off_result, off_output, reference, False)
            for log in ("keys.log", "state.log"):
                expected = frontend.read_reference(name, log + ".xz")
                actual = (off_output / log).read_bytes()
                if actual != expected:
                    raise AssertionError(f"{label}: trace-off {log} differs from the reference")

            first_result, first_output = debug_driver.run(case=case, timeout=1200)
            validate_run(label + " debug first", first_result, first_output, reference, True)
            compare_without_trace_provenance(label + " off/debug first", off_output, first_output)
            second_result, second_output = debug_driver.run(case=case, timeout=1200)
            validate_run(label + " debug second", second_result, second_output, reference, True)
            compare_without_trace_provenance(label + " off/debug second", off_output, second_output)

            comparison_root = debug_driver.root / "diff"
            comparison_root.mkdir()
            left = comparison_root / "left"
            right = comparison_root / "right"
            left.mkdir()
            right.mkdir()
            for source, destination in ((first_output, left), (second_output, right)):
                for path in source.iterdir():
                    if path.is_file():
                        destination.joinpath(path.name).write_bytes(path.read_bytes())
            comparison = subprocess.run(
                [str(ROOT / "harness/diff"), str(left), str(right)],
                capture_output=True,
                text=True,
            )
            if comparison.returncode != 0:
                raise AssertionError(
                    f"{label}: repeat-run difference\n{comparison.stdout}{comparison.stderr}"
                )
            return f"{label}: trace-off and two Debug trace/RNG runs passed"
        except subprocess.TimeoutExpired as error:
            raise AssertionError(f"{label}: timeout after {error.timeout} seconds") from error
        finally:
            off_driver.close()
            debug_driver.close()

    def test_all_eight_cases_replay_and_two_debug_runs_are_deterministic(self):
        work = frontend.smoke_cases()
        if len(work) != 8:
            raise AssertionError(f"expected eight smoke cases, found {work}")
        failures = []
        # Independent ConfiguredDriver roots make this safe. Two workers avoid
        # oversubscribing the four-CPU CI runner while retaining every full case.
        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as executor:
            futures = [executor.submit(self.run_case, name) for name in work]
            for future in concurrent.futures.as_completed(futures):
                try:
                    print(future.result(), flush=True)
                except Exception as error:
                    failures.append(str(error))
        if failures:
            self.fail("\n\n".join(failures))

    def test_one_c_field_mutation_changes_only_its_player_digest(self):
        with tempfile.TemporaryDirectory(prefix="oracle-field-mutation-") as temporary:
            build = Path(temporary) / "build"
            configure = subprocess.run(
                [
                    "cmake",
                    "-S",
                    str(ENGINE),
                    "-B",
                    str(build),
                    "-DCMAKE_BUILD_TYPE=Debug",
                    "-DCMAKE_C_FLAGS=-DANGBAND_TRACE",
                ],
                capture_output=True,
                text=True,
                timeout=120,
            )
            self.assertEqual(configure.returncode, 0, configure.stderr)
            source = build / "tree/src/angband-trace-impl.h"
            original = 'TRACE_I16(&h, "chp", player->chp);'
            text = source.read_text()
            self.assertEqual(text.count(original), 1)
            source.write_text(text.replace(original, 'TRACE_I16(&h, "chp", player->chp + 1);'))
            compiled = subprocess.run(
                ["cmake", "--build", str(build), "-j2"],
                capture_output=True,
                text=True,
                timeout=180,
            )
            self.assertEqual(compiled.returncode, 0, compiled.stderr + compiled.stdout[-4000:])

            normal_driver = ConfiguredDriver(self.debug_binary)
            mutated_driver = ConfiguredDriver(build / "game/angband")
            try:
                case, reference = normal_driver.replay_case(
                    "smoke-warrior-1", turns=1, exact=True
                )
                normal_result, normal_output = normal_driver.run(case=case, timeout=120)
                validate_run(
                    "normal one-turn", normal_result, normal_output, reference, True, False
                )
                mutated_result, mutated_output = mutated_driver.run(case=case, timeout=120)
                validate_run(
                    "mutated one-turn", mutated_result, mutated_output, reference, True, False
                )
                assert_same_bytes(
                    "field mutation leaves play unchanged",
                    normal_output,
                    mutated_output,
                    ("keys.log", "messages.log", "state.log", "commands.log", "rng.log"),
                )
                normal_lines = (normal_output / "trace.log").read_text().splitlines()
                mutated_lines = (mutated_output / "trace.log").read_text().splitlines()
                self.assertEqual(len(normal_lines), len(mutated_lines))
                differences = 0
                for index, (left, right) in enumerate(zip(normal_lines, mutated_lines), 1):
                    if left == right:
                        continue
                    left_fields = left.split()
                    right_fields = right.split()
                    self.assertEqual(len(left_fields), 11)
                    self.assertEqual(len(right_fields), 11)
                    for field in list(range(5)) + list(range(6, 11)):
                        self.assertEqual(
                            left_fields[field], right_fields[field],
                            f"observation {index}: non-player field {field} changed",
                        )
                    self.assertNotEqual(left_fields[5], right_fields[5])
                    differences += 1
                self.assertGreater(differences, 0, "the chp mutation changed no observation")

                left = Path(temporary) / "left"
                right = Path(temporary) / "right"
                for directory, output in ((left, normal_output), (right, mutated_output)):
                    directory.mkdir()
                    for path in output.iterdir():
                        if path.is_file():
                            directory.joinpath(path.name).write_bytes(path.read_bytes())
                comparison = subprocess.run(
                    [str(ROOT / "harness/diff"), str(left), str(right)],
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(comparison.returncode, 1)
                self.assertIn("first observation differs", comparison.stdout)
                self.assertIn("player: A=", comparison.stdout)
            finally:
                normal_driver.close()
                mutated_driver.close()

    # T2.30 (M1 review finding F17): the one-field player check above is one field,
    # one domain, one turn. This one changes a field of each digest, and three of the
    # running-only state the savefile does not write (SPEC section 4), in one build
    # tree, and requires that exactly that digest of the observation moves.
    MUTATIONS = (
        # (label, file in the patched tree, the C text, its mutation, observation field)
        ("player: current hit points", "angband-trace-impl.h",
         'TRACE_I16(&h, "chp", player->chp);', 'TRACE_I16(&h, "chp", player->chp + 1);', 5),
        ("level: the chunk's reproduction count", "angband-trace-impl.h",
         'TRACE_I32(h, "num_repro", c->num_repro);', 'TRACE_I32(h, "num_repro", c->num_repro + 1);', 6),
        ("monsters: a race's maximum number", "angband-trace-impl.h",
         'TRACE_U8(&h, "race.max_num", r_info[i].max_num);',
         'TRACE_U8(&h, "race.max_num", (uint8_t)(r_info[i].max_num + 1));', 7),
        ("objects: an object's stack size", "angband-trace-impl.h",
         'TRACE_U8(h, "number", obj->number);', 'TRACE_U8(h, "number", (uint8_t)(obj->number + 1));', 8),
        ("rng: Rand_value", "z-rand.c",
         'angband_trace_hash_u32(h, Rand_value);', 'angband_trace_hash_u32(h, Rand_value + 1);', 9),
        ("running-only: a square's light", "angband-trace-impl.h",
         'TRACE_I32(h, "square.light", s->light);', 'TRACE_I32(h, "square.light", s->light + 1);', 6),
        ("running-only: the command queue's repeat count", "cmd-core.c",
         'trace_cmd_i32(h, "command.nrepeats", cmd->nrepeats);',
         'trace_cmd_i32(h, "command.nrepeats", cmd->nrepeats + 1);', 5),
        ("running-only: the target's monster", "target.c",
         'angband_trace_hash_i32(h, value->midx);', 'angband_trace_hash_i32(h, value->midx + 1);', 5),
    )

    def test_one_field_of_every_digest_and_of_the_running_only_state_moves_only_its_digest(self):
        names = {5: "player", 6: "level", 7: "monsters", 8: "objects", 9: "rng"}
        with tempfile.TemporaryDirectory(prefix="oracle-field-matrix-") as temporary:
            build = Path(temporary) / "build"
            configure = subprocess.run(
                ["cmake", "-S", str(ENGINE), "-B", str(build), "-DCMAKE_BUILD_TYPE=Debug",
                 "-DCMAKE_C_FLAGS=-DANGBAND_TRACE"],
                capture_output=True, text=True, timeout=120,
            )
            self.assertEqual(configure.returncode, 0, configure.stderr)

            def compile_tree():
                compiled = subprocess.run(
                    ["cmake", "--build", str(build), "-j2"],
                    capture_output=True, text=True, timeout=300,
                )
                self.assertEqual(compiled.returncode, 0, compiled.stderr + compiled.stdout[-4000:])

            normal_driver = ConfiguredDriver(self.debug_binary)
            try:
                case, reference = normal_driver.replay_case(
                    "smoke-warrior-1", turns=1, exact=True
                )
                normal_result, normal_output = normal_driver.run(case=case, timeout=120)
                validate_run(
                    "normal one-turn", normal_result, normal_output, reference, True, False
                )
                normal_lines = (normal_output / "trace.log").read_text().splitlines()
                self.assertGreaterEqual(len(normal_lines), 2)
                moved_fields = set()
                for label, name, original, mutated, field in self.MUTATIONS:
                    with self.subTest(mutation=label):
                        source = build / "tree/src" / name
                        text = source.read_text()
                        self.assertEqual(text.count(original), 1, f"{name}: {original}")
                        source.write_text(text.replace(original, mutated))
                        try:
                            compile_tree()
                            mutated_driver = ConfiguredDriver(build / "game/angband")
                            try:
                                result, output = mutated_driver.run(case=case, timeout=120)
                                validate_run(
                                    label, result, output, reference, True, False
                                )
                                # the trace reads the game, it never changes it
                                assert_same_bytes(
                                    f"{label}: play is unchanged", normal_output, output,
                                    ("keys.log", "messages.log", "state.log", "commands.log", "rng.log"),
                                )
                                lines = (output / "trace.log").read_text().splitlines()
                            finally:
                                mutated_driver.close()
                        finally:
                            source.write_text(text)
                            compile_tree()
                        self.assertEqual(len(lines), len(normal_lines))
                        differing = 0
                        for index, (left, right) in enumerate(zip(normal_lines, lines), 1):
                            if left == right:
                                continue
                            left_fields, right_fields = left.split(), right.split()
                            self.assertEqual(len(left_fields), 11)
                            self.assertEqual(len(right_fields), 11)
                            changed = [
                                position for position in range(11)
                                if left_fields[position] != right_fields[position]
                            ]
                            self.assertEqual(
                                changed, [field],
                                f"{label}: observation {index} changed fields {changed}, "
                                f"expected only the {names[field]} digest",
                            )
                            differing += 1
                        self.assertGreater(differing, 0, f"{label}: no observation moved")
                        moved_fields.add(field)
                self.assertEqual(moved_fields, set(names), "every digest was moved by a field")
            finally:
                normal_driver.close()


# vec-form is left out: its format strings take more arguments than its calls pass,
# so inside a running game it reads whatever the stack holds and can crash (the
# committed form vector holds such bytes); vec-message cannot run after birth.
VECTOR_COMMANDS = (
    "vec-rng", "vec-dice", "vec-expr", "vec-bitflag", "vec-queue", "vec-quark",
    "vec-textblock", "vec-color", "vec-util",
)


def with_setup(case_path, *commands):
    """The case's text with setup commands after its `--`, which a replay runs after
    birth and before its first key."""
    return case_path.read_text() + "--\n" + "".join(command + "\n" for command in commands)


class VectorStateAndOptionOrderTest(unittest.TestCase):
    """T2.27 (M1 review finding F14): three differences between the driver and SPEC §2."""

    @classmethod
    def setUpClass(cls):
        cls.driver = frontend.Driver()

    @classmethod
    def tearDownClass(cls):
        cls.driver.close()

    def play(self, *commands, case_name="smoke-warrior-1"):
        case, _ = self.driver.replay_case(case_name, turns=1000, exact=True)
        text = with_setup(case, *commands) if commands else case.read_text()
        result, output = self.driver.run(case=self.driver.case(text), timeout=120)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
        return output, frontend.summary(output)

    def test_a_capture_leaves_the_game_that_follows_unchanged(self):
        plain_output, plain = self.play()
        captured_output, captured = self.play(*VECTOR_COMMANDS)
        for name in ("rng", "dice", "expr", "bitflag", "queue", "quark", "textblock", "color", "util"):
            self.assertTrue((captured_output / f"{name}.json").is_file(), name)
        # the same keys, the same states, the same random state, the same messages
        for name in ("keys.log", "state.log", "messages.log", "commands.log"):
            if name == "commands.log":
                continue  # it lists the setup commands that were run
            self.assertEqual(
                (captured_output / name).read_bytes(), (plain_output / name).read_bytes(), name
            )
        self.assertEqual(captured["game_rng"], plain["game_rng"])
        self.assertEqual(captured["game_turns"], plain["game_turns"])
        self.assertEqual(captured["keys"], plain["keys"])
        listed = (captured_output / "commands.log").read_text()
        self.assertIn("vec-quark", listed)

    def test_vec_message_after_birth_is_refused_in_every_build(self):
        case, _ = self.driver.replay_case("smoke-warrior-1", turns=1000, exact=True)
        text = with_setup(case, "vec-message")
        result, _ = self.driver.run(case=self.driver.case(text), timeout=120)
        self.assertEqual(result.returncode, 2)
        self.assertIn("vec-message cannot run after birth", result.stderr.decode(errors="replace"))

    def test_the_old_behaviour_is_what_the_check_would_have_caught(self):
        # Without the restoration the random state after vec-rng is the vector's.
        # The driver checks it itself after every capture and fails the command, so a
        # capture that does not restore cannot pass silently: its failure path is
        # reported by the command, which is what this reads.
        source = (ROOT / "engine/frontend/vec_z.c").read_text()
        self.assertIn("did not restore the RNG, quark or message state", source)
        self.assertIn("z_state_equal(&saved, &after)", source)

    def test_a_vector_command_still_captures_before_any_game(self):
        case = self.driver.case("seed 1\n--\nvec-message\nvec-quark\nvec-rng\nquit\n")
        result, output = self.driver.run(case=case, timeout=120)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
        for name in ("message", "quark", "rng"):
            self.assertTrue((output / f"{name}.json").is_file(), name)

    def test_the_synthetic_start_needs_its_options_declared(self):
        case, _ = self.driver.replay_case("smoke-mage-overexert-4", turns=20000)
        text = case.read_text()
        self.assertIn("option birth_force_descend true", text)
        stripped = "\n".join(
            line for line in text.splitlines()
            if not line.startswith("option birth_force_descend")
        ) + "\n"
        result, _ = self.driver.run(case=self.driver.case(stripped), timeout=120)
        self.assertEqual(result.returncode, 2, result.stderr.decode(errors="replace"))
        self.assertIn(
            "start-depth requires the case to declare `option birth_force_descend true`",
            result.stderr.decode(errors="replace"),
        )
        # declared false is no better than absent
        result, _ = self.driver.run(
            case=self.driver.case(text + "option birth_no_recall false\n"), timeout=120
        )
        self.assertEqual(result.returncode, 2)
        # declared, as the committed cases do, it plays (a case file of its own: the
        # driver names its case files by run number)
        result, output = self.driver.run(case=self.driver.case(text), timeout=120)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
        self.assertEqual(frontend.summary(output)["stop_reason"], "death")

    def test_the_option_set_is_applied_before_a_queued_key_is_delivered(self):
        source = (ROOT / "engine/frontend/main-oracle.c").read_text()
        body = source[source.index("static void term_event(bool wait)"):]
        body = body[:body.index("\n}\n")]
        self.assertLess(
            body.index("if (options_pending)"), body.index("if (pending_key_valid)"),
            "term_event must apply the option set before it delivers a pending key",
        )
        # and a scripted game with an option set and keys from its first line plays it
        case = self.driver.case(
            "seed 4242\noption pickup_always true\n--\n"
            "key space\nkey a\nkey a\nkey a\nkey enter\nkey enter\nkey enter\nkey enter\n"
            "dump-options\nquit\n"
        )
        result, output = self.driver.run(case=case, timeout=120)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
        options = [
            json.loads(line) for line in (output / "options.jsonl").read_text().splitlines()
        ]
        self.assertTrue(options)
        self.assertEqual(frontend.summary(output)["options"], {"pickup_always": True})


class TraceVectorStateTest(unittest.TestCase):
    """The trace build: the observation lines of a captured game are the played game's."""

    def setUp(self):
        binary = os.environ.get("ORACLE_TRACE_BIN")
        if not binary:
            self.skipTest("set ORACLE_TRACE_BIN to a Debug ANGBAND_TRACE build")
        with mock.patch.dict(os.environ, {"ORACLE_BIN": binary}):
            self.driver = frontend.Driver()

    def tearDown(self):
        self.driver.close()

    def play(self, *commands):
        case, _ = self.driver.replay_case("smoke-warrior-1", turns=1000, exact=True)
        text = with_setup(case, *commands) if commands else case.read_text()
        return self.driver.run(case=self.driver.case(text), timeout=300)

    def test_every_observation_line_of_a_captured_game_is_the_played_games(self):
        plain_result, plain = self.play()
        captured_result, captured = self.play(*VECTOR_COMMANDS)
        self.assertEqual(plain_result.returncode, 0, plain_result.stderr)
        self.assertEqual(captured_result.returncode, 0, captured_result.stderr.decode(errors="replace"))
        for name in ("trace.log", "keys.log", "state.log", "messages.log"):
            self.assertEqual(
                (captured / name).read_bytes(), (plain / name).read_bytes(), name
            )
        # rng.log is a log of draws, and keeps the capture's: it is the state, not the
        # log, that is restored
        self.assertGreater((captured / "rng.log").stat().st_size, (plain / "rng.log").stat().st_size)

    def test_vec_message_after_birth_is_refused_not_leaked_into_the_trace(self):
        result, _ = self.play("vec-message")
        self.assertEqual(result.returncode, 2)
        self.assertIn("vec-message cannot run after birth", result.stderr.decode(errors="replace"))

    def test_vec_message_before_any_game_still_runs(self):
        case = self.driver.case("seed 1\n--\nvec-message\nquit\n")
        result, output = self.driver.run(case=case, timeout=120)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
        self.assertTrue((output / "message.json").is_file())


if __name__ == "__main__":
    unittest.main()
