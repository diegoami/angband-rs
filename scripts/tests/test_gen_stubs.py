"""Focused regression tests for the M1 signature generator."""

import importlib.util
import re
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("gen_stubs", ROOT / "scripts/gen-stubs.py")
GEN = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GEN)


class GeneratorTest(unittest.TestCase):
    def test_scanner_and_rendering_special_cases(self):
        GEN.self_test()

    def test_nested_module_roots_have_the_real_parent_and_leaf(self):
        self.assertEqual(
            GEN.module_parent("angband/src/game/cmd/mod.rs"),
            ("angband/src/game/mod.rs", "cmd"),
        )
        self.assertEqual(
            GEN.module_parent("angband/src/game/cmd/core.rs"),
            ("angband/src/game/cmd/mod.rs", "core"),
        )
        self.assertEqual(
            GEN.module_parent("angband/src/sound/mod.rs"),
            ("angband/src/lib.rs", "sound"),
        )
        self.assertIsNone(GEN.module_parent("frontends/headless/src/lib.rs"))

    def test_scoped_generation_leaves_owned_test_support_modules_out(self):
        source_modules = {"angband/src/cave/mod.rs", "frontends/headless/src/lib.rs"}
        test_modules = {"angband/tests/common/mod.rs", "parity/tests/common/mod.rs"}
        self.assertEqual(GEN.task_module_paths(source_modules | test_modules), source_modules)

    def test_parser_uses_the_actual_parse_file_name(self):
        path = "src/mon-init.c"
        source = (ROOT / "engine/angband" / path).read_text()
        definitions = GEN.parse_functions(path, source)
        routes = GEN.parser_destinations(definitions, {path: source})
        self.assertEqual(routes[(path, "run_parse_pit")], "pit")
        self.assertEqual(routes[(path, "init_parse_pit")], "pit")
        self.assertEqual(routes[(path, "parse_lore_name")], "lore")
        self.assertNotIn("pits", set(routes.values()))


class ArrayParameterTest(unittest.TestCase):
    """T2.22 (#205): a C array parameter is a slice, never a reference to one element."""

    def parameters(self, text, function="f", body=""):
        resolver = GEN.TypeResolver()
        return resolver.parameters(text, function=function, body=body), resolver

    def test_brackets_bitflags_and_buffers_are_slices(self):
        result, _ = self.parameters(
            "bitflag flags[OF_SIZE], const bitflag *known, char *buf, size_t len, "
            "const char *text, const int values[], struct loc grids[4]"
        )
        self.assertEqual(
            [(p.name, p.rust_type) for p in result],
            [
                ("flags", "&mut [crate::types::misc::Bitflag]"),
                ("known", "&[crate::types::misc::Bitflag]"),
                ("buf", "&mut [u8]"),
                ("len", "usize"),
                ("text", "Option<&std::ffi::CStr>"),
                ("values", "&[i32]"),
                ("grids", "&mut [crate::types::misc::Loc]"),
            ],
        )

    def test_levels_nullable_and_out_arrays(self):
        with mock.patch.dict(GEN.ARRAY_PARAMETERS, {
            "f": {
                "names": GEN._array("nul"),
                "sections": GEN._fixed("N", levels=2),
                "maybe": GEN._by("n", nullable=True),
                "grown": GEN._fixed("m", out=True),
                "objs": GEN._by("n"),
            }
        }):
            result, _ = self.parameters(
                "const char **names, const char ***sections, int *maybe, int n, "
                "bool **grown, struct object **objs"
            )
        self.assertEqual(
            [p.rust_type for p in result],
            [
                "&mut [Option<&std::ffi::CStr>]",
                "&mut [&mut [Option<&std::ffi::CStr>]]",
                "Option<&mut [i32]>",
                "i32",
                "&mut Vec<bool>",
                "&mut [Option<&mut crate::obj::types::Object>]",
            ],
        )

    def test_a_pointer_beside_a_length_must_be_reviewed(self):
        result, resolver = self.parameters("int *values, int n", function="unreviewed")
        self.assertEqual(result[0].rust_type, "Option<&mut i32>")
        self.assertEqual(resolver.unreviewed, {("unreviewed", "values")})
        # a single object the table has reviewed is not an array and is not a suspect
        with mock.patch.dict(GEN.NOT_ARRAY_PARAMETERS, {"single": {"value": "one object"}}):
            result, resolver = self.parameters("int *value, int n", function="single")
        self.assertEqual(result[0].rust_type, "Option<&mut i32>")
        self.assertFalse(resolver.unreviewed)
        # an indexed parameter is a suspect even beside no length
        _, resolver = self.parameters("int *table", function="indexed", body="return table[2];")
        self.assertEqual(resolver.unreviewed, {("indexed", "table")})

    def test_a_malformed_entry_is_an_error(self):
        with mock.patch.dict(GEN.ARRAY_PARAMETERS, {"f": {"p": GEN._by("missing")}}):
            with self.assertRaisesRegex(ValueError, "names no parameter"):
                self.parameters("int *p, int n")
        with mock.patch.dict(GEN.ARRAY_PARAMETERS, {"f": {"p": GEN._fixed("N", levels=2)}}):
            with self.assertRaisesRegex(ValueError, "cannot be"):
                self.parameters("int *p, int n")

    def test_null_evidence(self):
        body = "if (!source) return;\nx = *in == 0;\ny = (dist == NULL || z);\nout[n] = a;"
        self.assertEqual(GEN.null_evidence(body, "source"), ["if (!source) return;"])
        self.assertEqual(GEN.null_evidence(body, "in"), [])
        self.assertEqual(GEN.null_evidence(body, "dist"), ["y = (dist == NULL || z);"])
        self.assertEqual(GEN.null_evidence(body, "out"), [])


