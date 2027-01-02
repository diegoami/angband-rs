#!/usr/bin/env python3
"""The backlog of angband-rs: every task and work package is a file under
backlog/, and this tool keeps the files, the GitHub issues and the index in
step (backlog/README.md).

  backlog.py check [--engine-root DIR]      validate the files
  backlog.py list [-m M2] [--wave N] ...    list tasks and packages
  backlog.py waves [-m M2]                  the parallel groups of a milestone
  backlog.py index [--write]                the index (backlog/INDEX.md)
  backlog.py coverage --engine-root DIR [--through M3]
                                         which upstream files are ported, partially ported, or declared
                                         not ported, over the whole plan or as of the end of one milestone
  backlog.py modules [--write]              the module map (docs/MODULES.md)
  backlog.py path --milestone M3 --engine-root DIR
  backlog.py scope --task T2.3 [--base B] [--head H]
                                            paths a task's PR changes outside
                                            what it owns (CI's check)
  backlog.py labels [--apply]               the labels and milestones on GitHub
  backlog.py file [-m M2] [--dry-run]       create an issue per task and package file
  backlog.py sync [--write]                 issue states back into the files
  backlog.py pins                         pins.json and the crate's constants name one pin
  backlog.py cnames --engine-root DIR    the C names a body cites: defined at the pin, and in a file
                                         the task claims (whole, or by function)
  backlog.py refresh                       re-post the issues whose file changed after filing

Only the Python standard library is used. The front matter of a file is YAML
in a subset this tool reads itself (scalars, `[a, b]` lists and block lists).
"""
import argparse
import json
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BACKLOG = os.path.join(ROOT, "backlog")

MILESTONES = {
    "M0": "Foundation",
    "M1": "The frame and the yardstick",
    "M2": "The base and the buses",
    "M3": "Reading the game",
    "M4": "The cave",
    "M5": "Objects",
    "M6": "Monsters and the character",
    "M7": "The dungeon generates",
    "M8": "Rules: combat, effects and projections",
    "M9": "The game: commands, loop, saves",
    "M10": "The terminal",
    "M11": "The Borg and the zoo",
    "M12": "Graphics and sound",
    "M13": "Release",
}
LANES = ["oracle", "ci", "types", "base", "data", "world", "object", "monster", "player", "rules",
         "game", "save", "ui", "frontend", "borg", "parity", "process"]
KINDS = ["task", "package"]
STATUSES = ["open", "in progress", "merged", "broken", "dropped"]
VERIFIED = ["self-check", "owner", "upstream-test", "vector", "data-dump", "level-dump", "transcript",
            "save-roundtrip", "frame-dump", "spoiler", "scenario"]
# Registries more than one task may append to in its PR.
# angband/Cargo.toml is shared for one purpose (T2.39): each port that ports an upstream
# suite appends its own `[[test]]` target (angband/tests/upstream/README.md).
SHARED = ["docs/PROVENANCE.md", "backlog/INDEX.md", "docs/MODULES.md", "docs/DEFECTS.md",
          "docs/DIVERGENCES.md", "backlog/not-ported.txt", "backlog/object-path-stubs.txt",
          "angband/Cargo.toml"]
# The lanes whose `ports` are ports. An oracle, parity, types, ci or process
# task cites the C it reads or checks; that is not a port.
PORT_LANES = {"base", "data", "world", "object", "monster", "player", "rules", "game", "save", "ui",
              "frontend", "borg"}


def ports_count(d):
    """True for real port claims, not oracle/parity/type/process read seams.

    T1.25 is the one historical lane exception: it actually ported the upstream
    unit-test framework. Recursive path scanning reaches showfail/showpass from
    every ported test, so treating that producer as a reader loses a real claim.
    """
    return (d["lane"] in PORT_LANES or d["title"].startswith("Signature stubs")
            or d["id"] == "T1.25")
FIELDS = ["id", "kind", "title", "milestone", "lane", "estimate", "status", "issue", "pr", "needs",
          "ports", "owns", "verified_by", "modules"]


def mnum(m):
    return int(m[1:])


# ---------------------------------------------------------------- files

def parse_front_matter(text):
    """Return (dict, body). Scalars are strings; lists are lists of strings."""
    if not text.startswith("---\n"):
        raise ValueError("no front matter")
    end = text.find("\n---\n", 4)
    if end < 0:
        raise ValueError("front matter not closed")
    fm, body = text[4:end], text[end + 5:]
    data, key = {}, None
    for line in fm.split("\n"):
        if not line.strip():
            continue
        if line.startswith("  - ") or line.startswith("- "):
            if key is None:
                raise ValueError("list item without a key")
            data[key].append(_unquote(line.strip()[2:]))
            continue
        m = re.match(r"^([a-z_]+):(?:\s+(.*))?$", line)
        if not m:
            raise ValueError("bad line: %r" % line)
        key, val = m.group(1), (m.group(2) or "").strip()
        if val.startswith("["):
            if not val.endswith("]"):
                raise ValueError("unclosed list: %r" % line)
            data[key] = _split_list(val[1:-1].strip())
        elif val == "":
            data[key] = []
        else:
            data[key] = _unquote(val)
    return data, body.lstrip("\n")


def _unquote(s):
    if len(s) >= 2 and s[0] == '"' and s[-1] == '"':
        return s[1:-1].replace('\\"', '"').replace("\\\\", "\\")
    return s


def _split_list(inner):
    """The elements of a `[a, "b, c", d]` list: a comma inside quotes is text."""
    out, cur, quoted, i = [], [], False, 0
    while i < len(inner):
        c = inner[i]
        if quoted:
            if c == "\\" and i + 1 < len(inner):
                cur.append(inner[i + 1])
                i += 2
                continue
            if c == '"':
                quoted = False
            else:
                cur.append(c)
        elif c == '"':
            quoted = True
        elif c == ",":
            out.append("".join(cur).strip())
            cur = []
        else:
            cur.append(c)
        i += 1
    out.append("".join(cur).strip())
    return [x for x in out if x != ""]


def _normalize(data):
    for field in FIELDS:
        data.setdefault(field, "" if field in ("issue", "pr") else [])
    for field in ("needs", "ports", "owns", "verified_by", "modules"):
        if isinstance(data[field], str):
            data[field] = [data[field]]
    for field in ("issue", "pr"):
        # a file written by hand leaves these out, or writes `pr: ""`; the
        # parser reads an empty value as [], and render() writes "" back as an
        # empty line, which reads as [] again: the round trip of "" fails (check)
        if data[field] == "":
            data[field] = []
    return data


def _quote(s):
    if s == "" or re.search(r"[:#\[\],\"&*!|>'%@`]", s) or s != s.strip():
        return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'
    return s


def render(d):
    """The front matter of an item, as `save` writes it."""
    lines = ["---"]
    for field in FIELDS:
        if field == "modules" and not d.get("modules"):
            continue
        val = d[field]
        if isinstance(val, list):
            lines.append("%s: [%s]" % (field, ", ".join(_quote(x) for x in val)))
        else:
            lines.append("%s: %s" % (field, _quote(str(val)) if val != "" else ""))
    lines.append("---")
    return "\n".join(lines) + "\n"


def load_all():
    """Every file under backlog/tasks and backlog/packages, by id."""
    items, errors = {}, []
    for kind_dir in ("tasks", "packages"):
        base = os.path.join(BACKLOG, kind_dir)
        for dirpath, dirnames, filenames in os.walk(base):
            for fn in sorted(filenames):
                if not fn.endswith(".md"):
                    continue
                path = os.path.join(dirpath, fn)
                rel = os.path.relpath(path, ROOT)
                try:
                    with open(path, encoding="utf-8") as f:
                        data, body = parse_front_matter(f.read())
                except (ValueError, OSError) as e:
                    errors.append("%s: %s" % (rel, e))
                    continue
                _normalize(data)
                data["path"], data["body"] = rel, body
                errors.extend(validate(data, rel))
                if data["id"] in items:
                    errors.append("%s: id %s is already %s" % (rel, data["id"], items[data["id"]]["path"]))
                items[data["id"]] = data
    return items, errors


def validate(d, rel):
    errs = []
    for field in ("id", "kind", "title", "milestone", "lane", "estimate", "status"):
        if not d.get(field):
            errs.append("%s: missing %s" % (rel, field))
    if d.get("kind") not in KINDS:
        errs.append("%s: kind %r is not one of %s" % (rel, d.get("kind"), KINDS))
    if d.get("milestone") not in MILESTONES:
        errs.append("%s: milestone %r is unknown" % (rel, d.get("milestone")))
    if d.get("lane") not in LANES:
        errs.append("%s: lane %r is unknown" % (rel, d.get("lane")))
    if d.get("status") not in STATUSES:
        errs.append("%s: status %r is not one of %s" % (rel, d.get("status"), STATUSES))
    if not isinstance(d.get("id"), str) or not re.match(r"^[TP]\d+\.\d+$", d.get("id", "")):
        errs.append("%s: id must be T<n>.<m> or P<n>.<m>" % rel)
    else:
        letter = d["id"][0]
        want = "task" if letter == "T" else "package"
        if d.get("kind") != want:
            errs.append("%s: a %s has id %s" % (rel, d.get("kind"), d["id"]))
        if mnum(d.get("milestone", "M0")) != int(d["id"][1:].split(".")[0]):
            errs.append("%s: id %s is not in milestone %s" % (rel, d["id"], d.get("milestone")))
        subdir = "tasks" if want == "task" else "packages"
        if not rel.startswith("backlog/%s/%s/" % (subdir, d.get("milestone"))):
            errs.append("%s: belongs in backlog/%s/%s/" % (rel, subdir, d.get("milestone")))
    for v in d.get("verified_by", []):
        if v not in VERIFIED:
            errs.append("%s: verified_by %r is unknown" % (rel, v))
    if d.get("issue") and not re.match(r"^\d+$", str(d["issue"])):
        errs.append("%s: issue %r is not a number" % (rel, d["issue"]))
    if d.get("pr") and not re.match(r"^\d+$", str(d["pr"])):
        errs.append("%s: pr %r is not a number" % (rel, d["pr"]))
    if not d.get("body", "").strip():
        errs.append("%s: empty body" % rel)
    return errs


def save(d):
    with open(os.path.join(ROOT, d["path"]), "w", encoding="utf-8") as f:
        f.write(render(d) + "\n" + d["body"])


# ---------------------------------------------------------------- graph

def waves(items):
    """Wave numbers: a task's wave is 1 + the largest wave of its needs."""
    memo, visiting = {}, set()

    def wave(tid):
        if tid in memo:
            return memo[tid]
        if tid in visiting:
            raise ValueError("cycle through %s" % tid)
        visiting.add(tid)
        d = items[tid]
        w = 0
        for n in d["needs"]:
            if n in items and items[n]["milestone"] == d["milestone"]:
                w = max(w, wave(n) + 1)
        visiting.discard(tid)
        memo[tid] = w
        return w
    for tid in items:
        wave(tid)
    return memo


def needs_transitively(items, a, b):
    """True when task a needs b (directly or through its needs)."""
    seen, stack = set(), list(items[a]["needs"])
    while stack:
        n = stack.pop()
        if n == b:
            return True
        if n in seen or n not in items:
            continue
        seen.add(n)
        stack.extend(items[n]["needs"])
    return False


def overlaps(p, q):
    p, q = p.rstrip("/"), q.rstrip("/")
    return p == q or p.startswith(q + "/") or q.startswith(p + "/")


