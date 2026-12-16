#!/usr/bin/env python3
"""Generate M1's Rust signature stubs from the pinned C tree.

The inventory starts with top-level header declarations. The explicitly named
internal files add externally reachable definitions and registered callbacks;
private helpers are not invented as public stubs. The scanner uses only the
Python standard library and preserves C source positions for exact citations.

``--task`` limits writes to the paths that stub review owns. With no task, all
stub domains and the shared state frame are selected. ``--check`` never writes.
"""

import argparse
import dataclasses
import re
import subprocess
import sys
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ENGINE = ROOT / "engine/angband"
MARK_BEGIN = "// BEGIN GENERATED SIGNATURE STUBS"
MARK_END = "// END GENERATED SIGNATURE STUBS"
STUB_TASKS = tuple([f"T1.{number}" for number in range(14, 22)] + ["T1.35", "T1.36"])

# GOALS D5, declared by the owner in #146. Only these C files use the new
# data/<registered-file>.rs routing. Existing UI and randart routing stays put.
PARSER_FALLBACKS = {
    "init.c": "angband/src/data/init.rs",
    "obj-init.c": "angband/src/obj/mod.rs",
    "mon-init.c": "angband/src/mon/mod.rs",
    "generate.c": "angband/src/gen/generate.rs",
    "store.c": "angband/src/rules/store.rs",
    "player-quest.c": "angband/src/player/quest.rs",
    "obj-chest.c": "angband/src/obj/chest.rs",
    "player-timed.c": "angband/src/player/timed.rs",
    "mon-summon.c": "angband/src/mon/summon.rs",
}
PARSER_DESTINATION_OVERRIDES = {
    "randart": "angband/src/obj/randart.rs",
}
# Declared in store.h but defined nowhere at the pin; D5 still names their home.
DECLARATION_ROUTE_OVERRIDES = {
    ("src/store.h", "store_parser_new"): "angband/src/data/store.rs",
    ("src/store.h", "store_owner_parser_new"): "angband/src/data/store.rs",
    ("src/savefile.h", "wr_randarts"): "angband/src/game/save/savefile.rs",
    ("src/savefile.h", "wr_ghost"): "angband/src/game/save/savefile.rs",
    ("src/savefile.h", "rd_monster_groups"): "angband/src/game/save/savefile.rs",
    ("src/savefile.h", "wr_monster_groups"): "angband/src/game/save/savefile.rs",
}

FRONTEND_ROUTES = {
    "src/main-gcu.c": "frontends/gcu/src/lib.rs",
    "src/main-spoil.c": "frontends/tools/src/lib.rs",
    "src/main-stats.c": "frontends/stats/src/lib.rs",
    "src/main-test.c": "frontends/headless/src/lib.rs",
    "src/main-win.c": "frontends/win/src/lib.rs",
    "src/main-x11.c": "frontends/x11/src/lib.rs",
    "src/main-sdl2.c": "frontends/sdl2/src/lib.rs",
    "src/snd-sdl.c": "frontends/sdl2/src/lib.rs",
    "src/snd-win.c": "frontends/win/src/lib.rs",
}

# main.h also names frontend entry points for platforms which have no source at
# the pin or which GOALS D11/not-ported.txt exclude. Supported GCU, SDL2, X11,
# headless, statistics and spoiler initializers are not in this exclusion set.
EXCLUDED_DECLARATIONS = {
    ("src/main.h", name)
    for name in (
        "init_lfb", "init_xpj", "init_cap", "init_dos", "init_ibm",
        "init_emx", "init_sla", "init_lsl", "init_ami", "init_vme",
        "init_vcs", "init_sdl",
    )
}
RETAINED_Z_VIRT = {"string_append"}
NON_GENERATED_TYPE_FILES = {"angband/src/ui/types.rs"}

# ARCHITECTURE §4's canonical order. GameState/Dun/SaveCodec/Terminals are named
# views for the additional state ownership rules in §3; they never recapture Game.
STATE_RULES = [
    ("Paths", "paths", "crate::types::state::Paths", False),
    ("GameData", "game_data", "crate::types::state::GameData", False),
    ("Player", "player", "crate::player::types::Player", False),
    ("Chunk", "chunk", "crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>", False),
    ("ChunkList", "chunk_list", "crate::types::state::ChunkList", True),
    ("Dun", "dun", "crate::types::state::Dun", False),
    ("Stores", "stores", "crate::types::state::Stores", True),
    ("Lore", "lore", "crate::types::state::Lore", True),
    ("ArtifactUpkeep", "artifact_upkeep", "crate::types::state::ArtifactUpkeep", True),
    ("Rng", "rng", "crate::types::state::Rng", True),
    ("Messages", "messages", "crate::types::state::Messages", True),
    ("CommandQueue", "command_queue", "crate::types::state::CommandQueue", True),
    ("EventBus", "event_bus", "crate::types::state::EventBus", True),
    ("Target", "target", "crate::types::target::Target", True),
    ("GameState", "game_state", "crate::types::state::GameState", False),
    ("SaveReader", "save_reader", "crate::types::savefile::SaveReader", True),
    ("SaveWriter", "save_writer", "crate::types::savefile::SaveWriter", True),
    ("Terminals", "terminals", "crate::types::state::Terminals", True),
    ("Ui", "ui", "crate::types::state::Ui", True),
    ("Log", "log", "crate::types::state::Log", True),
]
GLOBAL_OWNERS = {
    "Paths": {
        "configpath", "libpath", "datapath", "userpath", "ANGBAND_SYS",
        *(f"ANGBAND_DIR_{name}" for name in (
            "GAMEDATA", "CUSTOMIZE", "HELP", "SCREENS", "FONTS", "TILES",
            "SOUNDS", "ICONS", "USER", "SAVE", "PANIC", "SCORES", "ARCHIVE",
        )),
    },
    "GameData": {
        "z_info", "r_info", "k_info", "kb_info", "e_info", "a_info", "f_info",
        "trap_info", "dungeon_info", "races", "classes", "bodies", "quests",
        "room_templates", "vaults", "pit_profiles", "cave_profiles", "projections",
        "summons", "blow_methods", "blow_effects", "brands", "slays", "curses",
        "hints", "histories", "shapes", "timed_effects", "graphics_modes", "obj_flags",
        "list_element_names", "list_obj_flag_names", "options", "option_table",
    },
    "Player": {"player"},
    "Chunk": {"cave", "chunk", "current_chunk"},
    "ChunkList": {"chunk_list"},
    "Dun": {"dun"},
    "Stores": {"stores", "store_list"},
    "Lore": {"l_list"},
    "ArtifactUpkeep": {"aup_info"},
    "Rng": {"Rand_state", "state_i", "Rand_value", "Rand_quick", "STATE", "Rand_simple_state", "rand_fixed", "rand_fixval", "Rand_normal_table"},
    "Messages": {"messages", "message_buffer", "message_head", "message_tail"},
    "CommandQueue": {
        "cmd_head", "cmd_tail", "last_command_idx", "repeat_prev_allowed", "repeating",
        "last_command",
    },
    "EventBus": {"event_handlers", "event_list"},
    "Target": {"target", "old_target", "target_set", "target_fixed", "target_midx", "target_grid", "targeting"},
    "GameState": {
        "turn", "daycount", "character_generated", "character_dungeon", "character_saved",
        "play_again", "seed_randart", "seed_flavor", "total_winner", "noscore", "is_dead", "savefile",
    },
    "SaveReader": {"savefile_desc"},
    "Terminals": {
        "angband_term", "window_flag", "panel", "inkey_flag", "inkey_hack", "screen",
        "Term", "terms", "terms_suspending",
    },
    "Ui": {
        "get_string_hook", "get_quantity_hook", "get_check_hook", "get_com_hook",
        "get_rep_dir_hook", "get_aim_dir_hook", "get_point_hook",
        "get_spell_from_book_hook", "get_spell_hook", "get_item_hook", "get_curse_hook",
        "get_effect_from_list_hook", "confirm_debug_hook", "get_panel_hook",
        "panel_contains_hook", "map_is_visible_hook", "view_abilities_hook", "check_break_hook",
    },
    "Log": {"plog_aux", "quit_aux", "core", "argv0", "debug_hook"},
}
GLOBAL_OWNER_BY_NAME = {
    name: owner for owner, names in GLOBAL_OWNERS.items() for name in names
}
SAVE_BUFFER_GLOBALS = {"buffer", "buffer_pos", "buffer_check", "buffer_size"}
SAVE_WRITER_DIRECT = {"sf_put", "try_save"}
SAVE_READER_DIRECT = {"sf_get", "load_block"}

