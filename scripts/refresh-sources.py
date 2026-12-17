#!/usr/bin/env python3
"""Report and refresh the related repositories pinned by this repository.

Adapted from borg-reborn-rs's scripts/refresh-sources.py (T2.0, issue #29).
The Borg death-index and reference-copy machinery does not apply here: the
oracle and its references stay in this repository, and source checkouts are
read-only.

  scripts/refresh-sources.py                 report only (the default)
  scripts/refresh-sources.py --no-fetch      report from the fetched refs present
  scripts/refresh-sources.py --update [PIN..] report, then move related pins

The report covers commits since each pin, new or changed reference-game groups
named by a pin's ``recordings`` rules, and issues updated since ``read_on``.
An engine section lists upstream file changes and the committed evidence that
an engine move would re-record. Network and GitHub failures are reported, never
hidden. A pin marked ``"historical": true`` is provenance only (#225): it is
never cloned, fetched, reported or updated, and naming it is an error.
--update is atomic and never moves the ``angband`` engine pin: that
needs the owner's explicit word and its own re-recording work (RULES 21).
Standard library only.
"""

import argparse
import datetime
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ENGINE_PIN = "angband"


def git(repo, *args):
    return subprocess.run(
        ["git", "-C", str(repo), *args], capture_output=True, text=True
    )


class Source:
    def __init__(self, root, name, pin):
        self.root, self.name, self.pin = root, name, pin
        # A branch-following pin has its own clone, so two pins of one remote
        # never compete for one checkout (the source tool's branch contract).
        self.repo = root / "vendor" / pin.get(
            "vendor", pin["repository"].split("/")[1]
        )
        self.ref = (
            f"refs/remotes/origin/{pin['branch']}"
            if pin.get("branch")
            else "refs/remotes/origin/HEAD"
        )
        self.head = None
        self.problems = []

    def resolve_head(self, fetch):
        if not (self.repo / ".git").exists():
            self.problems.append(
                f"no clone in {self.repo.relative_to(self.root)} "
                "(run scripts/setup.sh)"
            )
            return
        if fetch:
            result = git(self.repo, "fetch", "-q", "--tags", "origin")
            if result.returncode:
                lines = result.stderr.strip().splitlines()
                self.problems.append(
                    "fetch failed; the fetched refs may be stale: "
                    + (lines[-1] if lines else "no message")
                )
            if not self.pin.get("branch") and git(
                self.repo, "rev-parse", "-q", "--verify", "refs/remotes/origin/HEAD"
            ).returncode:
                result = git(self.repo, "remote", "set-head", "origin", "-a")
                if result.returncode:
                    self.problems.append("cannot resolve origin's default branch")
        result = git(
            self.repo, "rev-parse", "-q", "--verify", self.ref + "^{commit}"
        )
        if result.returncode:
            self.problems.append(
                f"cannot resolve {self.ref.removeprefix('refs/remotes/')}"
            )
            return
        self.head = result.stdout.strip()
        if git(self.repo, "cat-file", "-e", self.pin["commit"] + "^{commit}").returncode:
            self.problems.append(f"pinned commit {self.pin['commit'][:12]} is missing")

    def tree(self, commit, path):
        """Return {path relative to path: blob id} at commit."""
        at_root = path in ("", ".")
        result = git(
            self.repo, "ls-tree", "-r", commit, "--", "." if at_root else path
        )
        if result.returncode:
            raise RuntimeError(
                f"{self.name}: cannot read {path or '.'} at {commit[:12]}: "
                f"{result.stderr.strip()}"
            )
        out = {}
        for line in result.stdout.splitlines():
            meta, filename = line.split("\t", 1)
            relative = filename if at_root else filename[len(path) :].lstrip("/")
            out[relative] = meta.split()[2]
        return out


def recording_groups(tree, depth):
    """Group relative recording files by their first ``depth`` components."""
    groups = {}
    for path, blob in tree.items():
        parts = path.split("/")
        if len(parts) > depth:
            groups.setdefault("/".join(parts[:depth]), {})[path] = blob
    return groups


