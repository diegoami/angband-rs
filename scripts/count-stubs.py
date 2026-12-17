#!/usr/bin/env python3
"""Count generated stubs against T1.27's declaration/internal inventory, and
cross-check them against the C compiler's own view of the tree.

There are two kinds of evidence here and they must not be confused (T2.25):

* **Self-consistency.** The citation-set comparison below checks the stubs against
  what ``gen-stubs.py`` would write: its own inventory. "Zero missing, zero
  invented" is that result. It cannot show that the inventory matches the C.
* **Source evidence.** ``--c-check`` (on by default) asks GCC for every function of
  the cited translation units (``-aux-info``: the compiler's prototypes, with
  parameter names for definitions, independent of the generator's text scanner).
  Every stub must name a function the compiler sees at the cited place with the
  C's parameter count and names, behind only the state parameters the generator
  injects; and every non-static function a stubbed ``.c`` file defines must have
  a stub or be named in ``backlog/not-ported.txt``. What it does not check: the
  parameter *types* (the generator's mapping is the audited part), the static
  helpers the generator does not select, and the bodies (``todo!()`` inside the
  generated block; a ported function, above it, has its own).

A function the port task has moved above the generated block and given a body is
counted by its citation like a stub, must be well formed and not ``todo!()``, and
is cross-checked against the compiler like a stub (docs/STUBS.md, T2.38).

``--task`` restricts both the expected and actual sets to the modules that review
owns; without it, check M1's complete generated frame.
"""

import argparse
import importlib.util
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ENGINE = ROOT / "engine/angband"

# Frontend files compile only under their own switch (main.c selects them).
DEFINES = {
    "src/main-gcu.c": ["-DUSE_GCU"],
    "src/main-x11.c": ["-DUSE_X11"],
    "src/main-stats.c": ["-DUSE_STATS"],
    "src/main-test.c": ["-DUSE_TEST"],
    "src/main-spoil.c": ["-DUSE_SPOIL"],
    "src/main-sdl2.c": ["-DUSE_SDL2"],
    "src/snd-sdl.c": ["-DUSE_SDL"],
}


