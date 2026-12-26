"""Integrity and semantic checks for T1.8's committed reference corpora."""
import hashlib
import json
import lzma
import os
from pathlib import Path
import re
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SUITES = ROOT / "harness" / "suites"
REFERENCES = ROOT / "harness" / "reference"
PIN = dict(
    line.split("=", 1) for line in (ROOT / "engine" / "UPSTREAM").read_text().splitlines() if "=" in line
)["commit"]
GCC_PACKAGE_PREFIX = "ARG GCC_PACKAGE_VERSION="
GCC_PACKAGE = next(
    line.removeprefix(GCC_PACKAGE_PREFIX)
    for line in (ROOT / "ci" / "Dockerfile").read_text().splitlines()
    if line.startswith(GCC_PACKAGE_PREFIX)
)
GCC_COMPILER_SUFFIX = f"(Ubuntu {GCC_PACKAGE}) {GCC_PACKAGE.split('-', 1)[0]}"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def read_log(path):
    if path.is_file():
        return path.read_bytes()
    with lzma.open(str(path) + ".xz", "rb") as stream:
        return stream.read()


def values(path):
    return dict(line.split("=", 1) for line in path.read_text().splitlines() if "=" in line)


def suite_rows(suite):
    path = SUITES / suite
    return [fields for line in path.read_text().splitlines()
        if (fields := line.split("#", 1)[0].split())]


def states(run):
    result = []
    for line in read_log(run / "state.log").decode().splitlines():
        field = line.split()
        result.append({
            "turn": int(field[0]),
            "x": int(field[1].split(",")[0]), "y": int(field[1].split(",")[1]),
            "depth": int(field[2][1:].split("/")[0]),
            "hp": int(field[3][2:].split("/")[0]), "food": int(field[5][1:]),
            "au": int(field[6][2:]), "xp": int(field[7][2:]),
            "level": int(field[8][2:]), "objects": field[10][1:], "pack": field[11][1:],
        })
    return result


def square(run, dump, y, x):
    for line in read_log(run / dump).decode().splitlines():
        record = json.loads(line)
        if record.get("record") == "square" and record.get("y") == y and record.get("x") == x:
            return record["code"]
    return None