def report_recordings(src, write, engine_pin):
    for rule in src.pin.get("recordings", []):
        path, depth = rule["path"], int(rule.get("depth", 1))
        old = recording_groups(src.tree(src.pin["commit"], path), depth)
        new = recording_groups(src.tree(src.head, path), depth)
        added = sorted(set(new) - set(old))
        removed = sorted(set(old) - set(new))
        changed = sorted(
            group for group in set(old) & set(new) if old[group] != new[group]
        )
        if not (added or removed or changed):
            continue
        write(
            f"- reference games `{path}`: {len(added)} new, "
            f"{len(changed)} changed, {len(removed)} removed\n"
        )
        for label, groups in (("new", added), ("changed", changed), ("removed", removed)):
            if groups:
                shown = ", ".join(groups[:20])
                more = f" (+{len(groups) - 20} more)" if len(groups) > 20 else ""
                write(f"  - {label}: {shown}{more}\n")
        if added and rule.get("engine_file"):
            at_pin, unreadable = [], []
            for group in added:
                blob = new[group].get(f"{group}/{rule['engine_file']}")
                if not blob:
                    unreadable.append(group)
                    continue
                result = git(src.repo, "cat-file", "blob", blob)
                try:
                    if result.returncode:
                        raise ValueError(result.stderr.strip())
                    build = json.loads(result.stdout)
                    keys = rule.get("engine_keys") or [rule.get("engine_key", "git_rev")]
                    revisions = [build[key] for key in keys if key in build]
                    if not revisions:
                        raise KeyError("no declared engine revision")
                    if engine_pin in revisions:
                        at_pin.append(group)
                except (ValueError, TypeError, KeyError, json.JSONDecodeError):
                    unreadable.append(group)
            write(
                f"  - **new recordings at engine pin {engine_pin[:12]}: "
                f"{len(at_pin)}/{len(added)}**\n"
            )
            for group in at_pin:
                write(f"    - {group}\n")
            if unreadable:
                write(
                    f"  - engine revision unreadable for {len(unreadable)} new "
                    f"recordings: {', '.join(unreadable)}\n"
                )


def engine_cost(root):
    """Measure today's re-recording surface; never infer a parity result."""
    harness = root / "harness/reference"
    parity = root / "parity/reference"
    suites = [p for p in harness.iterdir() if p.is_dir()] if harness.exists() else []
    cases = sum(1 for suite in suites for p in suite.iterdir() if p.is_dir())
    artifacts = sum(
        1 for base in (harness, parity) if base.exists() for p in base.rglob("*") if p.is_file()
    )
    vector_files = sorted((parity / "z").glob("*.json")) if parity.exists() else []
    vector_cases = 0
    for path in vector_files:
        envelope = json.loads(path.read_text())
        if not isinstance(envelope.get("cases"), list):
            raise ValueError(f"{path.relative_to(root)} has no cases list")
        vector_cases += len(envelope["cases"])
    data_files = sorted((parity / "data").glob("*.jsonl")) if parity.exists() else []
    data_records = 0
    for path in data_files:
        with path.open("rb") as stream:
            data_records += sum(1 for _ in stream)
    saves = sum(
        1
        for p in harness.rglob("*")
        if p.is_file() and p.parent.name == "save"
    ) if harness.exists() else 0
    return {
        "cases": cases,
        "artifacts": artifacts,
        "vector_files": len(vector_files),
        "vector_cases": vector_cases,
        "data_files": len(data_files),
        "data_records": data_records,
        "saves": saves,
    }


def report_engine(root, src, write):
    if src.head != src.pin["commit"]:
        result = git(
            src.repo,
            "diff",
            "--name-status",
            src.pin["commit"],
            src.head,
            "--",
            "src",
            "lib",
        )
        if result.returncode:
            write(f"- engine src/lib diff failed: {result.stderr.strip()}\n")
        else:
            rows = [line.split("\t") for line in result.stdout.splitlines()]
            added = [row[1] for row in rows if row[0] == "A"]
            write(
                f"- engine move changes {len(rows)} src/lib paths; "
                f"{len(added)} added files would need ownership claims (RULES 24)\n"
            )
            if added:
                write(f"  - added: {', '.join(added[:30])}\n")
                if len(added) > 30:
                    write(f"  - added list truncated: {len(added) - 30} more\n")
    try:
        cost = engine_cost(root)
        write(
            "- engine pin is owner-controlled and is never moved by --update; "
            f"a move re-records {cost['cases']} harness cases, "
            f"{cost['vector_files']} vectors/{cost['vector_cases']} cases, "
            f"{cost['data_files']} data dumps/{cost['data_records']} records and "
            f"{cost['saves']} saves ({cost['artifacts']} committed reference "
            "artifacts), then reruns the complete gate\n"
        )
    except (OSError, ValueError, json.JSONDecodeError) as exc:
        write(f"- engine move cost could not be measured: {exc}\n")