def load_generator():
    spec = importlib.util.spec_from_file_location(
        "gen_stubs", ROOT / "scripts/gen-stubs.py",
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def matching(text, opening):
    """Index of the parenthesis closing text[opening], or -1."""
    depth = 0
    for index in range(opening, len(text)):
        if text[index] == "(":
            depth += 1
        elif text[index] == ")":
            depth -= 1
            if depth == 0:
                return index
    return -1


def split_top(text):
    """Split on commas outside brackets, parentheses and angle brackets."""
    parts, depth, current = [], 0, ""
    for index, char in enumerate(text):
        if char in "<([":
            depth += 1
        elif char == ">" and text[index - 1:index] == "-":
            pass  # the arrow of an Fn(...) -> R type
        elif char in ">)]":
            depth -= 1
        if char == "," and depth == 0:
            parts.append(current.strip())
            current = ""
        else:
            current += char
    if current.strip():
        parts.append(current.strip())
    return parts


STUB = re.compile(
    r"^/// Port of `([^`]+)`\.\n(?:#\[[^\n]*\n)*pub fn (\w+)(?:<[^>]*>)?\(", re.M,
)


def rust_stubs(text):
    """(citation, function, [(parameter name, type)]) of every stub in a file."""
    result = []
    for match in STUB.finditer(text):
        opening = match.end() - 1
        closing = matching(text, opening)
        parameters = []
        for part in split_top(text[opening + 1:closing]):
            name, _, kind = part.partition(":")
            parameters.append((name.strip().removeprefix("r#").removesuffix("_arg"), kind.strip()))
        result.append((match.group(1), match.group(2), parameters))
    return result


MARK_BEGIN = "// BEGIN GENERATED SIGNATURE STUBS"
MARK_END = "// END GENERATED SIGNATURE STUBS"
CITATION = re.compile(r"^/// Port of `([^`]+)`\.$", re.M)
TODO_BODY = re.compile(
    r"^/// Port of `([^`]+)`\.\n(?:#\[[^\n]*\n)*pub fn (\w+)[^;]*?\{\n    todo!\(\)\n\}$",
    re.M | re.S,
)


def split_module(text):
    """(hand-written text, generated block) of a module. The block is the part the
    generator rewrites; a ported function lives outside it (docs/STUBS.md)."""
    begin, end = text.find(MARK_BEGIN), text.find(MARK_END)
    if begin < 0 or end < begin:
        return text, ""
    return text[:begin] + text[end + len(MARK_END):], text[begin:end + len(MARK_END)]


def audit_module(text):
    """([citations of the module], [problems]) for one generated module (T2.38).

    Inside the generated block every public function is a stub: one citation, a
    ``todo!()`` body. Outside it a function that cites the C is a port: its
    citation sits directly above a ``pub fn`` whose body is not ``todo!()``.
    Helpers that cite nothing are allowed outside the block, never inside it."""
    rest, block = split_module(text)
    problems = []
    block_citations = CITATION.findall(block)
    well_formed = re.findall(
        r"^/// Port of `([^`]+)`\.\n(?:#\[[^\n]*\n)*pub fn [^;]*?\{\n    todo!\(\)\n\}$",
        block, re.M | re.S,
    )
    if len(well_formed) != len(block_citations):
        problems.append("a stub in the generated block lacks its citation or its todo!() body")
    if len(re.findall(r"^pub fn ", block, re.M)) != len(block_citations):
        problems.append("a public function in the generated block is not a stub with a citation")
    ported_citations = CITATION.findall(rest)
    ported = STUB.findall(rest)
    if len(ported) != len(ported_citations):
        problems.append("a citation outside the generated block is not directly above a pub fn")
    for citation, name in TODO_BODY.findall(rest):
        problems.append(f"{name} ({citation}) is outside the generated block but its body is still todo!()")
    names = re.findall(r"^pub fn (?:r#)?(\w+)", block, re.M)
    for _, name in ported:
        if name in names:
            problems.append(f"{name} is defined above the generated block and again inside it")
    return block_citations + ported_citations, problems


AUX = re.compile(r"^/\* (\S+):(\d+):(\w+) \*/ (.*)$")


def c_parameters(prototype, name):
    """The parameter list of `name` in a compiler prototype: names (None when the
    compiler prints types only), or the marker ``...``. [] for ``(void)``."""
    start = prototype.find(f"{name} (")
    if start < 0:
        raise ValueError(f"no {name} in {prototype!r}")
    opening = prototype.index("(", start)
    closing = matching(prototype, opening)
    parts = split_top(prototype[opening + 1:closing])
    if parts == ["void"] or not parts:
        return []
    names = []
    for part in parts:
        if part == "...":
            names.append("...")
            continue
        pointer = re.search(r"\(\s*\*\s*(\w+)", part)
        names.append(pointer.group(1) if pointer else declarator_name(part))
    return names


TYPE_WORDS = {"int", "char", "void", "long", "short", "unsigned", "signed", "double", "float",
              "bool", "_Bool"}
QUALIFIERS = {"const", "volatile", "restrict", "__restrict", "static", "register"}


def declarator_name(part):
    """The name a compiler prototype gives one parameter, or None when it prints
    only the type (``const char *``, ``size_t``, ``struct object``)."""
    part = re.sub(r"\[[^]]*\]", "", part).strip()
    if part.endswith(("*", ")")):
        return None
    tokens = [word for word in re.findall(r"[A-Za-z_]\w*", part) if word not in QUALIFIERS]
    if len(tokens) < 2 or tokens[-1] in TYPE_WORDS or tokens[-2] in {"struct", "union", "enum"}:
        return None
    return tokens[-1]


def compile_unit(path):
    """GCC's prototypes of one translation unit: [(file, line, kind, text)], or
    None when the unit does not compile."""
    flags = ["-fsyntax-only", "-I", str(ENGINE / "src")] + DEFINES.get(path, [])
    with tempfile.TemporaryDirectory() as directory:
        out = Path(directory) / "aux.txt"
        if path.endswith(".c"):
            source = ENGINE / path
        else:
            source = Path(directory) / "unit.c"
            source.write_text(f'#include "angband.h"\n#include "{os.path.basename(path)}"\n')
        result = subprocess.run(
            ["gcc", *flags, "-aux-info", str(out), str(source)], capture_output=True, text=True,
        )
        if result.returncode or not out.exists():
            return None
        rows = []
        for line in out.read_text().splitlines():
            match = AUX.match(line)
            if match:
                rows.append((match.group(1), int(match.group(2)), match.group(3), match.group(4)))
        return rows


def not_ported_lines():
    """backlog/not-ported.txt: whole paths and (file, function) pairs."""
    whole, functions = set(), set()
    path = ROOT / "backlog/not-ported.txt"
    if path.exists():
        for line in path.read_text().splitlines():
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            entry = line.partition(" — ")[0].strip()
            file, _, function = entry.partition(":")
            if function:
                functions.add((file, function))
            else:
                whole.add(file)
    return whole, functions


def c_cross_check(stubs, reverse=True):
    """Compare stubs [(rust file, citation, function, parameters)] with GCC.
    ``reverse`` also demands a stub for every non-static function of a stubbed
    file (a ``--task`` run holds only part of a file's stubs and skips it).
    Returns (problems, summary)."""
    problems = []
    units = sorted({citation.split(":")[0] for _, citation, _, _ in stubs})
    with ThreadPoolExecutor(max_workers=4) as pool:
        compiled = dict(zip(units, pool.map(compile_unit, units)))
        # a unit that needs headers the container lacks (SDL) is judged by the
        # declarations of its own header, which may compile alone
        fallback = [unit[:-2] + ".h" for unit, rows in compiled.items()
                    if rows is None and unit.endswith(".c") and (ENGINE / (unit[:-2] + ".h")).exists()]
        compiled.update({unit: rows for unit, rows in zip(fallback, pool.map(compile_unit, fallback))
                         if rows is not None})
    prefix = str(ENGINE / "src") + "/"
    found = {}  # (file, name, kind letter F or C) -> (line, rest)
    for unit, rows in compiled.items():
        for path, line, kind, rest in rows or []:
            if not path.startswith(prefix):
                continue
            name = re.search(r"(\w+) \(", rest)
            if name:
                found.setdefault(("src/" + path[len(prefix):], name.group(1), kind[-1]), (line, rest))
    uncompiled = sorted(unit for unit in units if compiled[unit] is None)
    declared_anywhere = {}
    for (file, name, kind), value in found.items():
        if kind == "C":
            declared_anywhere.setdefault(name, value)
    checked = declaration_only = 0
    stubbed = set()
    for rust, citation, function, parameters in stubs:
        file, name, lines = citation.split(":")
        first, last = map(int, lines.split("-"))
        stubbed.add((file, name))
        definition = found.get((file, name, "F"))
        declaration = found.get((file, name, "C"))
        if compiled.get(file) is None:
            # the unit needs headers the container lacks (SDL): the declaration
            # in a header that does compile gives the name and arity, no more
            evidence = declared_anywhere.get(name)
            if evidence is None:
                problems.append(f"{rust}: {citation}: the unit does not compile and no header declares {name}")
                continue
            line, rest, exact = None, evidence[1], False
            declaration_only += 1
        elif definition:
            line, rest, exact = definition[0], definition[1], True
        elif declaration:
            line, rest, exact = declaration[0], declaration[1], False
        else:
            problems.append(f"{rust}: {citation}: the compiler sees no function {name} in {file}")
            continue
        if line is not None and not first <= line <= last:
            problems.append(f"{rust}: {citation}: the compiler puts {name} at {file}:{line}")
        names = c_parameters(rest, name)
        rust_names = [rust_name for rust_name, _ in parameters]
        if exact:
            # the C parameters, in order, among the stub's parameters; the rest
            # are the state the generator passes in place of the C's globals
            position = 0
            for c_name in names:
                # the generator snake-cases parameter names (rand_range's A and B)
                expected = "args" if c_name == "..." else c_name.removesuffix("_arg").lower()
                while position < len(rust_names) and rust_names[position].lower() != expected:
                    position += 1
                if position == len(rust_names):
                    problems.append(
                        f"{rust}: {citation}: C parameter {c_name} is missing from, or out of order in, "
                        f"the stub ({', '.join(rust_names)})"
                    )
                    break
                position += 1
        elif len(parameters) < len(names):
            problems.append(f"{rust}: {citation}: C has {len(names)} parameters, the stub {len(parameters)}")
        checked += 1
    # the other direction: a non-static function the compiler sees defined in a
    # stubbed file has a stub, or is declared not ported
    whole, functions = not_ported_lines()
    extra = 0
    for (file, name, kind), (line, rest) in sorted(found.items()):
        if not reverse or kind != "F" or not file.endswith(".c") or (file, name) in stubbed:
            continue
        if file not in {u for u in units} or rest.startswith("static"):
            continue
        stem = file[:-2]
        excluded = file in whole or any(
            f_name == name and f_file in (file, stem + ".h") for f_file, f_name in functions
        )
        if not excluded:
            problems.append(f"{file}:{name}:{line}: defined and not static, with no stub and not in backlog/not-ported.txt")
        else:
            extra += 1
    return problems, {
        "units": len(units), "uncompiled": uncompiled, "checked": checked,
        "declaration_only": declaration_only, "declared_not_ported": extra,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--task", help="check only this stub review's owned modules")
    parser.add_argument("--no-c-check", action="store_true",
                        help="skip the compiler cross-check (self-consistency only)")
    args = parser.parse_args()
    generator = load_generator()
    inventory = generator.build_inventory(args.task)
    expected_functions = [
        function
        for module, functions in inventory.by_module.items()
        if module in inventory.outputs
        for function in functions
    ]
    expected = Counter(function.citation for function in expected_functions)
    actual = Counter()
    malformed = []
    reasons = []
    for relative in sorted(inventory.outputs):
        if not relative.endswith(".rs"):
            continue
        path = ROOT / relative
        if not path.exists():
            continue
        text = path.read_text()
        citations, problems = audit_module(text)
        actual.update((relative, citation) for citation in citations)
        if problems:
            malformed.append(relative)
            reasons.extend(f"{relative}: {problem}" for problem in problems)

    unlinked = []
    linked_modules = set(inventory.outputs)
    linked_modules.update(
        path for path in generator.NON_GENERATED_TYPE_FILES if (ROOT / path).exists()
    )
    for relative in sorted(linked_modules):
        relation = generator.module_parent(relative)
        if relation is None:
            continue
        parent, leaf = relation
        parent_path = ROOT / parent
        identifier = generator.rust_identifier(leaf)
        if not parent_path.exists() or not re.search(
            rf"(?m)^pub\s+mod\s+{re.escape(identifier)}\s*;", parent_path.read_text()
        ):
            unlinked.append((relative, parent))

    expected_locations = Counter()
    for module, functions in inventory.by_module.items():
        if module not in inventory.outputs:
            continue
        for function in functions:
            expected_locations[(module, function.citation)] += 1

    missing = expected_locations - actual
    invented = actual - expected_locations
    duplicates = sorted(
        (module, citation, count)
        for (module, citation), count in actual.items() if count > 1
    )
    for (module, citation), count in sorted(missing.items()):
        print(f"missing {module}: {citation} ({count})")
    for (module, citation), count in sorted(invented.items()):
        print(f"invented {module}: {citation} ({count})")
    for module, citation, count in duplicates:
        print(f"duplicate {module}: {citation} ({count})")
    for reason in reasons:
        print(f"malformed {reason}")
    for module, parent in unlinked:
        print(f"unlinked {module}: {parent} does not declare it")

    declared_keys = set(inventory.declaration_pairs.values())
    expected_keys = {function.key for function in expected_functions}
    declared = len(expected_keys & declared_keys)
    internal = len(expected_keys & inventory.internal_keys)
    declared_only = sum(not function.is_definition for function in expected_functions)
    print(
        f"stub count ({args.task or 'all'}): expected {sum(expected.values())} "
        f"({declared} declared, {internal} internal, {declared_only} declared-only); "
        f"actual {sum(actual.values())}; missing {sum(missing.values())}; "
        f"invented {sum(invented.values())}; duplicates {len(duplicates)}; "
        f"malformed files {len(malformed)}; unlinked modules {len(unlinked)}"
    )
    consistent = not (missing or invented or duplicates or malformed or unlinked)
    if args.no_c_check:
        print("source evidence: skipped (--no-c-check); the result above is self-consistency only")
        return 0 if consistent else 1
    stubs = []
    for relative in sorted(inventory.outputs):
        path = ROOT / relative
        if relative.endswith(".rs") and path.exists():
            stubs.extend(
                (relative, citation, function, parameters)
                for citation, function, parameters in rust_stubs(path.read_text())
            )
    try:
        problems, summary = c_cross_check(stubs, reverse=not args.task)
    except FileNotFoundError as error:
        print(f"count-stubs.py: the C cross-check needs gcc ({error}); --no-c-check skips it", file=sys.stderr)
        return 2
    for problem in problems:
        print(f"c-check {problem}")
    print(
        f"source evidence (GCC -aux-info over {summary['units']} cited files): "
        f"{summary['checked']} stubs matched a compiler-seen function by place, parameter count "
        f"and, for definitions, names; {summary['declaration_only']} of them by a header declaration "
        f"alone (unit not compilable here: {', '.join(summary['uncompiled']) or 'none'}); "
        f"{summary['declared_not_ported']} non-static definitions are declared not ported; "
        f"{len(problems)} problems. Types, static helpers outside the inventory and bodies are not checked"
    )
    return 0 if consistent and not problems else 1


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, UnicodeError, ValueError) as error:
        print(f"count-stubs.py: {error}", file=sys.stderr)
        sys.exit(2)