PRIMITIVE_TYPES = {
    "void": "()", "bool": "bool", "char": "i8", "signed char": "i8",
    "unsigned char": "u8", "byte": "u8", "short": "i16", "short int": "i16",
    "signed short": "i16", "signed short int": "i16", "unsigned short": "u16",
    "unsigned short int": "u16", "int": "i32", "signed": "i32", "signed int": "i32",
    "unsigned": "u32", "unsigned int": "u32", "uint": "u32", "long": "i64",
    "long int": "i64", "signed long": "i64", "signed long int": "i64",
    "unsigned long": "u64", "unsigned long int": "u64", "long long": "i64",
    "long long int": "i64", "unsigned long long": "u64",
    "unsigned long long int": "u64", "int8_t": "i8", "uint8_t": "u8",
    "int16_t": "i16", "uint16_t": "u16", "int32_t": "i32", "uint32_t": "u32",
    "int64_t": "i64", "uint64_t": "u64", "s16b": "i16", "u16b": "u16",
    "s32b": "i32", "u32b": "u32", "size_t": "usize", "ssize_t": "isize",
    "ptrdiff_t": "isize", "intptr_t": "isize", "uintptr_t": "usize",
    "time_t": "i64", "off_t": "i64", "pid_t": "i32", "uid_t": "u32", "gid_t": "u32",
    "float": "f32", "double": "f64", "wint_t": "u32",
}
TYPE_QUALIFIERS = {
    "const", "volatile", "static", "extern", "register", "auto", "inline", "restrict",
    "__restrict", "__inline", "__inline__",
}
KEYWORDS = {
    "if", "for", "while", "switch", "return", "sizeof", "defined", "else", "do", "case",
    "goto", "break", "continue", "default",
    "ATTRIBUTE", "__attribute__", "__declspec",
}
RUST_KEYWORDS = {
    "as", "async", "await", "become", "box", "break", "const", "continue", "crate", "do",
    "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "try",
    "type", "typeof", "union", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
}


@dataclasses.dataclass
class CFunction:
    path: str
    name: str
    return_type: str
    parameters: str
    body: str
    start_line: int
    end_line: int
    doc: str
    start_offset: int
    end_offset: int
    body_start: int | None = None
    body_end: int | None = None
    declaration_path: str | None = None

    @property
    def key(self):
        return self.path, self.name

    @property
    def is_definition(self):
        return self.body_start is not None

    @property
    def is_static(self):
        return bool(re.search(r"\bstatic\b", self.return_type))

    @property
    def citation(self):
        return f"{self.path}:{self.name}:{self.start_line}-{self.end_line}"


@dataclasses.dataclass
class Parameter:
    name: str
    rust_type: str


@dataclasses.dataclass
class Global:
    name: str
    path: str
    mutable: bool
    external: bool


@dataclasses.dataclass
class Inventory:
    functions: list
    declaration_pairs: dict
    excluded_declarations: set
    internal_keys: set
    by_module: dict
    outputs: dict
    declarations_seen: int
    header_declarations: dict


def snake(name):
    name = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", name)
    name = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name)
    name = re.sub(r"[^A-Za-z0-9]+", "_", name)
    return name.lower().strip("_")


def pascal(name):
    return "".join(part.capitalize() for part in re.split(r"[^A-Za-z0-9]+", name) if part)


def mask_c(source):
    """Mask comments and literals while retaining every offset and newline."""
    result = list(source)
    index = 0
    while index < len(source):
        if source.startswith("//", index):
            end = source.find("\n", index)
            end = len(source) if end < 0 else end
            for position in range(index, end):
                result[position] = " "
            index = end
        elif source.startswith("/*", index):
            end = source.find("*/", index + 2)
            if end < 0:
                raise ValueError("unterminated C comment")
            end += 2
            for position in range(index, end):
                if source[position] != "\n":
                    result[position] = " "
            index = end
        elif source[index] in ('"', "'"):
            quote = source[index]
            index += 1
            while index < len(source):
                if source[index] == "\\":
                    if source[index] != "\n":
                        result[index] = " "
                    if index + 1 < len(source):
                        if source[index + 1] != "\n":
                            result[index + 1] = " "
                        index += 2
                    else:
                        index += 1
                elif source[index] == quote:
                    index += 1
                    break
                else:
                    if source[index] != "\n":
                        result[index] = " "
                    index += 1
        else:
            index += 1
    return "".join(result)


def eval_preprocessor(expression, macros):
    """Evaluate the small integer/defined expressions used for source selection."""
    expression = expression.split("/*", 1)[0].strip()

    def defined(match):
        return "1" if macros.get(match.group(1) or match.group(2), False) else "0"

    expression = re.sub(r"defined\s*\(\s*(\w+)\s*\)|defined\s+(\w+)", defined, expression)
    expression = expression.replace("&&", " and ").replace("||", " or ")
    expression = re.sub(r"!(?!=)", " not ", expression)

    def identifier(match):
        word = match.group()
        if word in {"and", "or", "not"}:
            return word
        value = macros.get(word, False)
        if isinstance(value, str) and value.isdigit():
            return value
        return "1" if value is True else "0"

    expression = re.sub(r"[A-Za-z_]\w*", identifier, expression)
    expression = re.sub(r"\b(\d+)[uUlL]+\b", r"\1", expression)
    if not re.fullmatch(r"[0-9\s()andornot=!<>+\-*/%]+", expression):
        return False
    try:
        return bool(eval(expression, {"__builtins__": {}}, {}))
    except (SyntaxError, ZeroDivisionError):
        return False


def initial_macros(path):
    """The oracle's Linux features, plus one frontend's own entry-point guard."""
    macros = {
        "__GNUC__": True, "UNIX": True, "HAVE_DIRENT_H": True,
        "HAVE_FCNTL_H": True, "HAVE_STAT": True,
    }
    feature_by_file = {
        "main-gcu.c": "USE_GCU", "main-test.c": "USE_TEST",
        "main-spoil.c": "USE_SPOIL", "main-stats.c": "USE_STATS",
        "main-sdl2.c": "USE_SDL2", "main-x11.c": "USE_X11",
        "snd-sdl.c": "SOUND_SDL2",
    }
    if path and Path(path).name in feature_by_file:
        macros[feature_by_file[Path(path).name]] = True
    return macros


def lex_c(source, path=None):
    """Mask C trivia and select the pinned Linux/GCC preprocessor branches.

    Unknown feature macros evaluate as undefined, as the C compiler does in #if.
    Header guards and ordinary #ifndef fallbacks still take their first branch.
    Offsets and line numbers are unchanged.
    """
    masked = mask_c(source)
    output = list(masked)
    macros = initial_macros(path)
    stack = []
    active = True
    continuation = False
    position = 0
    for line in masked.splitlines(keepends=True):
        directive = re.match(r"^[ \t]*#[ \t]*(\w+)([^\n]*)", line)
        if continuation:
            for index in range(position, position + len(line)):
                if output[index] != "\n":
                    output[index] = " "
            continuation = line.rstrip("\n").rstrip().endswith("\\")
            position += len(line)
            continue
        if directive:
            kind = directive.group(1)
            expression = directive.group(2).strip()
            if kind in ("if", "ifdef", "ifndef"):
                if kind == "ifdef":
                    condition = bool(macros.get(expression.split()[0], False)) if expression else False
                elif kind == "ifndef":
                    condition = not bool(macros.get(expression.split()[0], False)) if expression else True
                else:
                    condition = eval_preprocessor(expression, macros)
                stack.append({"parent": active, "taken": condition})
                active = active and condition
            elif kind in ("else", "elif") and stack:
                frame = stack[-1]
                selected = not frame["taken"] and (kind == "else" or eval_preprocessor(expression, macros))
                frame["taken"] |= selected
                active = frame["parent"] and selected
            elif kind == "endif" and stack:
                active = stack.pop()["parent"]
            elif active and kind == "define":
                match = re.match(r"(\w+)(?:\([^)]*\))?\s*(.*)", expression)
                if match:
                    value = match.group(2).strip()
                    macros[match.group(1)] = value if value.isdigit() else bool(value) or True
            elif active and kind == "undef":
                macros[expression.split()[0]] = False
            for index in range(position, position + len(line)):
                if output[index] != "\n":
                    output[index] = " "
            continuation = line.rstrip("\n").rstrip().endswith("\\")
        elif not active:
            for index in range(position, position + len(line)):
                if output[index] != "\n":
                    output[index] = " "
        position += len(line)
    if stack:
        raise ValueError("unterminated preprocessor conditional")
    return "".join(output)


def matching(text, opening, left="(", right=")"):
    depth = 0
    for index in range(opening, len(text)):
        if text[index] == left:
            depth += 1
        elif text[index] == right:
            depth -= 1
            if depth == 0:
                return index
    raise ValueError(f"unbalanced {left}{right} at byte {opening}")


