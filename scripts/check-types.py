#!/usr/bin/env python3
"""Compare M1's Rust lists and records with the pinned C headers.

Run from any directory:
    python3 scripts/check-types.py
    python3 scripts/check-types.py --engine-root /path/to/angband

The comparison is deliberately strict about field order, integer/container type,
fixed array capacity and every X-macro argument. Pointer ownership/ID mappings
are explicit below; an unrecognised mapping is an error.
"""

import argparse
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]


def strip_comments(text):
    out = []
    i = 0
    state = "code"
    while i < len(text):
        if state == "code":
            if text.startswith("/*", i):
                state, i = "block", i + 2
                out.extend("  ")
            elif text.startswith("//", i):
                state, i = "line", i + 2
                out.extend("  ")
            elif text[i] == '"':
                state = "string"
                out.append(text[i])
                i += 1
            elif text[i] == "'":
                state = "char"
                out.append(text[i])
                i += 1
            else:
                out.append(text[i])
                i += 1
        elif state == "block":
            if text.startswith("*/", i):
                state, i = "code", i + 2
                out.extend("  ")
            else:
                out.append("\n" if text[i] == "\n" else " ")
                i += 1
        elif state == "line":
            if text[i] == "\n":
                state = "code"
                out.append("\n")
            else:
                out.append(" ")
            i += 1
        else:
            quote = '"' if state == "string" else "'"
            out.append(text[i])
            if text[i] == "\\" and i + 1 < len(text):
                i += 1
                out.append(text[i])
            elif text[i] == quote:
                state = "code"
            i += 1
    return "".join(out)


def matching(text, start, opening="{", closing="}"):
    assert text[start] == opening
    depth = 0
    state = "code"
    i = start
    while i < len(text):
        c = text[i]
        if state == "code":
            if c == '"':
                state = "string"
            elif c == "'":
                state = "char"
            elif c == opening:
                depth += 1
            elif c == closing:
                depth -= 1
                if depth == 0:
                    return i
        else:
            quote = '"' if state == "string" else "'"
            if c == "\\":
                i += 1
            elif c == quote:
                state = "code"
        i += 1
    raise ValueError("unclosed delimiter")


def split_top(text, delimiter=","):
    result = []
    start = 0
    depths = {"(": 0, "[": 0, "{": 0}
    pairs = {")": "(", "]": "[", "}": "{"}
    state = "code"
    i = 0
    while i < len(text):
        c = text[i]
        if state == "code":
            if c == '"':
                state = "string"
            elif c == "'":
                state = "char"
            elif c in depths:
                depths[c] += 1
            elif c in pairs:
                depths[pairs[c]] -= 1
            elif c == delimiter and not any(depths.values()):
                result.append(text[start:i])
                start = i + 1
        else:
            quote = '"' if state == "string" else "'"
            if c == "\\":
                i += 1
            elif c == quote:
                state = "code"
        i += 1
    result.append(text[start:])
    return result


def canonical_arguments(text):
    """Remove formatting whitespace without changing strings or token boundaries."""
    out = []
    i = 0
    state = "code"
    pending_space = False
    while i < len(text):
        c = text[i]
        if state == "code":
            if c.isspace():
                pending_space = True
                i += 1
                continue
            if pending_space and out and (out[-1].isalnum() or out[-1] == "_") and (c.isalnum() or c == "_"):
                out.append(" ")
            pending_space = False
            out.append(c)
            if c == '"':
                state = "string"
            elif c == "'":
                state = "char"
        else:
            out.append(c)
            quote = '"' if state == "string" else "'"
            if c == "\\" and i + 1 < len(text):
                i += 1
                out.append(text[i])
            elif c == quote:
                state = "code"
        i += 1
    return "".join(out).strip()


def macro_entries(text, invocation=None):
    """Return (macro, canonical arguments), retaining strings and nesting."""
    text = strip_comments(text)
    pattern = invocation or r"(?m)^[ \t]*([A-Z][A-Z0-9_]*)\s*\("
    starts = list(re.finditer(pattern, text))
    result = []
    for match in starts:
        macro = match.group(1) if match.groups() else "$m"
        open_paren = text.find("(", match.start(), match.end())
        close = matching(text, open_paren, "(", ")")
        result.append((macro, canonical_arguments(text[open_paren + 1:close])))
    return result