def is_shared(path):
    return any(overlaps(path, s) for s in SHARED)


def check(items, errors, engine_root):
    # needs
    for tid, d in sorted(items.items()):
        for n in d["needs"]:
            if n not in items:
                errors.append("%s: needs %s, which does not exist" % (d["path"], n))
            elif mnum(items[n]["milestone"]) > mnum(d["milestone"]):
                errors.append("%s: needs %s of a later milestone" % (d["path"], n))
            elif n == tid:
                errors.append("%s: needs itself" % d["path"])
        if d["kind"] == "task" and d["status"] in ("merged",) and not d["issue"]:
            errors.append("%s: merged without an issue" % d["path"])
    try:
        waves(items)
    except ValueError as e:
        errors.append("needs form a cycle: %s" % e)
    # ownership inside a milestone: two open items (tasks or packages) never
    # share a path unless one needs the other
    by_m = {}
    for tid, d in items.items():
        by_m.setdefault(d["milestone"], []).append(d)
    for m, group in sorted(by_m.items(), key=lambda kv: mnum(kv[0])):
        live = [d for d in group if d["status"] not in ("merged", "dropped", "broken")]
        for i, a in enumerate(live):
            for b in live[i + 1:]:
                shared = [p for p in a["owns"] for q in b["owns"]
                          if overlaps(p, q) and not is_shared(p)]
                if shared and not (needs_transitively(items, a["id"], b["id"])
                                   or needs_transitively(items, b["id"], a["id"])):
                    errors.append("%s and %s both own %s and can run at the same time"
                                  % (a["id"], b["id"], shared[0]))
    # an exit task closes each milestone that has tasks
    for m, group in sorted(by_m.items(), key=lambda kv: mnum(kv[0])):
        tasks = [d for d in group if d["kind"] == "task"]
        if tasks:
            others = {d["id"] for d in tasks}
            exits = [d for d in tasks if d["title"].startswith(m + " exit")]
            if len(exits) != 1:
                errors.append("%s: exactly one task titled '%s exit: ...' is needed (found %d)"
                              % (m, m, len(exits)))
            else:
                missing = {t for t in others if t != exits[0]["id"]
                           and not needs_transitively(items, exits[0]["id"], t)}
                if missing:
                    errors.append("%s: the exit task %s does not need %s (even through other tasks)"
                                  % (m, exits[0]["id"], ", ".join(sorted(missing))))
    # paths
    for tid, d in sorted(items.items()):
        for p in d["owns"]:
            if p.startswith("/") or ".." in p:
                errors.append("%s: owns %s is not a repository path" % (d["path"], p))
    # the front matter survives its own writing (a quoted element with a comma)
    for tid, d in sorted(items.items()):
        again = _normalize(parse_front_matter(render(d) + d["body"])[0])
        for field in FIELDS:
            if again.get(field) != d.get(field):
                errors.append("%s: %s does not survive save(): %r becomes %r"
                              % (d["path"], field, d.get(field), again.get(field)))
    # two live items of one milestone do not claim the same C file whole unless
    # one needs the other: which of them ports which function would be text only
    for m, group in sorted(by_m.items(), key=lambda kv: mnum(kv[0])):
        live = [d for d in group if d["status"] not in ("merged", "dropped", "broken") and ports_count(d)]
        for i, a in enumerate(live):
            for b in live[i + 1:]:
                shared = [p for p in a["ports"] if ":" not in p and p in b["ports"]]
                if shared and not (needs_transitively(items, a["id"], b["id"])
                                   or needs_transitively(items, b["id"], a["id"])):
                    errors.append("%s and %s both claim %s whole and can run at the same time: "
                                  "claim the functions each ports (file:function), or add the need"
                                  % (a["id"], b["id"], shared[0]))
    if engine_root:
        for tid, d in sorted(items.items()):
            for p in d["ports"]:
                if not claim_exists(engine_root, p):
                    errors.append("%s: ports %s, which the engine tree at %s does not have"
                                  % (d["path"], p, engine_root))
        defined, _, _ = c_index(engine_root)
        for tid, d in sorted(items.items()):
            for p in d["ports"]:
                path, _, func = p.partition(":")
                if func and func.strip() not in defined:
                    errors.append("%s: ports %s, but the tree defines no %s there" % (d["path"], p, func.strip()))
                elif func and path not in defined[func.strip()]:
                    errors.append("%s: ports %s, but the tree defines %s in %s"
                                  % (d["path"], p, func.strip(), ", ".join(sorted(defined[func.strip()])) or "no file"))


def claim_exists(engine_root, claim):
    path = claim.split(":", 1)[0]
    return os.path.lexists(os.path.join(engine_root, path))


# ---------------------------------------------------------------- commands

def cmd_check(args):
    items, errors = load_all()
    check(items, errors, args.engine_root)
    tasks = [d for d in items.values() if d["kind"] == "task"]
    packs = [d for d in items.values() if d["kind"] == "package"]
    if not errors:
        print("backlog: %d tasks and %d packages in %d milestones: OK"
              % (len(tasks), len(packs), len({d["milestone"] for d in items.values()})))
    for e in errors:
        print("backlog: " + e)
    return 1 if errors else 0


def cmd_list(args):
    items, errors = load_all()
    w = waves(items) if not errors else {}
    rows = sorted(items.values(), key=lambda d: (mnum(d["milestone"]), w.get(d["id"], 0), d["id"]))
    for d in rows:
        if args.milestone and d["milestone"] != args.milestone:
            continue
        if args.kind and d["kind"] != args.kind:
            continue
        if args.lane and d["lane"] != args.lane:
            continue
        if args.status and d["status"] != args.status:
            continue
        if args.wave is not None and w.get(d["id"]) != args.wave:
            continue
        needs = ",".join(d["needs"]) or "-"
        issue = "#" + str(d["issue"]) if d["issue"] else ""
        print("%-6s %-3s w%d %-9s %-12s %-5s %-5s %-28s %s"
              % (d["id"], d["milestone"], w.get(d["id"], 0), d["kind"][:4], d["lane"], d["estimate"],
                 d["status"][:5], needs, d["title"]))
    return 1 if errors else 0


def cmd_waves(args):
    items, errors = load_all()
    w = waves(items)
    for m in sorted({d["milestone"] for d in items.values()}, key=mnum):
        if args.milestone and m != args.milestone:
            continue
        print("%s. %s" % (m, MILESTONES[m]))
        for n in sorted({w[d["id"]] for d in items.values() if d["milestone"] == m}):
            group = sorted((d for d in items.values() if d["milestone"] == m and w[d["id"]] == n),
                           key=lambda d: d["id"])
            live = [d for d in group if d["status"] not in ("merged", "dropped", "broken")]
            if not live and not args.all:
                continue
            lanes = sorted({d["lane"] for d in live})
            days = sum(int(d["estimate"][:-1]) for d in live if d["estimate"].endswith("d"))
            print("  wave %d: %d open, %d lane-days, lanes: %s" % (n, len(live), days, ", ".join(lanes)))
            for d in live:
                print("    %-6s %-10s %-4s %s" % (d["id"], d["lane"], d["estimate"], d["title"]))
    return 1 if errors else 0


def cmd_index(args):
    items, errors = load_all()
    w = waves(items)
    out = ["<!-- Generated by scripts/backlog.py index: do not edit. -->", "",
           "# The backlog, by milestone", "",
           "Tasks (`T`) are filed as issues; packages (`P`) are work units to be broken",
           "into tasks by the previous milestone's exit task. **Wave** is the parallel",
           "group inside the milestone: tasks of one wave have no needs among each other",
           "and own disjoint paths, so one session can take each. Lane-days are rough",
           "(one lane-day: one session's day).", ""]
    total = 0
    for m in sorted({d["milestone"] for d in items.values()}, key=mnum):
        group = sorted((d for d in items.values() if d["milestone"] == m),
                       key=lambda d: (d["kind"] != "task", w[d["id"]], d["id"]))
        live = [d for d in group if d["status"] not in ("merged", "dropped", "broken")]
        days = sum(int(d["estimate"][:-1]) for d in live if d["estimate"].endswith("d"))
        total += days
        out += ["## %s. %s" % (m, MILESTONES[m]), "",
                "| ID | Kind | Wave | Lane | Days | Needs | Status | Title |",
                "| --- | --- | --- | --- | --- | --- | --- | --- |"]
        for d in group:
            issue = ("[#%s](https://github.com/diegoami/angband-rs/issues/%s)" % (d["issue"], d["issue"])
                     if d["issue"] else "")
            title = issue + (" " if issue else "") + d["title"].replace("|", "\\|")
            out.append("| %s | %s | %d | %s | %s | %s | %s | %s |"
                       % (d["id"], d["kind"], w[d["id"]], d["lane"], d["estimate"],
                          ", ".join(d["needs"]) or "—", d["status"], title))
        out.append("")
        out.append("Open: %d items, about %d lane-days." % (len(live), days))
        out.append("")
    out += ["All open work: about %d lane-days." % total, ""]
    text = "\n".join(out)
    if args.write:
        with open(os.path.join(BACKLOG, "INDEX.md"), "w", encoding="utf-8") as f:
            f.write(text)
        print("wrote backlog/INDEX.md")
    else:
        sys.stdout.write(text)
    return 1 if errors else 0


def cmd_modules(args):
    """The module map: each Rust module of the engine, the C files ported into
    it and by which task or package. A `modules:` pair in the front matter
    (`angband/src/x.rs <- src/a.c, src/a.h`) is the truth; without one, the
    map pairs every Rust file the item owns with the C files it ports."""
    items, errors = load_all()
    rows, unpaired = {}, []
    for d in sorted(items.values(), key=lambda d: (mnum(d["milestone"]), d["id"])):
        if d["title"].startswith("Signature stubs"):
            continue  # they declare, they do not port
        pairs = []
        for m in d.get("modules", []):
            rust, _, cs = m.partition("<-")
            pairs.append((rust.strip(), [c.strip() for c in cs.split(",") if c.strip()]))
        if not pairs:
            c = [p.split(" (")[0] for p in d["ports"]
                 if p.startswith("src/") and (p.endswith(".c") or p.endswith(".h"))]
            rs = [o for o in d["owns"] if o.startswith("angband/src/") and o.endswith(".rs")]
            if len(rs) == 1 and c:
                pairs.append((rs[0], c))  # one module, several headers: unambiguous
            elif len(rs) > 1 and len(c) > 1:
                pairs.append(("", c))  # a cross product would invent pairs: the item needs modules:
        for rust, cs in pairs:
            if not rust:
                unpaired.append((d["id"], sorted(cs)))
                continue
            for x in cs:
                base = x.split(" (")[0].strip()
                rows.setdefault(rust, {}).setdefault(base, []).append(d["id"])
    out = ["<!-- Generated by scripts/backlog.py modules: do not edit. -->", "",
           "# The module map", "",
           "Every Rust module of the engine and the C files ported into it, with the task",
           "or package that owns it (RULES 24). One C file maps to one module; the",
           "skeleton's stub tasks of M1 are left out (they declare, they do not port).",
           "Regenerate with `python3 scripts/backlog.py modules --write`.", "",
           "| Module | C files ported into it (owner) |", "| --- | --- |"]
    for o in sorted(rows):
        cells = ["`%s` (%s)" % (x, ", ".join(rows[o][x])) for x in sorted(rows[o])]
        out.append("| `%s` | %s |" % (o, "; ".join(cells)))
    if unpaired:
        out += ["", "Items with several modules and several C files but no `modules:` pairs (add them):", ""]
        for tid, cs in unpaired:
            out.append("- %s: %s" % (tid, ", ".join("`%s`" % c for c in cs)))
    text = "\n".join(out) + "\n"
    if args.write:
        os.makedirs(os.path.join(ROOT, "docs"), exist_ok=True)
        with open(os.path.join(ROOT, "docs", "MODULES.md"), "w", encoding="utf-8") as f:
            f.write(text)
        print("wrote docs/MODULES.md")
    else:
        sys.stdout.write(text)
    return 1 if errors else 0


