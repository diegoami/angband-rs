"""Small fixed-input C/Rust parity pilot for angband-rs M6, Zoo #1057."""
from hashlib import sha256
from itertools import zip_longest
import json
import os
from pathlib import Path
import subprocess
import sys

repo, c_build, rust_bin, out = (Path(arg).resolve() for arg in sys.argv[1:])
oracle = c_build / "game/angband"
data = repo / "engine/angband/lib/gamedata"
keys = b"0 1 1b 0\n"
commands = b"dump-player\nset-player level 5\ngive-object light:Lantern\ndump-player\nquit\n"
profiles = ((1, 0, 0), (17, 5, 1), (101, 10, 8))
environment = {**os.environ, "LC_ALL": "C.UTF-8"}
out.mkdir(parents=True, exist_ok=False)
(out / "keys.txt").write_bytes(keys)
(out / "commands.txt").write_bytes(commands)
report = {
    "experiment": "angband-rs-m6-fixed-input",
    "zoo_issue": "https://github.com/diegoami/borg-zoo/issues/1057",
    "candidate": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip(),
    "oracle_build": (c_build / "BUILD_ID").read_text(),
    "rust_binary_sha256": sha256(rust_bin.read_bytes()).hexdigest(),
    "keys_sha256": sha256(keys).hexdigest(),
    "script_sha256": sha256(commands).hexdigest(),
    "repeats": 2,
    "pairs": [],
}

def execute(args, work, name, cwd):
    result = subprocess.run(args, cwd=cwd, env=environment, capture_output=True, timeout=30)
    (work / f"{name}.stderr").write_bytes(result.stderr)
    (work / f"{name}.stdout").write_bytes(result.stdout)
    result.check_returncode()
    return result.stdout

def arm_dirs(work):
    for name in ("user", "archive", "save", "panic", "scores"):
        (work / name).mkdir(parents=True)
    return [f"-d{name}={work / name}" for name in ("user", "archive", "save", "panic", "scores")]

def compare(repeat, label, c_capture, rust_capture):
    pair = {"repeat": repeat, "boundary": label}
    outputs = {}
    for arm, capture in (("c", c_capture), ("rust", rust_capture)):
        try:
            contents = capture()
        except (OSError, ValueError, subprocess.SubprocessError) as error:
            pair[arm] = {"status": "failed", "error": str(error)}
        else:
            outputs[arm] = contents
            pair[arm] = {"status": "ok", "sha256": sha256(contents).hexdigest(),
                         "records": len(contents.splitlines())}
    pair["equal"] = len(outputs) == 2 and outputs["c"] == outputs["rust"]
    if len(outputs) == 2 and not pair["equal"]:
        for line, (left, right) in enumerate(zip_longest(outputs["c"].splitlines(keepends=True),
                                                       outputs["rust"].splitlines(keepends=True)), 1):
            if left != right:
                pair["first_difference"] = {"record": line, "c": repr(left), "rust": repr(right)}
                break
    report["pairs"].append(pair)

for repeat in range(1, 3):
    root = out / f"repeat-{repeat}"
    for seed, race, cls in profiles:
        params = [str(n) for n in (seed, race, cls)]
        case = root / "-".join(params)
        c_work = case / "c"
        c_error = None
        try:
            dirs = arm_dirs(c_work)
            execute([oracle, "-moracle", "-n", *dirs, "-uM6Fixture", "--",
                     "--output", c_work / "capture", "--seed", params[0],
                     "--race", params[1], "--class", params[2], "--keys", out / "keys.txt",
                     "--no-borg-init-draw", "--script", out / "commands.txt"], c_work, "oracle",
                    oracle.parent)
        except (OSError, ValueError, subprocess.SubprocessError) as error:
            c_error = error
        for index, level in enumerate(("1", "5"), 1):
            def c_terminal():
                if c_error is not None:
                    raise c_error
                return (c_work / "capture" / f"player-{index:03d}.jsonl").read_bytes()
            def rust_terminal():
                work = case / f"rust-{level}"
                arm_dirs(work)
                return execute([rust_bin, "dump-player-at-terminal", data, work / "user",
                                *params, level, "M6Fixture"], work, "rust", repo)
            compare(repeat, f"terminal-{'-'.join(params)}-level-{level}", c_terminal, rust_terminal)

    def c_lore():
        work = root / "lore-c"
        dirs = arm_dirs(work)
        execute([oracle, "-mspoil", *dirs, "--", "-M", "monsters.txt"], work, "oracle", oracle.parent)
        return (work / "user" / "monsters.txt").read_bytes()

    def rust_lore():
        work = root / "lore-rust"
        arm_dirs(work)
        execute([rust_bin, "spoil-monsters", data, work / "user", work / "monsters.txt"],
                work, "rust", repo)
        return (work / "monsters.txt").read_bytes()

    compare(repeat, "extended-monster-lore", c_lore, rust_lore)

first, second = (report["pairs"][:7], report["pairs"][7:])
report["repeat_identical"] = all(all(a[arm] == b[arm] and a[arm]["status"] == "ok"
                                     for arm in ("c", "rust")) for a, b in zip(first, second))
report["matching_pairs"] = sum(pair["equal"] for pair in report["pairs"])
(out / "report.json").write_text(json.dumps(report, indent=2) + "\n")
print(f"{report['matching_pairs']}/{len(report['pairs'])} matching pairs")
print(f"Each arm reproduced: {report['repeat_identical']}")
sys.exit(0 if report["matching_pairs"] == len(report["pairs"]) and report["repeat_identical"] else 1)