def constant_token(arguments):
    parts = [p.strip() for p in split_top(arguments)]
    token = parts[0]
    if not re.fullmatch(r"[A-Z0-9][A-Z0-9_]*", token):
        token = parts[-1].upper() if token.startswith('"') else token.upper()
    return token


RECORDS = {
    "z-type.h": {
        "loc": ("misc.rs", "Loc"),
        "grouper": ("misc.rs", "Grouper"),
        "point_set": ("misc.rs", "PointSet"),
    },
    "cave.h": {
        "feature": ("cave.rs", "Feature"),
        "grid_data": ("cave.rs", "GridData"),
        "square": ("cave.rs", "Square"),
        "heatmap": ("cave.rs", "Heatmap"),
        "connector": ("cave.rs", "Connector"),
        "chunk": ("cave.rs", "Chunk"),
    },
    "game-event.h": {
        "message": ("event.rs", "EventMessage"),
        "birthstage": ("event.rs", "EventBirthstage"),
        "birthpoints": ("event.rs", "EventBirthpoints"),
        "explosion": ("event.rs", "EventExplosion"),
        "bolt": ("event.rs", "EventBolt"),
        "missile": ("event.rs", "EventMissile"),
        "size": ("event.rs", "EventSize"),
        "tunnel": ("event.rs", "EventTunnel"),
        "hack_map": ("event.rs", "EventHackMap"),
    },
    "option.h": {"player_options": ("option.rs", "PlayerOptions")},
    "target.h": {"target": ("target.rs", "Target")},
    "trap.h": {
        "trap_kind": ("trap.rs", "TrapKind"),
        "trap": ("trap.rs", "Trap"),
    },
    "store.h": {
        "object_buy": ("store.rs", "ObjectBuy"),
        "owner": ("store.rs", "Owner"),
        "store": ("store.rs", "Store"),
    },
    "score.h": {"high_score": ("score.rs", "HighScore")},
    "init.h": {
        "critical_level": ("misc.rs", "CriticalLevel"),
        "o_critical_level": ("misc.rs", "OCriticalLevel"),
        "angband_constants": ("misc.rs", "AngbandConstants"),
        "init_module": ("misc.rs", "InitModule"),
    },
    "generate.h": {
        "pit_monster_profile": ("misc.rs", "PitMonsterProfile"),
        "pit_color_profile": ("misc.rs", "PitColorProfile"),
        "pit_forbidden_monster": ("misc.rs", "PitForbiddenMonster"),
        "pit_profile": ("misc.rs", "PitProfile"),
        "dun_data": ("misc.rs", "DunData"),
        "tunnel_profile": ("misc.rs", "TunnelProfile"),
        "streamer_profile": ("misc.rs", "StreamerProfile"),
        "cave_profile": ("misc.rs", "CaveProfile"),
        "room_profile": ("misc.rs", "RoomProfile"),
        "vault": ("misc.rs", "Vault"),
        "room_template": ("misc.rs", "RoomTemplate"),
    },
    "grafmode.h": {"_graphics_mode": ("misc.rs", "GraphicsMode")},
    "hint.h": {"hint": ("misc.rs", "Hint")},
    "object.h": {
        "effect": ("../obj/types.rs", "Effect"),
        "chest_trap": ("../obj/types.rs", "ChestTrap"),
        "brand": ("../obj/types.rs", "Brand"),
        "slay": ("../obj/types.rs", "Slay"),
        "curse": ("../obj/types.rs", "Curse"),
        "element_info": ("../obj/types.rs", "ElementInfo"),
        "activation": ("../obj/types.rs", "Activation"),
        "object_base": ("../obj/types.rs", "ObjectBase"),
        "object_kind": ("../obj/types.rs", "ObjectKind"),
        "artifact": ("../obj/types.rs", "Artifact"),
        "artifact_upkeep": ("../obj/types.rs", "ArtifactUpkeep"),
        "poss_item": ("../obj/types.rs", "PossItem"),
        "ego_item": ("../obj/types.rs", "EgoItem"),
        "curse_data": ("../obj/types.rs", "CurseData"),
        "object": ("../obj/types.rs", "Object"),
        "flavor": ("../obj/types.rs", "Flavor"),
    },
    "obj-properties.h": {"obj_property": ("../obj/types.rs", "ObjProperty")},
    "monster.h": {
        "monster_flag": ("../mon/types.rs", "MonsterFlag"),
        "monster_blow": ("../mon/types.rs", "MonsterBlow"),
        "monster_pain": ("../mon/types.rs", "MonsterPain"),
        "monster_spell_level": ("../mon/types.rs", "MonsterSpellLevel"),
        "monster_spell": ("../mon/types.rs", "MonsterSpell"),
        "monster_altmsg": ("../mon/types.rs", "MonsterAltmsg"),
        "monster_base": ("../mon/types.rs", "MonsterBase"),
        "monster_drop": ("../mon/types.rs", "MonsterDrop"),
        "monster_friends": ("../mon/types.rs", "MonsterFriends"),
        "monster_friends_base": ("../mon/types.rs", "MonsterFriendsBase"),
        "monster_group_info": ("../mon/types.rs", "MonsterGroupInfo"),
        "monster_mimic": ("../mon/types.rs", "MonsterMimic"),
        "monster_shape": ("../mon/types.rs", "MonsterShape"),
        "monster_race": ("../mon/types.rs", "MonsterRace"),
        "monster_learned_player": ("../mon/types.rs", "MonsterLearnedPlayer"),
        "monster": ("../mon/types.rs", "Monster"),
    },
    "mon-blows.h": {
        "blow_message": ("../mon/types.rs", "BlowMessage"),
        "blow_method": ("../mon/types.rs", "BlowMethod"),
        "melee_effect_handler_context_s": ("../mon/types.rs", "MeleeEffectHandlerContext"),
        "blow_effect": ("../mon/types.rs", "BlowEffect"),
    },
    "mon-summon.h": {
        "monster_base_list": ("../mon/types.rs", "MonsterBaseList"),
        "summon": ("../mon/types.rs", "Summon"),
    },
    "mon-lore.h": {"monster_lore": ("../mon/types.rs", "MonsterLore")},
    "mon-group.h": {
        "mon_group_list_entry": ("../mon/types.rs", "MonGroupListEntry"),
        "monster_group": ("../mon/types.rs", "MonsterGroup"),
    },
    "player.h": {
        "quest": ("../player/types.rs", "Quest"),
        "equip_slot": ("../player/types.rs", "EquipSlot"),
        "player_body": ("../player/types.rs", "PlayerBody"),
        "player_race": ("../player/types.rs", "PlayerRace"),
        "player_blow": ("../player/types.rs", "PlayerBlow"),
        "player_shape": ("../player/types.rs", "PlayerShape"),
        "start_item": ("../player/types.rs", "StartItem"),
        "magic_realm": ("../player/types.rs", "MagicRealm"),
        "class_spell": ("../player/types.rs", "ClassSpell"),
        "class_book": ("../player/types.rs", "ClassBook"),
        "class_magic": ("../player/types.rs", "ClassMagic"),
        "player_class": ("../player/types.rs", "PlayerClass"),
        "player_ability": ("../player/types.rs", "PlayerAbility"),
        "history_entry": ("../player/types.rs", "HistoryEntry"),
        "history_chart": ("../player/types.rs", "HistoryChart"),
        "player_history": ("../player/types.rs", "PlayerHistory"),
        "player_state": ("../player/types.rs", "PlayerState"),
        "player_upkeep": ("../player/types.rs", "PlayerUpkeep"),
        "player": ("../player/types.rs", "Player"),
    },
    "player-history.h": {"history_info": ("../player/types.rs", "HistoryInfo")},
    "player-timed.h": {
        "timed_grade": ("../player/types.rs", "TimedGrade"),
        "timed_failure": ("../player/types.rs", "TimedFailure"),
        "timed_effect_data": ("../player/types.rs", "TimedEffectData"),
        "timed_effect_parse_state": ("../player/types.rs", "TimedEffectParseState"),
    },
}