class GeneratedArrayFrameTest(unittest.TestCase):
    """The whole tree at the pin: classified, current and free of one-element arrays."""

    @classmethod
    def setUpClass(cls):
        cls.inventory = GEN.build_inventory()

    def test_generated_files_are_current(self):
        outputs = GEN.format_outputs(self.inventory.outputs)
        self.assertEqual(GEN.write_outputs(outputs, write=False), [])

    def test_every_nonnull_array_is_never_tested_against_null_by_the_c(self):
        for (function, parameter), spec in self.inventory.arrays.items():
            if spec["evidence"]:
                self.assertTrue(
                    spec["nullable"], f"{function}({parameter}) is tested for NULL: {spec['evidence'][0]}"
                )

    def test_all_z_bitflag_functions_take_slices(self):
        text = (ROOT / "angband/src/base/bitflag.rs").read_text()
        self.assertNotIn("Option<&crate::types::misc::Bitflag>", text)
        self.assertNotIn("Option<&mut crate::types::misc::Bitflag>", text)
        header = (ROOT / "engine/angband/src/z-bitflag.h").read_text()
        for name in re.findall(r"(?m)^\w+\s+(flags?_\w+)\s*\(", header):
            self.assertIn(name, {key[0] for key in self.inventory.arrays}, name)

    def test_no_stub_in_the_tree_types_an_array_as_one_element(self):
        # Generated Rust uses slices or Vecs for C arrays and writable buffers.
        # A reviewed read-only C string can use CStr for its NUL-terminated input.
        roots = [ROOT / "angband/src"] + sorted((ROOT / "frontends").glob("*/src"))
        texts = [path.read_text() for root in roots for path in root.rglob("*.rs")]
        stubs = "\n".join(texts)
        # A ported function (outside the generated block, T2.38) chooses its own
        # representation: `utf8_fskip`'s position is an index, `my_stristr`'s too (T2.2).
        # A ported function is counted separately from the generated stubs.
        block = re.compile(re.escape(GEN.MARK_BEGIN) + r".*?" + re.escape(GEN.MARK_END), re.S)
        generated = "\n".join(match.group(0) for text in texts for match in block.finditer(text))
        matched = 0
        for (function, parameter), spec in self.inventory.arrays.items():
            pattern = re.compile(r"pub fn %s\b[^{]*?\b%s: ([^,]*?)(?=,|\s*\))" % (re.escape(GEN.snake(function)), re.escape(GEN.rust_identifier(parameter))), re.S)
            matched += len(pattern.findall(stubs))
            for match in pattern.finditer(generated):
                if (function, parameter) == ("flag_message", "name"):
                    # The C uses the name only as a %s input to its formatter.
                    self.assertTrue(spec["buffer"])
                    self.assertEqual(spec["extent"], "nul")
                    self.assertEqual(match.group(1), "&std::ffi::CStr")
                    continue
                self.assertTrue(
                    "[" in match.group(1) or "Vec<" in match.group(1),
                    f"{function}({parameter}) is {match.group(1)}",
                )
        self.assertGreaterEqual(matched, len(self.inventory.arrays))

    def test_reviewed_tables_name_only_real_parameters(self):
        # build_inventory raises for a table entry no stub matches; reaching
        # here means every entry is used.
        self.assertGreater(len(self.inventory.arrays), 150)