def report_issues(pin, write):
    since = pin.get("read_on")
    if not since:
        write("- issues: no read_on date on this pin\n")
        return
    if not shutil.which("gh"):
        write("- issues: gh not available\n")
        return
    result = subprocess.run(
        [
            "gh", "issue", "list", "-R", pin["repository"], "--state", "all",
            "--search", f"updated:>={since}", "--limit", "200",
            "--json", "number,title,state,url,body",
        ],
        capture_output=True,
        text=True,
    )
    if result.returncode:
        lines = result.stderr.strip().splitlines()
        write("- issues: gh failed (" + (lines[-1] if lines else "?") + ")\n")
        return
    try:
        items = json.loads(result.stdout)
        if not isinstance(items, list):
            raise ValueError("not a list")
    except ValueError as exc:
        write(f"- issues: gh returned invalid JSON ({exc})\n")
        return
    write(
        f"- issues updated since {since}: {len(items)}"
        + (" (first 200 only)" if len(items) == 200 else "")
        + "\n"
    )
    for item in items[:20]:
        write(
            f"  - #{item['number']} [{item['state'].lower()}] "
            f"{item['title'][:120]} — {item['url']}\n"
        )
    if len(items) > 20:
        write(f"  - issue list truncated: {len(items) - 20} more\n")
    relevant = [
        item for item in items
        if re.search(
            r"angband-rs|angband/src/|\b(?:z-[a-z-]+|message|event)\.[ch]\b",
            item["title"] + "\n" + (item.get("body") or ""),
            re.I,
        )
    ]
    if relevant:
        write(
            "- issues citing this port or its C modules: "
            + ", ".join(f"#{item['number']}" for item in relevant[:30])
            + ("\n" if len(relevant) <= 30 else f" (+{len(relevant) - 30} more)\n")
        )


def resolve_sources(root, data, pins, fetch):
    sources = {}
    for name in pins:
        src = Source(root, name, data["pins"][name])
        src.resolve_head(fetch)
        sources[name] = src
    return sources


def report(root, pins, fetch=True, issues=True, out=sys.stdout, sources=None):
    data = json.loads((root / "pins.json").read_text())
    sources = sources or resolve_sources(root, data, pins, fetch)
    write = out.write
    write(f"# Source refresh report ({datetime.date.today().isoformat()})\n\n")
    stale = False
    for name in pins:
        pin = data["pins"][name]
        src = sources[name]
        branch = f", branch {pin['branch']}" if pin.get("branch") else ""
        write(f"## {name} ({pin['repository']}{branch})\n\n")
        for problem in src.problems:
            write(f"- problem: {problem}\n")
        if not src.head:
            write("\n")
            continue
        if src.head == pin["commit"]:
            write(f"- at pin {pin['commit'][:12]}, nothing new\n")
        else:
            result = git(
                src.repo, "rev-list", "--count", f"{pin['commit']}..{src.head}"
            )
            count = result.stdout.strip() if result.returncode == 0 else "?"
            ancestor = git(
                src.repo, "merge-base", "--is-ancestor", pin["commit"], src.head
            ).returncode == 0
            relation = "" if ancestor else "; pin is not an ancestor of head"
            write(
                f"- **{count} commits** since pin {pin['commit'][:12]} "
                f"(head {src.head[:12]}, read on {pin.get('read_on', 'unknown')}"
                f"{relation})\n"
            )
            stale = True
            log = git(
                src.repo, "log", "--format=%h %s", "--max-count=20",
                f"{pin['commit']}..{src.head}",
            )
            for line in log.stdout.splitlines():
                write(f"  - {line}\n")
            if count.isdigit() and int(count) > 20:
                write(f"  - commit list truncated: {int(count) - 20} more\n")
        try:
            report_recordings(src, write, data["pins"][ENGINE_PIN]["commit"])
            if name == ENGINE_PIN:
                report_engine(root, src, write)
        except RuntimeError as exc:
            write(f"- problem: {exc}\n")
        if issues and pin.get("issues"):
            report_issues(pin, write)
        write("\n")
    return stale