PRIMITIVES = {
    "int": "i32",
    "unsigned int": "u32",
    "int16_t": "i16",
    "uint16_t": "u16",
    "int32_t": "i32",
    "uint32_t": "u32",
    "uint8_t": "u8",
    "size_t": "usize",
    "bool": "bool",
    "wchar_t": "Wchar",
    "bitflag": "Bitflag",
    "random_value": "RandomValue",
    "my_rational": "MyRational",
    "struct my_rational": "MyRational",
    "enum grid_light_level": "GridLightLevel",
    "enum monster_group_role": "MonsterGroupRole",
    "enum monster_altmsg_type": "MonsterAltmsgType",
    "quark_t": "usize",
}

IDS = {
    "struct feature": "FeatureId",
    "struct object": "ObjectId",
    "struct object_kind": "ObjectKindId",
    "struct monster": "MonsterId",
    "struct player": "PlayerId",
    "struct monster_group": "MonsterGroupId",
    "struct monster_race": "MonsterRaceId",
    "struct monster_base": "MonsterBaseId",
    "struct trap": "TrapId",
    "struct trap_kind": "TrapKindId",
    "struct effect": "EffectId",
    "struct owner": "OwnerId",
    "struct cave_profile": "CaveProfileId",
    "struct pit_profile": "PitProfileId",
    "void": "HostDataId",
    "struct connector": "ConnectorId",
}

