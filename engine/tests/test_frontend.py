"""Integration tests for the -moracle headless driver (T1.3).

Requires a built binary. The eight smoke games it replays are this repository's
own committed corpus (harness/suites/smoke, harness/reference/smoke/); nothing
outside the repository is read, and no environment variable selects a source:
  ORACLE_BIN=build/oracle/game/angband \
  python3 -m unittest discover -s engine/tests -p 'test_frontend.py'

No case is skipped. Every timeout, nonzero run, malformed output or missing file
is a failure. ORACLE_TEST_TIMEOUT may replace the per-run timeout in seconds for
slower instrumented builds; it changes no case or comparison. Tests never write
into the upstream engine tree.
"""

import hashlib
import json
import lzma
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
ENGINE = ROOT / "engine"


SMOKE_SUITE = ROOT / "harness/suites/smoke"
SMOKE_REFERENCE = ROOT / "harness/reference/smoke"


def smoke_cases():
    """The smoke suite's case names, in the committed suite file's order.

    Eight games: four recorded with the borg-rs option set and the same four
    with upstream's defaults (their names start with ``defaults-``).
    """
    return [
        fields[0]
        for line in SMOKE_SUITE.read_text().splitlines()
        if (fields := line.split("#", 1)[0].split())
    ]


def read_reference(case, name):
    """One file of a smoke case's committed reference (harness/reference/smoke)."""
    path = SMOKE_REFERENCE / case / name
    if not path.exists():
        raise AssertionError(f"missing committed reference {path}")
    if name.endswith(".xz"):
        with lzma.open(path, "rb") as stream:
            return stream.read()
    return path.read_bytes()


class Driver:
    def __init__(self, binary=None):
        configured = binary or os.environ.get("ORACLE_BIN")
        self.binary = Path(configured) if configured else ROOT / "build/oracle/game/angband"
        if not self.binary.is_file():
            raise AssertionError(f"no oracle binary at {self.binary}; build it first")
        self.binary = self.binary.resolve()
        self.tmp = tempfile.TemporaryDirectory(prefix="oracle-tests-")
        self.root = Path(self.tmp.name)
        self.sequence = 0

    def close(self):
        self.tmp.cleanup()

    def run(self, *, case=None, script=None, extra=(), timeout=30):
        timeout = int(os.environ.get("ORACLE_TEST_TIMEOUT", timeout))
        self.sequence += 1
        parent = self.root / f"run-{self.sequence}"
        parent.mkdir()
        output = parent / "out"
        output.mkdir()
        build_id = self.binary.parent.parent / "BUILD_ID"
        if build_id.is_file():
            shutil.copyfile(build_id, output / "BUILD_ID")
        # Match harness/run.sh's isolation. Upstream resolves PRIVATE_USER_PATH
        # through getpwuid(), so HOME alone cannot isolate parallel test drivers.
        command = [
            str(self.binary), "-moracle", "-n", "-uTest",
            f"-duser={output / 'user'}", f"-dsave={output / 'save'}",
            f"-dpanic={output / 'panic'}", f"-dscores={output / 'scores'}",
            f"-darchive={output / 'archive'}", "--",
            "--output", str(output),
        ]
        if case is not None:
            command += ["--case", str(case)]
        else:
            command += ["--seed", "1", "--script", str(script)]
        command += list(extra)
        environment = os.environ.copy()
        environment.update({"HOME": str(parent / "home"), "TZ": "UTC", "LC_ALL": "C.UTF-8"})
        result = subprocess.run(
            command,
            cwd=self.binary.parent,
            env=environment,
            capture_output=True,
            timeout=timeout,
        )
        return result, output

    def case(self, text, name="case"):
        path = self.root / f"{name}-{self.sequence + 1}.case"
        path.write_text(text, encoding="utf-8", newline="\n")
        return path

    def replay_case(self, case, extra="", turns=None, exact=False):
        summary = json.loads(read_reference(case, "summary.json"))
        keys = self.root / f"{case}-keys.log"
        keys.write_bytes(read_reference(case, "keys.log.xz"))
        lines = [
            f"seed {summary['seed']}",
            f"race {summary['race']}",
            f"class {summary['class']}",
            f"keys {keys}",
            "option pickup_always true",
            "borg-init-draw true",
        ]
        if turns is not None:
            lines.append(f"turns {turns}")
            lines.append(f"exact-turns {'true' if exact else 'false'}")
        for option, value in summary.get("game_options", {}).items():
            if option != "pickup_always" and value != default_option(option):
                lines.append(f"option {option} {'true' if value else 'false'}")
        if summary.get("start_depth"):
            lines.append(f"start-depth {summary['start_depth']}")
        if summary.get("start_monsters"):
            lines.append(f"start-monsters {summary['start_monsters']}")
        lines.append(extra)
        return self.case("\n".join(lines) + "\n"), summary