def test_files(engine_root):
    """Every path of the tree by which a body may cite a file: the bodies cite
    upstream's suites as `object/alloc.c` and its statistics code as `stats/db.c`."""
    out = set()
    for dirpath, dirnames, filenames in os.walk(engine_root):
        dirnames[:] = [x for x in dirnames if x != ".git"]
        for fn in filenames:
            rel = os.path.relpath(os.path.join(dirpath, fn), engine_root)
            parts = rel.split("/")
            out.add(fn)
            for i in range(len(parts)):
                out.add("/".join(parts[i:]))
    return out


def not_ported():
    """backlog/not-ported.txt: whole paths (and directories) -> reason, and
    file -> {function: reason} for its function-level lines."""
    np_whole, np_func = {}, {}
    np_path = os.path.join(BACKLOG, "not-ported.txt")
    if os.path.exists(np_path):
        with open(np_path, encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if not line or line.startswith("#"):
                    continue
                path, _, reason = line.partition(" — ")
                path, _, func = path.strip().partition(":")
                if func:
                    np_func.setdefault(path.strip(), {})[func.strip()] = reason.strip()
                else:
                    np_whole[path.strip()] = reason.strip()
    return np_whole, np_func


def claims_port(d):
    """True when an item's `ports` are ports for the coverage count. The lanes
    that port (PORT_LANES, the signature stubs and T1.25, see ports_count) and
    the `types` lane, which ports the headers into the Rust type frame. An
    oracle, parity, ci or process item reads, checks or ships the file: its
    claim keeps the file from being unclaimed, but nothing is ported."""
    return ports_count(d) or d["lane"] == "types"


def cmd_coverage(args):
    """Which files of the engine tree a task or package ports, and which are
    declared not ported (backlog/not-ported.txt). A claim is a path, a
    directory ending in '/', or `file:function` for part of a file. A file is
    ported when a port item claims it whole, partial when a port item claims
    only functions of it, read when only an oracle, parity, ci or process item
    claims it, not ported when backlog/not-ported.txt covers it. When a claim
    and a not-ported line both cover a file the more specific path decides, so
    a line for one file of a directory a task claims is an explicit exclusion
    from that claim, and a line for a directory does not override a claim for
    a path inside it. A function-level not-ported line on a ported file is
    listed as an exclusion."""
    items, errors = load_all()
    if not args.engine_root:
        print("backlog: coverage needs --engine-root DIR")
        return 2
    # claims of the port lanes and of the readers, kept apart
    whole, funcs = {}, {}
    read_whole, read_funcs = {}, {}
    through = args.through
    for d in items.values():
        if d["status"] == "dropped":
            continue
        if through and mnum(d["milestone"]) > mnum(through):
            continue  # coverage as it stands at the end of that milestone
        stub = d["title"].startswith("Signature stubs")
        porter = claims_port(d)
        for p in d["ports"]:
            path, _, func = p.partition(":")
            if func:
                (funcs if porter else read_funcs).setdefault(path, []).append((func.strip(), d["id"]))
            elif not (stub and path.endswith(".c") and not path.endswith("/")):
                (whole if porter else read_whole).setdefault(path, []).append(d["id"])
    np_whole, np_func = not_ported()
    for path in np_whole:
        for claims in (whole, read_whole):
            if path in claims:
                errors.append("backlog/not-ported.txt lists %s, which %s claims whole: claim the functions "
                              "that are ported (file:function) instead" % (path, ", ".join(claims[path])))
    files = []
    for dirpath, dirnames, filenames in os.walk(args.engine_root):
        dirnames[:] = sorted(x for x in dirnames if x != ".git")
        files.extend(os.path.relpath(os.path.join(dirpath, fn), args.engine_root) for fn in filenames)
    files.sort()

    def covers(claims, path):
        return [c for c in claims if (c.endswith("/") and path.startswith(c)) or path == c]

    ported, partial, read, skipped, missing, excluded = {}, {}, {}, {}, [], {}
    carved = {}  # file -> (claim it is excluded from, the not-ported line that excludes it)
    for path in files:
        w = covers(whole, path)
        r = covers(read_whole, path)
        n = covers(np_whole, path)
        # the most specific path decides between a whole claim and a not-ported
        # line: a line for a file of a claimed directory carves the file out of
        # the claim; a line for a directory leaves a claim inside it standing
        claim = max(w + r, key=len, default=None)
        if n and claim is not None and len(max(n, key=len)) > len(claim):
            carved[path] = (claim, max(n, key=len))
            skipped[path] = np_whole[max(n, key=len)]
            continue
        if w:
            ported[path] = sorted({tid for c in w for tid in whole[c]})
            if path in np_func:
                excluded[path] = np_func[path]
            continue
        f = covers(funcs, path)
        if f:
            partial[path] = sorted({tid for c in f for func, tid in funcs[c]})
            continue
        if r or covers(read_funcs, path):
            read[path] = sorted({tid for c in r for tid in read_whole[c]}
                                | {tid for c in covers(read_funcs, path) for func, tid in read_funcs[c]})
            continue
        if n:
            skipped[path] = np_whole[n[0]]
        else:
            missing.append(path)

    def group(p):
        parts = p.split("/")
        if parts[0] == "src" and len(parts) == 2:
            return "src (top level)"
        if parts[0] == "lib" and len(parts) > 2:
            return "lib/" + parts[1]
        return parts[0] + ("/" if len(parts) > 1 else "")

    counts = {}
    for name, table in (("ported", ported), ("partial", partial), ("read", read), ("not ported", skipped)):
        for p in table:
            counts.setdefault(group(p), {}).setdefault(name, 0)
            counts[group(p)][name] += 1
    for p in missing:
        counts.setdefault(group(p), {}).setdefault("UNCLAIMED", 0)
        counts[group(p)]["UNCLAIMED"] += 1
    print("%-24s %8s %8s %8s %12s %10s" % ("group", "ported", "partial", "read", "not ported", "UNCLAIMED"))
    for g in sorted(counts):
        c = counts[g]
        print("%-24s %8d %8d %8d %12d %10d" % (g, c.get("ported", 0), c.get("partial", 0), c.get("read", 0),
                                               c.get("not ported", 0), c.get("UNCLAIMED", 0)))
    print("%-24s %8d %8d %8d %12d %10d" % ("total", len(ported), len(partial), len(read), len(skipped), len(missing)))
    if carved:
        print("%d of the not-ported files are excluded from a directory claim by a more specific "
              "line of backlog/not-ported.txt" % len(carved))
    if through:
        print("as of the end of %s; the rest of the tree is claimed by later milestones" % through)
    if args.verbose:
        for p in sorted(ported):
            print("ported   %-50s %s%s" % (p, ", ".join(ported[p]),
                                          "  (not ported: %s)" % ", ".join(sorted(excluded[p])) if p in excluded else ""))
        for p in sorted(partial):
            print("partial  %-50s %s" % (p, ", ".join(partial[p])))
        for p in sorted(read):
            print("read     %-50s %s" % (p, ", ".join(read[p])))
        for p in sorted(skipped):
            print("not      %-50s %s%s" % (p, skipped[p],
                                          "  (excluded from the claim %s)" % carved[p][0] if p in carved else ""))
    for p in missing:
        if not through:
            print("UNCLAIMED %s" % p)
    if missing and not through:
        print("backlog: %d files of %s are claimed by no task or package and are not in "
              "backlog/not-ported.txt" % (len(missing), args.engine_root))
    for e in errors:
        print("backlog: " + e)
    return 1 if ((missing and not through) or errors) else 0


KEYWORDS = re.compile(r"^(?:if|for|while|switch|return|sizeof|else|do|case)\b")
FUNC = re.compile(r"^(?:static\s+|extern\s+|const\s+|struct\s+|enum\s+|union\s+|unsigned\s+|signed\s+)*"
                  r"[A-Za-z_][A-Za-z_0-9]*(?:\s+(?:const\s+|struct\s+|enum\s+|union\s+|unsigned\s+|signed\s+)*[A-Za-z_][A-Za-z_0-9]*)?"
                  r"[\s\*]*\b([A-Za-z_][A-Za-z_0-9]*)\s*\(")


def c_files(engine_root):
    """Every C source/header beneath src, recursively, in stable path order."""
    src = os.path.join(engine_root, "src")
    found = []
    for directory, dirnames, filenames in os.walk(src):
        dirnames.sort()
        for fn in sorted(filenames):
            path = os.path.join(directory, fn)
            if fn.endswith((".c", ".h")) and os.path.isfile(path):
                relative = os.path.relpath(path, engine_root).replace(os.sep, "/")
                found.append((relative, path))
    return found


def c_index(engine_root):
    """The tree at the pin: functions (name -> the C files that define it, and
    the headers that declare it), and every other name a header or a source
    declares at the left margin (struct tags, globals, macros)."""
    defined, others, declared = {}, set(), {}
    for relative, path in c_files(engine_root):
        fn = os.path.basename(path)
        with open(path, encoding="utf-8", errors="replace") as f:
            for line in f:
                m = re.match(r"^#define\s+([A-Za-z_][A-Za-z_0-9]*)", line)
                if m:
                    others.add(m.group(1))
                    continue
                if not line.strip() or line[0] in " \t#/*}":
                    continue
                if KEYWORDS.match(line):
                    continue
                m = FUNC.match(line)
                if m:
                    name = m.group(1)
                    if fn.endswith(".c"):
                        defined.setdefault(name, set()).add(relative)
                    else:
                        defined.setdefault(name, set())
                        declared.setdefault(name, set()).add(relative)
                    continue
                m = re.match(r"^(?:typedef\s+)?(?:struct|enum|union)\s+([A-Za-z_][A-Za-z_0-9]*)", line)
                if m:
                    others.add(m.group(1))
                ids = re.findall(r"\b([A-Za-z_][A-Za-z_0-9]*)\b", line)
                if ids and re.search(r"[\[=;,]\s*(?:\{\s*)?$", line):
                    others.update(ids)  # a declaration's names: `Rand_state[RAND_DEG];` too
                if fn.startswith("list-"):
                    others.update(ids)  # every option, flag and name the lists declare
    return defined, others, declared


def claimed_files(d):
    """The files a task claims whole, and the functions it claims by name."""
    whole, funcs = set(), set()
    for p in d["ports"]:
        path, _, func = p.partition(":")
        if func:
            funcs.add(func.strip())
        else:
            whole.add(path)
    return whole, funcs




# Words a body puts in backticks that are not C names: the front matter's fields.
NOT_NAMES = set("owns ports modules needs status lane issue pr kind milestone estimate verified_by".split())
# A line that says one of these names a later milestone's function it cites as
# deliberately not on its path (RULES 28). The excuse holds for the names cited
# on its own line, not for the whole body (the third pass, RR4).
NOT_REACHED = ("does not reach", "do not reach", "not reach them", "stay stubs", "stays a stub",
               "declared empty", "does not run", "it skips", "skips ui_visuals", "bodies from M",
               "not on this")
NOT_REACHED_RE = re.compile(r"\b(?:is|are)\s+M\d+(?:'s|\b)|,\s*M\d+'s")  # "is M10's", "`x`, M6's": a later milestone's
NOT_REACHED_AFTER = re.compile(r"`\s*\(\s*[PT]\d+\.\d+\b")     # "`x` (P6.9, ...)": the item that ports it


def excused_lines(body):
    """The lines (0-based) whose citations the body excuses as not on the path,
    and those that say a name it cites is defined nowhere."""
    lines = body.split("\n")
    not_reached, nowhere = set(), set()
    for i, line in enumerate(lines):
        if (any(x in line for x in NOT_REACHED) or NOT_REACHED_RE.search(line)
                or NOT_REACHED_AFTER.search(line)):
            not_reached.add(i)
        if "defined nowhere" in line:
            nowhere.add(i)
    return not_reached, nowhere


def cited_lines(body, start):
    """The 0-based line of an offset in the body."""
    return body.count("\n", 0, start)


def cmd_cnames(args):
    """Every C name a port task's body cites in backticks: a function name, a
    `file.c` or a `file.c:function`. Each must exist at the pin; a function
    must be claimed by a task or package of the citing item's milestone or an
    earlier one, unless the line that cites it says it is deliberately not on
    the path. A name declared in a header and defined nowhere passes only when
    its line says so; for a signature-stub task, a function declared in a
    header the task claims is claimed (its stubs come from those headers).
    Single words the tree does not know are not C names and are skipped; a
    word with an underscore that the tree does not know is flagged."""
    items, errors = load_all()
    if not args.engine_root:
        print("backlog: cnames needs --engine-root DIR")
        return 2
    defined, others, declared = c_index(args.engine_root)
    port_lanes = {"base", "data", "world", "object", "monster", "player", "rules", "game", "save", "ui",
                  "frontend", "borg"}
    # what is claimed by each milestone: cumulative, so an item sees its own and earlier milestones
    cum_whole, cum_funcs = {}, {}
    for m in sorted(MILESTONES, key=mnum):
        cum_whole[m], cum_funcs[m] = set(), {}
    by_m = {m: [] for m in MILESTONES}
    for d in items.values():
        if d["status"] != "dropped" and ports_count(d):
            by_m[d["milestone"]].append(d)
    for m in sorted(MILESTONES, key=mnum):
        whole, funcs = set(cum_whole.get("M%d" % (mnum(m) - 1), set())), {}
        funcs.update(cum_funcs.get("M%d" % (mnum(m) - 1), {}))
        for d in by_m[m]:
            stub = d["title"].startswith("Signature stubs")
            for p in d["ports"]:
                path, _, func = p.partition(":")
                if func:
                    funcs.setdefault(path, set()).add(func.strip())
                elif not (stub and path.endswith(".c")):
                    whole.add(path)
        cum_whole[m], cum_funcs[m] = whole, funcs
    problems = 0

    def flagged(d, name, why):
        nonlocal problems
        problems += 1
        print("%-6s %-44s %s" % (d["id"], name, why))

    for d in sorted(items.values(), key=lambda d: (mnum(d["milestone"]), d["id"])):
        if d["lane"] not in port_lanes:
            continue  # an oracle, parity, types or process task cites the C; it ports none
        body = d["body"]
        not_reached, says_nowhere = excused_lines(body)
        tests = test_files(args.engine_root)
        whole, funcs = cum_whole[d["milestone"]], cum_funcs[d["milestone"]]
        # a signature-stub task's stubs come from the headers it claims
        stub_headers = ({p for p in d["ports"] if p.endswith(".h")}
                        if d["title"].startswith("Signature stubs") else set())

        def is_claimed(fpath, name):
            return (fpath in whole or any(fpath.startswith(w) for w in whole if w.endswith("/"))
                    or name in funcs.get(fpath, ())
                    or any(h in stub_headers for h in declared.get(name, ())))

        def excused(m):
            return cited_lines(body, m.start()) in not_reached

        # `file.c:function` citations: the pin defines the function in that file
        seen_citations = set()
        for m in re.finditer(r"`([\w./-]+\.[ch]):([A-Za-z_][A-Za-z_0-9]*)`", body):
            if m.group(0) in seen_citations:
                continue
            seen_citations.add(m.group(0))
            fname, func = m.group(1), m.group(2)
            files = defined.get(func)
            fpath = fname if "/" in fname else "src/" + fname
            if not files:
                flagged(d, func, "cited as %s:%s: defined nowhere at the pin" % (fname, func))
            elif fpath not in files:
                flagged(d, func, "cited in %s, defined in %s" % (fname, ", ".join(sorted(files))))
            elif not is_claimed(fpath, func) and not excused(m):
                flagged(d, func, "cited as %s:%s: claimed by no task or package up to %s "
                                 "(say on that line that it is not on the path, or claim it)" % (fname, func, d["milestone"]))
        # `file.c` citations: the file exists at the pin
        for fname in sorted(set(re.findall(r"`([\w./-]+\.(?:c|h))`", body))):
            if "*" in fname or "..." in fname:
                continue
            fpath = fname if "/" in fname else "src/" + fname
            if not os.path.exists(os.path.join(args.engine_root, fpath)) and fname not in tests:
                flagged(d, fname, "no such file at the pin")
        # function names: excused when any line that cites the name says so
        citations = {}
        for m in re.finditer(r"`([A-Za-z_][A-Za-z_0-9]*)`", body):
            citations.setdefault(m.group(1), []).append(cited_lines(body, m.start()))
        for current in sorted(citations):
            if current in NOT_NAMES or current in NOT_C_NAMES or current.endswith("_"):
                continue
            lines_ = citations[current]
            files = defined.get(current)
            if files is None:
                if current not in others and "_" in current and ("no `%s` at the pin" % current) not in body:
                    flagged(d, current, "not defined at the pin")
                continue  # an unknown single word is a word, not a C name
            if not files:
                if not any(i in says_nowhere for i in lines_):
                    flagged(d, current, "declared in a header, defined nowhere: the line that cites it must say so")
                continue
            if not is_claimed(next(iter(files)), current) and not any(i in not_reached for i in lines_):
                flagged(d, current, "defined in %s: claimed by no task or package up to %s "
                                    "(say on that line that it is not on the path, or claim it)" % (", ".join(sorted(files)), d["milestone"]))
    print("backlog: cnames: %d names cited are absent at the pin or not claimed in time" % problems)
    return 1 if (problems or errors) else 0


def cmd_refresh(args):
    """Re-post the body of every filed task whose file changed since it was filed."""
    items, errors = load_all()
    r = gh("issue", "list", "--repo", args.repo, "--state", "open", "--limit", "1000",
           "--json", "number,body,title")
    if r.returncode:
        print(r.stderr.strip())
        return 1
    current = {str(it["number"]): it["body"] for it in json.loads(r.stdout)}
    changed, same = 0, 0
    for d in sorted(items.values(), key=lambda d: d["id"]):
        if not d["issue"] or d["issue"] not in current:
            continue
        want = issue_body(d, items)
        if current[d["issue"]].strip() == want.strip():
            same += 1
            continue
        changed += 1
        print("%s  #%s  %s" % (d["id"], d["issue"], d["title"]))
        if args.dry_run:
            continue
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as tf:
            tf.write(want)
            tmp = tf.name
        r = gh("issue", "edit", d["issue"], "--repo", args.repo, "--body-file", tmp)
        os.remove(tmp)
        if r.returncode:
            print(r.stderr.strip())
            return 1
    print("backlog: refresh: %d issue bodies differ%s; %d current" % (
        changed, " (not changed; remove --dry-run)" if args.dry_run else "", same))
    return 0


NOT_C_NAMES = set("""
int char void bool byte long short unsigned signed double float size_t errr struct enum union
const static extern typedef volatile inline register auto if else for while do switch case default
return sizeof goto break continue true false null NULL int8_t int16_t int32_t int64_t uint8_t
uint16_t uint32_t uint64_t s16b u16b s32b u32b ang_file bitflag term_win keypress ui_event
wchar_t wint_t time_t locale_t FILE DIR FILENAME_MAX PATH_MAX NLS TRUE FALSE KEYLEN
""".split())


# Functions a milestone declares it does not run (its exit check does not take
# that branch): named in the task body that says why.
# The exit check's entry points, per milestone: regular expressions over
# function names (full match). They are what the milestone's capture task
# records (T4.1's vectors, T7.1's levels and vectors) or what its driver runs
# (T3.11's module list): a function is on the path only if the check reaches it.
PATH_ENTRIES = {
    "M2": [r".*"],  # the base: every function of its files is exercised by its vectors or tests
    "M3": ["init_game_constants", "init_file_paths", "create_needed_dirs", "quarks_init", "messages_init",
           "init_arrays", "run_template_parser", "store_init", "init_options"],
    "M4": ["cave_new", "cave_monster.*", "count_feats", "count_neighbors", "lookup_feat", "lookup_feat_code",
           "motion_dir", "next_grid", "scatter", "scatter_ext", "square",
           "square_(set_(feat|mon|trap|known_feat)|light|mark|unmark|memorize|forget"
           "|know_pile|sense_pile|num_walls_adjacent|num_walls_diagonal|seemslikewall|wasseen|changeable"
           "|allows.*|monster|object|trap|feat|shopnum|in_bounds.*|is.*|open_door|close_door|unlock_door)",
           "feat_is.*", "cave_light", "cave_unlight", "cave_illuminate", "cave_known",
           "square_note_spot", "square_light_spot", "update_view", "map_info", "los",
           "distance", "calc_lighting"],
    "M5": ["object_prep", "ego_apply_magic", "make_fake_artifact", "make_object",
           "flavor_init", "flavor_set_all_aware", "object_desc", "object_flags(?:_known)?",
           "object_power", "object_value_real", "do_randart", "lookup_curse", "copy_curses",
           "curses_are_equal", "append_(?:object|artifact)_curse", "remove_object_curse",
           "modify_weight_for_curse", "spoil_obj_desc", "spoil_artifact", "object_info_ego",
           "dump_features", "dump_flavors", "textui_prefs_(?:init|free)",
           "test_.*", "setup_tests", "teardown_tests"],
    "M6": [r".*"],
    "M7": ["prepare_next_level", "cave_generate", "cave_clear", "cave_store", "forget_cave", "choose_profile",
           "find_cave_profile", "get_join_info", "calc_mon_feeling", "calc_obj_feeling", "place_feeling",
           "sanitize_player_loc", "room_build", "build_.*", ".*_gen", ".*_chunk", "town_gen.*",
           "generate_hole", "generate_mark", "generate_open", "generate_plus", "generate_room",
           "generate_starburst_room",
           "mon_select", "mon_restrict", "get_vault_monsters", "get_chamber_monsters", "spread_monsters",
           "lookup_pit_profile", "place_trap", "pick_trap", "lookup_trap", "cave_find.*", "shuffle",
           "place_(object|gold|closed_door|random_door|random_stairs|rubble|secret_door)", "alloc_.*",
           "vault_.*", "uncreate_artifacts", "find_.*", "grid_to_i", "i_to_grid", "new_player_spot",
           "correct_dir", "rand_dir", "set_pit_type", "mon_pit_hook", "lab_.*", "init_cavern",
           "mutate_cavern", "build_.*", "reset_entrance_data", "pierce_outer_wall", "handle_post_wall_step",
           "try_door", "possible_doorway", "next_to_corr", "do_traditional_tunneling",
           "build_staircase_rooms", "handle_level_stairs", "choose_random_entrance", "get_lot_bounds",
           "lot_has_shop", "lot_is_clear", "connect_caverns", "ensure_connectedness", "fix_colors",
           "join_region", "join_regions", "clear_small_regions", "count_colors", "first_color",
           "array_filler", "ignore_point", "build_color_point", "build_colors", "square_is_granite_with_flag",
           "allows_wall_piercing_door", "find_joinfree_vertical_seam", "find_normal_to_wall",
           "transform_join_list", "reset_entrance_data", "calc_default_transpose_weight",
           "get_random_symmetry_transform", "symmetry_transform", "chunk_copy", "chunk_write", "chunk_find.*",
           "chunk_list_add", "chunk_list_remove", "chunk_validate_objects", "append_entrance",
           "reserve_blocks", "check_for_unreserved_blocks", "find_space", "random_room_template",
           "random_vault", "draw_rectangle", "fill_rectangle", "fill_circle", "fill_xrange", "fill_yrange",
           "generate_hole", "generate_mark", "generate_open", "generate_plus", "generate_room",
           "generate_starburst_room", "hollow_out_room", "make_chamber", "make_inner_chamber_wall",
           "help_greater_vault", "set_bordering_walls", "set_marked_granite", "square_free_trap",
           "square_trap_flag", "square_trap_specific", "square_trap_timeout", "square_set_door_lock",
           "square_set_trap_timeout", "square_player_trap_allowed", "square_remove_trap",
           "square_remove_all_traps.*", "square_reveal_trap", "square_memorize_traps",
           "square_reveal_trap"],
}
# The production files whose functions the named entry patterns describe. This
# prevents generic names such as build_* or find_* from making score/UI/driver
# functions into M7 generator entries. An intended entry is never discarded for
# lacking a claim: cmd_path includes it and reports the missing claim.
PATH_ENTRY_FILES = {
    "M3": [r"src/(?:init|game-world|store|option|z-quark|message|generate)\.c$"],
    "M4": [r"src/(?:cave|cave-square|cave-view|cave-map|trap)\.c$"],
    "M5": [r"src/(?:obj-[^/]+|wiz-spoil|ui-prefs)\.c$",
           r"src/tests/(?:object/(?:pile|util|alloc|slays|info)|artifact/name)\.c$",
           r"src/tests/player/(?:combine-pack|inven-carry-num|inven-wield)\.c$"],
    "M7": [r"src/(?:gen-[^/]+|generate|trap)\.c$"],
}
# Source files a milestone's check does not reach, with the last milestone up
# to which that holds: a branch the check never takes (T4.1's chunks carry no
# objects and no monsters).
PATH_SKIP_FILES = {
    "M4": [(r"src/obj-.*\.c$", 4, "no object in a constructed chunk (T4.1)"),
           (r"src/mon-.*\.c$", 4, "no monster in a constructed chunk (T4.1)")],
}

# A static call from a fixture's function can belong to a branch that the
# fixture never selects. Keep the exclusion on that edge and milestone.
OBJECT_INFO_TEST = "src/tests/object/info.c"
OBJECT_SLAYS_TEST = "src/tests/object/slays.c"
COMBINE_PACK_TEST = "src/tests/player/combine-pack.c"
INVEN_CARRY_NUM_TEST = "src/tests/player/inven-carry-num.c"
INVEN_WIELD_TEST = "src/tests/player/inven-wield.c"
PATH_SKIP_EDGES = {
    "M5": {
        (("src/ui-prefs.c", "reset_visuals"), ("src/ui-prefs.c", "process_pref_file")):
            "textui_prefs_init uses load_prefs=false; font preferences belong to M10",
        (("src/ui-prefs.c", "reset_visuals"), ("src/ui-prefs.c", "process_pref_file_named")):
            "textui_prefs_init uses load_prefs=false; graphics preferences belong to M10",
        (("src/tests/object/info.c", "collect_damage_results"), ("src/player-attack.c", "py_attack_real")):
            "T5.31 replays the empirical sample; live melee sampling belongs to M8",
        (("src/tests/object/info.c", "collect_damage_results"), ("src/player-attack.c", "make_ranged_shot")):
            "T5.31 replays the empirical sample; live shot sampling belongs to M8",
        (("src/tests/object/info.c", "collect_damage_results"), ("src/player-attack.c", "make_ranged_throw")):
            "T5.31 replays the empirical sample; live throw sampling belongs to M8",
        ((OBJECT_INFO_TEST, "setup_tests"), ("src/player-birth.c", "player_make_simple")):
            "T5.124 restores the player snapshot; birth is P6.7 (M6), commands are P9.2 (M9)",
        ((OBJECT_INFO_TEST, "setup_tests"), ("src/tests/test-utils.c", "t_build_arena")):
            "T5.31 supplies the sampled results; the test arena supports P8.6 live combat (M8)",
        ((OBJECT_INFO_TEST, "setup_tests"), ("src/player-util.c", "player_place")):
            "T5.124 restores the player without placing it in the sampling arena; placement is P6.10 (M6)",
        ((OBJECT_INFO_TEST, "setup_tests"), ("src/mon-make.c", "place_new_monster")):
            "T5.31 supplies the monster-dependent samples; monster placement is P6.6 (M6)",
        ((OBJECT_INFO_TEST, "teardown_tests"), ("src/mon-make.c", "wipe_mon_list")):
            "T5.124 replays without a monster list; monster teardown is P6.6 (M6)",
        **{
            ((OBJECT_INFO_TEST, caller), ("src/player-calcs.c", "update_stuff")):
                "T5.124 restores installed equipment and player state; upkeep is P6.9 (M6)"
            for caller in (
                "collect_damage_results",
                "test_melee_weapon_damage_info",
                "test_launched_weapon_damage_info",
                "test_thrown_weapon_damage_info",
            )
        },
        **{
            ((OBJECT_INFO_TEST, caller), ("src/player-timed.c", "player_set_timed")):
                "T5.124 restores the timed counters for each query; timed transitions are P6.10 (M6)"
            for caller in (
                "add_random_effective_temporary_brand",
                "add_random_ineffective_temporary_brand",
                "add_random_effective_temporary_slay",
                "add_random_ineffective_temporary_slay",
                "remove_all_temporary_brands_and_slays",
            )
        },
        ((OBJECT_SLAYS_TEST, "setup_tests"), ("src/player-birth.c", "player_make_simple")):
            "T5.6 constructs the player fixture directly; birth is P6.7 (M6), commands are P9.2 (M9)",
        **{
            ((OBJECT_SLAYS_TEST, caller), ("src/player-timed.c", transition)):
                "T5.6 writes the timed counters directly; timed transitions are P6.10 (M6)"
            for caller, transition in (
                ("set_temporary_brand", "player_set_timed"),
                ("set_temporary_slay", "player_set_timed"),
                ("clear_temporary_brand", "player_clear_timed"),
                ("clear_temporary_slay", "player_clear_timed"),
            )
        },
        **{
            ((suite, "setup_tests"), ("src/player-birth.c", "player_make_simple")):
                "T5.17 constructs the player fixture directly. Birth belongs to P6.7 and the command queue to P9.2."
            for suite in (COMBINE_PACK_TEST, INVEN_CARRY_NUM_TEST, INVEN_WIELD_TEST)
        },
        **{
            ((suite, "setup_tests"), callee):
                "T5.17 constructs paired floor and remembered fixtures. Level generation belongs to T7.8 and transition to P9.4."
            for suite in (COMBINE_PACK_TEST, INVEN_WIELD_TEST)
            for callee in (
                ("src/generate.c", "prepare_next_level"),
                ("src/game-world.c", "on_new_level"),
            )
        },
        **{
            ((suite, "teardown_tests"), ("src/mon-make.c", "wipe_mon_list")):
                "The T5.17 fixtures contain no monsters. Monster teardown belongs to P6.6."
            for suite in (COMBINE_PACK_TEST, INVEN_WIELD_TEST)
        },
        ((INVEN_WIELD_TEST, "find_empty_spot"), ("src/effects.c", "effect_simple")):
            "T5.17 places the player on an empty test grid. Effect dispatch belongs to P8.1.",
        ((COMBINE_PACK_TEST, "populate_gear"), ("src/obj-knowledge.c", "object_learn_on_use")):
            "T5.17 sets flavor awareness, supplies the known effect, and refreshes knowledge. Experience belongs to P6.8.",
        **{
            (("src/obj-gear.c", caller), ("src/player-calcs.c", "update_stuff")):
                "T5.17 runs calc_inventory directly. The remaining update dispatcher belongs to P6.9."
            for caller in ("inven_carry", "inven_wield", "inven_takeoff", "pack_overflow")
        },
        (("src/obj-gear.c", "pack_overflow"), ("src/player-calcs.c", "notice_stuff")):
            "T5.17 runs combine_pack directly. All 62 C ignore checks skipped before command dispatch. The notice dispatcher belongs to P6.9.",
        (("src/obj-gear.c", "pack_overflow"), ("src/player-calcs.c", "redraw_stuff")):
            "T5.17 preserves pending redraw bits. The redraw dispatcher belongs to P6.9.",
        (("src/obj-gear.c", "pack_overflow"), ("src/player-util.c", "disturb")):
            "T5.17 exercises idle overflow and flushes input. The C running and resting branches had no coverage. Disturbance belongs to P6.10 and command dispatch to P9.2.",
    },
}


# Function -> the last milestone up to which it is skipped: a branch the exit
# checks do not take because its module is not ported yet (the module arrives
# with the next milestone), or a cleanup nothing runs on a dump's or a
# matrix's path (0: never skipped after M2). The task bodies say why.
PATH_SKIP = {
    "init_player": 5,              # player_module: P6.8 (M6)
    "init_rune": 4,                # rune_module: P5.5 (M5)
    "init_obj_make": 4,            # obj_make_module: P5.3 (M5)
    "init_ignore": 4,              # ignore_module: P5.10 (M5)
    "init_race_allocs": 5,         # mon_make_module: P6.6 (M6)
    "ui_visuals_module_init": 9,   # ui_visuals_module: M10
    "init_ui_player": 9,           # ui_player_module: M10
    "init_ui_equip_cmp": 9,        # ui_equip_cmp_module: M10
    "display_feeling": 8,          # a feeling square at the threshold: no M4 chunk carries one (T4.1); M9's commands reach it
    "square_unlock_door": 6,       # resets a door's lock trap through a random placement (T7.7); the cave vectors leave doors locked
    "age_scent": 7, "forget_noise": 7, "is_daytime": 7,          # birth_levels_persist is off in the matrix (T7.8)
    "restore_monsters": 7, "regen_monster": 7,                   # the same branch: P8.8 ports them
    "run_step": 8,                 # a run's step moves the character: the commands are M9's (P6.12)
    "player_leaving": 7,           # monster_swap's branch for the player: not on a pushed grid during generation
    "target_able": 7,              # target_set_monster clears a target: no monster to test (T7.8)
    "effect_do": 7,                # a timed effect's on-begin/on-end effect: none is set on a generated level
    "handle_stuff": 7,             # player_set_timed returns at "no change" before it: no timed effect changes
    "get_string": 8,               # choose_profile asks for a name only when the profile name is invalid
    "init_parse_ui_entry": 9,      # the two UI parsers init_arrays runs: M10
    "run_parse_ui_entry": 9,
    "finish_parse_ui_entry": 9,
    "cleanup_parse_ui_entry": 9,
    "init_parse_ui_entry_renderer": 9,
    "run_parse_ui_entry_renderer": 9,
    "finish_parse_ui_entry_renderer": 9,
    "cleanup_parse_ui_entry_renderer": 9,
    "bind_player_ability_to_ui_entry_by_name": 9,  # declared empty until M10
    "bind_object_property_to_ui_entry_by_name": 9,
    "visuals_cycler_set_cycle_for_race": 9,
    "cleanup_angband": 99, "cleanup_arrays": 99, "cleanup_template_parser": 99,
    "messages_free": 99, "quarks_free": 99, "clean_options": 99, "cleanup_stores": 99,
    "cleanup_player": 99, "cleanup_rune": 99, "cleanup_obj_make": 99, "cleanup_ignore": 99,
    "cleanup_race_allocs": 99, "ui_visuals_module_cleanup": 99, "cleanup_ui_player": 99,
    "cleanup_ui_equip_cmp": 99,
}


def strip_comments(text):
    """C without comments or literals: their names and braces are not calls."""
    return re.sub(
        r'/\*.*?\*/|//[^\n]*|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'',
        lambda match: (
            " " if match.group(0).startswith("/") else
            '""' if match.group(0).startswith('"') else "''"
        ),
        text,
        flags=re.S,
    )


def c_definition(lines, start, path, name):
    """Return (body, last line) for a definition, or None for a prototype.

    A function ends at its balanced outer brace, not at the first nested `}`
    that happens to start in column zero. Comments and character/string
    literals cannot perturb the depth.
    """
    opening = None
    for index in range(start, len(lines)):
        bare = strip_comments(lines[index])
        semi, brace = bare.find(";"), bare.find("{")
        if semi != -1 and (brace == -1 or semi < brace):
            return None
        if brace != -1:
            opening = index
            break
    if opening is None:
        raise ValueError(f"{path}:{name}: definition has no opening brace")
    depth = 0
    conditionals = []  # (depth at #if, deepest net result of its alternatives)
    for index in range(opening, len(lines)):
        bare = strip_comments(lines[index])
        if index == opening:
            bare = bare[bare.find("{"):]
        directive = re.match(r"\s*#\s*(\w+)", bare)
        if directive:
            word = directive.group(1)
            if word in ("if", "ifdef", "ifndef"):
                conditionals.append([depth, depth])
            elif word in ("else", "elif") and conditionals:
                conditionals[-1][1] = max(conditionals[-1][1], depth)
                depth = conditionals[-1][0]
            elif word == "endif" and conditionals:
                baseline, deepest = conditionals.pop()
                depth = max(baseline, deepest, depth)
            continue
        for char in bare:
            if char == "{":
                depth += 1
            elif char == "}":
                depth -= 1
                if depth == 0:
                    return "\n".join(lines[start:index + 1]), index
                if depth < 0:
                    break
    raise ValueError(f"{path}:{name}: definition has no closing brace")


def call_graph(engine_root):
    """A static call graph of all recursive C sources: every function as
    ('src/x.c', name), including tests and other subdirectories; an edge for a
    direct call, for a function-like macro's body (one level), for a parser hook
    registered by parser_reg, from a run_parser(&table) call to the table's
    functions, and from a run_parser(list[i].member) call to every table in that
    list (init_arrays runs the parsers of init.c's pl[] that way). Function
    pointers held in other tables are not resolved: the result is a lower bound.
    """
    defined, others, declared = c_index(engine_root)
    bodies, macros, fparsers, flists, modules = {}, {}, {}, {}, {"init": [], "cleanup": []}
    for relative, path in c_files(engine_root):
        fn = os.path.basename(path)
        with open(path, encoding="utf-8", errors="replace") as f:
            text = f.read()
        if fn.endswith(".h"):
            for mm in re.finditer(r"^#define\s+([A-Za-z_]\w*)\(([^)]*)\)((?:.*\\\n)*.*)", text, re.M):
                macros[mm.group(1)] = mm.group(3).replace("\\\n", " ")
            continue
        lines = text.split("\n")
        i = 0
        while i < len(lines):
            m = FUNC.match(lines[i])
            if m and not KEYWORDS.match(lines[i]) and m.group(1) not in NOT_C_NAMES:
                definition = c_definition(lines, i, relative, m.group(1))
                if definition is None:
                    i += 1
                    continue
                body, last = definition
                bodies[(relative, m.group(1))] = body
                i = last + 1
            else:
                i += 1
        for mm in re.finditer(r"struct\s+file_parser\s+(\w+)\s*=\s*\{([^}]*)\}", text):
            # without the name string: `"chest_trap"` is not the function chest_trap
            names = [x for x in re.findall(r"\b([A-Za-z_]\w*)\b", strip_comments(mm.group(2)))
                     if x in defined]
            if names:
                fparsers[mm.group(1)] = names
        # a list of file parsers: a struct with a `struct file_parser *` member,
        # closed as `} name[] = { { "x", &x_parser }, ... };`
        for mm in re.finditer(r"struct\s+file_parser\s*\*\s*\w+\s*;[^{}]*\}\s*(\w+)\s*\[\s*\]\s*=\s*\{(.*?)\n\};",
                              text, re.S):
            flists[mm.group(1)] = re.findall(r"&\s*([A-Za-z_]\w*)", mm.group(2))
        for mm in re.finditer(r"struct\s+init_module\s+(?:\w+)\s*=\s*\{([^}]*)\}", text):
            for key in ("init", "cleanup"):
                fns = re.findall(r"\.%s\s*=\s*([A-Za-z_]\w*)" % key, mm.group(1))
                modules[key].extend(fns)
    edges = {}
    for node, body in bodies.items():
        body = strip_comments(body)
        out = set()
        toks = set(re.findall(r"\b([A-Za-z_]\w*)\s*\(", body))
        for tok in toks:
            if KEYWORDS.match(tok + " ") or tok == node[1] or tok in ("parser_reg",):
                continue
            todo = [tok]
            if tok in macros:
                todo += [t for t in re.findall(r"\b([A-Za-z_]\w*)\s*\(", macros[tok])
                         if not KEYWORDS.match(t + " ")]
            for t in todo:
                if t in NOT_C_NAMES:
                    continue
                # Upstream links unit-test.c separately with one suite at a
                # time. Its setup/teardown externals are not edges to every
                # same-named suite function; claimed suites are entries of their
                # own, so their bodies and showfail/showpass calls remain covered.
                if node[0] == "src/tests/unit-test.c" and t in ("setup_tests", "teardown_tests"):
                    continue
                files = [f for f in (defined.get(t) or ()) if f.endswith(".c")]
                if node[0] in files:
                    files = [node[0]]  # a static of the same name in another file is another function
                for f in files:
                    out.add((f, t))
        for h in re.findall(r"parser_reg\s*\(\s*[A-Za-z_]\w*\s*,\s*\"[^\"]*\"\s*,\s*([A-Za-z_]\w*)", body):
            files = [f for f in (defined.get(h) or ()) if f.endswith(".c")]
            if node[0] in files:
                files = [node[0]]
            for f in files:
                out.add((f, h))
        run = r"(?:run_parser|parse_file|cleanup_parser)\s*\(\s*"
        tables = re.findall(run + r"&\s*(\w+)", body)
        for t in re.findall(r"(?:run_parser|cleanup_parser)\s*\(\s*(\w+)\s*\[", body):
            tables += flists.get(t, [])  # run_parser(pl[i].parser): a list of file parsers
        for t in tables:
            for fn_ in fparsers.get(t, ()):
                for f in (defined.get(fn_) or ()):
                    out.add((f, fn_))
        if node[1] in ("init_angband", "cleanup_angband"):
            key = "init" if node[1] == "init_angband" else "cleanup"
            for fn_ in modules[key]:
                for f in (defined.get(fn_) or ()):
                    out.add((f, fn_))
        edges[node] = out
    return bodies, edges


# Generated stubs carry one C citation immediately before the signature.
# Include stand-alone placeholders outside the generated blocks as well.
RUST_PATH_STUB = re.compile(
    r"^/// Port of `(src/[^:`\n]+):(\w+):[^`\n]+`\.\n"
    r"(?:#\[[^\n]*\n)*"
    r"pub(?:\([^\n)]*\))? (?:const |unsafe |async )*fn (?:r#)?\w+[^{;]*"
    r'\{\s*(?:todo|unimplemented)!\((?:[^(){}"\\]|"(?:\\.|[^"\\])*")*\)\s*;?\s*\}',
    re.M,
)


def rust_path_stubs():
    """Find C-cited Rust functions with a single placeholder body."""
    stubs = {}
    for directory, _, filenames in os.walk(os.path.join(ROOT, "angband", "src")):
        for name in sorted(filenames):
            if not name.endswith(".rs"):
                continue
            path = os.path.join(directory, name)
            with open(path, encoding="utf-8") as fh:
                text = fh.read()
            for match in RUST_PATH_STUB.finditer(text):
                loc = "%s:%d" % (os.path.relpath(path, ROOT), text.count("\n", 0, match.start()) + 1)
                stubs.setdefault(match.groups(), []).append(loc)
    return stubs


# The path exceptions the owner approved, beyond M5's: the function, its owner,
# the milestone its line names, and the milestones the exception covers.
PATH_DEFERRALS = {
    # 2027-01-02: savefile loading waits for M9's block loaders (T6.475).
    ("src/savefile.c", "savefile_load"): ("P9.8", "M6", ("M6", "M7", "M8")),
}


def path_exception_covers(node, exception, milestone):
    """Whether a stub's exception exempts it at this milestone."""
    deferral = PATH_DEFERRALS.get(node)
    if deferral and exception == deferral[1]:
        return milestone in deferral[2]
    return exception == milestone


def path_stub_owners(items, stubs, errors):
    """Load per-function ownership and any milestone-specific exception."""
    path = os.path.join(ROOT, "backlog", "object-path-stubs.txt")
    if not os.path.exists(path):
        return {}
    owners = {}
    with open(path, encoding="utf-8") as fh:
        for number, line in enumerate(fh, 1):
            fields = line.partition("#")[0].split()
            if not fields:
                continue
            citation, *disposition = fields
            node = tuple(citation.split(":", 1))
            source = "object-path-stubs.txt:%d" % number
            if len(disposition) not in (1, 2):
                errors.append(f"{source}: expected citation, owner and optional exception milestone")
                continue
            task_id, *exception = disposition
            owner = items.get(task_id)
            if not owner or not owner["issue"] or owner["status"] in {"broken", "merged", "dropped"}:
                errors.append(f"{source}: {citation} needs a filed, open owner, found {task_id}")
                continue
            deferral = PATH_DEFERRALS.get(node)
            approved = exception and (
                (exception[0] == "M5" and task_id in {"T5.19", "T5.20"})
                or (deferral and (task_id, exception[0]) == deferral[:2])
            )
            if exception and not approved:
                errors.append(f"{source}: {citation} has an unapproved path exception")
                continue
            if node in owners:
                errors.append(f"{source}: {citation} has more than one owner")
                continue
            if node not in stubs:
                errors.append(f"{source}: {citation} is no longer a stub, remove its disposition")
            owners[node] = (task_id, owner["issue"], exception[0] if exception else None)
    return owners


def audit_rust_path(items, milestone, seen, declared, verbose, errors):
    """Audit placeholders separately from upstream source coverage."""
    stubs = rust_path_stubs()
    owners = path_stub_owners(items, stubs, errors)
    m5_whole_files = {
        claim for item in items.values()
        if item["milestone"] == "M5" and item["status"] == "merged" and ports_count(item)
        for claim in item["ports"] if ":" not in claim
    }
    reached, elsewhere = [], []
    for (path, name), locations in sorted(stubs.items()):
        node = (path, name)
        owner = owners.get(node)
        on_path = node in seen and node not in declared
        in_m5_whole_file = path in m5_whole_files or any(
            claim.endswith("/") and path.startswith(claim) for claim in m5_whole_files
        )
        if not (on_path or in_m5_whole_file or owner):
            continue
        label = f"{path}:{name} ({', '.join(locations)})"
        if owner:
            task, issue, exception = owner
            label += f" -> {task} (#{issue})"
        if on_path:
            if owner and path_exception_covers(node, exception, milestone):
                reached.append(f"  deferred Rust stub on path: {label}")
            else:
                reached.append(f"  missing Rust implementation on path: {label}")
                errors.append(f"reachable Rust stub without a {milestone} exception: {path}:{name}")
        else:
            elsewhere.append(label)
            if not owner:
                errors.append(f"M5 whole-file claim has an unassigned Rust stub: {path}:{name}")
    print(f"{milestone} Rust stub audit: {len(reached)} on the path, "
          f"{len(elsewhere)} outside the path")
    for line in reached:
        print(line)
    if verbose:
        for label in elsewhere:
            print(f"  Rust stub outside path: {label}")


def cmd_path(args):
    """The path rule checked (RULES 28): every function reachable from the
    functions a milestone ports must be claimed by a task or package of that
    milestone or an earlier one. Entries: every function of a source file
    claimed whole by then, and every function claimed by name."""
    items, errors = load_all()
    if not args.engine_root or not args.milestone:
        print("backlog: path needs --milestone M<n> --engine-root DIR")
        return 2
    through = mnum(args.milestone)
    whole, entry_whole, funcs = set(), set(), {}
    for d in items.values():
        if d["status"] == "dropped" or mnum(d["milestone"]) > through or not ports_count(d):
            continue
        stub = d["title"].startswith("Signature stubs")
        for p in d["ports"]:
            path, _, func = p.partition(":")
            if func:
                funcs.setdefault(path, set()).add(func.strip())
            elif not (stub and path.endswith(".c")):
                whole.add(path)
                # The M1 framework is a callee of the suites, not a request to
                # exercise every generic helper in every milestone's path.
                if d["id"] != "T1.25":
                    entry_whole.add(path)
    bodies, edges = call_graph(args.engine_root)

    np_whole, np_func = not_ported()

    def claimed(node):
        """A task or package ports it (a claim)."""
        f, n = node
        return (f in whole or any(f.startswith(w) for w in whole if w.endswith("/"))
                or n in funcs.get(f, ()))

    def declared_not_ported(node):
        """backlog/not-ported.txt names it (replaced, out of scope, kept, unreachable).
        That accounts for the function; it is not a claim that anything ports it (T2.34)."""
        f, n = node
        return (f in np_whole or any(f.startswith(w) for w in np_whole if w.endswith("/"))
                or n in np_func.get(f, ()))

    skip = {name for name, last in PATH_SKIP.items() if through <= last}
    if args.entry:
        requested = {name.strip() for name in args.entry.split(",") if name.strip()}
        entries = {n for n in bodies if n[1] in requested}
        missing_entries = requested - {n[1] for n in entries}
        if missing_entries:
            errors.append("entry points not defined: " + ", ".join(sorted(missing_entries)))
    else:
        entries = set()
        entry_files = [re.compile(p) for p in PATH_ENTRY_FILES.get(args.milestone, [])]
        for text in PATH_ENTRIES.get(args.milestone, []):
            pattern = re.compile(text + "$")
            matches = {n for n in bodies if n[0].endswith(".c")
                       and not n[0].startswith("src/borg/") and pattern.match(n[1])
                       and (not entry_files or any(p.match(n[0]) for p in entry_files))}
            if not matches:
                errors.append(f"entry pattern {text!r} names no function")
            if text == r".*":
                # A milestone-wide rule means every function of the files it
                # claims, not every function in upstream. Specific entries stay
                # visible even when their file has no claim, so the check fails.
                matches = {n for n in matches if n[0] in entry_whole
                           or any(n[0].startswith(w) for w in entry_whole if w.endswith("/"))
                           or n[1] in funcs.get(n[0], ())}
            entries.update(matches)
        if not PATH_ENTRIES.get(args.milestone):
            # A milestone of packages: every function of files claimed by then.
            entries = {n for n in bodies if n[0] in entry_whole
                       or any(n[0].startswith(w) for w in entry_whole if w.endswith("/"))
                       or n[1] in funcs.get(n[0], ())}
    skipped_edges = PATH_SKIP_EDGES.get(args.milestone, {})
    seen, stack = set(), list(entries)
    while stack:
        node = stack.pop()
        if node in seen or node[1] in skip:
            continue
        if any(re.compile(p).match(node[0]) for p, last, _ in PATH_SKIP_FILES.get(args.milestone, [])
               if through <= last):
            continue
        seen.add(node)
        stack.extend(target for target in edges.get(node, ()) if (node, target) not in skipped_edges)
    ported = sorted(n for n in seen if claimed(n))
    declared = sorted(n for n in seen if not claimed(n) and declared_not_ported(n))
    unclaimed = sorted(n for n in seen if not claimed(n) and not declared_not_ported(n))
    # A function the owner deferred is accounted for, and reported as such.
    exceptions = path_stub_owners(items, rust_path_stubs(), []) if through >= 5 else {}
    deferred = [n for n in unclaimed
                if n in exceptions and path_exception_covers(n, exceptions[n][2], args.milestone)]
    unclaimed = [n for n in unclaimed if n not in deferred]
    for f, n in deferred:
        task, number, _ = exceptions[(f, n)]
        print("  deferred by the owner: %s:%s -> %s (#%s)" % (f, n, task, number))
    by_file = {}
    for f, n in unclaimed:
        by_file.setdefault(f, []).append(n)
    print("%s: %d functions reachable from %d entries; %d claimed by a task or package; "
          "%d declared not ported (not claims); %d are claimed by no task or package and declared nowhere up to %s"
          % (args.milestone, len(seen), len(entries), len(ported), len(declared), len(unclaimed), args.milestone))
    for f in sorted(by_file):
        print("  %-24s %3d  %s" % (f, len(by_file[f]), " ".join(by_file[f])))
    if declared and getattr(args, "verbose", False):
        for f, n in declared:
            print("  declared not ported: %s:%s" % (f, n))
    if getattr(args, "verbose", False):
        for (source, target), reason in sorted(skipped_edges.items()):
            if source in seen and target in edges.get(source, ()):
                print("  skipped edge: %s:%s -> %s:%s (%s)" % (*source, *target, reason))
    if through >= 5:
        audit_rust_path(items, args.milestone, seen, set(declared), getattr(args, "verbose", False), errors)
    for error in errors:
        print("backlog: " + error)
    return 1 if (unclaimed or errors) else 0


def cmd_scope(args):
    items, errors = load_all()
    if args.task not in items:
        print("backlog: no task %s" % args.task)
        return 2
    d = items[args.task]
    base, head = args.base, args.head
    git = lambda *a: subprocess.run(["git", "-C", ROOT] + list(a), capture_output=True, text=True)
    if base is None:
        # the merge base with main, or main
        base = (git("merge-base", "origin/main", "HEAD").stdout
                or git("merge-base", "main", "HEAD").stdout).strip() or "main"
    # NUL delimiters preserve every legal pathname byte except NUL itself;
    # split() would turn spaces/newlines into apparent additional paths (#149).
    # --no-renames lists both sides of a rename: by default only the new path
    # is printed, so a PR could delete an unowned file by renaming it into an
    # owned path (M1 review F7). It also overrides a configured diff.renames.
    diff = git("diff", "--name-only", "--no-renames", "-z", base, head)
    if diff.returncode:
        print("backlog: git diff %s..%s failed: %s" % (base, head, diff.stderr.strip()))
        return 2
    bad = []
    whole, funcs = claimed_files(d)
    is_refresh = "pins.json" in d["owns"]  # only a source refresh moves a pin (RULES 21)
    is_exit = d["kind"] == "task" and " exit" in d["title"]
    is_stub = d["title"].startswith("Signature stubs")

    def in_base(path):
        """True when the base commit already has the path."""
        return git("cat-file", "-e", "%s:%s" % (base, path)).returncode == 0

    for path in diff.stdout.split("\0"):
        if not path:
            continue
        own = is_shared(path) or path == d["path"] or any(overlaps(path, p) for p in d["owns"])
        # a task found during work, or a signature-fix task: a backlog file the
        # base does not have yet (RULES 23, 25). It is judged against the base,
        # not against the tree: the file is loaded from the head, so there it is
        # always known (the third pass, RR1).
        if not own and path.startswith(("backlog/tasks/", "backlog/packages/")) and path.endswith(".md") \
                and not in_base(path):
            own = True
        # the exit task's bookkeeping: sync, the breakdown of the next milestone, PLAN's state column
        if not own and is_exit and (path.startswith("backlog/") or path == "PLAN.md"
                                    or path.startswith("docs/reviews/")):
            own = True
        # M1's stub reviews fix the generator, never a stub (RULES 23)
        if not own and is_stub and path in ("scripts/gen-stubs.py", "docs/STUBS.md"):
            own = True
        if not own and re.match(r"docs/handover/\d{4}-\d{2}-\d{2}-%s-" % re.escape(d["id"]), path):
            own = True
        # the engine pin moves only in a source refresh (RULES 21): any other
        # change to pins.json must leave the angband entry as it was
        if path == "pins.json" and not is_refresh:
            before = git("show", "%s:pins.json" % base).stdout
            after = open(os.path.join(ROOT, "pins.json"), encoding="utf-8").read()
            try:
                if json.loads(before)["pins"]["angband"] != json.loads(after)["pins"]["angband"]:
                    bad.append(path + " (the engine pin moves only in a source refresh, RULES 21)")
                    continue
            except (ValueError, KeyError, OSError):
                bad.append(path + " (cannot read the engine pin)")
                continue
            own = is_shared(path)
        if not own:
            bad.append(path)
    if bad:
        print("%s changes paths outside what it owns (RULES 22):" % d["id"])
        for p in bad:
            print("  " + p)
        print("owned: " + ", ".join(d["owns"]))
        return 1
    print("%s: every changed path is owned" % d["id"])
    return 0


def gh(*args):
    return subprocess.run(["gh"] + list(args), capture_output=True, text=True)


def issue_body(d, items):
    needs = []
    for n in d["needs"]:
        nd = items.get(n)
        needs.append("#%s (%s)" % (nd["issue"], n) if nd and nd["issue"] else "%s (not filed yet)" % n)
    ports = ", ".join("`%s`" % p for p in d["ports"]) or "—"
    owns = ", ".join("`%s`" % p for p in d["owns"]) or "—"
    kind = "Package" if d["kind"] == "package" else "Task"
    w = waves(items)[d["id"]]
    if d["kind"] == "package":
        tail = ("**A package is not taken.** The exit task of the milestone before breaks it into "
                "task issues (backlog/README.md, *Breaking a package down*); its `ports` and `owns` "
                "partition into theirs, and this issue is then closed with a comment that lists them.")
    else:
        tail = (
            "## Taking the task (AGENTS.md, *Choosing the work*)\n\n"
            "```sh\n"
            "git fetch origin\n"
            "git worktree add .worktrees/<short-name> -b task/%s-<short-name> origin/main\n"
            "```\n\n"
            "`<short-name>` is yours (short, lowercase, hyphens). Then add the label `in progress` "
            "and comment with the branch name. A PR has this issue alone and says "
            "`Closes #<this issue's number>`; it "
            "changes only the owned paths and adds its handover note "
            "(`docs/handover/YYYY-MM-DD-%s-<short-name>.md`)." % (d["id"], d["id"]))
    return """<!-- angband-rs backlog: {id}. The source of this issue is `{path}`; edit that file, not the text below. -->

# {id} — {title}

| Kind | Milestone | Lane | Wave | Estimate |
| --- | --- | --- | --- | --- |
| {kind} | {m}. {mtitle} | `{lane}` | {wave} | {est} |

**Needs:** {needs}
**Ports (the C it takes):** {ports}
**Owns (the paths only it edits):** {owns}
**Verified by:** {verified}

{body}

{tail}
""".format(id=d["id"], title=d["title"], path=d["path"], kind=kind, m=d["milestone"],
           mtitle=MILESTONES[d["milestone"]], lane=d["lane"], wave=w, est=d["estimate"],
           needs=", ".join(needs) or "—", ports=ports, owns=owns, verified=", ".join(d["verified_by"]),
           body=d["body"].strip(), tail=tail)


def cmd_labels(args):
    labels = [("task", "A planned task of a milestone", "1d76db"),
              ("package", "A work package, to be broken into tasks", "c5def5"),
              ("in progress", "A session is working on it (branch named in a comment)", "fbca04"),
              ("process", "Repository process and tooling", "ededed"),
              ("bug", "Something isn't working", "d73a4a"),
              ("owner", "Needs the owner: a decision or routing", "d93f0b"),
              ("review", "A milestone review", "5319e7"),
              ("divergence", "A declared difference from the C", "0e8a16")]
    for m in MILESTONES:
        if m != "M0":
            labels.append((m, "%s. %s" % (m, MILESTONES[m]), "ededed"))
    for lane in LANES:
        labels.append(("lane:" + lane, "Ownership domain: " + lane, "bef5f2"))
    for name, desc, color in labels:
        print("%-18s %s  %s" % (name, color, desc))
        if args.apply:
            r = gh("label", "create", name, "--repo", args.repo, "--description", desc, "--color", color,
                   "--force")
            if r.returncode:
                print(r.stderr.strip())
    for m in MILESTONES:
        if m == "M0":
            continue
        title = "%s. %s" % (m, MILESTONES[m])
        print("milestone         %s" % title)
        if args.apply:
            r = gh("api", "-X", "POST", "repos/%s/milestones" % args.repo, "-f", "title=" + title)
            if r.returncode and "already_exists" not in r.stderr:
                print(r.stderr.strip())
    return 0


def cmd_file(args):
    items, errors = load_all()
    check(items, errors, None)
    if errors:
        for e in errors:
            print("backlog: " + e)
        return 1
    w = waves(items)
    # tasks and packages alike: a task of a later milestone may need a package
    todo = [d for d in items.values() if not d["issue"] and d["status"] != "dropped"
            and (not args.milestone or d["milestone"] == args.milestone)]
    todo.sort(key=lambda d: (mnum(d["milestone"]), w[d["id"]], d["id"]))
    # every need filed first, or filed in this run
    ids = {d["id"] for d in todo}
    for d in todo:
        for n in d["needs"]:
            nd = items.get(n)
            if n in ids or (nd and nd["issue"]):
                continue
            print("backlog: %s needs %s, which is not filed and is not being filed" % (d["id"], n))
            return 1
    for d in todo:
        title = "[%s] %s" % (d["id"], d["title"])
        print("%s  %s" % (d["id"], d["title"]))
        if args.dry_run:
            continue
        # a temporary file outside the repository: a linked worktree's .git is a file
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as tf:
            tf.write(issue_body(d, items))
            tmp = tf.name
        cmd = ["issue", "create", "--repo", args.repo, "--title", title, "--body-file", tmp,
               "--label", d["kind"], "--label", d["milestone"], "--label", "lane:" + d["lane"],
               "--milestone", "%s. %s" % (d["milestone"], MILESTONES[d["milestone"]])]
        r = gh(*cmd)
        os.remove(tmp)
        if r.returncode:
            print(r.stderr.strip())
            return 1
        m = re.search(r"/issues/(\d+)", r.stdout + r.stderr)
        if not m:
            print("backlog: no issue number in: %s" % (r.stdout + r.stderr).strip())
            return 1
        d["issue"] = m.group(1)
        save(d)
        print("      -> #%s" % d["issue"])
    print("backlog: %d issues %s" % (len(todo), "to file" if args.dry_run else "filed; commit the task files"))
    return 0


def cmd_pins(args):
    """pins.json's engine entry and the constants of angband/src/lib.rs must
    name one pin: a pin moves in both places, in its own PR (RULES 21)."""
    with open(os.path.join(ROOT, "pins.json"), encoding="utf-8") as f:
        pins = json.load(f)["pins"]
    with open(os.path.join(ROOT, "angband", "src", "lib.rs"), encoding="utf-8") as f:
        lib = f.read()
    errors = []

    def constant(name):
        m = re.search(r'pub const %s: &str = "([^"]*)";' % name, lib)
        return m.group(1) if m else None
    engine = pins.get("angband", {})
    pairs = [("ENGINE_PIN", engine.get("commit")), ("ENGINE_TREE", engine.get("tree")),
             ("ENGINE_DESCRIBE", engine.get("describe")), ("PARITY_BASELINE", "4.2.6")]
    for name, want in pairs:
        have = constant(name)
        if have is None:
            errors.append("angband/src/lib.rs declares no %s" % name)
        elif want is None:
            errors.append("pins.json's angband entry has no value for %s" % name)
        elif have != want:
            errors.append("%s is %r in angband/src/lib.rs and %r in pins.json" % (name, have, want))
    pin, tree, describe = constant("ENGINE_PIN"), constant("ENGINE_TREE"), constant("ENGINE_DESCRIBE")
    if pin and (len(pin) != 40 or any(c not in "0123456789abcdef" for c in pin)):
        errors.append("ENGINE_PIN is not a full commit id")
    if tree and len(tree) != 40:
        errors.append("ENGINE_TREE is not a full tree id")
    if pin and describe and not describe.endswith(pin[:9]):
        errors.append("ENGINE_DESCRIBE does not end with the short pin")
    engine_dir = os.path.join(ROOT, "engine", "angband")
    upstream = os.path.join(ROOT, "engine", "UPSTREAM")
    if os.path.isdir(engine_dir):
        if not os.path.exists(upstream):
            errors.append("engine/angband/ exists without engine/UPSTREAM")
        else:
            with open(upstream, encoding="utf-8") as f:
                lines = dict(l.strip().split("=", 1) for l in f if "=" in l)
            if lines.get("commit") != pin:
                errors.append("engine/UPSTREAM names commit %s, the crate %s" % (lines.get("commit"), pin))
    for e in errors:
        print("backlog: " + e)
    if not errors:
        print("backlog: pins: the engine pin is %s (%s) in pins.json and in the crate%s"
              % (pin, describe, " and in engine/UPSTREAM" if os.path.exists(upstream) else ""))
    return 1 if errors else 0


def cmd_sync(args):
    items, errors = load_all()
    r = gh("issue", "list", "--repo", args.repo, "--state", "all", "--limit", "1000",
           "--json", "number,state,labels")
    if r.returncode:
        print(r.stderr.strip())
        return 1
    state = {}
    for it in json.loads(r.stdout):
        state[str(it["number"])] = (it["state"], [l["name"] for l in it["labels"]])
    changed = 0
    for d in sorted(items.values(), key=lambda d: d["id"]):
        if not d["issue"] or d["issue"] not in state:
            continue
        st, labels = state[d["issue"]]
        new = d["status"]
        if st == "CLOSED" and d["status"] not in ("merged", "dropped", "broken"):
            new = "broken" if d["kind"] == "package" else "merged"
        elif st == "OPEN" and "in progress" in labels:
            new = "in progress"
        elif st == "OPEN" and d["status"] == "in progress":
            new = "open"
        if new != d["status"]:
            print("%s: %s -> %s" % (d["id"], d["status"], new))
            d["status"] = new
            changed += 1
            if args.write:
                save(d)
    print("backlog: %d statuses changed%s" % (changed, "" if args.write else " (not written; --write)"))
    return 0


def main(argv):
    ap = argparse.ArgumentParser(prog="backlog.py", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("check"); p.add_argument("--engine-root"); p.set_defaults(fn=cmd_check)
    p = sub.add_parser("list"); p.add_argument("-m", "--milestone"); p.add_argument("--kind")
    p.add_argument("--lane"); p.add_argument("--status"); p.add_argument("--wave", type=int)
    p.set_defaults(fn=cmd_list)
    p = sub.add_parser("waves"); p.add_argument("-m", "--milestone"); p.add_argument("--all", action="store_true")
    p.set_defaults(fn=cmd_waves)
    p = sub.add_parser("index"); p.add_argument("--write", action="store_true"); p.set_defaults(fn=cmd_index)
    p = sub.add_parser("modules"); p.add_argument("--write", action="store_true"); p.set_defaults(fn=cmd_modules)
    p = sub.add_parser("coverage"); p.add_argument("--engine-root"); p.add_argument("-v", "--verbose",
                                                                                    action="store_true")
    p.add_argument("--through", help="count only the claims of milestones up to this one (M3)")
    p.set_defaults(fn=cmd_coverage)
    p = sub.add_parser("path"); p.add_argument("--milestone", required=True); p.add_argument("--engine-root")
    p.add_argument("-v", "--verbose", action="store_true", help="also list the functions declared not ported")
    p.add_argument("--entry", help="comma-separated function names instead of the milestone's own files")
    p.set_defaults(fn=cmd_path)
    p = sub.add_parser("scope"); p.add_argument("--task", required=True); p.add_argument("--base")
    p.add_argument("--head", default="HEAD"); p.set_defaults(fn=cmd_scope)
    p = sub.add_parser("labels"); p.add_argument("--apply", action="store_true")
    p.add_argument("--repo", default="diegoami/angband-rs"); p.set_defaults(fn=cmd_labels)
    p = sub.add_parser("file"); p.add_argument("-m", "--milestone"); p.add_argument("--dry-run", action="store_true")
    p.add_argument("--repo", default="diegoami/angband-rs"); p.set_defaults(fn=cmd_file)
    p = sub.add_parser("sync"); p.add_argument("--write", action="store_true")
    p.add_argument("--repo", default="diegoami/angband-rs"); p.set_defaults(fn=cmd_sync)
    p = sub.add_parser("pins"); p.set_defaults(fn=cmd_pins)
    p = sub.add_parser("cnames"); p.add_argument("--engine-root"); p.set_defaults(fn=cmd_cnames)
    p = sub.add_parser("refresh"); p.add_argument("--dry-run", action="store_true")
    p.add_argument("--repo", default="diegoami/angband-rs"); p.set_defaults(fn=cmd_refresh)
    args = ap.parse_args(argv)
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
