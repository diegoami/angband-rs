#!/usr/bin/env python3
"""List C argument lists containing more than one potential random draw.

The reference compiler is GCC on x86-64: argument evaluation is right to left
(RULES 15). The scanner covers every .c/.h file beneath --engine-root (the
upstream root or its src directory), masks comments and literals, and recognizes
the random-advancing API/macros declared by z-rand.h at the pin. Draws nested in
an argument count as draws of that argument. This is a source audit, not a C
interpreter: port tasks still read the C and preserve conditional draw behavior.
"""

import argparse
import dataclasses
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DRAW_FUNCTIONS = {
    "Rand_div",
    "Rand_normal",
    "Rand_sample",
    "Rand_simple",
    "damcalc",
    "damroll",
    "m_bonus",
    "m_bonus_calc",
    "one_in_",
    "rand_range",
    "rand_spread",
    "randcalc",
    "randint0",
    "randint1",
    "random_chance_check",
    "random_chance_scaled",
}
# randcalc_valid(), randcalc_varies(), seeding and state inspection do not draw.
NON_CALLS = {"if", "for", "while", "switch", "return", "sizeof", "defined"}
IDENTIFIER = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


@dataclasses.dataclass(frozen=True)
class Call:
    name: str
    start: int
    open: int
    close: int


@dataclasses.dataclass(frozen=True)
class Site:
    path: str
    line: int
    column: int
    call: str
    arguments: tuple


def mask_c(source):
    """Replace comments and string/character contents, preserving positions."""
    output = list(source)
    index = 0
    length = len(source)
    while index < length:
        if source.startswith("//", index):
            end = source.find("\n", index)
            end = length if end < 0 else end
            for position in range(index, end):
                output[position] = " "
            index = end
            continue
        if source.startswith("/*", index):
            end = source.find("*/", index + 2)
            end = length if end < 0 else end + 2
            for position in range(index, end):
                if source[position] != "\n":
                    output[position] = " "
            index = end
            continue
        if source[index] in ('"', "'"):
            quote = source[index]
            # Keep delimiters; only their contents are masked.
            index += 1
            while index < length:
                if source[index] == "\\":
                    if source[index] != "\n":
                        output[index] = " "
                    if index + 1 < length:
                        if source[index + 1] != "\n":
                            output[index + 1] = " "
                        index += 2
                    else:
                        index += 1
                    continue
                if source[index] == quote:
                    index += 1
                    break
                if source[index] != "\n":
                    output[index] = " "
                index += 1
            continue
        index += 1
    return "".join(output)


def calls(masked):
    """Return identifier(...) constructs with balanced parentheses."""
    found = []
    for match in IDENTIFIER.finditer(masked):
        name = match.group()
        if name in NON_CALLS:
            continue
        open_paren = match.end()
        while open_paren < len(masked) and masked[open_paren].isspace():
            open_paren += 1
        if open_paren >= len(masked) or masked[open_paren] != "(":
            continue
        depth = 1
        cursor = open_paren + 1
        while cursor < len(masked) and depth:
            if masked[cursor] == "(":
                depth += 1
            elif masked[cursor] == ")":
                depth -= 1
            cursor += 1
        if depth:
            raise ValueError(f"unbalanced call parentheses at byte {open_paren}")
        found.append(Call(name, match.start(), open_paren, cursor - 1))
    return found


def top_level_arguments(masked, call):
    """Split on commas which are not inside nested parentheses/brackets."""
    result = []
    start = call.open + 1
    parentheses = brackets = braces = 0
    for index in range(start, call.close):
        byte = masked[index]
        if byte == "(":
            parentheses += 1
        elif byte == ")":
            parentheses -= 1
        elif byte == "[":
            brackets += 1
        elif byte == "]":
            brackets -= 1
        elif byte == "{":
            braces += 1
        elif byte == "}":
            braces -= 1
        elif byte == "," and not (parentheses or brackets or braces):
            result.append((start, index))
            start = index + 1
    result.append((start, call.close))
    return result


def sites(path, source):
    masked = mask_c(source)
    all_calls = calls(masked)
    draws = [call for call in all_calls if call.name in DRAW_FUNCTIONS]
    result = []
    for call in all_calls:
        arguments = []
        for number, (start, end) in enumerate(top_level_arguments(masked, call), 1):
            nested = [draw for draw in draws if start <= draw.start and draw.close <= end]
            if nested:
                text = " ".join(source[start:end].split())
                arguments.append((number, len(nested), text))
        if sum(argument[1] for argument in arguments) > 1:
            line = source.count("\n", 0, call.start) + 1
            last_newline = source.rfind("\n", 0, call.start)
            column = call.start - last_newline
            text = " ".join(source[call.start:call.close + 1].split())
            result.append(Site(str(path), line, column, text, tuple(arguments)))
    return result


def scan(root):
    source_root = root / "src" if (root / "src").is_dir() else root
    if not source_root.is_dir():
        raise ValueError(f"no C source directory at {source_root}")
    found = []
    for pattern in ("*.c", "*.h"):
        for path in source_root.rglob(pattern):
            relative = path.relative_to(root) if path.is_relative_to(root) else path
            found.extend(sites(str(relative), path.read_text(encoding="utf-8")))
    return sorted(found, key=lambda site: (site.path, site.line, site.column, site.call))


def self_test():
    source = r'''
/* ignored(one_in_(2), randint0(3)) */
const char *s = "ignored(randint0(2), randint0(3))";
int direct(int a, int b);
int direct(rand_range(1, 2), randint0(3)); // declaration-looking audit input
int nested(void) {
    return direct(damroll(randint0(2), 6), one_in_(4));
}
int single(void) { return direct(randint0(2), 7); }
'''
    found = sites("fixture.c", source)
    assert len(found) == 2, found
    direct = found[0]
    assert direct.call.startswith("direct(rand_range")
    assert [argument[:2] for argument in direct.arguments] == [(1, 1), (2, 1)]
    nested = found[1]
    assert nested.call.startswith("direct(damroll")
    assert [argument[:2] for argument in nested.arguments] == [(1, 2), (2, 1)]
    assert any(call.name == "damroll" for call in calls(mask_c(source)))
    print("draw-order self-test: 2 multi-draw sites; comments/literals and single draws ignored")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine-root", type=Path, default=ROOT / "engine/angband")
    parser.add_argument("--self-test", action="store_true")
    arguments = parser.parse_args()
    if arguments.self_test:
        self_test()
        if arguments.engine_root != ROOT / "engine/angband":
            parser.error("--self-test does not take --engine-root")
        return 0
    found = scan(arguments.engine_root)
    if not found:
        print("no multi-draw call sites found; this is suspicious at the pinned engine", file=sys.stderr)
        return 1
    for site in found:
        detail = "; ".join(
            f"arg{number}:{count}={text}" for number, count, text in site.arguments
        )
        print(
            f"{site.path}:{site.line}:{site.column}: {site.call}\n"
            f"  GCC x86-64 evaluates arguments right to left; {detail}"
        )
    print(f"draw-order: {len(found)} multi-draw argument lists; reference order is right to left")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, UnicodeError, ValueError) as error:
        print(f"check-draw-order.py: {error}", file=sys.stderr)
        sys.exit(2)