BOXED = {
    "struct critical_level": "CriticalLevel",
    "struct o_critical_level": "OCriticalLevel",
    "struct hint": "Hint",
    "struct object_buy": "ObjectBuy",
    "struct pit_monster_profile": "PitMonsterProfile",
    "struct pit_color_profile": "PitColorProfile",
    "struct pit_forbidden_monster": "PitForbiddenMonster",
    "struct pit_profile": "PitProfile",
    "struct room_profile": "RoomProfile",
    "struct vault": "Vault",
    "struct room_template": "RoomTemplate",
    "struct _graphics_mode": "GraphicsMode",
}

RUST_NAMES = {}
for records in RECORDS.values():
    for c_name, (_, rust_name) in records.items():
        RUST_NAMES["struct " + c_name] = rust_name


def vec_of(base, pointers):
    value = base
    for _ in range(pointers):
        value = f"Vec<{value}>"
    return value


def expected_type(record, field, base, pointers, array):
    """The one sanctioned C declaration -> Rust field mapping."""
    base = " ".join(re.sub(r"\bconst\b", "", base).split())
    if base == "function":
        return "Option<ModuleLifecycle>"
    if base == "cave_builder":
        return "Option<CaveBuilder>"
    if base == "room_builder":
        return "Option<RoomBuilder>"
    if base == "dice_t":
        return "Option<DiceId>"
    if array:
        if base == "char" and pointers == 0:
            return f"StrBuf<{array}>"
        if base == "char" and pointers == 1:
            return f"[Option<String>; {array}]"
        inner = PRIMITIVES.get(base) or RUST_NAMES.get(base)
        if inner is None:
            raise ValueError(f"no array mapping for {record}.{field}: {base}")
        if pointers:
            raise ValueError(f"unexpected pointer array for {record}.{field}")
        return f"[{inner}; {array}]"
    if base == "char":
        if pointers == 1:
            return "Option<String>"
        if pointers == 2:
            return "Vec<Option<String>>"
        raise ValueError(f"unsupported char mapping for {record}.{field}")

    # Record-specific distinctions between owning, aliased and arena pointers.
    overrides = {
        ("Chunk", "objects"): "Vec<Option<O>>",
        ("Chunk", "monsters"): "Vec<Option<M>>",
        ("Store", "owners"): "Option<Box<Owner>>",
        ("Store", "owner"): "Option<OwnerId>",
        ("Owner", "next"): "Option<Box<Owner>>",
        ("DunData", "profile"): "Option<CaveProfileId>",
        ("DunData", "pit_type"): "Option<PitProfileId>",
        ("DunData", "curr_join"): "Option<ConnectorId>",
        ("Trap", "next"): "Option<TrapId>",
        ("Square", "info"): "[Bitflag; SQUARE_SIZE]",
        ("Connector", "info"): "[Bitflag; SQUARE_SIZE]",
        ("MonsterLore", "blows"): "Vec<MonsterBlow>",
        ("MonsterRace", "blow"): "Vec<MonsterBlow>",
        ("Object", "curses"): "Vec<CurseData>",
        ("ClassBook", "spells"): "Vec<ClassSpell>",
        ("ClassMagic", "books"): "Vec<ClassBook>",
        ("PlayerHistory", "entries"): "Vec<HistoryInfo>",
        # T2.24: one owned upkeep and one owned rune-knowledge object per player,
        # and an object reference that may point into any container
        ("Player", "upkeep"): "Box<PlayerUpkeep>",
        ("Player", "obj_k"): "Option<Box<Object>>",
        ("PlayerUpkeep", "object"): "Option<ObjectRef>",
        ("EventMissile", "obj"): "Option<ObjectRef>",
        ("PlayerUpkeep", "quiver"): "Vec<Option<ObjectId>>",
        ("PlayerUpkeep", "inven"): "Vec<Option<ObjectId>>",
    }
    if (record, field) in overrides:
        return overrides[(record, field)]
    if base == "struct owner" and field == "next":
        return "Option<Box<Owner>>"
    if base == "struct cave_profile" and field == "next":
        return "Option<Box<CaveProfile>>"
    if base in BOXED:
        return f"Option<Box<{BOXED[base]}>>"
    if base in IDS:
        if pointers == 1:
            return f"Option<{IDS[base]}>"
        if base == "struct object_kind" and pointers == 2:
            return "Vec<ObjectKindId>"
        if base == "struct monster_group" and pointers == 2:
            return "Vec<Option<MonsterGroupId>>"
        raise ValueError(f"unsupported ID array mapping for {record}.{field}: {base}")
    if base in PRIMITIVES:
        value = PRIMITIVES[base]
        if pointers:
            return vec_of(value, pointers)
        return value
    if base in RUST_NAMES:
        value = RUST_NAMES[base]
        if pointers == 0:
            return value
        if base == "struct loc":
            return vec_of(value, pointers)
        if pointers == 1:
            return f"Option<{value}Id>"
        if base == "struct square" and pointers == 2:
            return "Vec<Vec<Square>>"
        if base == "struct object_kind" and pointers == 2:
            return "Vec<ObjectKindId>"
        if base == "struct monster_group" and pointers == 2:
            return "Vec<Option<MonsterGroupId>>"
        if base == "struct object" and pointers == 2:
            return "Vec<Vec<ObjectId>>"
    raise ValueError(
        f"no Rust mapping for {record}.{field}: {base} pointers={pointers} array={array}"
    )