def atomic_write(path, content):
    handle, temporary = tempfile.mkstemp(prefix=".refresh-pins-", dir=path.parent)
    try:
        with os.fdopen(handle, "w") as stream:
            stream.write(content)
        os.replace(temporary, path)
    except BaseException:
        try:
            os.unlink(temporary)
        except FileNotFoundError:
            pass
        raise


def update(root, pins, fetch=True, today=None, out=sys.stdout):
    """Report first, then atomically move related pins and clean checkouts."""
    path = root / "pins.json"
    before = path.read_bytes()
    data = json.loads(before)
    today = today or datetime.date.today().isoformat()
    sources = resolve_sources(root, data, pins, fetch)
    report(root, pins, issues=True, out=out, sources=sources)
    movable = [name for name in pins if name != ENGINE_PIN]
    if ENGINE_PIN in pins:
        out.write(f"{ENGINE_PIN}: engine pin left unchanged (owner decision required)\n")
    for name in movable:
        src = sources[name]
        if src.problems or not src.head:
            raise SystemExit(
                f"{name}: cannot update: {'; '.join(src.problems) or 'no head'}; "
                "nothing was changed"
            )
    moved = [(name, sources[name].pin["commit"], sources[name].head) for name in movable]
    checkouts = []
    for name, old, new in moved:
        src = sources[name]
        if old == new:
            continue
        if git(src.repo, "status", "--porcelain").stdout:
            raise SystemExit(f"{name}: checkout has local changes; nothing was changed")
        checkouts.append((src, git(src.repo, "rev-parse", "HEAD").stdout.strip(), new))
    completed = []
    try:
        for name, old, new in moved:
            data["pins"][name]["commit"] = new
            data["pins"][name]["read_on"] = today
        for src, was, new in checkouts:
            result = git(src.repo, "checkout", "-q", "--detach", new)
            if result.returncode:
                raise RuntimeError(
                    f"{src.name}: checkout of {new[:12]} failed: {result.stderr.strip()}"
                )
            completed.append((src, was))
        atomic_write(path, json.dumps(data, indent=2, ensure_ascii=False) + "\n")
    except BaseException:
        path.write_bytes(before)
        for src, was in reversed(completed):
            result = git(src.repo, "checkout", "-q", "--detach", was)
            if result.returncode:
                print(
                    f"refresh-sources: rollback of {src.name} failed: "
                    f"{result.stderr.strip()}",
                    file=sys.stderr,
                )
        raise
    for name, old, new in moved:
        if old != new:
            out.write(f"{name}: {old[:12]} -> {new[:12]}\n")
        else:
            out.write(f"{name}: already at {old[:12]}; read_on refreshed\n")
    return [(name, old, new) for name, old, new in moved if old != new]


def active_pins(data):
    """The pins a refresh reads: every one not marked historical."""
    return [name for name, pin in data["pins"].items() if not pin.get("historical")]


def main(argv=None):
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("pins", nargs="*", help="pins to report or update (default: all)")
    parser.add_argument("--update", action="store_true")
    parser.add_argument("--no-fetch", action="store_true")
    parser.add_argument("--no-issues", action="store_true")
    parser.add_argument("--root", type=Path, default=ROOT, help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    data = json.loads((args.root / "pins.json").read_text())
    pins = args.pins or active_pins(data)
    unknown = [name for name in pins if name not in data["pins"]]
    if unknown:
        parser.error(f"unknown pins: {unknown}")
    historical = [name for name in pins if data["pins"][name].get("historical")]
    if historical:
        parser.error(f"historical pins are provenance only and never read: {historical}")
    if args.update:
        if args.no_issues:
            parser.error("--update always reports issues; use the read-only report to skip them")
        moved = update(args.root, pins, fetch=not args.no_fetch)
        print(
            f"updated {len(moved)} related pins; the report above is the pre-update state; "
            "commit pins.json in its own PR"
        )
    else:
        report(
            args.root, pins, fetch=not args.no_fetch, issues=not args.no_issues
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
