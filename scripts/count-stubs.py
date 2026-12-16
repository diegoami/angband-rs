#!/usr/bin/env python3
"""Count generated stubs against T1.27's declaration/internal inventory.

This is an exact citation-set comparison, not a numerical smoke test. It reports
missing, invented, duplicate and malformed stubs. ``--task`` restricts both the
expected and actual sets to the modules that review owns; without it, check M1's
complete generated frame.
"""

import argparse
import importlib.util
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def load_generator():
    spec = importlib.util.spec_from_file_location(
        "gen_stubs", ROOT / "scripts/gen-stubs.py",
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--task", help="check only this stub review's owned modules")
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
    for relative in sorted(inventory.outputs):
        if not relative.endswith(".rs"):
            continue
        path = ROOT / relative
        if not path.exists():
            continue
        text = path.read_text()
        citations = re.findall(r"^/// Port of `([^`]+)`\.$", text, re.M)
        actual.update((relative, citation) for citation in citations)
        well_formed = re.findall(
            r"^/// Port of `([^`]+)`\.\n"
            r"pub fn [^;]*?\{\n    todo!\(\)\n\}$",
            text, re.M | re.S,
        )
        if len(well_formed) != len(citations):
            malformed.append(relative)
        # In M1 these leaf/module files contain no handwritten public functions.
        # A citation-less public function is therefore an invented stub even if
        # the expected citation counts happen to agree.
        public_functions = len(re.findall(r"^pub fn ", text, re.M))
        if public_functions != len(citations):
            if relative not in malformed:
                malformed.append(relative)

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
    for module in malformed:
        print(f"malformed {module}: every public stub needs one citation and a todo!() body")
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
    return 1 if missing or invented or duplicates or malformed or unlinked else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, UnicodeError, ValueError) as error:
        print(f"count-stubs.py: {error}", file=sys.stderr)
        sys.exit(2)