def c_declarations(body):
    """Yield field name, base, pointer count and array expression in C order."""
    for declaration in split_top(body, ";"):
        declaration = " ".join(declaration.split())
        if not declaration:
            continue
        function = re.search(r"\(\*(\w+)\)\s*\([^)]*\)", declaration)
        if function:
            yield function.group(1), "function", 1, None
            continue
        pieces = split_top(declaration)
        base = None
        for piece_index, piece in enumerate(pieces):
            piece = piece.strip()
            match = re.match(r"(.*?)\b(r#)?([A-Za-z_]\w*)\s*(?:\[([^]]+)\])?$", piece)
            if not match:
                raise ValueError(f"cannot parse C field declaration: {declaration}")
            prefix, _, field, array = match.groups()
            if piece_index == 0:
                pointer_prefix = prefix
                base = prefix.replace("*", " ").strip()
                base = " ".join(base.split())
                pointers = prefix.count("*")
            else:
                pointer_prefix = prefix
                pointers = prefix.count("*")
            yield field, base, pointers, array


def c_records(text):
    text = strip_comments(text)
    pattern = re.compile(r"\bstruct(?:\s+(\w+))?\s*\{")
    for match in pattern.finditer(text):
        c_name = match.group(1)
        open_brace = text.find("{", match.start(), match.end())
        close = matching(text, open_brace)
        trailing = text[close + 1:text.find(";", close + 1)]
        if c_name is None:
            names = re.findall(r"[A-Za-z_]\w*", trailing)
            c_name = names[-1] if names else None
        if c_name:
            yield c_name, text[open_brace + 1:close]


def rust_records(text):
    pattern = re.compile(r"\bpub\s+struct\s+(\w+)(?:\s*<[^>]*>)?\s*\{")
    for match in pattern.finditer(text):
        name = match.group(1)
        open_brace = text.find("{", match.start(), match.end())
        close = matching(text, open_brace)
        body = text[open_brace + 1:close]
        fields = []
        for line in body.splitlines():
            field = re.match(r"\s*pub\s+(r#)?(\w+)\s*:\s*([^,]+),\s*$", line)
            if field:
                fields.append((field.group(2), "".join(field.group(3).split())))
        yield name, fields


def snake(name):
    first = re.sub(r"(.)([A-Z][a-z]+)", r"\1_\2", name)
    return re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", first).lower()