class ConstDepthTest(unittest.TestCase):
    """T2.23 (#206): const is kept per pointer level, and the frame's own types are found."""

    def resolve(self, c_type):
        return GEN.TypeResolver().resolve(c_type)

    def test_const_applies_only_to_the_level_it_qualifies(self):
        # the string pointer is writable, the characters are not (cmd_get_arg_string)
        self.assertEqual(
            self.resolve("const char **"), "Option<&mut Option<&std::ffi::CStr>>"
        )
        self.assertEqual(
            self.resolve("const char ***"),
            "Option<&mut Option<&mut Option<&std::ffi::CStr>>>",
        )
        self.assertEqual(
            self.resolve("const char *const *"), "Option<&Option<&std::ffi::CStr>>"
        )
        self.assertEqual(
            self.resolve("char *const *"), "Option<&Option<&mut std::ffi::CStr>>"
        )
        self.assertEqual(self.resolve("const char *"), "Option<&std::ffi::CStr>")

    def test_a_const_pointer_does_not_make_its_target_const(self):
        # pile_last_item(struct object *const pile) returns a writable object
        self.assertEqual(
            self.resolve("struct object *const"), "Option<&mut crate::obj::types::Object>"
        )
        self.assertEqual(
            self.resolve("const struct object *"), "Option<&crate::obj::types::Object>"
        )

    def test_const_depth_in_array_levels(self):
        resolver = GEN.TypeResolver()
        cases = {
            "const char *names[]": "&mut [Option<&std::ffi::CStr>]",
            "const char *const names[]": "&[Option<&std::ffi::CStr>]",
            "char *const names[]": "&[Option<&mut std::ffi::CStr>]",
        }
        with mock.patch.dict(GEN.ARRAY_PARAMETERS, {"f": {"names": GEN._array("nul")}}):
            for c_type, expected in cases.items():
                with self.subTest(c_type=c_type):
                    self.assertEqual(
                        resolver.parameters(c_type, function="f")[0].rust_type, expected
                    )

    def test_a_typedef_finds_the_frame_type_it_is_named_for(self):
        self.assertEqual(self.resolve("quark_t"), "crate::obj::types::Quark")
        self.assertEqual(
            self.resolve("struct melee_effect_handler_context_t *"),
            "Option<&mut crate::mon::types::MeleeEffectHandlerContext>",
        )

    def test_a_typedef_without_a_frame_type_stays_an_opaque_marker(self):
        resolver = GEN.TypeResolver()
        self.assertEqual(
            resolver.resolve("not_in_the_frame_t *"),
            "Option<&mut crate::types::state::OpaqueNotInTheFrameT>",
        )
        self.assertIn("NotInTheFrameT", resolver.opaque)

    def test_no_generated_signature_uses_the_markers_for_frame_types(self):
        state = (ROOT / "angband/src/types/state.rs").read_text()
        self.assertNotIn("OpaqueQuarkT", state)
        self.assertNotIn("OpaqueMeleeEffectHandlerContextT", state)
        sources = "".join(p.read_text() for p in (ROOT / "angband/src").rglob("*.rs"))
        self.assertNotIn("OpaqueQuarkT", sources)
        self.assertNotIn("OpaqueMeleeEffectHandlerContextT", sources)

    def test_the_const_char_double_pointers_are_writable_at_the_outer_level(self):
        text = (ROOT / "angband/src/gen/cave.rs").read_text()
        self.assertIn("p_error: Option<&'a mut Option<&'a std::ffi::CStr>>", text)
        self.assertNotIn("p_error: Option<&'a Option<", text)
        core = (ROOT / "angband/src/game/cmd/core.rs").read_text()
        self.assertIn("str: Option<&mut Option<&std::ffi::CStr>>", core)