def split_top(text, separator=","):
    result = []
    start = 0
    parentheses = brackets = braces = 0
    for index, char in enumerate(text):
        if char == "(":
            parentheses += 1
        elif char == ")":
            parentheses -= 1
        elif char == "[":
            brackets += 1
        elif char == "]":
            brackets -= 1
        elif char == "{":
            braces += 1
        elif char == "}":
            braces -= 1
        elif char == separator and not (parentheses or brackets or braces):
            result.append(text[start:index])
            start = index + 1
    result.append(text[start:])
    return result


def skip_attributes(text, position):
    while True:
        while position < len(text) and text[position].isspace():
            position += 1
        match = re.match(r"(?:__attribute__|__declspec|__nonnull__|ATTRIBUTE)\s*", text[position:])
        if not match:
            return position
        position += match.end()
        if position < len(text) and text[position] == "(":
            position = matching(text, position) + 1


def doc_before(source, start):
    prefix = source[:start]
    end = len(prefix.rstrip())
    if not prefix[:end].endswith("*/"):
        return ""
    begin = prefix.rfind("/*", 0, end - 2)
    if begin < 0:
        return ""
    comment = prefix[begin:end]
    opening = 3 if comment.startswith("/**") else 2
    comment = comment[opening:-2]
    lines = []
    for line in comment.splitlines():
        lines.append(re.sub(r"^\s*\* ?", "", line).strip())
    return "\n".join(lines).strip()


def scan_functions(path, source, definitions):
    """Find file-scope definitions or prototypes with balanced declarators."""
    masked = lex_c(source, path)
    functions = []
    for match in re.finditer(r"\b([A-Za-z_]\w*)\s*\(", masked):
        name = match.group(1)
        if name in KEYWORDS:
            continue
        opening = masked.find("(", match.start(1))
        try:
            closing = matching(masked, opening)
        except ValueError as error:
            raise ValueError(f"{path}: {name}: {error}") from error
        after = skip_attributes(masked, closing + 1)
        is_definition = after < len(masked) and masked[after] == "{"
        is_declaration = after < len(masked) and masked[after] == ";"
        if is_definition != definitions or (definitions and not is_definition) or (not definitions and not is_declaration):
            continue
        previous = max(
            masked.rfind(";", 0, match.start(1)),
            masked.rfind("}", 0, match.start(1)),
            masked.rfind("{", 0, match.start(1)),
        )
        prefix_start = previous + 1
        prefix = masked[prefix_start:match.start(1)]
        # ATTRIBUTE((...)) and nested declarators are not another function.
        if "(" in prefix or ")" in prefix:
            continue
        first = re.search(r"\S", prefix)
        if not first:
            continue
        start = prefix_start + first.start()
        return_type = masked[start:match.start(1)].strip()
        if not return_type or re.search(r"\btypedef\b", return_type):
            continue
        if definitions:
            try:
                end = matching(masked, after, "{", "}")
            except ValueError as error:
                raise ValueError(f"{path}: {name}: {error}") from error
            body_start, body_end = after + 1, end
            end_offset = end + 1
            body = source[body_start:body_end]
        else:
            body_start = body_end = None
            end_offset = after + 1
            body = ""
        functions.append(CFunction(
            path=path, name=name, return_type=return_type,
            parameters=masked[opening + 1:closing], body=body,
            start_line=source.count("\n", 0, start) + 1,
            end_line=source.count("\n", 0, end_offset - 1) + 1,
            doc=doc_before(source, start), start_offset=start, end_offset=end_offset,
            body_start=body_start, body_end=body_end,
        ))
    return functions


def parse_functions(path, source):
    return scan_functions(path, source, True)


def parse_declarations(path, source):
    return scan_functions(path, source, False)


def extract_globals(path, source, functions):
    masked = list(lex_c(source, path))
    for function in functions:
        if not function.is_definition:
            continue
        for index in range(function.start_offset, function.end_offset):
            if masked[index] != "\n":
                masked[index] = " "
    text = "".join(masked)
    result = {}
    start = 0
    parentheses = brackets = braces = 0
    for index, char in enumerate(text):
        if char == "(":
            parentheses += 1
        elif char == ")":
            parentheses -= 1
        elif char == "[":
            brackets += 1
        elif char == "]":
            brackets -= 1
        elif char == "{":
            braces += 1
        elif char == "}":
            braces -= 1
        if char != ";" or parentheses or brackets or braces:
            continue
        statement = text[start:index].strip()
        start = index + 1
        if not statement or re.search(r"\btypedef\b", statement):
            continue
        first_parenthesis = statement.find("(")
        if first_parenthesis >= 0 and not re.match(r"\(\s*\*", statement[first_parenthesis:]):
            continue
        if "{" in statement and "=" not in statement.split("{", 1)[0]:
            continue
        external = path.endswith(".h") or not re.search(r"\bstatic\b", statement)
        mutable = not bool(re.search(r"\bconst\b", statement))
        for declarator in split_top(statement):
            declarator = split_top_equal(declarator)
            pointer_name = re.search(r"\(\s*\*\s*([A-Za-z_]\w*)", declarator)
            if pointer_name:
                name = pointer_name.group(1)
            else:
                declarator = re.sub(r"\[[^]]*\]", "", declarator)
                names = re.findall(r"[A-Za-z_]\w*", declarator)
                names = [word for word in names if word not in TYPE_QUALIFIERS]
                if not names:
                    continue
                name = names[-1]
                if len(names) == 1 or (len(names) == 2 and names[0] in {"struct", "enum", "union"}):
                    continue
            result[name] = Global(name, path, mutable, external)
    return result


def split_top_equal(text):
    parentheses = brackets = braces = 0
    for index, char in enumerate(text):
        if char == "(":
            parentheses += 1
        elif char == ")":
            parentheses -= 1
        elif char == "[":
            brackets += 1
        elif char == "]":
            brackets -= 1
        elif char == "{":
            braces += 1
        elif char == "}":
            braces -= 1
        elif char == "=" and not (parentheses or brackets or braces):
            return text[:index]
    return text


