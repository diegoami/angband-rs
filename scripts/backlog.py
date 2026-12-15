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
SHARED = ["docs/PROVENANCE.md", "backlog/INDEX.md", "docs/MODULES.md"]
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
            inner = val[1:-1].strip()
            data[key] = [_unquote(x.strip()) for x in inner.split(",")] if inner else []
        elif val == "":
            data[key] = []
        else:
            data[key] = _unquote(val)
    return data, body.lstrip("\n")


def _unquote(s):
    if len(s) >= 2 and s[0] == '"' and s[-1] == '"':
        return s[1:-1].replace('\\"', '"').replace("\\\\", "\\")
    return s


def _quote(s):
    if s == "" or re.search(r"[:#\[\],\"&*!|>'%@`]", s) or s != s.strip():
        return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'
    return s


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
                for field in FIELDS:
                    data.setdefault(field, "" if field in ("issue", "pr") else [])
                for field in ("needs", "ports", "owns", "verified_by", "modules"):
                    if isinstance(data[field], str):
                        data[field] = [data[field]]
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
    with open(os.path.join(ROOT, d["path"]), "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n" + d["body"])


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
    if engine_root:
        for tid, d in sorted(items.items()):
            for p in d["ports"]:
                if not claim_exists(engine_root, p):
                    errors.append("%s: ports %s, which the engine tree at %s does not have"
                                  % (d["path"], p, engine_root))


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
    rows = {}
    for d in sorted(items.values(), key=lambda d: (mnum(d["milestone"]), d["id"])):
        pairs = []
        for m in d.get("modules", []):
            rust, _, cs = m.partition("<-")
            pairs.append((rust.strip(), [c.strip() for c in cs.split(",") if c.strip()]))
        if not pairs:
            c = [p for p in d["ports"] if p.startswith("src/") and (p.endswith(".c") or p.endswith(".h"))]
            for o in d["owns"]:
                if o.startswith("angband/src/") and o.endswith(".rs") and c:
                    pairs.append((o, c))
        for rust, cs in pairs:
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
    text = "\n".join(out) + "\n"
    if args.write:
        os.makedirs(os.path.join(ROOT, "docs"), exist_ok=True)
        with open(os.path.join(ROOT, "docs", "MODULES.md"), "w", encoding="utf-8") as f:
            f.write(text)
        print("wrote docs/MODULES.md")
    else:
        sys.stdout.write(text)
    return 1 if errors else 0


def cmd_coverage(args):
    """Which files of the engine tree a task or package ports, and which are
    declared not ported (backlog/not-ported.txt). A claim is a path, a
    directory ending in '/', or `file:function` for part of a file. A file is
    ported when a claim covers it whole, partial when only functions of it are
    claimed, not ported when only not-ported.txt names it; a function-level
    not-ported line on a ported file is listed as an exclusion."""
    items, errors = load_all()
    if not args.engine_root:
        print("backlog: coverage needs --engine-root DIR")
        return 2
    whole, funcs = {}, {}
    through = args.through
    for d in items.values():
        if d["status"] == "dropped":
            continue
        if through and mnum(d["milestone"]) > mnum(through):
            continue  # coverage as it stands at the end of that milestone
        for p in d["ports"]:
            path, _, func = p.partition(":")
            if func:
                funcs.setdefault(path, []).append((func.strip(), d["id"]))
            else:
                whole.setdefault(path, []).append(d["id"])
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
    for path in np_whole:
        if path in whole:
            errors.append("backlog/not-ported.txt lists %s, which %s claims whole: claim the functions "
                          "that are ported (file:function) instead" % (path, ", ".join(whole[path])))
    files = []
    for dirpath, dirnames, filenames in os.walk(args.engine_root):
        dirnames[:] = sorted(x for x in dirnames if x != ".git")
        files.extend(os.path.relpath(os.path.join(dirpath, fn), args.engine_root) for fn in filenames)
    files.sort()

    def covers(claims, path):
        return [c for c in claims if (c.endswith("/") and path.startswith(c)) or path == c]

    ported, partial, skipped, missing, excluded = {}, {}, {}, [], {}
    for path in files:
        w = covers(whole, path)
        if w:
            ported[path] = sorted({tid for c in w for tid in whole[c]})
            if path in np_func:
                excluded[path] = np_func[path]
            continue
        f = covers(funcs, path)
        if f:
            partial[path] = sorted({tid for c in f for func, tid in funcs[c]})
            continue
        n = covers(np_whole, path)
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
    for name, table in (("ported", ported), ("partial", partial), ("not ported", skipped)):
        for p in table:
            counts.setdefault(group(p), {}).setdefault(name, 0)
            counts[group(p)][name] += 1
    for p in missing:
        counts.setdefault(group(p), {}).setdefault("UNCLAIMED", 0)
        counts[group(p)]["UNCLAIMED"] += 1
    print("%-24s %8s %8s %12s %10s" % ("group", "ported", "partial", "not ported", "UNCLAIMED"))
    for g in sorted(counts):
        c = counts[g]
        print("%-24s %8d %8d %12d %10d" % (g, c.get("ported", 0), c.get("partial", 0),
                                           c.get("not ported", 0), c.get("UNCLAIMED", 0)))
    print("%-24s %8d %8d %12d %10d" % ("total", len(ported), len(partial), len(skipped), len(missing)))
    if through:
        print("as of the end of %s; the rest of the tree is claimed by later milestones" % through)
    if args.verbose:
        for p in sorted(ported):
            print("ported   %-50s %s%s" % (p, ", ".join(ported[p]),
                                          "  (not ported: %s)" % ", ".join(sorted(excluded[p])) if p in excluded else ""))
        for p in sorted(partial):
            print("partial  %-50s %s" % (p, ", ".join(partial[p])))
        for p in sorted(skipped):
            print("not      %-50s %s" % (p, skipped[p]))
    for p in missing:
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
                  r"[\s\*]*\b([a-z_][a-z_0-9]*)\s*\(")