def check_lists(engine, rust, errors):
    checked_entries = 0
    files = sorted((engine / "src").glob("list-*.h"))
    expected_modules = set()
    for c_path in files:
        slug = c_path.stem.removeprefix("list-").replace("-", "_")
        expected_modules.add(slug)
        rust_path = rust / "list" / f"{slug}.rs"
        if not rust_path.exists():
            errors.append(f"{c_path.name}: missing {rust_path.relative_to(ROOT)}")
            continue
        c_entries = macro_entries(c_path.read_text())
        r_text = rust_path.read_text()
        r_entries = macro_entries(r_text, r"\$m!\s*\(")
        r_args = [args for _, args in r_entries]
        c_args = [args for _, args in c_entries]
        if c_args != r_args:
            errors.append(f"{c_path.name}: macro entries/arguments differ")
        macro = c_entries[0][0]
        prefix = {"effects": "EF", "options": "OPT"}.get(slug, macro)
        count = re.search(rf"pub const {prefix}_COUNT: usize = (\d+);", r_text)
        if not count or int(count.group(1)) != len(c_entries):
            errors.append(f"{c_path.name}: wrong {prefix}_COUNT")
        offset = {
            "effects": 1, "object_flags": 1, "object_modifiers": 5,
            "projections": 25, "room_flags": 1,
        }.get(slug, 0)
        if slug not in ("dun_profiles", "rooms"):
            for index, (_, arguments) in enumerate(c_entries):
                name = f"{prefix}_{constant_token(arguments)}"
                expected = index + offset
                found = re.search(rf"pub const {name}: i32 = (\d+);", r_text)
                if not found or int(found.group(1)) != expected:
                    errors.append(f"{c_path.name}: wrong or missing {name} = {expected}")
        extra = {
            "effects": ["pub const EF_NONE: i32 = 0;", "pub const EF_MAX: i32 = 113;"],
            "elements": ["pub const ELEM_MAX: i32 = 25;"],
            "equip_slots": ["pub const EQUIP_MAX: i32 = 12;"],
            "history_types": ["pub const HIST_MAX: i32 = 11;"],
            "ignore_types": ["pub const ITYPE_MAX: i32 = 27;"],
            "message": ["pub const SOUND_MAX: i32 = MSG_MAX;"],
            "mon_race_flags": ["pub const RF_MAX: i32 = 85;"],
            "mon_temp_flags": ["pub const MFLAG_MAX: i32 = 11;"],
            "object_flags": ["pub const OF_NONE: i32 = 0;"],
            "object_modifiers": ["pub const OBJ_MOD_MAX: i32 = 16;"],
            "origins": ["pub const ORIGIN_MAX: i32 = 26;"],
            "options": ["pub const OPT_MAX: i32 = 46;"],
            "parser_errors": ["pub const PARSE_ERROR_MAX: i32 = 65;"],
            "player_flags": ["pub const PF_MAX: i32 = 18;"],
            "player_timed": ["pub const TMD_MAX: i32 = 53;"],
            "projections": ["pub const PROJ_MAX: i32 = 56;"],
            "room_flags": ["pub const ROOMF_NONE: i32 = 0;"],
            "stats": ["pub const STAT_MAX: i32 = 5;"],
            "terrain": ["pub const FEAT_MAX: i32 = 25;"],
            "terrain_flags": ["pub const TF_MAX: i32 = 32;"],
            "trap_flags": ["pub const TRF_MAX: i32 = 15;"],
            "tvals": ["pub const TV_MAX: i32 = 36;"],
        }.get(slug, [])
        if slug == "object_modifiers":
            for index, (_, arguments) in enumerate(macro_entries((engine / "src/list-stats.h").read_text())):
                extra.append(f"pub const OBJ_MOD_{constant_token(arguments)}: i32 = {index};")
        elif slug == "projections":
            for index, (_, arguments) in enumerate(macro_entries((engine / "src/list-elements.h").read_text())):
                extra.append(f"pub const PROJ_{constant_token(arguments)}: i32 = {index};")
        for declaration in extra:
            if declaration not in r_text:
                errors.append(f"{c_path.name}: missing/different `{declaration}`")
        checked_entries += len(c_entries)
    actual_modules = {p.stem for p in (rust / "list").glob("*.rs") if p.name != "mod.rs"}
    if actual_modules != expected_modules:
        errors.append(f"list modules differ: {sorted(actual_modules ^ expected_modules)}")
    mod_text = (rust / "list/mod.rs").read_text()
    for slug in sorted(expected_modules):
        if mod_text.count(f"pub mod {slug};") != 1:
            errors.append(f"list/mod.rs: missing or duplicate declaration of {slug}")
    return len(files), checked_entries


