#!/usr/bin/env python3
"""Compare M1's Rust lists and records with the pinned C headers.

Run from any directory:
    python3 scripts/check-types.py
    python3 scripts/check-types.py --engine-root /path/to/angband

The comparison is deliberately strict about field order, integer/container type,
fixed array capacity and every X-macro argument. Pointer ownership/ID mappings
are explicit below; an unrecognised mapping is an error.

Since T2.29 it also takes *values* from the C compiler (a probe program built
against the pinned headers, needs gcc): every `pub const` integer of the frame,
every C-named enum discriminant, the width and signedness of each type alias and
of each ID newtype that replaces a C scalar, and the zero-ness of every
hand-written `Default`. Every struct, enum and union of the frame is either
compared with its C record or named, with its evidence, in FRAME_EXCLUSIONS.
`scripts/tests/test_check_types.py` mutates the frame and requires each failure.
"""

import argparse
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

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


# The one list whose C constants are not upper case: `OPT(p, opt_name)` pastes the
# lowercase option name (`OPT_center_player`), which the Rust frame spells `OPT_CENTER_PLAYER`.
# That rename is declared here and nowhere else (M1 F23, T2.36): any other lower-case
# constant is a mismatch, not something to be upper-cased to pass.
LOWERCASE_CONSTANTS = {"options"}


def constant_token(arguments, slug=None):
    """The Rust constant suffix of a list entry. An entry that is not already upper
    case is renamed only for a list in LOWERCASE_CONSTANTS."""
    parts = [p.strip() for p in split_top(arguments)]
    token = parts[0]
    if token.startswith('"'):
        token = parts[-1]
    if re.fullmatch(r"[A-Z0-9][A-Z0-9_]*", token):
        return token
    if slug in LOWERCASE_CONSTANTS and re.fullmatch(r"[a-z][a-z0-9_]*", token):
        return token.upper()
    raise ValueError(f"constant `{token}` is not upper case and its list is not renamed")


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
    "target.h": {"target": ("target.rs", "TargetLocation")},
    # T2.29: the records the first audit found unchecked
    "z-rand.h": {"random": ("misc.rs", "RandomValue")},
    "z-util.h": {"my_rational": ("misc.rs", "MyRational")},
    "project.h": {"projection": ("projection.rs", "Projection")},
    "ui-event.h": {
        "keypress": ("../ui/types.rs", "Keypress"),
        "mouseclick": ("../ui/types.rs", "Mouseclick"),
    },
    "ui-game.h": {"savefile_details": ("../ui/types.rs", "SavefileDetails")},
    "ui-input.h": {
        "cmd_info": ("../ui/types.rs", "CmdInfo"),
        "command_list": ("../ui/types.rs", "CommandList"),
    },
    "ui-output.h": {"region": ("../ui/types.rs", "Region")},
    "ui-menu.h": {
        "menu_action": ("../ui/types.rs", "MenuAction"),
        "menu_iter": ("../ui/types.rs", "MenuIter"),
        "menu_skin": ("../ui/types.rs", "MenuSkin"),
        "menu": ("../ui/types.rs", "Menu"),
    },
    "ui-entry-combiner.h": {
        "ui_entry_combiner_state": ("../ui/types.rs", "UiEntryCombinerState"),
        "ui_entry_combiner_funcs": ("../ui/types.rs", "UiEntryCombinerFuncs"),
    },
    "ui-entry-renderers.h": {"ui_entry_details": ("../ui/types.rs", "UiEntryDetails")},
    "ui-term.h": {
        "term_win": ("../ui/types.rs", "TermWin"),
        "term": ("../ui/types.rs", "Term"),
    },
    "ui-prefs.h": {"prefs_data": ("../ui/types.rs", "PrefsData")},
    "ui-knowledge.h": {
        "ui_monster_category": ("../ui/types.rs", "UiMonsterCategory"),
        "ui_knowledge_parse_state": ("../ui/types.rs", "UiKnowledgeParseState"),
    },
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
    "keycode_t": "Keycode",
    "ui_event_type": "UiEventType",
    "cmd_code": "CmdCode",
    "cmd_context": "CmdContext",
    "ui_event": "UiEvent",
    "region": "Region",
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
    "struct term_win": "TermWin",
    "term_win": "TermWin",
    "struct ui_monster_category": "UiMonsterCategory",
}

# Records whose function-pointer fields are plain `fn` pointers: only the field
# names and order are compared, not the hook signatures (that is the signature
# generator's job and cnames' evidence, not this checker's).
FN_POINTER_RECORDS = {
    "Menu", "MenuAction", "MenuIter", "MenuSkin", "UiEntryCombinerFuncs", "Term",
    "CmdInfo", "PrefsData", "UiEntryDetails",
}