class TypeResolver:
    def __init__(self, frontend=False):
        self.frontend = frontend
        self.named = {}
        self.callbacks = {}
        self.function_callbacks = set()
        self.opaque = set()
        for path in (ROOT / "angband/src").rglob("*.rs"):
            if path == ROOT / "angband/src/types/state.rs":
                continue  # generated opaque markers must not become resolver inputs
            text = path.read_text()
            for match in re.finditer(r"(?m)^pub\s+(?:struct|enum|union)\s+(\w+)", text):
                rust_name = match.group(1)
                self.named.setdefault(snake(rust_name), f"crate::{self.module(path)}::{rust_name}")
            for match in re.finditer(r"(?m)^pub\s+type\s+(\w+)", text):
                rust_name = match.group(1)
                self.named.setdefault(snake(rust_name), f"crate::{self.module(path)}::{rust_name}")
        self.named.update({
            "errr": "crate::types::misc::Errr",
            "wchar_t": "crate::types::misc::Wchar",
            "bitflag": "crate::types::misc::Bitflag",
            "random": "crate::types::misc::RandomValue",
            "keycode_t": "crate::ui::types::Keycode",
            "chunk": "crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>",
        })

    @staticmethod
    def module(path):
        relative = path.relative_to(ROOT / "angband/src").with_suffix("")
        parts = list(relative.parts)
        if parts[-1] == "mod":
            parts.pop()
        return "::".join(parts)

    def add_callbacks(self, source, path=None):
        masked = lex_c(source, path)
        pattern = re.compile(r"\btypedef\s+([^;]+?)\(\s*\*\s*(\w+)\s*\)\s*\(", re.S)
        for match in pattern.finditer(masked):
            opening = masked.find("(", match.end() - 1)
            try:
                closing = matching(masked, opening)
            except ValueError:
                continue
            self.callbacks[match.group(2)] = (match.group(1), masked[opening + 1:closing])
        # C also permits a typedef of the function type itself, then declares
        # parameters as name *. game_event_handler is the in-scope example.
        function_pattern = re.compile(r"\btypedef\s+([^;{}]+?)\b([A-Za-z_]\w*)\s*\(", re.S)
        for match in function_pattern.finditer(masked):
            opening = masked.find("(", match.end() - 1)
            closing = matching(masked, opening)
            if masked[closing + 1:].lstrip().startswith(";"):
                name = match.group(2)
                self.callbacks[name] = (match.group(1), masked[opening + 1:closing])
                self.function_callbacks.add(name)

    def externalize(self, rust_type):
        if not self.frontend:
            return rust_type
        rust_type = rust_type.replace("crate::types::state::", "crate::state::")
        return re.sub(r"crate::(?!state\b)", "angband::", rust_type)

    def resolve(self, c_type):
        return self.externalize(self.resolve_raw(c_type))

    def resolve_raw(self, c_type):
        c_type = re.sub(r"\s+", " ", c_type.strip())
        c_type = re.sub(r"\b(?:static|extern|inline|__inline__|__inline|register|auto)\b", "", c_type)
        has_array = bool(re.search(r"\[[^]]*\]", c_type))
        c_type = re.sub(r"\s*\[[^]]*\]", "", c_type)
        c_type = re.sub(r"\b(?:struct|enum|union)\b", "", c_type).strip()
        pointer_count = c_type.count("*") + int(has_array)
        is_const = bool(re.search(r"\bconst\b", c_type))
        base = re.sub(r"\b(?:const|volatile|restrict|__restrict)\b", "", c_type)
        base = re.sub(r"\s+", " ", base.replace("*", " ")).strip()
        if base == "va_list":
            rust = "crate::types::state::VaList"
            pointer_count = max(1, pointer_count)
            is_const = False
        elif base in PRIMITIVE_TYPES:
            rust = PRIMITIVE_TYPES[base]
        elif base in self.named:
            rust = self.named[base]
        elif base in self.callbacks:
            return_type, arguments = self.callbacks[base]
            rust = self.callback_type(return_type, arguments)
            if base in self.function_callbacks:
                # The typedef names the function; its declarator's * supplies
                # the one pointer level represented by the Fn reference.
                pointer_count = max(0, pointer_count - 1)
        else:
            opaque = pascal(base) or "Value"
            self.opaque.add(opaque)
            rust = f"crate::types::state::Opaque{opaque}"
        for _ in range(pointer_count):
            if base == "char" and rust == "i8":
                rust = "std::ffi::CStr"
            elif base == "void" and rust == "()":
                rust = "dyn std::any::Any"
            rust = f"Option<&{'mut ' if not is_const else ''}{rust}>"
        return rust

    def callback_type(self, return_type, arguments):
        args = self.parameters(arguments, callback_arguments=True)
        rendered = ", ".join(parameter.rust_type for parameter in args)
        result = self.resolve_raw(return_type)
        suffix = "" if result == "()" else f" -> {result}"
        return f"Option<&dyn Fn({rendered}){suffix}>"

    def parameters(self, text, callback_arguments=False):
        text = text.strip()
        if not text or text == "void":
            return []
        result = []
        for index, raw in enumerate(split_top(text)):
            raw = raw.strip()
            if raw == "...":
                result.append(Parameter("args", self.externalize("&[crate::types::state::VariadicArg]")))
                continue
            callback = re.match(r"(?s)^(.+?)\(\s*\*\s*(\w+)\s*\)\s*\((.*)\)$", raw)
            if callback:
                return_type, name, arguments = callback.groups()
                rust_type = self.callback_type(return_type, arguments)
                result.append(Parameter(name, self.externalize(rust_type)))
                continue
            array = re.search(r"(\[[^]]*\])\s*$", raw)
            if array:
                raw = raw[:array.start()].rstrip()
            tokens = list(re.finditer(r"[A-Za-z_]\w*", raw))
            name = f"arg{index}"
            c_type = raw
            if tokens:
                last = tokens[-1]
                normalized = re.sub(r"\b(?:const|volatile|restrict|__restrict|static|extern|register)\b", "", raw)
                normalized = normalized.replace("*", " ").strip()
                normalized = re.sub(r"\s+", " ", normalized)
                bare_type = re.sub(r"\b(?:struct|enum|union)\b", "", normalized).strip()
                is_only_type = bare_type in PRIMITIVE_TYPES or bare_type in self.named or bare_type in self.callbacks
                follows_tag = len(tokens) >= 2 and tokens[-2].group() in {"struct", "enum", "union"}
                if len(tokens) >= 2 and not is_only_type and not follows_tag and last.group() not in TYPE_QUALIFIERS:
                    name = last.group()
                    c_type = raw[:last.start()].strip()
            if array:
                c_type += array.group(1)
            if callback_arguments:
                name = f"arg{index}"
            result.append(Parameter(name, self.resolve(c_type)))
        return result