class ReferenceIntegrityTest(unittest.TestCase):
    def test_every_suite_case_and_build_identity_is_complete(self):
        self.assertFalse((SUITES / "full").exists())
        self.assertFalse((REFERENCES / "full").exists())
        for suite in ("upstream", "scenarios", "smoke"):
            rows = suite_rows(suite)
            self.assertTrue(rows)
            self.assertEqual(len({row[0] for row in rows}), len(rows))
            root = REFERENCES / suite
            root_reference = values(root / "REFERENCE")
            build = values(root / "BUILD_ID")
            self.assertEqual(root_reference["engine_upstream"], PIN)
            self.assertEqual(root_reference["suite_sha256"], sha((SUITES / suite).read_bytes()))
            self.assertEqual(root_reference["recorded_twice"], "true")
            self.assertEqual(build["arg_order"], "rtl")
            self.assertTrue(
                build["cc"].endswith(GCC_COMPILER_SUFFIX),
                f"{root / 'BUILD_ID'}: expected {GCC_COMPILER_SUFFIX}, found {build['cc']}",
            )
            for key in ("engine_upstream", "source_sha256", "binary_sha256", "cc"):
                self.assertEqual(root_reference[key], build[key])
            self.assertEqual(
                {path.name for path in root.iterdir() if path.is_dir()},
                {row[0] for row in rows},
            )
            for name, case_relative in rows:
                case_path = (SUITES / case_relative).resolve()
                run = root / name
                reference = values(run / "REFERENCE")
                summary_bytes = (run / "summary.json").read_bytes()
                summary = json.loads(summary_bytes)
                self.assertEqual(reference["engine_upstream"], PIN)
                self.assertEqual(reference["case_sha256"], sha(case_path.read_bytes()))
                self.assertEqual(reference["case_path"], case_relative)
                self.assertEqual(reference["summary_sha256"], sha(summary_bytes))
                self.assertEqual(reference["options_sha256"], sha(canonical(summary["options"])))
                self.assertEqual(summary["format"], "angband-oracle-run@1")
                self.assertEqual(summary["status"], 0)
                self.assertNotIn("wall_seconds", summary)
                for log in ("keys.log", "messages.log", "state.log", "commands.log"):
                    self.assertEqual(
                        reference[log.replace(".", "_") + "_sha256"],
                        sha(read_log(run / log)),
                        f"{suite}/{name}/{log}",
                    )
                for key in ("source_sha256", "binary_sha256", "cc", "arg_order"):
                    self.assertEqual(reference[key], build[key])
                covered = {"keys.log", "messages.log", "state.log", "commands.log", "summary.json", "REFERENCE"}
                for path in run.rglob("*"):
                    if not path.is_file():
                        continue
                    relative = path.relative_to(run).as_posix()
                    if relative in covered or relative.endswith(".xz"):
                        continue
                    self.assertEqual(reference[f"extra_sha256.{relative}"], sha(path.read_bytes()), relative)

    def test_death_references_do_not_publish_time_and_uid_scores(self):
        for name in ("smoke-mage-overexert-4", "defaults-smoke-mage-overexert-4"):
            run = REFERENCES / "smoke" / name
            reference = values(run / "REFERENCE")
            self.assertFalse((run / "scores" / "scores.raw").exists(), name)
            self.assertFalse(any(key.startswith("extra_sha256.scores/") for key in reference), name)

    def test_smoke_provenance_matches_game_state_and_records_message_boundary(self):
        for name, case_relative in suite_rows("smoke"):
            run = REFERENCES / "smoke" / name
            reference = values(run / "REFERENCE")
            summary = json.loads((run / "summary.json").read_text())
            self.assertEqual(reference["source_engine_upstream"], PIN)
            self.assertTrue(reference["source_reference"])
            case_lines = (SUITES / case_relative).read_text().splitlines()
            keys_directive = next(line for line in case_lines if line.startswith("keys "))
            input_keys = ((SUITES / case_relative).parent / keys_directive.split(None, 1)[1]).resolve()
            self.assertEqual(sha(input_keys.read_bytes()), reference["source_keys_sha256"])
            self.assertEqual(sha(read_log(run / "keys.log")), reference["source_keys_sha256"])
            self.assertEqual(sha(read_log(run / "state.log")), reference["source_state_sha256"])
            self.assertIn(reference["source_messages_relation"], {"identical", "source-includes-borg-notes"})
            self.assertEqual(sha(read_log(run / "messages.log")), reference["messages_log_sha256"])
            self.assertEqual(sha(canonical(summary["game_options"])), reference["source_game_options_sha256"])
            self.assertEqual(sha(canonical(summary["game_rng"])), reference["source_game_rng_sha256"])

    def test_birth_matrix_has_exact_identity_and_post_birth_evidence(self):
        births = {}
        for name, relative in suite_rows("scenarios"):
            if not name.startswith("birth-"):
                continue
            case = (SUITES / relative).read_text()
            race = re.search(r"^race (.+)$", case, re.M).group(1)
            cls = re.search(r"^class (.+)$", case, re.M).group(1)
            run = REFERENCES / "scenarios" / name
            summary = json.loads((run / "summary.json").read_text())
            self.assertEqual((summary["race"], summary["class"]), (race, cls))
            self.assertEqual(read_log(run / "stdout.log").decode(),
                f"player-race: {race}\nplayer-class: {cls}\n")
            self.assertEqual(len(states(run)), 1)
            self.assertGreater((run / "player-001.jsonl").stat().st_size, 0)
            births[(race, cls)] = name
        for race in ("Human", "Half-Elf", "Elf", "Hobbit", "Gnome", "Dwarf",
                "Half-Orc", "Half-Troll", "Dunadan", "High-Elf", "Kobold"):
            self.assertIn((race, "Warrior"), births)
        for cls in ("Warrior", "Mage", "Druid", "Priest", "Necromancer", "Paladin",
                "Rogue", "Ranger", "Blackguard"):
            self.assertIn(("Human", cls), births)
        self.assertEqual(len(births), 19)

    def test_every_action_scenario_has_its_observed_effect(self):
        expected = {"walk", "run", "dig", "pickup", "drop", "quaff", "read", "eat",
            "use-staff", "aim-wand", "zap-rod", "throw", "stairs-down", "stairs-up",
            "shop-buy-sell", "rest", "search", "look", "map", "save-quit"}
        self.assertEqual({name for name, _ in suite_rows("scenarios") if not name.startswith("birth-")}, expected)
        for name in sorted(expected):
            run = REFERENCES / "scenarios" / name
            messages = read_log(run / "messages.log").decode()
            commands = read_log(run / "commands.log").decode()
            state = states(run)
            summary = json.loads((run / "summary.json").read_text())
            first, last = state[0], state[-1]
            if name == "walk":
                self.assertEqual((first["x"], first["y"], last["x"], last["y"]), (4, 3, 5, 3))
                self.assertEqual(summary["player_turns"], 1)
            elif name == "run":
                self.assertEqual((first["x"], last["x"]), (1, 13))
                self.assertEqual(summary["player_turns"], 12)
            elif name == "dig":
                self.assertIn("You have removed the rubble with your weapon.", messages)
                self.assertEqual(square(run, "level-002.jsonl", 2, 3), "FLOOR")
            elif name == "pickup":
                self.assertRegex(messages, r"You have .*Potion")
                self.assertNotEqual(first["pack"], last["pack"])
            elif name == "drop":
                self.assertIn("You drop a Ration of Food", messages)
                self.assertNotEqual(first["pack"], last["pack"])
                self.assertIsNotNone(square(run, "level-001.jsonl", 3, 4))
            elif name == "quaff":
                self.assertIn("You feel much better.", messages)
                self.assertGreater(last["hp"], first["hp"])
                self.assertNotEqual(first["pack"], last["pack"])
            elif name == "read":
                self.assertIn("You are surrounded by a white light.", messages)
                self.assertNotEqual(first["pack"], last["pack"])
            elif name == "eat":
                self.assertIn("That tastes good.", messages)
                self.assertGreater(last["food"], first["food"])
                self.assertNotEqual(first["pack"], last["pack"])
            elif name == "use-staff":
                self.assertIn("Staff of Light", messages)
                self.assertIn("You are surrounded by a white light.", messages)
                self.assertNotEqual(first["pack"], last["pack"])
                self.assertEqual(last["level"], 50)
            elif name == "aim-wand":
                self.assertIn("Wand of Magic Missile", messages)
                self.assertIn("The kobold (offscreen) dies.", messages)
                self.assertNotEqual(first["pack"], last["pack"])
                self.assertEqual(summary["player_turns"], 1)
            elif name == "zap-rod":
                self.assertIn("Rod of Magic Mapping (charging)", messages)
                self.assertIn(",", last["objects"])
                self.assertEqual(summary["player_turns"], 1)
            elif name == "throw":
                self.assertIn("The Ration of Food breaks.", messages)
                self.assertNotEqual(first["pack"], last["pack"])
            elif name == "stairs-down":
                self.assertIn("You enter a maze of down staircases.", messages)
                self.assertEqual((first["depth"], last["depth"], summary["depth"]), (0, 1, 1))
            elif name == "stairs-up":
                self.assertIn("You enter a maze of up staircases.", messages)
                self.assertEqual((first["depth"], last["depth"], summary["depth"]), (1, 0, 0))
            elif name == "shop-buy-sell":
                self.assertIn("You bought ", messages)
                self.assertIn("You sold ", messages)
                self.assertEqual((first["au"], last["au"]), (591, 571))
            elif name == "rest":
                self.assertEqual(summary["player_turns"], 10)
                self.assertGreater(last["hp"], first["hp"])
                self.assertEqual((first["x"], first["y"]), (last["x"], last["y"]))
            elif name == "search":
                self.assertIn("You have found a secret door.", messages)
                self.assertEqual(square(run, "level-002.jsonl", 2, 3), "CLOSED")
            elif name == "look":
                self.assertIn("Target Selected.", messages)
                self.assertTrue(all((entry["x"], entry["y"]) == (4, 3) for entry in state))
            elif name == "map":
                self.assertIn("key M", commands)
                self.assertEqual(len(state), 3)
                self.assertTrue(all((entry["x"], entry["y"], entry["depth"]) == (4, 3, 1) for entry in state))
            elif name == "save-quit":
                self.assertIn("key C-s", commands)
                save = run / "save" / "T1_8"
                self.assertTrue(save.is_file())
                self.assertGreater(save.stat().st_size, 0)
            # The Ctrl-S case deliberately does not claim normal Ctrl-X shutdown.
            self.assertEqual(summary["status"], 0)
            self.assertEqual(summary["stop_reason"], "quit")