def default_option(name):
    """Defaults of list-options.h at the pin, used only to identify differences."""
    defaults = {
        "pickup_inven", "show_target", "disturb_near", "hp_changes_color",
        "mouse_movement", "birth_connect_stairs", "birth_stacking",
        "birth_feelings", "birth_no_selling", "birth_start_kit", "birth_ai_learn",
    }
    return name in defaults


def write_reference(output, summary):
    """The case/reference metadata T1.8 preserves, with the actual option set."""
    canonical = json.dumps(summary["options"], sort_keys=True, separators=(",", ":"))
    digest = hashlib.sha256(canonical.encode()).hexdigest()
    pin = dict(
        line.split("=", 1) for line in (ENGINE / "UPSTREAM").read_text().splitlines()
    )["commit"]
    (output / "REFERENCE").write_text(
        f"engine_upstream={pin}\noptions={canonical}\noptions_sha256={digest}\n"
    )
    return digest


def summary(output):
    path = output / "summary.json"
    if not path.is_file():
        raise AssertionError(f"no summary.json in {output}")
    value = json.loads(path.read_text())
    if value["format"] != "angband-oracle-run@1":
        raise AssertionError(value)
    if "wall_seconds" in value:
        raise AssertionError("wall time entered the deterministic summary")
    return value


class FrontendTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.driver = Driver()

    @classmethod
    def tearDownClass(cls):
        cls.driver.close()

    def assert_success(self, result, output, reason=None):
        self.assertEqual(
            result.returncode, 0,
            f"stdout={result.stdout!r}\nstderr={result.stderr!r}",
        )
        value = summary(output)
        self.assertEqual(value["status"], 0)
        if reason is not None:
            self.assertEqual(value["stop_reason"], reason)
        for name in ("keys.log", "messages.log", "state.log", "commands.log"):
            self.assertTrue((output / name).is_file(), name)
        return value

    def test_every_upstream_end_to_end_case(self):
        cases = sorted(
            path.parent
            for suite in ("trivial", "birth")
            for path in (ENGINE / "angband/tests" / suite).glob("*/input")
        )
        self.assertEqual(
            [str(case.relative_to(ENGINE / "angband/tests")) for case in cases],
            ["birth/Dw-Pa", "birth/Hu-Wa", "birth/new-game-0", "birth/new-game-1", "trivial/matcher"],
        )
        for case in cases:
            with self.subTest(case=str(case.relative_to(ENGINE / "angband/tests"))):
                result, output = self.driver.run(script=case / "input")
                self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
                copied = output / "case"
                shutil.copytree(case, copied)
                (copied / "run.out").write_bytes(result.stdout)
                matcher = copied / "matcher"
                if matcher.is_file() and os.access(matcher, os.X_OK):
                    match = subprocess.run([str(matcher), str(copied)], capture_output=True)
                    self.assertEqual(match.returncode, 0, match.stderr.decode(errors="replace"))
                else:
                    self.assertEqual(result.stdout, (copied / "output").read_bytes())
                self.assert_success(result, output, "quit")

    def test_unknown_command_and_option_fail_loudly(self):
        for content, expected in (
            ("--\ndefinitely-not-a-command\n", "unknown command"),
            ("option pickup_detail true\n--\nquit\n", "unknown option"),
        ):
            with self.subTest(expected=expected):
                case = self.driver.case("seed 1\n" + content)
                result, output = self.driver.run(case=case)
                self.assertEqual(result.returncode, 2)
                self.assertEqual(summary(output)["stop_reason"], "error")
                self.assertIn(expected, (result.stderr.decode(errors="replace") + summary(output).get("error", "")).lower())

    def test_world_has_no_default_root_relative_to_the_working_directory(self):
        # F23: the root used to default to "harness/worlds" relative to the process's
        # working directory, so a case worked or failed with where the driver ran.
        # A world file under that name in the working directory must not be found.
        stray = self.driver.binary.parent / "harness" / "worlds"
        stray.mkdir(parents=True, exist_ok=True)
        try:
            (stray / "tiny").write_text(
                "world 1\nlegend # PERM\nlegend . FLOOR\nlegend @ FLOOR player\n"
                "map\n#####\n#...#\n#.@.#\n#...#\n#####\nend\n"
            )
            case = self.driver.case(
                "seed 4242\n--\nkey space\nkey a\nkey a\nkey a\n"
                "key enter\nkey enter\nkey enter\nkey enter\n"
                "world tiny\nquit\n"
            )
            result, output = self.driver.run(case=case)
            self.assertEqual(result.returncode, 2)
            self.assertEqual(summary(output)["stop_reason"], "error")
            self.assertIn(
                "no world-root",
                result.stderr.decode(errors="replace") + summary(output).get("error", ""),
            )
        finally:
            (stray / "tiny").unlink(missing_ok=True)
            for directory in (stray, stray.parent):
                try:
                    directory.rmdir()
                except OSError:
                    pass

    def test_malformed_replay_and_unknown_key_fail_loudly(self):
        bad_keys = self.driver.root / "bad.keys"
        bad_keys.write_text("not a key record\n")
        for extra, text in (
            ((), "seed 1\n--\nkey no-such-key\n"),
            (("--keys", str(bad_keys)), "seed 1\n"),
        ):
            with self.subTest(text=text):
                case = self.driver.case(text)
                result, output = self.driver.run(case=case, extra=extra)
                self.assertEqual(result.returncode, 2)
                self.assertEqual(summary(output)["stop_reason"], "error")

    def test_all_eight_smoke_cases_match_full_keys_state_and_final_rng(self):
        cases = smoke_cases()
        self.assertEqual(len(cases), 8)
        self.assertEqual(
            sorted(path.name for path in SMOKE_REFERENCE.iterdir() if path.is_dir()),
            sorted(cases),
        )
        for name in cases:
            with self.subTest(case=name):
                reference = json.loads(read_reference(name, "summary.json"))
                case, _ = self.driver.replay_case(
                    name, turns=reference["game_turns"], exact=False
                )
                result, output = self.driver.run(case=case, timeout=120)
                value = self.assert_success(result, output, reference["stop_reason"])
                self.assertEqual(value["game_turns"], reference["game_turns"])
                self.assertEqual(value["keys"], reference["keys"])
                self.assertEqual(value["game_rng"], reference["game_rng"])
                self.assertEqual(value["game_options"], reference["game_options"])
                self.assertEqual(
                    (output / "keys.log").read_bytes(),
                    read_reference(name, "keys.log.xz"),
                )
                self.assertEqual(
                    (output / "state.log").read_bytes(),
                    read_reference(name, "state.log.xz"),
                )

    def test_exact_1000_turn_walk_matches_reference(self):
        case, _ = self.driver.replay_case(
            "smoke-warrior-1", turns=1000, exact=True
        )
        result, output = self.driver.run(case=case, timeout=120)
        value = self.assert_success(result, output, "turns")
        self.assertEqual(value["game_turns"], 1000)
        self.assertEqual(value["keys"], 408)
        expected_keys = read_reference("smoke-warrior-1", "keys.log.xz").splitlines(keepends=True)
        expected_state = read_reference("smoke-warrior-1", "state.log.xz").splitlines(keepends=True)
        self.assertEqual((output / "keys.log").read_bytes(), b"".join(expected_keys[:408]))
        self.assertEqual((output / "state.log").read_bytes(), b"".join(expected_state[:408]))

    def test_option_set_changes_play_and_enters_reference_hash(self):
        world_root = self.driver.root / "worlds-option"
        world_root.mkdir()
        (world_root / "tiny").write_text(
            "world 1\nlegend # PERM\nlegend . FLOOR\nlegend @ FLOOR player\n"
            "map\n#####\n#...#\n#.@.#\n#...#\n#####\nend\n"
        )
        hashes = set()
        states = []
        for enabled in (True, False):
            case = self.driver.case(
                f"seed 4242\noption pickup_always {'true' if enabled else 'false'}\n"
                f"world-root {world_root}\n--\n"
                "key space\nkey a\nkey a\nkey a\n"
                "key enter\nkey enter\nkey enter\nkey enter\n"
                "world tiny\nplace-player 1 1\n"
                "place-object \"potion:Cure Light Wounds\" 1 2\n"
                "key right\nkey right\ndump-player\nquit\n"
            )
            result, output = self.driver.run(case=case, timeout=120)
            value = self.assert_success(result, output, "quit")
            self.assertEqual(value["options"], {"pickup_always": enabled})
            hashes.add(write_reference(output, value))
            states.append((output / "state.log").read_bytes())
            messages = (output / "messages.log").read_text()
            self.assertIn("You have an Icky Green Potion" if enabled else "You feel an Icky Green Potion", messages)
        self.assertEqual(len(hashes), 2)
        self.assertNotEqual(states[0], states[1])

    def test_scenario_commands_and_all_dump_outputs(self):
        world_root = self.driver.root / "worlds"
        world_root.mkdir()
        (world_root / "tiny").write_text(
            "world 1\nlegend # PERM\nlegend . FLOOR\nlegend @ FLOOR player\n"
            "map\n#####\n#...#\n#.@.#\n#...#\n#####\nend\n"
        )
        case = self.driver.case(
            "seed 4242\noption pickup_always true\nworld-root " + str(world_root) + "\n--\n"
            "key space\nkey a\nkey a\nkey a\nkey enter\nkey enter\nkey enter\nkey enter\n"
            "gen 1\nworld tiny\nplace-player 1 1\n"
            "place-monster kobold 1 2 awake\n"
            "place-object \"potion:Cure Light Wounds\" 2 1 2\n"
            "place-trap \"poison gas trap\" 2 3\n"
            "place-chest \"chest:Small wooden chest\" 3 2 locked\n"
            "set-player stat:STR 18\nset-player timed:POISONED 10\n"
            "set-player option:auto_more true\n"
            "give-object \"potion:Cure Light Wounds\" 2\n"
            "equip-object \"left hand\" \"ring:Strength\"\n"
            "dump-player\ndump-level\ndump-options\ndump-graphics\n"
            "dump-data after-store-init\ndump-data after-init\nquit\n"
        )
        result, output = self.driver.run(case=case, timeout=120)
        self.assert_success(result, output, "quit")
        for name in (
            "options.jsonl", "graphics.jsonl", "data-after-store-init.jsonl",
            "data-after-init.jsonl",
        ):
            lines = (output / name).read_text().splitlines()
            self.assertTrue(lines, name)
            for line in lines:
                json.loads(line)
        self.assertTrue(list(output.glob("level-*.jsonl")))
        self.assertTrue(list(output.glob("player-*.jsonl")))
        commands = (output / "commands.log").read_text()
        for command in (
            "world tiny", "place-player", "place-monster", "place-object",
            "place-trap", "place-chest", "set-player", "give-object",
            "equip-object", "dump-data after-store-init", "dump-data after-init",
        ):
            self.assertIn(command, commands)

    def test_level_and_depth_stop_rules(self):
        for directive, reason in (("stop-level 2", "level"), ("stop-depth 1", "depth")):
            with self.subTest(directive=directive):
                case, _ = self.driver.replay_case(
                    "smoke-warrior-1", extra=directive, turns=20000
                )
                result, output = self.driver.run(case=case, timeout=120)
                value = self.assert_success(result, output, reason)
                self.assertLess(value["game_turns"], 20000)

    def test_synthetic_start_stops_on_death(self):
        case, reference = self.driver.replay_case(
            "smoke-mage-overexert-4", turns=20000,
        )
        result, output = self.driver.run(case=case, timeout=120)
        value = self.assert_success(result, output, "death")
        self.assertTrue(value["dead"])
        self.assertEqual(value["keys"], reference["keys"])
        self.assertEqual(value["game_rng"], reference["game_rng"])
        self.assertEqual(
            (output / "keys.log").read_bytes(),
            read_reference("smoke-mage-overexert-4", "keys.log.xz"),
        )
        self.assertEqual(
            (output / "state.log").read_bytes(),
            read_reference("smoke-mage-overexert-4", "state.log.xz"),
        )


if __name__ == "__main__":
    unittest.main()