PORTED_LOC = """/// Port of `src/z-type.c:loc:23-28`.
pub fn loc(x: i32, y: i32) -> crate::types::misc::Loc {
    crate::types::misc::Loc { x, y }
}

"""
TYPES = "angband/src/base/types.rs"


class PortedFunctionTest(unittest.TestCase):
    """T2.38: a ported function lives above the generated block and is left alone."""

    def test_the_definitions_outside_the_block_are_the_ported_names(self):
        text = (
            "pub fn first(x: i32) {}\n"
            "pub fn r#type<'a>(x: &'a i32) {}\n"
            "fn private() {}\n"
            "    pub fn indented() {}\n"
            f"{GEN.MARK_BEGIN}\n\npub fn stub() {{\n    todo!()\n}}\n{GEN.MARK_END}\n"
            "pub fn last() {}\n"
        )
        self.assertEqual(GEN.ported_names(text), {"first", "type", "last"})
        self.assertEqual(GEN.ported_names(""), set())

    def test_a_ported_name_gets_no_stub_but_stays_reserved(self):
        function = GEN.parse_functions("src/z-type.c", "int loc(int x, int y) { return x; }")[0]
        resolver = GEN.TypeResolver()
        used = set()
        self.assertIsNone(GEN.render_function(function, None, resolver, {}, {}, used, {"loc"}))
        self.assertEqual(used, {"loc"})  # a later function of the same name is suffixed as before
        text = GEN.render_function(function, None, resolver, {}, {}, set(), set())
        self.assertIn("pub fn loc(", text)

    def test_moving_a_stub_above_the_block_leaves_the_rest_current(self):
        # Keep a remaining stub in the fixture even after the real module is ported.
        path = "angband/src/cave/square.rs"
        real = ROOT / path
        name = "square_in_bounds"
        sibling = "square_in_bounds_fully"
        ported = f"/// Port of `src/cave-square.c:{name}:1-1`.\npub fn {name}() -> i32 {{\n    7\n}}\n\n"
        sibling_stub = f"pub fn {sibling}() -> bool {{\n    todo!()\n}}\n"
        edited = ported + GEN.generated_block([sibling_stub])
        read = Path.read_text

        def patched(path_, *args, **kwargs):
            return edited if Path(path_) == real else read(path_, *args, **kwargs)

        with mock.patch.object(Path, "read_text", patched):
            inventory = GEN.build_inventory()
        output = GEN.format_outputs({path: inventory.outputs[path]})[path]
        # the port is untouched, the block is regenerated without it, nothing else moved
        self.assertIn(ported.strip(), output)
        head, block = output.split(GEN.MARK_BEGIN)
        self.assertIn(f"pub fn {name}(", head)
        self.assertNotIn(f"pub fn {name}(", block)
        self.assertIn(f"pub fn {sibling}(", block)
        self.assertIn(name, inventory.ported[path])
        # a generated module reads back as the same set of ported names
        self.assertIn(name, GEN.ported_names(output))

    def test_a_stub_left_next_to_its_port_is_dropped_by_regeneration(self):
        base = PORTED_LOC + GEN.MARK_BEGIN + "\n\n/// Port of `src/z-type.c:loc:23-28`.\npub fn loc() {\n    todo!()\n}\n" + GEN.MARK_END + "\n"
        self.assertEqual(GEN.ported_names(base), {"loc"})