def import_backlog():
    import importlib.util
    spec = importlib.util.spec_from_file_location("backlog_tool", ROOT / "scripts/backlog.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def backlog_items():
    backlog = import_backlog()
    items, errors = backlog.load_all()
    if errors:
        raise ValueError("\n".join(errors))
    return items


def is_owned(path, owned):
    return any(path == claim or (claim.endswith("/") and path.startswith(claim)) for claim in owned)


def module_map():
    result = defaultdict(list)
    for line in (ROOT / "docs/MODULES.md").read_text().splitlines():
        if not line.startswith("| `angband/src/"):
            continue
        cells = line.split("`")
        module = cells[1]
        for c_file in re.findall(r"`(src/[^`]+)`", line):
            result[c_file].append(module)
    return result


def parser_destinations(all_definitions, source_texts):
    """Map file_parser entries and their parser_reg callbacks to real filenames."""
    by_name = defaultdict(list)
    for function in all_definitions:
        by_name[function.name].append(function)
    registrations = {}
    for path, source in source_texts.items():
        if Path(path).name not in PARSER_FALLBACKS:
            continue
        masked = lex_c(source, path)
        for match in re.finditer(r"\bstruct\s+file_parser\s+(\w+)\s*=\s*\{", masked):
            opening = masked.find("{", match.start())
            closing = matching(masked, opening, "{", "}")
            fields = split_top(source[opening + 1:closing])
            if len(fields) < 4:
                raise ValueError(f"{path}: {match.group(1)}: incomplete file_parser")
            label_match = re.search(r'"([^"]+)"', fields[0])
            if not label_match:
                raise ValueError(f"{path}: {match.group(1)}: no registered parser label")
            run_match = re.search(r"[A-Za-z_]\w*", lex_c(fields[2]))
            if not run_match:
                raise ValueError(f"{path}: {match.group(1)}: no run function")
            run_name = run_match.group()
            run_definitions = [f for f in by_name.get(run_name, []) if f.path == path]
            if len(run_definitions) != 1:
                raise ValueError(f"{path}:{run_name}: no unique registered run function")
            filenames = re.findall(
                r"\bparse_file(?:_quit_not_found)?\s*\([^;]*?\"([A-Za-z0-9_]+)\"",
                run_definitions[0].body, re.S,
            )
            if len(set(filenames)) != 1:
                raise ValueError(
                    f"{path}:{run_name}: expected one actual parse_file filename, got {filenames}"
                )
            # The file_parser label is not always the filename: pit_parser says
            # "pits" while run_parse_pit reads "pit". D5 names the latter.
            filename = filenames[0]
            for field in fields[1:5]:
                name_match = re.search(r"[A-Za-z_]\w*", lex_c(field))
                if name_match and name_match.group() != "NULL":
                    registrations.setdefault((path, name_match.group()), []).append(filename)
    resolved = {}
    for key, filenames in registrations.items():
        unique = sorted(set(filenames))
        if len(unique) > 1:
            # randart reuses artifact's initializer/cleanup; artifact is primary.
            if unique == ["artifact", "randart"] and key[1] in {"init_parse_artifact", "cleanup_artifact"}:
                unique = ["artifact"]
            else:
                raise ValueError(f"{key[0]}:{key[1]}: ambiguous parser destinations {unique}")
        resolved[key] = unique[0]
    # parse hooks are reached through the initializer's parser_reg registrations.
    for (path, init_name), filename in list(resolved.items()):
        if not init_name.startswith("init_parse_"):
            continue
        definitions = [function for function in by_name.get(init_name, []) if function.path == path]
        if len(definitions) != 1:
            raise ValueError(f"{path}:{init_name}: no unique registered initializer")
        body = lex_c(definitions[0].body, path)
        for match in re.finditer(r"\bparser_reg\s*\(", body):
            closing = matching(body, body.find("(", match.start()))
            arguments = split_top(body[body.find("(", match.start()) + 1:closing])
            if len(arguments) < 3:
                continue
            callback = re.search(r"[A-Za-z_]\w*", arguments[-1])
            if callback:
                key = (path, callback.group())
                previous = resolved.setdefault(key, filename)
                if previous != filename:
                    raise ValueError(f"{path}:{callback.group()}: parser registered for {previous} and {filename}")
    return resolved


def fallback_route(path, owned):
    if path in FRONTEND_ROUTES:
        return FRONTEND_ROUTES[path]
    name = Path(path).name
    if name in PARSER_FALLBACKS:
        return PARSER_FALLBACKS[name]
    special = {
        "main.c": "angband/src/game/paths.rs",
        "buildid.c": "angband/src/game/buildid.rs",
        "save.c": "angband/src/game/save/mod.rs",
        "savefile.c": "angband/src/game/save/savefile.rs",
        "score.c": "angband/src/game/score/mod.rs",
        "source.c": "angband/src/obj/source.rs",
        "effects-info.c": "angband/src/rules/info.rs",
        "sound-core.c": "angband/src/sound/mod.rs",
        "z-virt.c": "angband/src/base/util.rs",
        "ui-entry-renderers.c": "angband/src/ui/entry/renderers.rs",
        "ui-entry-combiner.c": "angband/src/ui/entry/combiner.rs",
    }
    if name in special:
        return special[name]
    prefixes = {
        "cmd": "angband/src/game/cmd", "cave": "angband/src/cave", "gen": "angband/src/gen",
        "mon": "angband/src/mon", "obj": "angband/src/obj", "player": "angband/src/player",
        "project": "angband/src/rules/project", "save": "angband/src/game/save",
        "score": "angband/src/game/score", "ui": "angband/src/ui", "wiz": "angband/src/game/wiz",
        "z": "angband/src/base",
    }
    if "-" in name:
        prefix, leaf = name.split("-", 1)
        if prefix in prefixes:
            candidate = f"{prefixes[prefix]}/{snake(Path(leaf).stem)}.rs"
            if is_owned(candidate, owned):
                return candidate
    raise ValueError(f"{path}: no owned basename fallback")


def is_type_module(path):
    return path.startswith("angband/src/types/") or path in {
        "angband/src/obj/types.rs", "angband/src/mon/types.rs",
        "angband/src/player/types.rs", "angband/src/ui/types.rs",
    }


def route_definition(function, modules, parser_routes, owned):
    if function.path in FRONTEND_ROUTES:
        return FRONTEND_ROUTES[function.path]
    key = (function.path, function.name)
    if key in parser_routes:
        filename = parser_routes[key]
        if filename in PARSER_DESTINATION_OVERRIDES:
            return PARSER_DESTINATION_OVERRIDES[filename]
        return f"angband/src/data/{filename}.rs"
    if Path(function.path).name in PARSER_FALLBACKS:
        # D5 moves only registered parser functions. A parser-only module-map
        # entry must not capture the defining file's other functions.
        return PARSER_FALLBACKS[Path(function.path).name]
    candidates = modules.get(function.path, [])
    if len(candidates) == 1:
        return candidates[0]
    if len(candidates) > 1:
        non_type = [path for path in candidates if not is_type_module(path)]
        if len(non_type) == 1:
            return non_type[0]
    return fallback_route(function.path, owned)


def route_declaration(declaration, modules, owned):
    override = DECLARATION_ROUTE_OVERRIDES.get((declaration.path, declaration.name))
    if override:
        return override
    candidates = modules.get(declaration.path, [])
    non_type = [path for path in candidates if not is_type_module(path)]
    if len(non_type) == 1:
        return non_type[0]
    if len(candidates) == 1 and not is_type_module(candidates[0]):
        return candidates[0]
    # A declaration with no C definition follows the header's mechanical name.
    header_as_c = str(Path(declaration.path).with_suffix(".c"))
    return fallback_route(header_as_c, owned)


def local_names(function):
    names = set(re.findall(r"\b([A-Za-z_]\w*)\s*(?:\[[^]]*\])?\s*\(", function.parameters))
    # Parameter names are parsed separately too; this regex handles only the C text
    # shadow check and deliberately over-approximates declarations, never globals.
    parameter_text = function.parameters
    for raw in split_top(parameter_text):
        tokens = re.findall(r"[A-Za-z_]\w*", raw)
        if len(tokens) >= 2:
            names.add(tokens[-1])
    declaration = re.compile(
        r"(?:^|[;{(])\s*(?:static\s+|const\s+|volatile\s+|register\s+)*"
        r"(?:struct\s+\w+|enum\s+\w+|union\s+\w+|[A-Za-z_]\w*(?:\s+[A-Za-z_]\w*)*)"
        r"[\s\*]+([A-Za-z_]\w*)\s*(?:=|;|\[|,)", re.M,
    )
    for match in declaration.finditer(lex_c(function.body, function.path)):
        statement = match.group(0).lstrip(";{( \t\r\n")
        first_word = re.match(r"[A-Za-z_]\w*", statement)
        if first_word and first_word.group() in KEYWORDS:
            continue
        if match.group(1) not in KEYWORDS:
            names.add(match.group(1))
    return names


def global_used(masked, name):
    """C identifier use excluding a struct/union member spelled the same way."""
    for match in re.finditer(rf"\b{re.escape(name)}\b", masked):
        before = masked[:match.start()].rstrip()
        if before.endswith(".") or before.endswith("->"):
            continue
        return True
    return False


def global_writes(masked, name):
    escaped = re.escape(name)
    assignment = rf"\b{escaped}\b(?:\s*\[[^]]+\]|\s*(?:->|\.)\s*[A-Za-z_]\w*)*\s*(?:=|\+=|-=|\*=|/=|%=|\|=|&=|\^=|\+\+|--)"
    if re.search(assignment, masked) or re.search(rf"(?:\+\+|--)\s*{escaped}\b", masked):
        return True
    if re.search(rf"&\s*{escaped}\b", masked):
        return True
    return bool(re.search(rf"\b(?:memset|memcpy|memmove|free|mem_free|string_free)\s*\([^)]*\b{escaped}\b", masked))


def direct_state_requirements(function, globals_by_file, external_globals):
    available = dict(external_globals)
    available.update(globals_by_file.get(function.path, {}))
    shadowed = local_names(function)
    found = {}
    if not function.is_definition:
        return found
    masked_body = lex_c(function.body, function.path)
    for name, global_value in available.items():
        if not global_used(masked_body, name) or name in shadowed:
            continue
        owner = GLOBAL_OWNER_BY_NAME.get(name)
        if function.path == "src/savefile.c" and name in SAVE_BUFFER_GLOBALS:
            owner = "SaveCodec"
        elif owner is None:
            owner = "GameData" if Path(global_value.path).name in PARSER_FALLBACKS else "GameState"
        if not global_value.mutable and owner not in {"Paths", "GameData"}:
            continue
        found[owner] = found.get(owner, False) or global_writes(masked_body, name)
    codec = found.pop("SaveCodec", None)
    if codec is not None:
        if function.name in SAVE_WRITER_DIRECT:
            owner = "SaveWriter"
        elif function.name in SAVE_READER_DIRECT:
            owner = "SaveReader"
        else:
            raise ValueError(f"{function.citation}: direct save buffer access has no reader/writer direction")
        found[owner] = codec
    # These macros expand to Rand_div calls. Their draw is a direct C-level RNG
    # dependency even though the header's macro body is not a C function body.
    if re.search(r"\b(?:randint0|randint1|rand_spread|one_in_)\s*\(", masked_body):
        found["Rng"] = True
    if re.search(r"\bstatic\s+(?!const\b)", masked_body):
        owner = "Rng" if function.path == "src/z-rand.c" else "GameState"
        found[owner] = True
    return found


def parser_entry_functions(all_definitions, source_texts):
    """Named file_parser variables -> the functions their drivers can invoke."""
    by_name = defaultdict(list)
    for function in all_definitions:
        by_name[function.name].append(function)
    entries = {}
    for path, source in source_texts.items():
        masked = lex_c(source, path)
        for match in re.finditer(r"\bstruct\s+file_parser\s+(\w+)\s*=\s*\{", masked):
            opening = masked.find("{", match.start())
            closing = matching(masked, opening, "{", "}")
            fields = split_top(source[opening + 1:closing])
            if len(fields) < 4:
                continue
            names = []
            for field in fields[1:5]:
                found = re.search(r"[A-Za-z_]\w*", lex_c(field, path))
                names.append(found.group() if found and found.group() != "NULL" else None)

            def keys_for(name):
                if not name:
                    return set()
                return {f.key for f in by_name.get(name, []) if f.path == path}

            run_keys = set()
            for name in names[:3]:
                run_keys.update(keys_for(name))
            # The init function registers the callbacks invoked by run/parse_file.
            init_definitions = [f for f in by_name.get(names[0], []) if f.path == path]
            if init_definitions:
                body = lex_c(init_definitions[0].body, path)
                for call in re.finditer(r"\bparser_reg\s*\(", body):
                    opening_call = body.find("(", call.start())
                    arguments = split_top(body[opening_call + 1:matching(body, opening_call)])
                    if len(arguments) >= 3:
                        found = re.search(r"[A-Za-z_]\w*", arguments[-1])
                        if found:
                            run_keys.update(keys_for(found.group()))
            entries[(path, match.group(1))] = {
                "run_parser": run_keys,
                "cleanup_parser": keys_for(names[3] if len(names) > 3 else None),
            }
    return entries


def build_state_requirements(all_definitions, globals_by_file, external_globals, source_texts):
    """Propagate explicit state through the C call graph to a fixed point."""
    definitions_by_name = defaultdict(list)
    for function in all_definitions:
        if function.path.startswith("src/tests/"):
            continue
        if function.path == "src/z-virt.c" and function.name not in RETAINED_Z_VIRT:
            continue  # Rust ownership replaces this API; its fatal allocation policy is not propagated
        definitions_by_name[function.name].append(function)
    direct = {
        function.key: direct_state_requirements(function, globals_by_file, external_globals)
        for function in all_definitions
    }
    requirements = {key: dict(value) for key, value in direct.items()}
    parser_entries = parser_entry_functions(all_definitions, source_texts)
    calls = {}
    for function in all_definitions:
        masked = lex_c(function.body, function.path)
        callees = set()
        for match in re.finditer(r"\b([A-Za-z_]\w*)\s*\(", masked):
            name = match.group(1)
            if name in KEYWORDS:
                continue
            candidates = definitions_by_name.get(name, [])
            same_file = [candidate for candidate in candidates if candidate.path == function.path]
            if same_file:
                candidates = same_file
            else:
                external = [candidate for candidate in candidates if not candidate.is_static]
                if external:
                    candidates = external
            if len(candidates) == 1:
                callees.add(candidates[0].key)
        for driver in ("run_parser", "cleanup_parser"):
            for call in re.finditer(rf"\b{driver}\s*\(", masked):
                opening = masked.find("(", call.start())
                arguments = split_top(masked[opening + 1:matching(masked, opening)])
                named = re.fullmatch(r"&\s*([A-Za-z_]\w*)", arguments[0].strip()) if arguments else None
                if not named:
                    continue
                variable = named.group(1)
                entry = parser_entries.get((function.path, variable))
                if entry is None:
                    external_entries = [
                        value for (path, name), value in parser_entries.items()
                        if name == variable and path != function.path
                    ]
                    if len(external_entries) == 1:
                        entry = external_entries[0]
                if entry is not None:
                    callees.update(entry[driver])
        calls[function.key] = callees
    changed = True
    while changed:
        changed = False
        for function in all_definitions:
            combined = dict(requirements[function.key])
            for callee in calls[function.key]:
                for owner, mutable in requirements.get(callee, {}).items():
                    combined[owner] = combined.get(owner, False) or mutable
            if combined != requirements[function.key]:
                requirements[function.key] = combined
                changed = True
    return requirements, direct


def state_injections(function, parameters, requirements, direct):
    found = dict(requirements.get(function.key, {}))
    direct_found = direct.get(function.key, {})
    # A C player/chunk parameter can satisfy a callee's transitive need. A direct
    # access to the process global still gets its own argument unless shadowed.
    for owner, marker in (("Player", "crate::player::types::Player"), ("Chunk", "crate::types::cave::Chunk<")):
        if owner in found and owner not in direct_found and any(marker in parameter.rust_type for parameter in parameters):
            del found[owner]
    result = []
    used_names = {parameter.name for parameter in parameters}
    for owner, default_name, rust_type, always_mut in STATE_RULES:
        if owner not in found:
            continue
        name = default_name
        if name in used_names:
            name += "_state"
        used_names.add(name)
        mutable = always_mut or found[owner]
        trait = owner in {"Ui", "Log"}
        reference = f"&{'mut ' if mutable else ''}{'dyn ' if trait else ''}{rust_type}"
        result.append(Parameter(name, reference))
    return result


def rust_identifier(name):
    name = snake(name)
    if name in {"self", "super", "crate"}:
        return name + "_arg"
    return f"r#{name}" if name in RUST_KEYWORDS else name


def render_function(function, declaration, resolver, requirements, direct, used_names):
    rust_name = rust_identifier(function.name)
    if rust_name in used_names:
        suffix = pascal(function.path.replace("src/", "").replace(".c", "").replace(".h", ""))
        rust_name += "__" + snake(suffix)
    used_names.add(rust_name)
    c_parameters = resolver.parameters(function.parameters)
    injected = state_injections(function, c_parameters, requirements, direct)
    for parameter in injected:
        parameter.rust_type = resolver.externalize(parameter.rust_type)
    parameters = injected + c_parameters
    names = set()
    for parameter in parameters:
        base = rust_identifier(parameter.name)
        name = base
        suffix = 2
        while name in names:
            name = f"{base}_arg{suffix}"
            suffix += 1
        parameter.name = name
        names.add(name)
    rendered = ", ".join(f"{parameter.name}: {parameter.rust_type}" for parameter in parameters)
    return_type = resolver.resolve(function.return_type)
    # Elision cannot choose a C pointer return's owner when there are zero or
    # several input references. Use one explicit stub lifetime only in that case.
    generic = ""
    if "&" in return_type and rendered.count("&") != 1:
        generic = "<'a>"
        rendered = rendered.replace("&", "&'a ")
        return_type = return_type.replace("&", "&'a ")
    suffix = "" if return_type == "()" else f" -> {return_type}"
    lines = []
    doc = function.doc or (declaration.doc if declaration else "")
    if doc:
        lines.extend(f"/// {line}" if line else "///" for line in doc.splitlines())
    lines.append(f"/// Port of `{function.citation}`.")
    lines.append(f"pub fn {rust_name}{generic}({rendered}){suffix} {{")
    lines.append("    todo!()")
    lines.append("}")
    return "\n".join(lines)


def state_file(opaque):
    lines = [
        "//! Explicit state views used by generated M1 signatures.",
        "//!",
        "//! These empty frames are ownership markers, not game implementations or",
        "//! process globals. The real fields arrive with their owning modules.",
        "",
        "pub trait Ui {}",
        "pub trait Log {}",
        "",
        "pub struct Paths;",
        "pub struct GameData;",
        "pub struct ChunkList;",
        "pub struct Dun;",
        "pub struct Stores;",
        "pub struct Lore;",
        "pub struct ArtifactUpkeep;",
        "pub struct Rng;",
        "pub struct Messages;",
        "pub struct CommandQueue;",
        "pub struct EventBus;",
        "pub struct GameState;",
        "pub struct Terminals;",
        "pub struct VaList;",
        "",
        "#[derive(Clone, Debug, PartialEq)]",
        "pub enum VariadicArg {",
        "    Signed(i64),",
        "    Unsigned(u64),",
        "    Real(f64),",
        "    Text(std::ffi::CString),",
        "    Pointer(usize),",
        "}",
        "",
    ]
    for name in sorted(opaque):
        lines.append("#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]")
        lines.append(f"pub struct Opaque{name};")
    return "\n".join(lines) + "\n"


def generated_block(functions):
    return "\n".join([MARK_BEGIN, "", *functions, MARK_END, ""])


def with_generated_allows(base):
    attributes = [
        "#![allow(dead_code, unused_variables)]",
        "#![allow(clippy::too_many_arguments, clippy::type_complexity, "
        "clippy::doc_lazy_continuation)]",
    ]
    lines = base.splitlines(keepends=True)
    position = 0
    while position < len(lines) and lines[position].startswith("//!"):
        position += 1
    normalized = re.sub(r"\s+", "", base)
    for attribute in reversed(attributes):
        if re.sub(r"\s+", "", attribute) not in normalized:
            lines.insert(position, attribute + "\n")
    return "".join(lines)


def replace_generated(base, functions):
    if MARK_BEGIN in base or MARK_END in base:
        if MARK_BEGIN not in base or MARK_END not in base:
            raise ValueError("unpaired generated signature marker")
        prefix, rest = base.split(MARK_BEGIN, 1)
        _, suffix = rest.split(MARK_END, 1)
        base = prefix.rstrip("\n") + "\n" + suffix.lstrip("\n")
    if not base:
        base = "//! Generated C signature frame; see docs/STUBS.md.\n"
    if not functions:
        return base.rstrip("\n") + "\n"
    return base.rstrip("\n") + "\n\n" + generated_block(functions)


def ensure_module_declaration(base, leaf):
    identifier = rust_identifier(leaf)
    declaration = f"pub mod {identifier};"
    if identifier != leaf:
        base = re.sub(rf"(?m)^pub\s+mod\s+{re.escape(leaf)}\s*;", declaration, base)
    if MARK_BEGIN in base:
        # Declarations belong before the generated function block regardless of
        # whether a domain or its parent was generated first. Canonicalize the
        # whole declaration set so scoped and one-shot output converge.
        pattern = re.compile(r"(?m)^pub\s+mod\s+((?:r#)?\w+)\s*;\n?")
        declarations = {match.group(1) for match in pattern.finditer(base)}
        declarations.add(identifier)
        base = pattern.sub("", base)
        before, after = base.split(MARK_BEGIN, 1)
        after = after.lstrip("\n")
        rendered = "\n".join(f"pub mod {name};" for name in sorted(declarations))
        return before.rstrip("\n") + "\n\n" + rendered + "\n\n" + MARK_BEGIN + "\n\n" + after
    if re.search(rf"(?m)^pub\s+mod\s+{re.escape(identifier)}\s*;", base):
        return base
    matches = list(re.finditer(r"(?m)^pub\s+mod\s+(?:r#)?\w+\s*;", base))
    if matches:
        position = matches[-1].end()
        return base[:position] + "\n" + declaration + base[position:]
    return base.rstrip("\n") + "\n\n" + declaration + "\n"


def module_parent(module):
    """Return (parent source file, Rust leaf name) for a generated module."""
    path = Path(module)
    if path.name == "lib.rs":
        return None
    if path.name == "mod.rs":
        leaf = path.parent.name
        parent = path.parent.parent / "mod.rs"
        if parent == Path("angband/src/mod.rs"):
            parent = Path("angband/src/lib.rs")
        return str(parent), leaf
    if path.parent.name == "src" and module.startswith("frontends/"):
        return str(path.parent / "lib.rs"), path.stem
    return str(path.parent / "mod.rs"), path.stem


def task_paths(task, items):
    if task is None:
        paths = set()
        for task_id in STUB_TASKS:
            paths.update(items[task_id]["owns"])
        paths.update(items["T1.27"]["owns"])
        return paths
    if task not in items:
        raise ValueError(f"unknown task {task}")
    return set(items[task]["owns"])


def task_module_paths(paths):
    result = set()
    for path in paths:
        if path.endswith(".rs") and path not in NON_GENERATED_TYPE_FILES and not path.startswith("angband/tests/"):
            result.add(path)
        elif path == "angband/src/sound/":
            result.add(path + "mod.rs")
        elif path.startswith("frontends/") and path.endswith("/"):
            result.add(path + "src/lib.rs")
    return result


def build_inventory(task=None):
    items = backlog_items()
    _, not_ported_functions = import_backlog().not_ported()
    owned = {path for item in items.values() for path in item["owns"]}
    source_texts = {}
    all_definitions = []
    globals_by_file = {}
    header_declarations = {}
    source_paths = sorted(path for path in (ENGINE / "src").rglob("*") if path.suffix in {".c", ".h"})
    for source_path in source_paths:
        path = str(source_path.relative_to(ENGINE))
        source = source_path.read_text()
        source_texts[path] = source
        definitions = parse_functions(path, source) if path.endswith(".c") else []
        all_definitions.extend(definitions)
        globals_by_file[path] = extract_globals(path, source, definitions)
        if path.endswith(".h") and path.count("/") == 1:
            header_declarations[path] = parse_declarations(path, source)

    definitions_by_name = defaultdict(list)
    for function in all_definitions:
        if not function.path.startswith("src/tests/"):
            definitions_by_name[function.name].append(function)
    declaration_names = {name for declarations in header_declarations.values() for declaration in declarations for name in [declaration.name]}

    internal_files = {path for path in source_texts if Path(path).name in PARSER_FALLBACKS}
    for task_id in STUB_TASKS:
        internal_files.update(path for path in items[task_id]["ports"] if path.endswith(".c"))
    internal_keys = set()
    candidates = [
        function for function in all_definitions
        if function.path in internal_files
        and function.name not in declaration_names
        and function.name not in not_ported_functions.get(function.path, {})
    ]
    candidate_names = {function.name for function in candidates}
    references = defaultdict(set)
    address_references = defaultdict(set)
    # One lexical pass builds the complete reference index. Re-lexing every file
    # for every candidate made the first full audit needlessly quadratic.
    for other_path, other_source in source_texts.items():
        masked = lex_c(other_source, other_path)
        for match in re.finditer(r"\b[A-Za-z_]\w*\b", masked):
            name = match.group()
            if name not in candidate_names:
                continue
            references[name].add(other_path)
            if not masked[match.end():].lstrip().startswith("("):
                address_references[name].add(other_path)
    for function in candidates:
        external_referenced = any(path != function.path for path in references[function.name])
        if not function.is_static or address_references[function.name] or external_referenced:
            internal_keys.add(function.key)

    selected = {}
    declaration_pairs = {}
    excluded = set()
    for header, declarations in sorted(header_declarations.items()):
        for declaration in declarations:
            pair = (header, declaration.name)
            if pair in EXCLUDED_DECLARATIONS or (header == "src/z-virt.h" and declaration.name not in RETAINED_Z_VIRT):
                excluded.add(pair)
                continue
            candidates = definitions_by_name.get(declaration.name, [])
            if len(candidates) > 1:
                preferred = [f for f in candidates if f.path == str(Path(header).with_suffix(".c"))]
                if len(preferred) == 1:
                    candidates = preferred
            if len(candidates) > 1:
                raise ValueError(f"{header}:{declaration.name}: multiple C definitions {[f.path for f in candidates]}")
            if candidates:
                function = candidates[0]
                # Out-of-scope C files stay excluded even when a common header declares them.
                if function.path in {"src/main-ibm.c", "src/main-sdl.c"}:
                    excluded.add(pair)
                    continue
            else:
                function = dataclasses.replace(
                    declaration, declaration_path=header,
                )
            if function.name in not_ported_functions.get(function.path, {}):
                excluded.add(pair)
                continue
            selected[function.key] = function
            declaration_pairs[pair] = function.key
    for key in internal_keys:
        function = next(function for function in all_definitions if function.key == key)
        selected[key] = function

    # Every retained declaration belongs to a review task; no header is silently
    # omitted because the original eight-task list forgot a domain.
    for pair in declaration_pairs:
        if pair in excluded:
            continue
        if not any(pair[0] in items[task_id]["ports"] for task_id in STUB_TASKS):
            raise ValueError(f"{pair[0]}:{pair[1]}: declaration has no stub-review owner")

    modules = module_map()
    parser_routes = parser_destinations(all_definitions, source_texts)
    declaration_for_key = {}
    for pair, key in declaration_pairs.items():
        header, name = pair
        declaration = next(d for d in header_declarations[header] if d.name == name)
        declaration_for_key.setdefault(key, declaration)
    by_module = defaultdict(list)
    for function in selected.values():
        if function.is_definition:
            module = route_definition(function, modules, parser_routes, owned)
        else:
            module = route_declaration(function, modules, owned)
        by_module[module].append(function)
    for module_functions in by_module.values():
        module_functions.sort(key=lambda f: (f.path, f.start_line, f.name))

    selected_paths = task_paths(task, items)
    target_modules = task_module_paths(selected_paths)
    resolvers = {False: TypeResolver(False), True: TypeResolver(True)}
    for path, source in source_texts.items():
        for resolver in resolvers.values():
            resolver.add_callbacks(source, path)

    external_globals = {}
    not_ported = {
        line.split(" ", 1)[0].strip()
        for line in (ROOT / "backlog/not-ported.txt").read_text().splitlines()
        if line.startswith("src/")
    }
    for path, values in globals_by_file.items():
        if path.startswith("src/tests/") or path in not_ported:
            continue
        for name, value in values.items():
            if value.external:
                external_globals.setdefault(name, value)
    requirements, direct = build_state_requirements(
        all_definitions, globals_by_file, external_globals, source_texts,
    )
    # Resolve the complete type inventory before task filtering. T1.27 owns the
    # shared marker file, and later reviews must not need to rewrite it piecemeal.
    for function in selected.values():
        for resolver in resolvers.values():
            resolver.parameters(function.parameters)
            resolver.resolve(function.return_type)
    outputs = {}
    for module in sorted(set(by_module) | target_modules):
        if not is_owned(module, selected_paths):
            continue
        base_path = ROOT / module
        base = base_path.read_text() if base_path.exists() else ""
        if module.startswith("frontends/") and not base:
            base = (
                "//! Generated C signature frame; see docs/STUBS.md.\n"
                "#![allow(dead_code, unused_variables)]\n"
            )
        resolver = resolvers[module.startswith("frontends/")]
        used_names = set()
        rendered = []
        for function in by_module.get(module, []):
            declaration = declaration_for_key.get(function.key)
            rendered.append(render_function(
                function, declaration, resolver, requirements, direct, used_names,
            ))
        outputs[module] = replace_generated(with_generated_allows(base), rendered)
    # Usually this is already identical. A review that corrects a type mapping
    # must regenerate the shared markers and own that deliberate correction.
    outputs["angband/src/types/state.rs"] = state_file(resolvers[False].opaque)
    frontend_roots = {
        module.split("/src/", 1)[0] for module in by_module
        if module.startswith("frontends/") and is_owned(module, selected_paths)
    }
    for frontend_root in sorted(frontend_roots):
        outputs[f"{frontend_root}/src/state.rs"] = state_file(resolvers[True].opaque)

    # Declare every generated leaf, including empty modules, but only through a
    # parent root the selected task owns. A manually maintained C record frame is
    # declared but never overwritten (ui/types.rs).
    declaration_modules = set(outputs)
    declaration_modules.update(
        path for path in NON_GENERATED_TYPE_FILES if is_owned(path, selected_paths)
    )
    for module in sorted(declaration_modules):
        relation = module_parent(module)
        if relation is None:
            continue
        parent, leaf = relation
        if parent == module or not is_owned(parent, selected_paths):
            continue
        base = outputs.get(parent)
        if base is None:
            parent_path = ROOT / parent
            base = parent_path.read_text() if parent_path.exists() else ""
        outputs[parent] = ensure_module_declaration(base, leaf)
    if task is None:
        unselected = sorted(set(by_module) - set(outputs))
        if unselected:
            raise ValueError(f"functions routed outside the complete output set: {unselected}")
    return Inventory(
        functions=list(selected.values()), declaration_pairs=declaration_pairs,
        excluded_declarations=excluded, internal_keys=internal_keys,
        by_module=dict(by_module), outputs=outputs,
        declarations_seen=sum(len(value) for value in header_declarations.values()),
        header_declarations=header_declarations,
    )


def format_outputs(outputs):
    """Rustfmt the exact candidate bytes in isolation, including in --check mode."""
    if not outputs:
        return outputs
    with tempfile.TemporaryDirectory(prefix="angband-stub-rustfmt-") as temporary:
        temporary_path = Path(temporary)
        files = []
        for relative, text in sorted(outputs.items()):
            path = temporary_path / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
            files.append(str(path))
        result = subprocess.run(
            ["rustfmt", "--edition", "2021", "--config", "skip_children=true", *files],
            capture_output=True, text=True,
        )
        if result.returncode:
            raise ValueError(f"rustfmt rejected generated output:\n{result.stderr}")
        return {
            relative: (temporary_path / relative).read_text()
            for relative in outputs
        }


def write_outputs(outputs, write):
    changed = []
    for relative, expected in sorted(outputs.items()):
        path = ROOT / relative
        current = path.read_text() if path.exists() else None
        if current == expected:
            continue
        if not write:
            changed.append(relative)
            continue
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(expected)
        changed.append(relative)
    return changed


def self_test():
    header = r'''
#ifndef TEST_H
#define TEST_H
/** Example doc. */
extern int first(const char *value);
void formatted(const char *format, ...) ATTRIBUTE ((format (printf, 1, 2)));
#endif
'''
    declarations = parse_declarations("src/test.h", header)
    assert [function.name for function in declarations] == ["first", "formatted"]
    source = r'''
/** Example doc. */
static int draw(char *name, int values[2]) { return values[0]; }
const char *text(const char *value) { /* ) */ return value; }
static int callback(bool (*predicate)(const struct object *obj)) { return 0; }
#ifdef RANDNAME_TESTING
bool duplicate(void) { return true; }
#endif
'''
    parsed = parse_functions("src/test.c", source)
    assert [function.name for function in parsed] == ["draw", "text", "callback"]
    assert parsed[0].start_line == 3 and parsed[0].doc == "Example doc."
    resolver = TypeResolver()
    assert resolver.parameters(parsed[0].parameters)[1].rust_type == "Option<&mut i32>"
    assert resolver.parameters(parsed[1].parameters)[0].rust_type == "Option<&std::ffi::CStr>"
    assert "Option<&dyn Fn(" in resolver.parameters(parsed[2].parameters)[0].rust_type
    assert "Chunk<crate::obj::types::Object" in resolver.resolve("struct chunk *")
    assert resolver.resolve("struct random") == "crate::types::misc::RandomValue"
    resolver.add_callbacks(
        "typedef void game_event_handler(game_event_type type, game_event_data *data, void *user);",
        "src/game-event.h",
    )
    event_callback = resolver.resolve("game_event_handler *")
    assert event_callback.startswith("Option<&dyn Fn(")
    assert "types::event::GameEventData" in event_callback and "mut Option" not in event_callback
    non_parser = parse_functions("src/mon-summon.c", "int summon_name_to_idx(void) { return 0; }")[0]
    assert route_definition(
        non_parser, {"src/mon-summon.c": ["angband/src/data/summon.rs"]}, {}, set(),
    ) == "angband/src/mon/summon.rs"
    registered_parser = parse_functions("src/mon-summon.c", "int run_parse_summon(void) { return 0; }")[0]
    assert route_definition(
        registered_parser, {}, {("src/mon-summon.c", "run_parse_summon"): "summon"}, set(),
    ) == "angband/src/data/summon.rs"
    globals_source = r'''
enum { DIR_NONE = 5, DIR_SE = 3 };
void qp_flush(struct priority_queue *qp, void (*payload_free)(void *));
extern bool (*real_hook)(const char *prompt);
'''
    globals_found = extract_globals("src/test.h", globals_source, [])
    assert set(globals_found) == {"real_hook"}
    rng_function = parse_functions(
        "src/test.c", "int roll(void) { return one_in_(2); }",
    )[0]
    assert direct_state_requirements(rng_function, {}, {}) == {"Rng": True}
    target_source = "static bool target_set;\nbool target_is_set(void) { return target_set; }\n"
    target_function = parse_functions("src/target.c", target_source)[0]
    target_globals = {"src/target.c": {"target_set": Global("target_set", "src/target.c", True, False)}}
    assert direct_state_requirements(target_function, target_globals, {}) == {"Target": False}
    member_function = parse_functions(
        "src/test.c", "void free_member(struct object *obj) { mem_free(obj->curses); }",
    )[0]
    member_globals = {"src/test.c": {"curses": Global("curses", "src/test.c", True, False)}}
    assert direct_state_requirements(member_function, member_globals, {}) == {}
    global_function = parse_functions(
        "src/test.c", "void clear_curses(void) { curses = NULL; }",
    )[0]
    assert direct_state_requirements(global_function, member_globals, {}) == {"GameData": True}
    parser_source = r'''
int parse_store(struct parser *p) { stores = NULL; return 0; }
int init_parse_store(void) { parser_reg(p, "store str feat", parse_store); return 0; }
int run_parse_store(void) { return z_info->store_max; }
int finish_parse_store(void) { return 0; }
void cleanup_store(void) { }
struct file_parser store_parser = { "store", init_parse_store, run_parse_store, finish_parse_store, cleanup_store };
void store_init(void) { run_parser(&store_parser); }
void unrelated(void) { }
'''
    parser_functions = parse_functions("src/store.c", parser_source)
    external = {
        "stores": Global("stores", "src/store.c", True, True),
        "z_info": Global("z_info", "src/store.c", True, True),
    }
    propagated, _ = build_state_requirements(
        parser_functions, {}, external, {"src/store.c": parser_source},
    )
    store_init = next(f for f in parser_functions if f.name == "store_init")
    unrelated = next(f for f in parser_functions if f.name == "unrelated")
    assert propagated[store_init.key]["GameData"] is False
    assert propagated[store_init.key]["Stores"] is True
    assert propagated[unrelated.key] == {}
    first = replace_generated("", ["pub fn one() {\n    todo!()\n}"])
    assert replace_generated(first, ["pub fn one() {\n    todo!()\n}"]) == first
    assert snake("Rand_normal") == "rand_normal"
    assert not task_module_paths({"angband/tests/types_ui.rs"})
    print("gen-stubs self-test: declarations, attributes, preprocessor, pointers, callbacks and idempotence pass")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare exact output bytes without writing")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--task", help="generate only this stub review's owned modules")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    inventory = build_inventory(args.task)
    inventory.outputs = format_outputs(inventory.outputs)
    changed = write_outputs(inventory.outputs, write=not args.check)
    if args.check and changed:
        print("generated signature files differ:", file=sys.stderr)
        for path in changed:
            print(f"  {path}", file=sys.stderr)
        return 1
    print(
        f"stubs: {len(inventory.functions)} unique functions; "
        f"{inventory.declarations_seen} declarations; {len(inventory.internal_keys)} internal candidates; "
        f"{len(inventory.outputs)} selected files; "
        f"{'check clean' if args.check else f'{len(changed)} files changed'}"
    )
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, UnicodeError, ValueError, AssertionError) as error:
        print(f"gen-stubs.py: {error}", file=sys.stderr)
        sys.exit(2)