class RunnerScoreTest(unittest.TestCase):
    def test_score_file_is_omitted_across_dates_and_uids(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            binary = base / "build/oracle/game/angband"
            binary.parent.mkdir(parents=True)
            binary.write_text("""#!/usr/bin/env bash
set -eu
out=
while [ "$#" -gt 0 ]; do
    if [ "$1" = --output ]; then
        out=$2
        shift 2
    else
        shift
    fi
done
mkdir -p "$out/scores"
printf '@%s uid=%s\\n' "$FAKE_DAY" "$FAKE_UID" > "$out/scores/scores.raw"
printf '@%s uid=%s\\n' "$FAKE_DAY" "$FAKE_UID" >> "$FAKE_WITNESS"
for name in keys.log messages.log state.log commands.log; do
    : > "$out/$name"
done
printf '{"format":"angband-oracle-run@1","status":0}\\n' > "$out/summary.json"
""")
            binary.chmod(0o755)
            case = base / "death.case"
            case.write_text("seed 1\n")
            witness = base / "witness"
            outputs = []
            for run, day, uid in (("first", "20261216", "1000"), ("second", "20261217", "2000")):
                output = base / run
                env = dict(
                    os.environ,
                    ANGBAND_BIN=str(binary),
                    FAKE_DAY=day,
                    FAKE_UID=uid,
                    FAKE_WITNESS=str(witness),
                )
                subprocess.run(
                    [str(ROOT / "harness/run.sh"), str(output), str(case)],
                    env=env,
                    check=True,
                    capture_output=True,
                )
                self.assertFalse((output / "scores").exists())
                outputs.append(output)
            self.assertEqual(witness.read_text(), "@20261216 uid=1000\n@20261217 uid=2000\n")
            for name in ("keys.log", "messages.log", "state.log", "commands.log", "summary.json"):
                self.assertEqual((outputs[0] / name).read_bytes(), (outputs[1] / name).read_bytes(), name)


if __name__ == "__main__":
    unittest.main()