class StateHomeTest(unittest.TestCase):
    """T2.37 (#248): a state part is defined by its owning module and re-exported."""

    def test_a_homed_part_is_reexported_and_the_rest_stay_markers(self):
        text = GEN.state_file(set())
        self.assertIn("pub use crate::base::rand::Rng;", text)
        self.assertIn("pub use crate::game::message::Messages;", text)
        self.assertIn("pub use crate::game::event::EventBus;", text)
        self.assertIn("pub use crate::game::paths::Paths;", text)
        self.assertIn("pub use crate::data::gamedata::GameData;", text)
        self.assertIn("pub use crate::data::gamedata::GameState;", text)
        self.assertNotIn("pub struct Rng;", text)
        self.assertIn("pub use crate::game::cmd::core::CommandQueue;", text)
        with mock.patch.dict(GEN.STATE_HOMES):
            del GEN.STATE_HOMES["CommandQueue"]
            self.assertIn("pub struct CommandQueue;", GEN.state_file(set()))

    def test_a_frontend_reexports_through_the_engine_crate(self):
        text = GEN.state_file(set(), frontend=True)
        self.assertIn("pub use angband::base::rand::Rng;", text)
        self.assertIn("pub use angband::game::cmd::core::CommandQueue;", text)
        self.assertNotIn("crate::base", text)

    def test_every_state_part_is_declared_once(self):
        text = GEN.state_file(set())
        for part in GEN.STATE_PARTS:
            declared = len(re.findall(rf"(?m)^pub (?:struct {part};|use [\w:]+::{part};)$", text))
            self.assertEqual(declared, 1, part)

    def test_a_home_without_its_struct_is_an_error(self):
        with mock.patch.dict(GEN.STATE_HOMES, {"Lore": "base/rand.rs"}):
            with self.assertRaisesRegex(ValueError, "Lore's home .* defines no hand-written"):
                GEN.state_file(set())

    def test_a_struct_inside_the_generated_block_is_not_a_home(self):
        # the generator rewrites its block, so a struct there is not hand-written
        import tempfile
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for part, relative in GEN.STATE_HOMES.items():
                path = root / "angband/src" / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                with path.open("a") as source:
                    source.write(f"pub struct {part} {{}}\n")
            hidden = root / "angband/src/base/rand.rs"
            hidden.write_text(f"{GEN.MARK_BEGIN}\npub struct Rng {{}}\n{GEN.MARK_END}\n")
            with mock.patch.object(GEN, "ROOT", root):
                with self.assertRaisesRegex(ValueError, "Rng's home .* defines no hand-written"):
                    GEN.check_state_homes()
                hidden.write_text("pub struct Rng {}\n" + f"{GEN.MARK_BEGIN}\n{GEN.MARK_END}\n")
                GEN.check_state_homes()

    def test_log_is_reexported_from_its_trait_home(self):
        text = GEN.state_file(set())
        self.assertIn("pub use crate::base::util::Log;", text)
        self.assertNotIn("pub trait Log", text)
        self.assertIn("pub use angband::base::util::Log;", GEN.state_file(set(), frontend=True))

    def test_engine_ui_frame_has_level_hooks(self):
        text = GEN.state_file(set())
        self.assertIn("pub trait Ui {", text)
        self.assertIn("fn panel_contains(&mut self, _y: u32, _x: u32) -> bool", text)
        self.assertIn("fn map_is_visible(&mut self) -> bool", text)
        self.assertIn("fn check_break(&mut self, _user_event: bool, _messaging: i32) -> bool", text)
        self.assertIn("pub trait Ui {}", GEN.state_file(set(), frontend=True))

    def test_a_trait_home_without_its_trait_is_an_error(self):
        import tempfile
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "angband/src" / GEN.TRAIT_HOMES["Log"]
            path.parent.mkdir(parents=True)
            path.write_text("")
            with mock.patch.object(GEN, "ROOT", root):
                with self.assertRaisesRegex(ValueError, "Log's home .* defines no hand-written `pub trait Log`"):
                    GEN.check_trait_homes()
                # a trait inside the generated block is rewritten, so it is not a home
                path.write_text(f"{GEN.MARK_BEGIN}\npub trait Log {{}}\n{GEN.MARK_END}\n")
                with self.assertRaises(ValueError):
                    GEN.check_trait_homes()
                path.write_text("pub trait Log {}\n" + f"{GEN.MARK_BEGIN}\n{GEN.MARK_END}\n")
                GEN.check_trait_homes()

    def test_the_real_log_trait_is_hand_written_in_its_home(self):
        text = (ROOT / "angband/src" / GEN.TRAIT_HOMES["Log"]).read_text()
        outside = re.sub(
            re.escape(GEN.MARK_BEGIN) + r".*?" + re.escape(GEN.MARK_END), "", text, flags=re.S,
        )
        self.assertRegex(outside, r"(?m)^pub trait Log\b")

    def test_an_unknown_part_is_an_error(self):
        with mock.patch.dict(GEN.STATE_HOMES, {"NoSuchPart": "base/rand.rs"}):
            with self.assertRaisesRegex(ValueError, "not a state part"):
                GEN.state_file(set())

    def test_the_generated_frame_has_the_real_structs(self):
        for relative, name in (("base/rand.rs", "Rng"), ("game/message.rs", "Messages"), ("game/event.rs", "EventBus")):
            text = (ROOT / "angband/src" / relative).read_text()
            outside = re.sub(
                re.escape(GEN.MARK_BEGIN) + r".*?" + re.escape(GEN.MARK_END), "", text, flags=re.S,
            )
            self.assertRegex(outside, rf"(?m)^pub struct {name}\b")
        self.assertNotIn("OpaqueAspect", (ROOT / "angband/src/types/state.rs").read_text())

    def test_aspect_is_the_c_enum_in_the_c_order(self):
        header = (ROOT / "engine/angband/src/z-rand.h").read_text()
        match = re.search(r"typedef enum \{([^}]*)\} aspect;", header)
        c_names = re.findall(r"[A-Z]+", match.group(1))
        rust = (ROOT / "angband/src/types/misc.rs").read_text()
        body = re.search(r"pub enum Aspect \{(.*?)\n\}", rust, re.S).group(1)
        self.assertEqual(re.findall(r"\b([A-Z]{5,})\b", re.sub(r"#\[[^\]]*\]", "", body)), c_names)

