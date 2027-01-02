"""Regression and mutation tests for backlog.py's C path scanner (T2.19)."""

import contextlib
import importlib.util
import io
from pathlib import Path
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("backlog", HERE.parent / "backlog.py")
backlog = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(backlog)


def write(root, relative, text):
    path = root / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def item(ports):
    return {
        "id": "T4.test",
        "kind": "task",
        "title": "Test port",
        "milestone": "M4",
        "lane": "base",
        "status": "open",
        "ports": ports,
    }


class PathScannerTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def test_uppercase_callees_and_nested_sources_are_linked(self):
        write(self.root, "src/z-rand.c", """int Rand_div(int value) { return value; }
int randint1(int value) { return Rand_div(value); }
int damroll(int value) { return randint1(value); }
""")
        write(self.root, "src/tests/nested/caller.c", """int test_caller(void) { return damroll(1); }
""")
        bodies, edges = backlog.call_graph(self.root)
        rng = ("src/z-rand.c", "Rand_div")
        self.assertIn(rng, bodies)
        self.assertIn(rng, edges[("src/z-rand.c", "randint1")])
        self.assertIn(("src/z-rand.c", "randint1"), edges[("src/z-rand.c", "damroll")])
        self.assertIn(("src/z-rand.c", "damroll"), edges[("src/tests/nested/caller.c", "test_caller")])
        defined, _, _ = backlog.c_index(self.root)
        self.assertIn("src/tests/nested/caller.c", defined["test_caller"])

    def test_body_boundaries_balance_nested_braces_literals_and_alternatives(self):
        write(self.root, "src/nested/braces.c", """int outer(void)
{
#if ALTERNATIVE
    if (AltOne()) {
#else
    if (AltTwo()) {
#endif
        const char *text = "} // not a comment";
        char brace = '}';
        /* A comment's } is not a boundary either. */
        return Nested(text, brace);
}
}
int after(void) { return 0; }
int AltOne(void) { return 1; }
int AltTwo(void) { return 1; }
int Nested(const char *text, char brace) { return text[0] + brace; }
""")
        bodies, edges = backlog.call_graph(self.root)
        outer = ("src/nested/braces.c", "outer")
        self.assertIn(("src/nested/braces.c", "after"), bodies)
        self.assertIn("return Nested", bodies[outer])
        self.assertNotIn("int after", bodies[outer])
        self.assertEqual(
            edges[outer],
            {
                ("src/nested/braces.c", "Nested"),
                ("src/nested/braces.c", "AltOne"),
                ("src/nested/braces.c", "AltTwo"),
            },
        )

    def run_path(self, items, entry=None, patterns=None, milestone="M4", np=({}, {}), verbose=False):
        args = SimpleNamespace(engine_root=str(self.root), milestone=milestone, entry=entry, verbose=verbose)
        items = {"T4.test": items} if "ports" in items else items
        out = io.StringIO()
        with mock.patch.object(backlog, "ROOT", str(self.root)), \
                mock.patch.object(backlog, "load_all", return_value=(items, [])), \
                mock.patch.object(backlog, "not_ported", return_value=np), \
                mock.patch.dict(backlog.PATH_ENTRIES, {milestone: patterns or ["declared_entry"]}), \
                contextlib.redirect_stdout(out):
            result = backlog.cmd_path(args)
        return result, out.getvalue()

    def test_removing_a_claim_fails_and_preserves_the_declared_entry(self):
        write(self.root, "src/cave-square.c", """int declared_entry(void) { return Helper(); }
int Helper(void) { return 1; }
""")
        result, text = self.run_path(item(["src/cave-square.c"]))
        self.assertEqual(result, 0, text)
        self.assertIn("2 functions reachable from 1 entries", text)

        result, text = self.run_path(item([]))
        self.assertEqual(result, 1)
        self.assertIn("2 are claimed by no task or package", text)
        self.assertIn("declared_entry", text)
        self.assertIn("Helper", text)

    def test_a_not_ported_entry_is_declared_not_counted_as_a_claim(self):
        # T2.34: z-virt.c's allocators are reached and replaced, not ported
        write(self.root, "src/cave-square.c", """int declared_entry(void) { return Helper() + mem_alloc(1); }
int Helper(void) { return 1; }
""")
        write(self.root, "src/z-virt.c", "int mem_alloc(int n) { return n; }\n")
        np = ({}, {"src/z-virt.c": {"mem_alloc": "replaced: ownership"}})
        result, text = self.run_path(item(["src/cave-square.c"]), np=np, verbose=True)
        self.assertEqual(result, 0, text)
        self.assertIn("1 declared not ported (not claims)", text)
        self.assertIn("2 claimed by a task or package", text)
        self.assertIn("0 are claimed by no task or package and declared nowhere", text)
        self.assertIn("declared not ported: src/z-virt.c:mem_alloc", text)
        # a whole file declared not ported accounts for its functions the same way
        result, text = self.run_path(item(["src/cave-square.c"]), np=({"src/z-virt.c": "replaced"}, {}))
        self.assertEqual(result, 0, text)
        self.assertIn("1 declared not ported (not claims)", text)
        # with no declaration the function is unaccounted for and the check fails
        result, text = self.run_path(item(["src/cave-square.c"]))
        self.assertEqual(result, 1, text)
        self.assertIn("0 declared not ported", text)
        self.assertIn("1 are claimed by no task or package and declared nowhere", text)
        self.assertIn("mem_alloc", text)

    def test_generic_entry_names_are_limited_to_their_production_sources(self):
        write(self.root, "src/score.c", "int build_score(void) { return 0; }\n")
        write(self.root, "src/gen-cave.c", "int build_tunnel(void) { return 0; }\n")
        result, text = self.run_path(item([]), patterns=["build_.*"], milestone="M7")
        self.assertEqual(result, 1)
        self.assertIn("build_tunnel", text)
        self.assertNotIn("build_score", text)
        self.assertIn("1 functions reachable from 1 entries", text)

    def test_test_framework_is_a_claimed_callee_not_a_generic_entry(self):
        write(self.root, "src/tests/unit-test.c", """int showfail(void) { return 1; }
int main(void) { return 0; }
""")
        write(self.root, "src/tests/test-utils.c", """int read_edit_files(void) { return Unrelated(); }
int Unrelated(void) { return 0; }
""")
        write(self.root, "src/tests/z-bitflag/bitflag.c", """int test_flags(void) { return showfail(); }
""")
        framework = item(["src/tests/unit-test.c", "src/tests/test-utils.c"])
        framework.update(id="T1.25", milestone="M1", lane="parity")
        suite = item(["src/tests/z-bitflag/"])
        suite.update(id="T2.5", milestone="M2")
        items = {"T1.25": framework, "T2.5": suite}
        result, text = self.run_path(items, patterns=[".*"], milestone="M2")
        self.assertEqual(result, 0, text)
        self.assertIn("2 functions reachable from 1 entries", text)
        self.assertNotIn("read_edit_files", text)
        self.assertNotIn("main", text)

        del items["T1.25"]
        result, text = self.run_path(items, patterns=[".*"], milestone="M2")
        self.assertEqual(result, 1)
        self.assertIn("showfail", text)

    def test_missing_explicit_entries_and_unmatched_patterns_fail(self):
        write(self.root, "src/cave-square.c", "int declared_entry(void) { return 0; }\n")
        result, text = self.run_path(item(["src/cave-square.c"]), entry="removed_entry")
        self.assertEqual(result, 1)
        self.assertIn("entry points not defined: removed_entry", text)

        result, text = self.run_path(item(["src/cave-square.c"]), patterns=["removed_pattern"])
        self.assertEqual(result, 1)
        self.assertIn("entry pattern 'removed_pattern' names no function", text)


    def setup_claimed_stubs(self):
        write(self.root, "src/obj-info.c", """int declared_entry(void) { return pending(); }
int pending(void) { return 1; }
int later(void) { return 2; }
""")
        write(self.root, "angband/src/obj.rs", """/// Port of `src/obj-info.c:declared_entry:1-1`.
pub fn declared_entry() -> i32 { pending() }
/// Port of `src/obj-info.c:pending:2-2`.
#[allow(dead_code)]
pub fn pending() -> i32 {
    todo!("later {work}")
}
/// Port of `src/obj-info.c:later:3-3`.
pub fn later() -> i32 { unimplemented!(); }
""")
        port = item(["src/obj-info.c"])
        port.update(id="T5.7", milestone="M5", status="merged", issue=416)
        return {
            "T5.7": port,
            "T5.19": dict(port, id="T5.19", status="open", issue=428),
            "T6.6": dict(port, id="T6.6", status="open", milestone="M6", issue=701),
        }

    def test_whole_file_claim_cannot_hide_a_reachable_stub(self):
        result, text = self.run_path(self.setup_claimed_stubs(), milestone="M5")
        self.assertEqual(result, 1)
        self.assertIn("2 claimed by a task or package", text)
        self.assertIn("M5 Rust stub audit: 1 on the path, 1 outside the path", text)
        self.assertIn("missing Rust implementation on path: src/obj-info.c:pending", text)
        self.assertIn("M5 whole-file claim has an unassigned Rust stub: src/obj-info.c:later", text)

    def test_review_exception_is_reported_and_expires_after_m5(self):
        items = self.setup_claimed_stubs()
        write(self.root, "backlog/object-path-stubs.txt", """src/obj-info.c:pending T5.19 M5
src/obj-info.c:later T6.6
""")
        result, text = self.run_path(items, milestone="M5", verbose=True)
        self.assertEqual(result, 0, text)
        self.assertIn("deferred Rust stub on path: src/obj-info.c:pending", text)
        self.assertIn("-> T5.19 (#428)", text)
        self.assertIn("Rust stub outside path: src/obj-info.c:later", text)

        result, text = self.run_path(items, milestone="M6")
        self.assertEqual(result, 1)
        self.assertIn("reachable Rust stub without a M6 exception: src/obj-info.c:pending", text)

    def test_file_ownership_does_not_exempt_a_newly_reachable_stub(self):
        items = self.setup_claimed_stubs()
        write(self.root, "backlog/object-path-stubs.txt", """src/obj-info.c:pending T5.19 M5
src/obj-info.c:later T6.6
""")
        result, text = self.run_path(items, entry="later", milestone="M5")
        self.assertEqual(result, 1)
        self.assertIn("reachable Rust stub without a M5 exception: src/obj-info.c:later", text)

    def test_disposition_requires_a_filed_open_owner_and_a_live_stub(self):
        items = self.setup_claimed_stubs()
        write(self.root, "backlog/object-path-stubs.txt", """src/obj-info.c:pending T5.19 M5
src/obj-info.c:later T5.7
src/obj-info.c:declared_entry T6.6
""")
        result, text = self.run_path(items, milestone="M5")
        self.assertEqual(result, 1)
        self.assertIn("src/obj-info.c:later needs a filed, open owner", text)
        self.assertIn("src/obj-info.c:declared_entry is no longer a stub", text)
    def test_the_savefile_deferral_covers_m6_to_m8_and_nothing_else(self):
        node = ("src/savefile.c", "savefile_load")
        for milestone, covered in (("M5", False), ("M6", True), ("M8", True), ("M9", False)):
            self.assertEqual(backlog.path_exception_covers(node, "M6", milestone), covered)
        other = ("src/savefile.c", "savefile_save")
        self.assertFalse(backlog.path_exception_covers(other, "M6", "M7"))

    def test_an_unapproved_m6_exception_is_refused(self):
        items = self.setup_claimed_stubs()
        write(self.root, "backlog/object-path-stubs.txt", """src/obj-info.c:pending T6.6 M6
""")
        result, text = self.run_path(items, milestone="M6")
        self.assertEqual(result, 1)
        self.assertIn("src/obj-info.c:pending has an unapproved path exception", text)


if __name__ == "__main__":
    unittest.main()
