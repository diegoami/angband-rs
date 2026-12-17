"""Tests of count-stubs.py's compiler cross-check (T2.25, #208).

The real compiler runs over a few real translation units of the pinned tree; the
stubs are the generated ones, mutated where a test needs the check to fail.
"""

import importlib.util
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("count_stubs", ROOT / "scripts/count-stubs.py")
COUNT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COUNT)

RAND = "angband/src/base/rand.rs"


def stubs_of(relative):
    return [
        (relative, citation, function, parameters)
        for citation, function, parameters in COUNT.rust_stubs((ROOT / relative).read_text())
    ]


class ParsingTest(unittest.TestCase):
    def test_a_stub_is_read_with_its_parameters_and_fn_types(self):
        text = (
            "/// Port of `src/x.c:f:1-3`.\n"
            "pub fn f<'a>(\n"
            "    rng: &'a mut crate::types::state::Rng,\n"
            "    r#type: i32,\n"
            "    hook: Option<&dyn Fn(i32, i32) -> bool>,\n"
            "    self_arg: i32,\n"
            ") -> bool {\n    todo!()\n}\n"
        )
        [(citation, function, parameters)] = COUNT.rust_stubs(text)
        self.assertEqual((citation, function), ("src/x.c:f:1-3", "f"))
        self.assertEqual([name for name, _ in parameters], ["rng", "type", "hook", "self"])

    def test_compiler_prototypes_give_names_only_for_definitions(self):
        definition = "extern struct object *pile_last_item (struct object *const const pile); /* (pile) x */"
        self.assertEqual(COUNT.c_parameters(definition, "pile_last_item"), ["pile"])
        declaration = "extern size_t utf32_to_utf8 (char *, size_t, const uint32_t *, size_t, size_t *);"
        self.assertEqual(COUNT.c_parameters(declaration, "utf32_to_utf8"), [None] * 5)
        self.assertEqual(COUNT.c_parameters("extern void f (void);", "f"), [])
        self.assertEqual(COUNT.c_parameters("extern void f (const char *fmt, ...);", "f"), ["fmt", "..."])
        self.assertEqual(
            COUNT.c_parameters("extern void f (bool (*pred)(int), int n[3]);", "f"), ["pred", "n"]
        )
        self.assertIsNone(COUNT.declarator_name("struct object"))
        self.assertIsNone(COUNT.declarator_name("unsigned int"))
        self.assertEqual(COUNT.declarator_name("unsigned int count"), "count")


STUB_TEXT = "/// Port of `src/z-type.c:loc_eq:33-36`.\npub fn loc_eq(a: i32, b: i32) -> bool {\n    todo!()\n}\n"
PORT_TEXT = "/// Port of `src/z-type.c:loc:23-28`.\npub fn loc(x: i32, y: i32) -> i32 {\n    x + y\n}\n"


def module(*parts, block=""):
    body = "".join(parts)
    if block:
        body += "\n" + COUNT.MARK_BEGIN + "\n\n" + block + COUNT.MARK_END + "\n"
    return body


class AuditTest(unittest.TestCase):
    """T2.38: stubs inside the generated block, ports above it."""

    def test_a_module_of_stubs_is_clean_as_before(self):
        citations, problems = COUNT.audit_module(module(block=STUB_TEXT))
        self.assertEqual((citations, problems), (["src/z-type.c:loc_eq:33-36"], []))

    def test_a_port_above_the_block_counts_by_its_citation(self):
        citations, problems = COUNT.audit_module(module(PORT_TEXT, block=STUB_TEXT))
        self.assertEqual(sorted(citations), ["src/z-type.c:loc:23-28", "src/z-type.c:loc_eq:33-36"])
        self.assertEqual(problems, [])
        # a module that ported everything has no block at all
        self.assertEqual(COUNT.audit_module(PORT_TEXT), (["src/z-type.c:loc:23-28"], []))

    def test_a_port_with_a_todo_body_is_reported_by_name(self):
        moved = PORT_TEXT.replace("    x + y\n", "    todo!()\n")
        _, problems = COUNT.audit_module(module(moved, block=STUB_TEXT))
        self.assertEqual(len(problems), 1)
        self.assertIn("loc (src/z-type.c:loc:23-28)", problems[0])
        self.assertIn("still todo!()", problems[0])

    def test_a_citation_that_is_not_above_a_function_is_reported(self):
        stray = "/// Port of `src/z-type.c:loc:23-28`.\nconst X: i32 = 1;\n"
        _, problems = COUNT.audit_module(module(stray, block=STUB_TEXT))
        self.assertTrue(any("not directly above a pub fn" in problem for problem in problems), problems)

    def test_a_stub_next_to_its_port_is_reported(self):
        both = PORT_TEXT + "\n"
        block = "/// Port of `src/z-type.c:loc:23-28`.\npub fn loc(x: i32, y: i32) -> i32 {\n    todo!()\n}\n"
        _, problems = COUNT.audit_module(module(both, block=block))
        self.assertTrue(any("defined above the generated block and again inside it" in p for p in problems), problems)

    def test_a_helper_is_allowed_above_the_block_and_invented_inside_it(self):
        helper = "pub fn helper() {}\n"
        self.assertEqual(COUNT.audit_module(module(helper, block=STUB_TEXT))[1], [])
        _, problems = COUNT.audit_module(module(block=STUB_TEXT + helper))
        self.assertTrue(any("not a stub with a citation" in problem for problem in problems), problems)

    def test_a_port_is_read_with_its_parameters_for_the_compiler_check(self):
        [(citation, function, parameters)] = COUNT.rust_stubs(PORT_TEXT)
        self.assertEqual((citation, function), ("src/z-type.c:loc:23-28", "loc"))
        self.assertEqual([name for name, _ in parameters], ["x", "y"])


class CrossCheckTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.stubs = stubs_of(RAND)

    def check(self, stubs, reverse=False):
        return COUNT.c_cross_check(stubs, reverse=reverse)

    def test_the_generated_stubs_of_a_file_match_the_compiler(self):
        problems, summary = self.check(self.stubs)
        self.assertEqual(problems, [])
        self.assertEqual(summary["checked"], len(self.stubs))
        self.assertGreater(len(self.stubs), 10)

    def test_an_invented_function_is_found(self):
        rust, citation, function, parameters = self.stubs[0]
        file, name, lines = citation.split(":")
        invented = (rust, f"{file}:no_such_function:{lines}", "no_such_function", parameters)
        problems, _ = self.check([invented])
        self.assertTrue(any("sees no function no_such_function" in p for p in problems), problems)

    def test_a_dropped_or_renamed_c_parameter_is_found(self):
        rust, citation, function, parameters = next(s for s in self.stubs if s[2] == "rand_range")
        problems, _ = self.check([(rust, citation, function, parameters[:-1])])
        self.assertTrue(any("C parameter B is missing" in p for p in problems), problems)
        renamed = [(name if name != "b" else "bound", kind) for name, kind in parameters]
        problems, _ = self.check([(rust, citation, function, renamed)])
        self.assertTrue(any("C parameter B is missing" in p for p in problems), problems)

    def test_parameters_out_of_order_are_found(self):
        rust, citation, function, parameters = next(s for s in self.stubs if s[2] == "rand_range")
        problems, _ = self.check([(rust, citation, function, list(reversed(parameters)))])
        self.assertTrue(problems)

    def test_a_citation_at_the_wrong_place_is_found(self):
        rust, citation, function, parameters = self.stubs[0]
        file, name, _ = citation.split(":")
        moved = (rust, f"{file}:{name}:1-2", function, parameters)
        problems, _ = self.check([moved])
        self.assertTrue(any("the compiler puts" in p for p in problems), problems)

    def test_a_non_static_function_without_a_stub_is_found(self):
        dropped = [s for s in self.stubs if s[2] != "rand_range"]
        problems, _ = self.check(dropped, reverse=True)
        self.assertTrue(
            any("src/z-rand.c:rand_range" in p and "no stub" in p for p in problems), problems
        )
        problems, _ = self.check(dropped, reverse=False)
        self.assertEqual(problems, [])

    def test_a_function_declared_not_ported_is_not_a_problem(self):
        # z-virt.c's allocators are replaced by ownership (not-ported.txt); only
        # string_append has a stub (the setuid functions of z-file.c are in scope, T2.34)
        problems, summary = self.check(stubs_of("angband/src/base/util.rs"), reverse=True)
        self.assertEqual(problems, [])
        self.assertGreaterEqual(summary["declared_not_ported"], 6)


class DocumentationTest(unittest.TestCase):
    def test_the_docs_do_not_call_self_consistency_source_evidence(self):
        stubs = (ROOT / "docs/STUBS.md").read_text()
        self.assertIn("self-consistency", stubs)
        report = re.sub(r"\s+", " ", (ROOT / "docs/reviews/M1-report.md").read_text())
        self.assertRegex(
            report,
            r"zero missing, invented, duplicate, malformed, or unlinked\. That is a \*\*self-consistency\*\* result",
        )


if __name__ == "__main__":
    unittest.main()