if __name__ == "__main__":
    unittest.main()


class SmallerItemsTest(unittest.TestCase):
    """T2.36 (#219), the M1 review's F23: the generator's smaller items."""

    @classmethod
    def setUpClass(cls):
        cls.inventory = GEN.build_inventory()
        cls.scoped = GEN.build_inventory("T1.15")

    def test_the_pile_last_item_override_preserves_the_c_object_qualifier(self):
        function = next(fn for fn in self.inventory.functions if fn.name == "pile_last_item")
        pile, = GEN.TypeResolver().parameters(function.parameters)
        self.assertEqual(pile.rust_type, "Option<&mut crate::obj::types::Object>")

        # The ownership override locates the last slot using a read-only arena borrow.
        text = (ROOT / "angband/src/obj/pile.rs").read_text()
        self.assertRegex(
            text,
            r"pub fn pile_last_item\(\s*arena: &\[Option<Object>\],\s*"
            r"pile: Option<ObjectId>,?\s*\) -> Option<ObjectId>",
        )

    def test_a_static_function_of_the_same_name_in_another_file_is_not_a_stub(self):
        # cmd-obj.c:112 and player-spell.c:486 each define their own static beam_chance
        citations = {function.citation for function in self.inventory.functions}
        self.assertFalse([c for c in citations if ":beam_chance:" in c], citations)
        self.assertNotIn("pub fn beam_chance", (ROOT / "angband/src/game/cmd/obj.rs").read_text())
        # ... while a static another file really uses by that name stays a stub when it
        # is not shadowed by a definition of its own: the rule is the shadowing, not the name
        defining = {}
        source = {
            path: (ROOT / "engine/angband" / path).read_text()
            for path in ("src/cmd-obj.c", "src/player-spell.c")
        }
        for path, text in source.items():
            for function in GEN.parse_functions(path, text):
                if function.name == "beam_chance":
                    defining[path] = function.is_static
        self.assertEqual(defining, {"src/cmd-obj.c": True, "src/player-spell.c": True})

    def test_a_scoped_run_leaves_the_shared_state_frame_alone(self):
        self.assertIn("angband/src/types/state.rs", self.inventory.outputs)
        # T1.15 does not own it; T1.14 does, and still regenerates it
        self.assertNotIn("angband/src/types/state.rs", self.scoped.outputs)
        self.assertTrue(self.scoped.outputs)
        # A review may also own a frontend state frame without owning that
        # frontend's stubs, as when a Rust type replaces an opaque marker.
        frontend_state = "frontends/gcu/src/state.rs"
        items = GEN.backlog_items()
        items["T1.14"]["owns"].append(frontend_state)
        with mock.patch.object(GEN, "backlog_items", return_value=items):
            refreshed = GEN.build_inventory("T1.14").outputs
        self.assertIn("angband/src/types/state.rs", refreshed)
        self.assertNotIn("frontends/gcu/src/lib.rs", refreshed)
        self.assertEqual(refreshed[frontend_state], self.inventory.outputs[frontend_state])