def c_index(engine_root):
    """The tree at the pin: functions (name -> the 'src/x.c' that define it, and
    the headers that declare it), and every other name a header or a source
    declares at the left margin (struct tags, globals, macros)."""
    defined, others, declared = {}, set(), {}
    src = os.path.join(engine_root, "src")
    for fn in sorted(os.listdir(src)):
        path = os.path.join(src, fn)
        if not (fn.endswith(".c") or fn.endswith(".h")) or not os.path.isfile(path):
            continue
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
                        defined.setdefault(name, set()).add("src/" + fn)
                    else:
                        defined.setdefault(name, set())
                        declared.setdefault(name, set()).add("src/" + fn)
                    continue
                m = re.match(r"^(?:typedef\s+)?(?:struct|enum|union)\s+([A-Za-z_][A-Za-z_0-9]*)", line)
                if m:
                    others.add(m.group(1))
                ids = re.findall(r"\b([a-z_][a-z_0-9]*)\b", line)
                if ids and re.search(r"[\[=;,]\s*(?:\{\s*)?$", line):
                    others.add(ids[-1])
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


def cmd_cnames(args):
    """Every C name a body cites in backticks: is it defined at the pin, and is
    it in a file the task claims? A body that names a function of another file
    claims work that is not its own (GOALS principle 1, RULES 11)."""
    items, errors = load_all()
    if not args.engine_root:
        print("backlog: cnames needs --engine-root DIR")
        return 2
    defined, others, declared = c_index(args.engine_root)
    problems = 0
    port_lanes = {"base", "data", "world", "object", "monster", "player", "rules", "game", "save", "ui",
                  "frontend", "borg"}
    for d in sorted(items.values(), key=lambda d: (mnum(d["milestone"]), d["id"])):
        if d["lane"] not in port_lanes:
            continue  # an oracle, parity, types or process task cites the C; it ports none
        whole, funcs = claimed_files(d)
        for name in sorted(set(re.findall(r"`([A-Za-z_][A-Za-z_0-9]*)`", d["body"]))):
            files = defined.get(name)
            if files is None:
                if name not in others and re.match(r"^[a-z]+(_[a-z_0-9]+)+$", name):
                    print("%-6s %-44s not defined at the pin" % (d["id"], name))
                    problems += 1
                continue
            if not files:
                continue  # declared, defined nowhere: nothing to attribute
            ok = all(f in whole or any(f.startswith(w) for w in whole if w.endswith("/")) for f in files)
            if not ok and name in funcs:
                ok = True
            if not ok and not files.intersection({f for f in whole if f.endswith(".c")}):
                ok = any(h in whole for h in declared.get(name, ()))  # a stub task claims the header
            if not ok:
                print("%-6s %-44s defined in %s, which the task does not claim" % (d["id"], name, ", ".join(sorted(files)) or "?"))
                problems += 1
    print("backlog: cnames: %d names cited are absent at the pin or outside the claimed files" % problems)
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
    diff = git("diff", "--name-only", base, head)
    if diff.returncode:
        print("backlog: git diff %s..%s failed: %s" % (base, head, diff.stderr.strip()))
        return 2
    bad = []
    whole, funcs = claimed_files(d)
    is_refresh = "pins.json" in d["owns"]  # only a source refresh moves a pin (RULES 21)
    for path in diff.stdout.split():
        own = is_shared(path) or path == d["path"] or any(overlaps(path, p) for p in d["owns"])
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