def check_records(engine, rust, errors):
    struct_count = 0
    field_count = 0
    for header, records in RECORDS.items():
        c_text = (engine / "src" / header).read_text()
        found_c = dict(c_records(c_text))
        rust_cache = {}
        for c_name, (filename, rust_name) in records.items():
            if c_name not in found_c:
                errors.append(f"{header}: claimed C struct {c_name} was not found")
                continue
            if filename not in rust_cache:
                rust_cache[filename] = dict(rust_records((rust / "types" / filename).read_text()))
            rust_fields = rust_cache[filename].get(rust_name)
            if rust_fields is None:
                errors.append(f"{header}:{c_name}: missing Rust {rust_name} in {filename}")
                continue
            expected = []
            try:
                for field, base, pointers, array in c_declarations(found_c[c_name]):
                    ty = expected_type(rust_name, field, base, pointers, array)
                    expected.append((snake(field), "".join(ty.split())))
            except ValueError as exc:
                errors.append(str(exc))
                continue
            if expected != rust_fields:
                errors.append(
                    f"{header}:{c_name} -> {rust_name}: fields differ\n"
                    f"  C/Rust expected: {expected}\n  actual Rust: {rust_fields}"
                )
            struct_count += 1
            field_count += len(expected)
    return struct_count, field_count


def check_event_enum(engine, rust, errors):
    c_text = strip_comments((engine / "src/game-event.h").read_text())
    c_match = re.search(r"typedef\s+enum\s+game_event_type\s*\{", c_text)
    c_open = c_text.find("{", c_match.start(), c_match.end())
    c_close = matching(c_text, c_open)
    c_names = []
    for item in split_top(c_text[c_open + 1:c_close]):
        name = re.match(r"\s*(EVENT_\w+)", item)
        if name:
            c_names.append(name.group(1))
    r_text = (rust / "types/event.rs").read_text()
    r_match = re.search(r"pub enum GameEventType\s*\{", r_text)
    r_open = r_text.find("{", r_match.start(), r_match.end())
    r_close = matching(r_text, r_open)
    r_names = re.findall(r"^\s*(EVENT_\w+)(?:\s*=\s*\d+)?\s*,", r_text[r_open + 1:r_close], re.M)
    if c_names != r_names:
        errors.append("game-event.h: GameEventType order/names differ")
    expected_variants = ["None"]
    union = re.search(r"typedef\s+union\s*\{", c_text)
    union_open = c_text.find("{", union.start(), union.end())
    union_close = matching(c_text, union_open)
    payload_names = []
    for declaration in split_top(c_text[union_open + 1:union_close], ";"):
        declaration = " ".join(declaration.split())
        names = re.findall(r"[A-Za-z_]\w*", declaration)
        if names:
            payload_names.append(names[-1])
    mapping = {
        "point": "Point", "string": "String", "flag": "Flag",
        "message": "Message", "birthstage": "Birthstage",
        "birthpoints": "Birthpoints", "explosion": "Explosion", "bolt": "Bolt",
        "missile": "Missile", "size": "Size", "tunnel": "Tunnel", "hack_map": "HackMap",
    }
    expected_variants.extend(mapping[name] for name in payload_names)
    enum = re.search(r"pub enum GameEventData\s*\{", r_text)
    enum_open = r_text.find("{", enum.start(), enum.end())
    enum_close = matching(r_text, enum_open)
    actual_variants = re.findall(r"^\s*(\w+)(?:\([^)]*\))?\s*,", r_text[enum_open + 1:enum_close], re.M)
    if actual_variants != expected_variants:
        errors.append(f"game-event.h: GameEventData variants differ: {actual_variants} != {expected_variants}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine-root", type=Path, default=ROOT / "engine/angband")
    parser.add_argument("--rust-root", type=Path, default=ROOT / "angband/src")
    args = parser.parse_args()
    errors = []
    list_count, entry_count = check_lists(args.engine_root, args.rust_root, errors)
    struct_count, field_count = check_records(args.engine_root, args.rust_root, errors)
    check_event_enum(args.engine_root, args.rust_root, errors)
    for error in errors:
        print("check-types:", error, file=sys.stderr)
    if errors:
        print(f"check-types: {len(errors)} error(s)", file=sys.stderr)
        return 1
    print(
        f"check-types: {list_count} lists/{entry_count} entries; "
        f"{struct_count} C records/{field_count} fields; event enum and union OK"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