# These fields are copied from parser text without UTF-8 conversion
# (src/obj-init.c:229-299,873-906,1447-1457,1607-1626;
# src/generate.c:94-110,151-187,319-327,423-430,480-497,582-594;
# src/init.c:2346-2383,2505-2513,2909-2967,4365-4374;
# src/mon-init.c:501-514,1000-1007,1059-1066; src/obj-init.c:680-792;
# src/init.c:1230-1427,2608-2618,3019-3028,3295-3326;
# src/player-timed.c:113-165,244-341,550-561; src/store.c:236-252;
# src/obj-chest.c:59-87,224-240; src/player-quest.c:36-46;
# src/mon-init.c:1123; src/obj-init.c:1047-1058,1280-1321,1717,3189-3203,3353-3399;
# src/init.c:1551-1562,1893-1943,2058-2071,2153-2235,4268-4302;
# src/obj-init.c:514-533,2002-2040,2256-2270,2527-2535,2701-2717,2920-2928,2962-2970;
# src/mon-init.c:102-196,289-386,769-928,1374-1381,1470-1485,1591-1621,1685-1718,1995-2004;
# src/mon-summon.c:63-71,130-142).
C_STRING_FIELDS = {
    "Player": {"history"},
    "ClassSpell": {"name", "text"},
    "PlayerClass": {"name", "title"},
    "Activation": {"name", "message", "desc"},
    "Artifact": {"name", "text", "alt_msg"},
    "Brand": {"code", "name", "verb"},
    "CaveProfile": {"name"},
    "ChestTrap": {"name", "code", "msg", "msg_death"},
    "Effect": {"msg"},
    "EgoItem": {"name", "text"},
    "EquipSlot": {"name"},
    "Flavor": {"text"},
    "Hint": {"hint"},
    "HistoryEntry": {"text"},
    "MagicRealm": {"name", "verb", "spell_noun", "book_noun"},
    "MonsterBase": {"name", "text"},
    "MonsterPain": {"messages"},
    "MonsterRace": {"name", "text", "plural"},
    "ObjectBase": {"name"},
    "ObjectKind": {"name", "text", "effect_msg", "vis_msg"},
    "Owner": {"name"},
    "PlayerAbility": {"type", "name", "desc"},
    "PlayerBlow": {"name"},
    "PlayerBody": {"name"},
    "PlayerRace": {"name"},
    "PlayerShape": {"name"},
    "Projection": {"name", "type", "desc", "player_desc", "blind_desc", "lash_desc"},
    "Quest": {"name"},
    "RoomProfile": {"name"},
    "RoomTemplate": {"name", "text"},
    "Slay": {"code", "name", "base", "melee_verb", "range_verb"},
    "TimedEffectData": {"desc", "on_end", "on_increase", "on_decrease"},
    "TimedGrade": {"name", "up_msg", "down_msg"},
    "Vault": {"name", "text", "typ"},
    "Curse": {"name", "conflict", "desc"},
    "Feature": {"name", "desc", "walk_msg", "run_msg", "hurt_msg", "die_msg", "confused_msg", "look_prefix", "look_in_preposition"},
    "Object": {"effect_msg"},
    "ObjProperty": {"name", "adjective", "neg_adj", "msg", "desc"},
    "TrapKind": {"name", "text", "desc", "msg", "msg_good", "msg_bad", "msg_xtra"},
    "BlowMessage": {"act_msg"},
    "BlowMethod": {"name", "desc"},
    "BlowEffect": {"name", "desc", "effect_type"},
    "MonsterAltmsg": {"message"},
    "MonsterFriends": {"name"},
    "MonsterShape": {"name"},
    "MonsterSpellLevel": {"lore_desc", "message", "blind_message", "miss_message", "save_message"},
    "Summon": {"name", "fallback_name", "desc"},
    "PitProfile": {"name"},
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
        return "Option<fn>" if record in FN_POINTER_RECORDS else "Option<ModuleLifecycle>"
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
            inner = "CString" if field in C_STRING_FIELDS.get(record, ()) else "String"
            return f"[Option<{inner}>; {array}]"
        inner = PRIMITIVES.get(base) or RUST_NAMES.get(base)
        if inner is None:
            raise ValueError(f"no array mapping for {record}.{field}: {base}")
        if pointers:
            raise ValueError(f"unexpected pointer array for {record}.{field}")
        return f"[{inner}; {array}]"
    if base == "char":
        if pointers == 0:
            return "i8"  # a plain C `char` is signed on the oracle's x86-64
        if pointers == 1:
            if field in C_STRING_FIELDS.get(record, ()):
                return "Option<CString>"
            return "Option<String>"
        if pointers == 2:
            return "Vec<Option<String>>"
        raise ValueError(f"unsupported char mapping for {record}.{field}")

    # Record-specific distinctions between owning, aliased and arena pointers.
    overrides = {
        ("Chunk", "objects"): "Vec<Option<O>>",
        ("Chunk", "monsters"): "Vec<Option<M>>",
        # T6.30: each chunk owns its groups at their original indices. The
        # head-first member list owns the monster slot IDs of its C nodes.
        ("Chunk", "monster_groups"): "Vec<Option<MonsterGroup>>",
        ("MonsterGroup", "member_list"): "Vec<MonsterId>",
        ("Store", "owners"): "Option<Box<Owner>>",
        ("Store", "owner"): "Option<OwnerId>",
        ("Owner", "next"): "Option<Box<Owner>>",
        ("DunData", "profile"): "Option<CaveProfileId>",
        ("DunData", "pit_type"): "Option<PitProfileId>",
        ("PitProfile", "next"): "Option<PitProfileId>",
        ("DunData", "curr_join"): "Option<ConnectorId>",
        ("CaveProfile", "room_profiles"): "Vec<RoomProfile>",
        ("RoomProfile", "next"): "Option<RoomProfileId>",
        # T4.25: a grid's trap list is owned by its head (trap.c:square_free_trap)
        ("Trap", "next"): "Option<Box<Trap>>",
        ("Square", "trap"): "Option<Box<Trap>>",
        ("GridData", "trap"): "Option<Trap>",
        ("Square", "info"): "[Bitflag; SQUARE_SIZE]",
        ("Connector", "info"): "[Bitflag; SQUARE_SIZE]",
        ("MonsterLore", "blows"): "Vec<MonsterBlow>",
        ("MonsterRace", "blow"): "Vec<MonsterBlow>",
        ("Object", "curses"): "Vec<CurseData>",
        ("ClassBook", "spells"): "Vec<ClassSpell>",
        ("ClassMagic", "books"): "Vec<ClassBook>",
        ("PlayerHistory", "entries"): "Vec<HistoryInfo>",
        # T6.67: birth gives each player a private array copied from the catalogue.
        ("Player", "quests"): "Vec<Quest>",
        # T2.24: one owned upkeep and one owned rune-knowledge object per player,
        # and an object reference that may point into any container
        ("Player", "upkeep"): "Box<PlayerUpkeep>",
        ("Player", "obj_k"): "Option<Box<Object>>",
        ("PlayerUpkeep", "object"): "Option<ObjectRef>",
        ("EventMissile", "obj"): "Option<ObjectRef>",
        ("CommandList", "list"): "Vec<CmdInfo>",
        ("CmdInfo", "cmd"): "Option<CmdCode>",
        ("Menu", "skin"): "Option<&'static MenuSkin>",
        ("Menu", "row_funcs"): "Option<&'static MenuIter>",
        # NULL means "no filter" (ui-menu.c), so an empty list is not the same value
        ("Menu", "filter_list"): "Option<Vec<i32>>",
        ("UiMonsterCategory", "inc_bases"): "Vec<MonsterBaseId>",
        ("UiKnowledgeParseState", "categories"): "Option<Box<UiMonsterCategory>>",
        ("PlayerUpkeep", "quiver"): "Vec<Option<ObjectId>>",
        ("PlayerUpkeep", "inven"): "Vec<Option<ObjectId>>",
    }
    if (record, field) in overrides:
        return overrides[(record, field)]
    if base == "struct owner" and field == "next":
        return "Option<Box<Owner>>"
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


def split_rust_fields(body):
    """Split a struct body on the commas that end a field: not those inside
    parentheses, brackets, braces or generic angle brackets (`->` is no bracket)."""
    parts, depth, start = [], 0, 0
    for index, char in enumerate(body):
        if char in "([{<":
            depth += 1
        elif char == ">" and body[index - 1:index] == "-":
            continue
        elif char in ")]}>":
            depth -= 1
        elif char == "," and depth == 0:
            parts.append(body[start:index])
            start = index + 1
    parts.append(body[start:])
    return parts


def rust_records(text):
    text = strip_comments(text)
    pattern = re.compile(r"\bpub\s+struct\s+(\w+)(?:\s*<[^>]*>)?\s*\{")
    for match in pattern.finditer(text):
        name = match.group(1)
        open_brace = text.find("{", match.start(), match.end())
        close = matching(text, open_brace)
        body = re.sub(r"#\[[^\]]*\]", "", text[open_brace + 1:close])
        fields = []
        for item in split_rust_fields(body):
            field = re.match(r"\s*pub\s+(?:r#)?(\w+)\s*:\s*(.+?)\s*$", item, re.S)
            if field:
                kind = "".join(field.group(2).split())
                if re.fullmatch(r"Option<fn\(.*\)(?:->.*)?>", kind):
                    kind = "Option<fn>" if name in FN_POINTER_RECORDS else kind
                fields.append((field.group(1), kind))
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
                try:
                    name = f"{prefix}_{constant_token(arguments, slug)}"
                except ValueError as error:
                    errors.append(f"{c_path.name}: {error}")
                    continue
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
            field_count += len(expected)
            if rust_name == "Player":
                # The C gear heads name linked allocations. Rust owns those
                # allocations in separate slot tables while preserving the heads.
                expected.extend([
                    ("gear_slots", "Vec<Option<Object>>"),
                    ("known_gear_slots", "Vec<Option<Object>>"),
                ])
            elif rust_name == "Store":
                # The C stock heads name linked allocations. Each Rust store
                # owns the corresponding real and known slot tables.
                expected.extend([
                    ("stock_slots", "Vec<Option<Object>>"),
                    ("known_stock_slots", "Vec<Option<Object>>"),
                ])
            if expected != rust_fields:
                errors.append(
                    f"{header}:{c_name} -> {rust_name}: fields differ\n"
                    f"  C/Rust expected: {expected}\n  actual Rust: {rust_fields}"
                )
            struct_count += 1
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



# ---------------------------------------------------------------------------
# T2.29 (#212): constants, enum discriminants, aliases, ID widths and Default.
#
# The record and list checks above compare declarations as text. The checks below
# take the *values* from the C compiler: a probe program is compiled against the
# pinned headers (gcc, -I engine/angband/src) and run, and every number it prints
# is compared with the number the Rust frame evaluates to. Rust values come from a
# small evaluator over the frame's `pub const` and `enum` items (integer literals,
# `as`, `+ - * /`, `.div_ceil(n)`, `flag_size(n)` and paths to other constants).
# ---------------------------------------------------------------------------

FRAME_GLOBS = ["types/*.rs", "obj/types.rs", "mon/types.rs", "player/types.rs", "ui/types.rs"]
FRAME_SKIP = {"types/state.rs"}  # generated ownership markers: no constants, no C record

# Rust constants with no C counterpart, each with its evidence. A frame constant
# that is neither defined by the pinned C nor named here is an error.
RUST_ONLY_CONSTANTS = {}

# Rust integer types by (size in bytes, signed) as the C compiler reports them.
RUST_INTEGER = {
    (1, False): "u8", (2, False): "u16", (4, False): "u32", (8, False): "usize",
    (1, True): "i8", (2, True): "i16", (4, True): "i32", (8, True): "i64",
}

# Frame type aliases and the C typedef each one stands for.
ALIASES = {
    ("types/misc.rs", "Bitflag"): "bitflag",
    ("types/misc.rs", "Errr"): "errr",
    ("types/misc.rs", "Wchar"): "wchar_t",
    ("ui/types.rs", "Keycode"): "keycode_t",
    ("obj/types.rs", "Quark"): "quark_t",
}

# Frame ID newtypes that replace a C scalar index: (the C scalar as a probed
# expression, a reason when the frame holds it narrower than the C, else None). The
# width must equal the C scalar's, or carry the reason it may be narrower.
ID_WIDTHS = {
    "ObjectId": ("((struct object *)0)->oidx", None),
    "ObjectKindId": ("((struct object_kind *)0)->kidx", None),
    "MonsterId": ("((struct square *)0)->mon", None),
    "MonsterRaceId": ("((struct monster_race *)0)->ridx", None),
    "OwnerId": ("((struct owner *)0)->oidx", None),
    "FeatureId": (
        "((struct feature *)0)->fidx",
        "the feature table has FEAT_MAX (25 at the pin) entries and no count in init.h reaches 16 bits; the C uses an int",
    ),
    "TrapKindId": (
        "((struct trap_kind *)0)->tidx",
        "the kinds are counted by z_info->trap_max, a uint16_t (init.h:53)",
    ),
    "PitProfileId": (
        "((struct pit_profile *)0)->pit_idx",
        "the profiles are counted by z_info->pit_max, a uint16_t (init.h:60)",
    ),
    "MonsterGroupId": (
        "((struct monster_group *)0)->index",
        "groups are bounded by z_info->level_monster_max, a uint16_t (init.h:78)",
    ),
}

# Frame ID newtypes that replace a C pointer, or an index the C keeps no scalar for:
# the width is the frame's choice (a table position), not a C width.
POINTER_IDS = {
    "MonsterBaseId", "TrapId", "EffectId", "CaveProfileId", "RoomProfileId", "HostDataId", "ConnectorId",
    "DiceId", "ChestTrapId", "BrandId", "SlayId", "CurseId", "ActivationId", "ObjectBaseId",
    "ArtifactId", "EgoItemId", "PossItemId", "FlavorId", "ObjPropertyId", "QuestId",
    "EquipSlotId", "PlayerBodyId", "PlayerRaceId", "PlayerBlowId", "PlayerShapeId",
    "StartItemId", "MagicRealmId", "PlayerClassId", "PlayerAbilityId", "HistoryEntryId",
    "HistoryChartId", "ChunkId", "TimedGradeId", "TimedFailureId", "TimedEffectDataId",
}


def frame_files(rust):
    files = {}
    for pattern in FRAME_GLOBS:
        for path in sorted(rust.glob(pattern)):
            relative = path.relative_to(rust).as_posix()
            if relative not in FRAME_SKIP:
                files[relative] = path.read_text()
    return files


def blank_comments(text):
    """strip_comments, then drop attributes' content only where they hide items."""
    return strip_comments(text)


CONST_ITEM = re.compile(r"^pub const (\w+):\s*([\w:<>\[\]; ]+?)\s*=\s*(.+?);\s*$", re.M | re.S)
ENUM_ITEM = re.compile(r"^pub enum (\w+)\s*\{", re.M)


def rust_enum_variants(text, name):
    """[(variant, discriminant)] of `pub enum name`, following Rust's rules."""
    match = re.search(rf"^pub enum {re.escape(name)}\s*\{{", text, re.M)
    if not match:
        return None
    opening = text.find("{", match.start(), match.end())
    body = text[opening + 1:matching(text, opening)]
    # attributes such as #[default] carry no value; strip them for parsing
    body = re.sub(r"#\[[^\]]*\]", "", body)
    variants, next_value = [], 0
    for item in split_top(body):
        item = item.strip()
        if not item:
            continue
        found = re.fullmatch(r"(\w+)\s*(?:=\s*(.+))?", item, re.S)
        if not found:
            return None  # a payload variant: not a C-style enum
        value = next_value if found.group(2) is None else None
        variants.append([found.group(1), found.group(2), value])
        next_value = (next_value if value is not None else 0) + 1
    return variants


class RustValues:
    """Evaluates the integer constants and enum discriminants of the frame."""

    def __init__(self, rust):
        self.rust = rust
        self.texts = {}
        for path in sorted(rust.rglob("*.rs")):
            self.texts[path.relative_to(rust).as_posix()] = strip_comments(path.read_text())
        self.cache = {}

    # -- module paths -------------------------------------------------------
    def module_file(self, parts):
        base = "/".join(parts)
        for candidate in (f"{base}.rs", f"{base}/mod.rs"):
            if candidate in self.texts:
                return candidate
        return None

    def resolve_path(self, current, parts):
        """The file and the item name a path written in `current` refers to."""
        parts = list(parts)
        directory = current.rsplit("/", 1)[0] if "/" in current else ""
        if parts[0] == "crate":
            parts = parts[1:]
        elif parts[0] == "super":
            parent = directory.rsplit("/", 1)[0] if "/" in directory else ""
            parts = ([parent] if parent else []) + parts[1:]
        elif parts[0] == "self":
            parts = ([directory] if directory else []) + parts[1:]
        else:
            return None
        return parts

    def imports(self, current):
        """name -> module-path parts, from the `use` declarations of a file."""
        result = {}
        for match in re.finditer(r"^\s*(?:pub )?use ([^;]+);", self.texts[current], re.M):
            self.add_use(result, match.group(1))
        return result

    def add_use(self, result, spec):
        spec = spec.strip()
        group = re.match(r"(.*)::\{(.*)\}$", spec, re.S)
        if group:
            prefix = group.group(1).split("::")
            for part in split_top(group.group(2)):
                self.add_use(result, "::".join(prefix + [part.strip()]))
            return
        parts = spec.split("::")
        alias = parts[-1]
        if " as " in alias:
            alias = alias.split(" as ")[1].strip()
            parts[-1] = parts[-1].split(" as ")[0].strip()
        result[alias] = parts

    def const_text(self, current, name):
        match = re.search(
            rf"^pub const {re.escape(name)}:\s*([\w:<>\[\]; ]+?)\s*=\s*(.+?);\s*$",
            self.texts[current], re.M | re.S,
        )
        return match

    def value(self, current, name):
        key = (current, name)
        if key in self.cache:
            return self.cache[key]
        self.cache[key] = None  # a cycle is an error
        match = self.const_text(current, name)
        if match:
            result = Expression(self, current, match.group(2)).parse()
        else:
            imported = self.imports(current).get(name)
            if not imported:
                raise ValueError(f"{current}: no constant {name}")
            parts = self.resolve_path(current, imported)
            if parts is None:
                raise ValueError(f"{current}: cannot resolve {'::'.join(imported)}")
            result = self.value(self.module_file(parts[:-1]), parts[-1])
        self.cache[key] = result
        return result

    def call(self, current, parts, argument):
        """Evaluate a one-argument `pub const fn` of the frame (flag_size)."""
        if len(parts) == 1:
            name = parts[0]
            file = current
            if not re.search(rf"^pub const fn {re.escape(name)}\b", self.texts[current], re.M):
                imported = self.imports(current).get(name)
                if imported is None:
                    raise ValueError(f"{current}: no function {name}")
                resolved = self.resolve_path(current, imported)
                file, name = self.module_file(resolved[:-1]), resolved[-1]
        else:
            resolved = self.resolve_path(current, parts)
            if resolved is None:
                imported = self.imports(current).get(parts[0])
                if imported is None:
                    raise ValueError(f"{current}: cannot resolve {'::'.join(parts)}")
                resolved = self.resolve_path(current, imported) + parts[1:]
            file, name = self.module_file(resolved[:-1]), resolved[-1]
        match = re.search(
            rf"^pub const fn {re.escape(name)}\((\w+):\s*\w+\)\s*->\s*\w+\s*\{{\s*(.+?)\s*\}}",
            self.texts[file], re.M | re.S,
        )
        if not match:
            raise ValueError(f"{file}: no one-argument const fn {name}")
        return Expression(self, file, match.group(2), {match.group(1): argument}).parse()

    def variant(self, current, enum, variant):
        text = self.texts[current]
        variants = rust_enum_variants(text, enum)
        if variants is None:
            raise ValueError(f"{current}: no C-style enum {enum}")
        number = None
        for name, explicit, implicit in variants:
            if explicit is not None:
                number = Expression(self, current, explicit).parse()
            elif number is None:
                number = 0
            else:
                number += 1
            if name == variant:
                return number
        raise ValueError(f"{current}: {enum} has no variant {variant}")


class Expression:
    """A recursive-descent evaluator for the Rust integer expressions of the frame."""

    TOKEN = re.compile(r"\s*(0x[0-9a-fA-F_]+|\d[\d_]*|[A-Za-z_][\w]*(?:::[A-Za-z_]\w*)*|\.|[-+*/()])")

    def __init__(self, values, current, text, locals_=None):
        self.values, self.current = values, current
        self.locals = locals_ or {}
        self.tokens = []
        position = 0
        text = text.strip()
        while position < len(text):
            match = self.TOKEN.match(text, position)
            if not match:
                raise ValueError(f"{current}: cannot evaluate `{text}`")
            self.tokens.append(match.group(1))
            position = match.end()
        self.index = 0

    def peek(self):
        return self.tokens[self.index] if self.index < len(self.tokens) else None

    def take(self):
        token = self.peek()
        self.index += 1
        return token

    def parse(self):
        result = self.sum()
        if self.peek() is not None:
            raise ValueError(f"{self.current}: unexpected `{self.peek()}` in `{' '.join(self.tokens)}`")
        return result

    def sum(self):
        result = self.product()
        while self.peek() in ("+", "-"):
            operator = self.take()
            right = self.product()
            result = result + right if operator == "+" else result - right
        return result

    def product(self):
        result = self.unary()
        while self.peek() in ("*", "/"):
            operator = self.take()
            right = self.unary()
            result = result * right if operator == "*" else result // right
        return result

    def unary(self):
        result = self.primary()
        while True:
            if self.peek() == "as":
                self.take()
                self.take()  # the target type: values are exact integers
            elif self.peek() == ".":
                self.take()
                method = self.take()
                if method != "div_ceil" or self.take() != "(":
                    raise ValueError(f"{self.current}: unsupported method {method}")
                argument = self.sum()
                if self.take() != ")":
                    raise ValueError(f"{self.current}: unclosed div_ceil")
                result = -(-result // argument)
            else:
                return result

    def primary(self):
        token = self.take()
        if token is None:
            raise ValueError(f"{self.current}: expression ends early")
        if token == "(":
            result = self.sum()
            if self.take() != ")":
                raise ValueError(f"{self.current}: unclosed parenthesis")
            return result
        if re.fullmatch(r"0x[0-9a-fA-F_]+", token):
            return int(token.replace("_", ""), 16)
        if re.fullmatch(r"\d[\d_]*", token):
            return int(token.replace("_", ""))
        if self.peek() == "(":
            self.take()
            argument = self.sum()
            if self.take() != ")":
                raise ValueError(f"{self.current}: unclosed call")
            return self.values.call(self.current, token.split("::"), argument)
        parts = token.split("::")
        if len(parts) == 1 and parts[0] in self.locals:
            return self.locals[parts[0]]
        if len(parts) == 1:
            return self.values.value(self.current, parts[0])
        # Enum::VARIANT in this file, or a module path to a constant
        if len(parts) == 2 and rust_enum_variants(self.values.texts[self.current], parts[0]) is not None:
            return self.values.variant(self.current, parts[0], parts[1])
        resolved = self.values.resolve_path(self.current, parts)
        if resolved is None:
            imported = self.values.imports(self.current).get(parts[0])
            if imported is None:
                raise ValueError(f"{self.current}: cannot resolve {token}")
            resolved = self.values.resolve_path(self.current, imported) + parts[1:]
        file = self.values.module_file(resolved[:-1])
        if file is None:
            raise ValueError(f"{self.current}: no module for {token}")
        return self.values.value(file, resolved[-1])


def c_probe(engine, lines, errors, what):
    """Compile and run a probe `main` printing `name=value` for each C expression
    in `lines` ((name, expression)); expressions the C does not define are dropped
    and returned separately. Returns (values, undefined names)."""
    headers = sorted(path.name for path in (engine / "src").glob("ui-*.h"))
    wanted = [
        "angband.h", "savefile.h", "score.h", "grafmode.h", "hint.h", "mon-blows.h",
        "mon-lore.h", "mon-group.h", "mon-summon.h", "player-history.h", "player-timed.h",
        "project.h", "target.h", "generate.h", "init.h", "trap.h", "store.h", "option.h",
    ]
    includes = [name for name in wanted if (engine / "src" / name).exists()]
    includes += [name for name in headers if name not in includes]
    undefined = []
    live = list(lines)
    with tempfile.TemporaryDirectory() as directory:
        for _ in range(8):
            source = Path(directory) / "probe.c"
            body = "".join(
                f'    printf("%s=%lld\\n", "{name}", (long long)({expression}));\n'
                for name, expression in live
            )
            source.write_text(
                "".join(f'#include "{name}"\n' for name in includes)
                + "#include <stdio.h>\nint main(void) {\n" + body + "    return 0;\n}\n"
            )
            binary = Path(directory) / "probe"
            result = subprocess.run(
                ["gcc", "-w", "-I", str(engine / "src"), "-o", str(binary), str(source)],
                capture_output=True, text=True, env={**os.environ, "LC_ALL": "C"},
            )
            if result.returncode == 0:
                break
            missing = set(re.findall(r"'(\w+)' undeclared", result.stderr))
            dropped = [(n, e) for n, e in live if any(re.search(rf"\b{m}\b", e) for m in missing)]
            if not missing or not dropped:
                errors.append(f"{what}: the C probe does not compile:\n{result.stderr[:1500]}")
                return {}, undefined
            undefined.extend(n for n, _ in dropped)
            live = [item for item in live if item not in dropped]
        else:
            errors.append(f"{what}: the C probe never compiled")
            return {}, undefined
        run = subprocess.run([str(binary)], capture_output=True, text=True)
    values = {}
    for line in run.stdout.splitlines():
        name, _, value = line.partition("=")
        values[name] = int(value)
    return values, undefined


def frame_constants(values, files):
    """[(file, name, evaluated value)] for every `pub const` integer of the frame."""
    found = []
    for relative in files:
        text = values.texts[relative]
        for match in re.finditer(r"^pub const (\w+):\s*(?:usize|[iu](?:8|16|32|64))\s*=", text, re.M):
            found.append((relative, match.group(1)))
    return found


def check_constants(engine, rust, errors):
    files = frame_files(rust)
    values = RustValues(rust)
    items = frame_constants(values, files)
    probe_lines = sorted({(name, name) for _, name in items})
    c_values, undefined = c_probe(engine, probe_lines, errors, "constants")
    checked = 0
    for relative, name in items:
        if name in undefined:
            if name not in RUST_ONLY_CONSTANTS:
                errors.append(f"{relative}: constant {name} is not defined by the pinned C and has no RUST_ONLY_CONSTANTS entry")
            continue
        if name not in c_values:
            continue
        try:
            ours = values.value(relative, name)
        except ValueError as exc:
            errors.append(f"{relative}: {name}: {exc}")
            continue
        if ours != c_values[name]:
            errors.append(f"{relative}: {name} is {ours}, the C compiler says {c_values[name]}")
        checked += 1
    for name in RUST_ONLY_CONSTANTS:
        if not any(n == name for _, n in items):
            errors.append(f"RUST_ONLY_CONSTANTS names {name}, which no frame file defines")
    return checked


def check_enums(engine, rust, errors):
    """Every C-style frame enum whose variants carry C names: each discriminant."""
    files = frame_files(rust)
    values = RustValues(rust)
    lines, owners = [], {}
    for relative in files:
        text = values.texts[relative]
        for match in ENUM_ITEM.finditer(text):
            name = match.group(1)
            variants = rust_enum_variants(text, name)
            if not variants or not all(re.fullmatch(r"[A-Z][A-Z0-9_]*", v[0]) for v in variants):
                continue
            for variant, _, _ in variants:
                lines.append((variant, variant))
                owners.setdefault(variant, []).append((relative, name))
    c_values, undefined = c_probe(engine, sorted(set(lines)), errors, "enums")
    checked = 0
    for variant in undefined:
        errors.append(f"{owners[variant][0][0]}: enum variant {variant} is not defined by the pinned C")
    for variant, where in owners.items():
        if variant not in c_values:
            continue
        for relative, name in where:
            try:
                ours = values.variant(relative, name, variant)
            except ValueError as exc:
                errors.append(str(exc))
                continue
            if ours != c_values[variant]:
                errors.append(f"{relative}: {name}::{variant} is {ours}, the C compiler says {c_values[variant]}")
            checked += 1
    return checked


def check_aliases(engine, rust, errors):
    files = frame_files(rust)
    found = {}
    for relative, text in files.items():
        for match in re.finditer(r"^pub type (\w+)\s*=\s*([^;]+);", strip_comments(text), re.M):
            found[(relative, match.group(1))] = match.group(2).strip()
    for key in found:
        if key not in ALIASES:
            errors.append(f"{key[0]}: type alias {key[1]} has no ALIASES entry naming its C typedef")
    for key in ALIASES:
        if key not in found:
            errors.append(f"ALIASES names {key[1]} in {key[0]}, which does not define it")
    lines = []
    for (relative, alias), c_type in ALIASES.items():
        lines.append((f"size:{alias}", f"sizeof({c_type})"))
        lines.append((f"signed:{alias}", f"(({c_type})-1 < 0)"))
    c_values, undefined = c_probe(engine, lines, errors, "aliases")
    for name in undefined:
        errors.append(f"alias {name}: the C type is not defined")
    checked = 0
    for (relative, alias), c_type in ALIASES.items():
        if f"size:{alias}" not in c_values or (relative, alias) not in found:
            continue
        expected = RUST_INTEGER.get((c_values[f"size:{alias}"], bool(c_values[f"signed:{alias}"])))
        if found[(relative, alias)] != expected:
            errors.append(
                f"{relative}: {alias} is {found[(relative, alias)]}, but C {c_type} is {expected}"
            )
        checked += 1
    return checked


def check_id_widths(engine, rust, errors):
    ids = {}
    for relative, source in frame_files(rust).items():
        for match in re.finditer(r"(?:id_type|domain_id)!\(\s*(\w+)\s*,\s*(\w+)\s*,", strip_comments(source)):
            ids[match.group(1)] = match.group(2)
    for name in ids:
        if name not in ID_WIDTHS and name not in POINTER_IDS:
            errors.append(f"ID type {name} is in neither ID_WIDTHS (the C scalar it replaces) nor POINTER_IDS")
    for name in list(ID_WIDTHS) + sorted(POINTER_IDS):
        if name not in ids:
            errors.append(f"the ID tables name {name}, which the frame does not define")
    lines = []
    for name, (expression, _) in ID_WIDTHS.items():
        lines.append((f"size:{name}", f"sizeof({expression})"))
        lines.append((f"signed:{name}", f"((__typeof__({expression}))-1 < 0)"))
    c_values, undefined = c_probe(engine, lines, errors, "ID widths")
    for name in undefined:
        errors.append(f"ID width {name}: the C expression is not defined")
    checked = 0
    for name, (expression, narrowed) in ID_WIDTHS.items():
        if name not in ids or f"size:{name}" not in c_values:
            continue
        expected = RUST_INTEGER.get((c_values[f"size:{name}"], bool(c_values[f"signed:{name}"])))
        if ids[name] != expected and not narrowed:
            errors.append(f"ID {name} is {ids[name]}, but the C scalar `{expression}` is {expected}")
        checked += 1
    return checked


ZERO_LIKE = re.compile(
    r"None|0|0\.0|false|Vec::new\(\)|String::new\(\)|Box::default\(\)|Default::default\(\)|"
    r"\[(?:0|false|None|Default::default\(\)|[A-Za-z_:]+::default\(\)); [\w:]+\]|"
    r"[A-Z]\w*::default\(\)"
)

# Hand-written `Default` initialisers that are not the C's zero, with their evidence.
DEFAULT_EXCEPTIONS = {
    ("MenuIterId", "MN_ITER_ACTIONS"):
        "ui-menu.h:80-92: the enum has no zero enumerator; its first is 1",
    ("SkinId", "MN_SKIN_SCROLL"):
        "ui-menu.h:148-153: the enum has no zero enumerator; its first is 1",
}


def check_defaults(engine, rust, errors):
    """A C record is zero-initialised (`mem_zalloc`, a static): a derived Default is
    zero, None or empty by construction. The two ways a Default can differ are a
    hand-written impl and an enum `#[default]` variant."""
    files = frame_files(rust)
    values = RustValues(rust)
    checked = 0
    for relative, raw in files.items():
        text = values.texts[relative]
        for match in re.finditer(r"impl(?:<[^>]*>)? Default for (\w+)(?:<[^>]*>)? \{\s*fn default\(\) -> Self \{", text):
            name = match.group(1)
            body_open = text.find("{", match.end() - 1)
            body = text[body_open + 1:matching(text, body_open)]
            struct = re.match(r"\s*Self\s*\{(.*)\}\s*$", body, re.S)
            variant = re.match(r"\s*Self::(\w+)\((?:\w+::)?(\w+)::(\w+)\)\s*$", body)
            single = re.match(r"\s*Self\(\[(.*)\]\)\s*$", body, re.S)
            if struct:
                for item in split_top(struct.group(1)):
                    field, _, init = item.partition(":")
                    field, init = field.strip(), " ".join(init.split())
                    if not field:
                        continue
                    if (name, field) in DEFAULT_EXCEPTIONS:
                        continue
                    if not ZERO_LIKE.fullmatch(init):
                        errors.append(f"{relative}: Default for {name}: {field} starts as `{init}`, not the C's zero")
                checked += 1
            elif variant:
                enum, member = variant.group(2), variant.group(3)
                number = values.variant(relative_of_enum(values, enum, relative), enum, member)
                if number != 0 and (name, member) not in DEFAULT_EXCEPTIONS:
                    errors.append(f"{relative}: Default for {name} is {enum}::{member} = {number}, not the C's zero")
                checked += 1
            elif single:
                if not re.fullmatch(r"0|false|None", single.group(1).split(";")[0].strip()):
                    errors.append(f"{relative}: Default for {name} is not an array of zeros")
                checked += 1
            else:
                errors.append(f"{relative}: Default for {name} has a body the checker cannot read")
        for enum in ENUM_ITEM.finditer(text):
            name = enum.group(1)
            opening = text.find("{", enum.start(), enum.end())
            body = text[opening + 1:matching(text, opening)]
            default = re.search(r"#\[default\]\s*(\w+)", body)
            if default and rust_enum_variants(text, name) is None:
                # a union stand-in with payload variants: the zero C value is the
                # empty first variant
                first = re.match(r"\s*(?:#\[[^\]]*\]\s*)*(\w+)", body)
                if not first or first.group(1) != default.group(1) or (name, default.group(1)) in DEFAULT_EXCEPTIONS:
                    if (name, default.group(1)) not in DEFAULT_EXCEPTIONS:
                        errors.append(f"{relative}: {name}'s #[default] {default.group(1)} is not its first variant")
                checked += 1
            elif default:
                number = values.variant(relative, name, default.group(1))
                if number != 0 and (name, default.group(1)) not in DEFAULT_EXCEPTIONS:
                    errors.append(f"{relative}: {name}'s #[default] {default.group(1)} is {number}, not the C's zero")
                checked += 1
    return checked


# Frame types with no C record to compare field by field, each with its evidence.
# Every other `pub struct`/`enum` of the frame is a C record (RECORDS) or an enum
# whose C-named variants are probed (check_enums).
FRAME_EXCLUSIONS = {
    "Target": "game-owned aggregate of the player targeting globals (target.c:36-51); TargetLocation is checked against the C record",
    "GameEventData": "safe stand-in for the game_event_data union (game-event.h:113-211): its variants are compared by check_event_enum",
    "UiEvent": "safe stand-in for the ui_event union (ui-event.h:224-228): Key/Mouse carry the compared Keypress/Mouseclick; its Default is checked by check_defaults and tests/types_ui.rs",
    "StrBuf": "the carrier of C `char name[N]` arrays: the capacity N of every use is compared as `StrBuf<N>` by the record checks",
    "ObjectContainer": "T2.24 frame type with no C counterpart: which of the three object arenas an ObjectId indexes (ARCHITECTURE section 3); tested in tests/types_obj_mon.rs",
    "ObjectRef": "T2.24 frame type with no C counterpart: a struct object * that may point into any container; tested in tests/types_obj_mon.rs",
    "DetachedObject": "T5.2 owned real and known records for a stack split or transfer; object.h does not own links",
    "ObjectLocation": "T5.2 distinguishes an arena reference from a caller-owned detached record",
    "ModuleLifecycle": "identity of an init.c lifecycle function replacing a C function pointer: the init_module record compares its field names (Option<ModuleLifecycle>)",
    "CaveBuilder": "identity of a list-dun-profiles.h builder replacing a C function pointer: the list's entries are compared by check_lists",
    "RoomBuilder": "identity of a list-rooms.h builder replacing a C function pointer: the list's entries are compared by check_lists",
    "SaveCodecState": "Rust-only per-operation state for savefile.c's statics (ARCHITECTURE section 7); no C record",
    "ObjectMemoryWidths": "Rust-only reader state for load.c:74-79 file-provided object record widths (ARCHITECTURE section 7); no C record",
    "SaveReader": "Rust-only reader state for load.c's statics (ARCHITECTURE section 7); no C record",
    "SaveWriter": "Rust-only writer state for save.c's statics (ARCHITECTURE section 7); no C record",
    "PlayerId": "handle for the one GameState::player a melee context targets (mon/types.rs); no C record",
    "RendererAppearance": "the preference-customizable fields (name, colors, label_colors, symbols) of struct renderer_info (ui-entry-renderers.c:162-178), a record private to that file",
}


def check_frame_coverage(engine, rust, errors):
    """Every struct, enum and union of the frame is compared with the C, or named
    in FRAME_EXCLUSIONS with its evidence. Index newtypes (`XxxId`) are typed table
    positions replacing a pointer; they carry no C record."""
    covered = {rust_name for records in RECORDS.values() for (_, rust_name) in records.values()}
    seen, count = set(), 0
    for relative, text in frame_files(rust).items():
        text = strip_comments(text)
        for match in re.finditer(r"^pub (struct|enum|union) (\w+)", text, re.M):
            kind, name = match.groups()
            seen.add(name)
            if name in covered or name in FRAME_EXCLUSIONS or name.endswith("Id"):
                count += 1
                continue
            if kind == "enum":
                variants = rust_enum_variants(text, name)
                if variants and all(re.fullmatch(r"[A-Z][A-Z0-9_]*", v[0]) for v in variants):
                    count += 1
                    continue
            errors.append(
                f"{relative}: {kind} {name} is neither a compared C record, a probed C enum, "
                "an index newtype, nor in FRAME_EXCLUSIONS"
            )
    for name in FRAME_EXCLUSIONS:
        if name not in seen:
            errors.append(f"FRAME_EXCLUSIONS names {name}, which no frame file defines")
    return count


def relative_of_enum(values, enum, preferred):
    if rust_enum_variants(values.texts[preferred], enum) is not None:
        return preferred
    for relative, text in values.texts.items():
        if rust_enum_variants(text, enum) is not None:
            return relative
    raise ValueError(f"no enum {enum}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine-root", type=Path, default=ROOT / "engine/angband")
    parser.add_argument("--rust-root", type=Path, default=ROOT / "angband/src")
    args = parser.parse_args()
    errors = []
    list_count, entry_count = check_lists(args.engine_root, args.rust_root, errors)
    struct_count, field_count = check_records(args.engine_root, args.rust_root, errors)
    check_event_enum(args.engine_root, args.rust_root, errors)
    constants = check_constants(args.engine_root, args.rust_root, errors)
    enums = check_enums(args.engine_root, args.rust_root, errors)
    aliases = check_aliases(args.engine_root, args.rust_root, errors)
    id_widths = check_id_widths(args.engine_root, args.rust_root, errors)
    defaults = check_defaults(args.engine_root, args.rust_root, errors)
    frame_types = check_frame_coverage(args.engine_root, args.rust_root, errors)
    for error in errors:
        print("check-types:", error, file=sys.stderr)
    if errors:
        print(f"check-types: {len(errors)} error(s)", file=sys.stderr)
        return 1
    print(
        f"check-types: {list_count} lists/{entry_count} entries; "
        f"{struct_count} C records/{field_count} fields; event enum and union OK; "
        f"C-compiler values: {constants} constants, {enums} enum discriminants, "
        f"{aliases} aliases, {id_widths} ID widths; {defaults} Defaults; "
        f"{frame_types} frame types accounted for"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
