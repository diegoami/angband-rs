#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::form::strnfcat;
use crate::base::quark::quark_str;
use crate::base::util::{is_a_vowel, my_strcpy};
use crate::list::kind_flags::{KF_SHOW_DICE, KF_SHOW_MULT};
use crate::list::object_flags::OF_NO_FUEL;
use crate::list::object_modifiers::OBJ_MOD_MIGHT;
use crate::list::options::OPT_SHOW_FLAVORS;
use crate::list::tvals::*;
use crate::obj::chest::chest_trap_name;
use crate::obj::ignore::ignore_item_ok;
use crate::obj::knowledge::{
    object_has_standard_to_h, object_is_known_artifact, object_runes_known,
};
use crate::obj::tval::{
    tval_can_have_charges, tval_can_have_flavor_k, tval_is_armor, tval_is_body_armor,
    tval_is_book_k, tval_is_chest, tval_is_light, tval_is_money, tval_is_rod, tval_is_weapon,
};
use crate::obj::types::{Object, ObjectKind, KF_SIZE, OBJ_MOD_MAX, OBJ_NOTICE_ASSESSED, OF_SIZE};
use crate::obj::util::{number_charging, object_to_ac, object_to_dam, object_to_hit};
use crate::player::types::Player;
use crate::types::misc::Bitflag;
use crate::types::state::{GameData, GameState, Rng, VariadicArg, VariadicArg::Signed};
use std::ffi::CStr;

// src/obj-desc.h:object description modes:21-45.
pub const ODESC_BASE: u32 = 0;
pub const ODESC_COMBAT: u32 = 0x01;
pub const ODESC_EXTRA: u32 = 0x02;
pub const ODESC_FULL: u32 = ODESC_COMBAT | ODESC_EXTRA;
pub const ODESC_STORE: u32 = 0x04;
pub const ODESC_PLURAL: u32 = 0x08;
pub const ODESC_SINGULAR: u32 = 0x10;
pub const ODESC_SPOIL: u32 = 0x20;
pub const ODESC_PREFIX: u32 = 0x40;
pub const ODESC_CAPITAL: u32 = 0x80;
pub const ODESC_TERSE: u32 = 0x100;
pub const ODESC_NOEGO: u32 = 0x200;
pub const ODESC_ALTNUM: u32 = 0x400;

/// Formats 'fmt' into 'buf', with the following formatting characters:
///
/// '~' at the end of a word (e.g. "fridge~") will pluralise
///
/// '|x|y|' will be output as 'x' if singular or 'y' if plural
/// (e.g. "kni|fe|ves|")
///
/// '#' will be replaced with 'modstr' (which may contain the pluralising
/// formats given above).
/// With space available, the returned offset points to the terminating NUL.
/// Port of `src/obj-desc.c:obj_desc_name_format:231-293`.
pub fn obj_desc_name_format(
    buf: &mut [u8],
    max: usize,
    end: usize,
    fmt: Option<&std::ffi::CStr>,
    modstr: Option<&std::ffi::CStr>,
    pluralise: bool,
) -> usize {
    use std::ffi::CString;
    let max = max.min(buf.len());
    if max == 0 {
        return 0;
    }
    let bytes = fmt.unwrap_or_default().to_bytes();
    let limit = max - 1;
    let mut end = end.min(limit);
    let mut index = 0;
    while end < limit && index < bytes.len() {
        match bytes[index] {
            b'&' => {
                while bytes.get(index).is_some_and(|b| matches!(b, b' ' | b'&')) {
                    index += 1;
                }
                continue;
            }
            b'~' => {
                if pluralise {
                    let suffix = if index > 0 && matches!(bytes[index - 1], b's' | b'h' | b'x') {
                        c"es"
                    } else {
                        c"s"
                    };
                    strnfcat(buf, max, &mut end, Some(suffix), &[]);
                }
            }
            b'|' => {
                let rest = &bytes[index + 1..];
                let Some(split) = rest.iter().position(|&b| b == b'|') else {
                    break;
                };
                let plural = &rest[split + 1..];
                let Some(stop) = plural.iter().position(|&b| b == b'|') else {
                    break;
                };
                let selected = if pluralise {
                    &plural[..stop]
                } else {
                    &rest[..split]
                };
                let selected = CString::new(selected).expect("object name token");
                strnfcat(
                    buf,
                    max,
                    &mut end,
                    Some(c"%s"),
                    &[VariadicArg::Text(selected)],
                );
                index += split + stop + 2;
            }
            b'#' if modstr.is_some() => {
                end = obj_desc_name_format(buf, max, end, modstr, None, pluralise);
            }
            byte => {
                buf[end] = byte;
                end += 1;
            }
        }
        index += 1;
    }
    buf[end] = 0;
    end
}

#[test]
fn object_name_format_keeps_regular_irregular_and_modifier_order() {
    use std::ffi::CStr;
    for (pattern, modifier, plural, expected) in [
        (c"&  Torch~", None, false, c"Torch"),
        (c"&  Torch~", None, true, c"Torches"),
        (c"& Kni|fe|ves|", None, false, c"Knife"),
        (c"& Kni|fe|ves|", None, true, c"Knives"),
        (c"& # Wand~", Some(c"old box~"), true, c"old boxes Wands"),
    ] {
        let mut buffer = [0; 64];
        let end = obj_desc_name_format(&mut buffer, 64, 0, Some(pattern), modifier, plural);
        assert_eq!(
            CStr::from_bytes_with_nul(&buffer[..=end]).unwrap(),
            expected
        );
    }
}

/// Format the loaded base's singular or plural name into `buf`.
/// Port of `src/obj-desc.c:object_base_name:31-38`.
pub fn object_base_name(game_data: &GameData, buf: &mut [u8], max: usize, tval: i32, plural: bool) {
    let name = game_data
        .object_bases
        .get(tval as usize)
        .and_then(|base| base.name.as_deref());
    if let Some(name) = name.filter(|name| !name.to_bytes().is_empty()) {
        obj_desc_name_format(buf, max, 0, Some(name), None, plural);
    }
}

/// Write a kind's short name, using its flavor until it is known.
/// Port of `src/obj-desc.c:object_kind_name:48-58`.
pub fn object_kind_name(
    game_data: &GameData,
    buf: &mut [u8],
    max: usize,
    kind: Option<&crate::obj::types::ObjectKind>,
    easy_know: bool,
) {
    let Some(kind) = kind else {
        return;
    };
    if !easy_know && !kind.aware {
        let flavor_text = kind
            .flavor
            .and_then(|id| game_data.flavors.records.get(id.0 as usize))
            .and_then(|flavor| flavor.text.as_deref());
        if let Some(text) = flavor_text {
            my_strcpy(buf, text, max.min(buf.len()));
            return;
        }
    }

    if let Some(name) = kind.name.as_deref() {
        obj_desc_name_format(buf, max, 0, Some(name), None, false);
    }
}

struct Description<'a> {
    buf: &'a mut [u8],
    end: usize,
}

impl Description<'_> {
    fn append(&mut self, fmt: &CStr, args: &[VariadicArg]) {
        strnfcat(self.buf, self.buf.len(), &mut self.end, Some(fmt), args);
    }

    fn number(&mut self, fmt: &CStr, value: impl Into<i64>) {
        self.append(fmt, &[Signed(value.into())]);
    }

    fn text(&mut self, fmt: &CStr, text: &CStr) {
        self.append(fmt, &[VariadicArg::Text(text.to_owned())]);
    }
}

/// Choose the loaded flavor or book name used as a pattern modifier.
/// `src/obj-desc.c:obj_desc_get_modstr:66-75`.
fn obj_desc_get_modstr<'a>(data: &'a GameData, kind: &'a ObjectKind) -> &'a CStr {
    if tval_can_have_flavor_k(Some(kind)) {
        return kind
            .flavor
            .and_then(|id| data.flavors.records.get(id.0 as usize))
            .and_then(|flavor| flavor.text.as_deref())
            .unwrap_or_default();
    }
    if tval_is_book_k(Some(kind)) {
        return kind.name.as_deref().unwrap_or_default();
    }
    c""
}

/// Choose the ordinary kind pattern or the grammar for its category.
/// `src/obj-desc.c:obj_desc_get_basename:82-178`.
fn obj_desc_get_basename<'a>(
    obj: &Object,
    kind: &'a ObjectKind,
    aware: bool,
    known_artifact: bool,
    mode: u32,
    p: Option<&Player>,
) -> &'a CStr {
    let terse = mode & ODESC_TERSE != 0;
    let show_flavor = !terse
        && kind.flavor.is_some()
        && mode & ODESC_STORE == 0
        && (!aware || p.is_none_or(|p| p.opts.opt[OPT_SHOW_FLAVORS as usize]));
    if obj.artifact.is_some() && (aware || known_artifact || terse || kind.flavor.is_none()) {
        return kind.name.as_deref().unwrap_or_default();
    }

    let (plain, flavored) = match i32::from(obj.tval) {
        TV_FLASK | TV_CHEST | TV_SHOT | TV_BOLT | TV_ARROW | TV_BOW | TV_HAFTED | TV_POLEARM
        | TV_SWORD | TV_DIGGING | TV_BOOTS | TV_GLOVES | TV_CLOAK | TV_CROWN | TV_HELM
        | TV_SHIELD | TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR | TV_LIGHT | TV_FOOD => {
            return kind.name.as_deref().unwrap_or_default();
        }
        TV_AMULET => (c"& Amulet~", c"& # Amulet~"),
        TV_RING => (c"& Ring~", c"& # Ring~"),
        TV_STAFF => (c"& Sta|ff|ves|", c"& # Sta|ff|ves|"),
        TV_WAND => (c"& Wand~", c"& # Wand~"),
        TV_ROD => (c"& Rod~", c"& # Rod~"),
        TV_POTION => (c"& Potion~", c"& # Potion~"),
        TV_SCROLL => (c"& Scroll~", c"& Scroll~ titled #"),
        TV_MUSHROOM => (c"& Mushroom~", c"& # Mushroom~"),
        TV_SHADOW_BOOK if terse => return c"& Tome~ #",
        TV_MAGIC_BOOK | TV_PRAYER_BOOK | TV_NATURE_BOOK | TV_OTHER_BOOK if terse => {
            return c"& Book~ #";
        }
        TV_MAGIC_BOOK => return c"& Book~ of Magic Spells #",
        TV_PRAYER_BOOK => return c"& Holy Book~ of Prayers #",
        TV_NATURE_BOOK => return c"& Book~ of Nature Magics #",
        TV_SHADOW_BOOK => return c"& Necromantic Tome~ #",
        TV_OTHER_BOOK => return c"& Book of Mysteries~ #",
        _ => return c"(nothing)",
    };
    if show_flavor {
        flavored
    } else {
        plain
    }
}

/// Prefix a stack count or the appropriate article.
/// `src/obj-desc.c:obj_desc_name_prefix:184-216`.
fn obj_desc_name_prefix(
    out: &mut Description<'_>,
    basename: &CStr,
    modifier: &CStr,
    known_artifact: bool,
    terse: bool,
    count: u16,
) {
    match count {
        0 => out.append(c"no more ", &[]),
        2.. => out.append(c"%u ", &[VariadicArg::Unsigned(u64::from(count))]),
        _ if known_artifact => out.append(c"the ", &[]),
        _ if !terse && basename.to_bytes().first() == Some(&b'&') => {
            let first = basename.to_bytes()[1..]
                .iter()
                .copied()
                .find(|&b| b != b' ');
            let first = if first == Some(b'#') {
                modifier.to_bytes().first().copied()
            } else {
                first
            };
            let article = if first.is_some_and(|b| is_a_vowel(i32::from(b))) {
                c"an "
            } else {
                c"a "
            };
            out.append(article, &[]);
        }
        _ => (),
    }
}

/// Format the displayed name and any known template name suffix.
/// `src/obj-desc.c:obj_desc_name:299-342`.
fn obj_desc_name(
    out: &mut Description<'_>,
    data: &GameData,
    obj: &Object,
    known: &Object,
    kind: &ObjectKind,
    mode: u32,
    p: Option<&Player>,
    artifact_name: Option<&CStr>,
) {
    let count = if mode & ODESC_ALTNUM != 0 {
        (mode >> 16) as u16
    } else {
        u16::from(obj.number)
    };
    let store = mode & ODESC_STORE != 0;
    let terse = mode & ODESC_TERSE != 0;
    let aware = kind.aware || store || mode & ODESC_SPOIL != 0;
    let plural = mode & ODESC_SINGULAR == 0
        && obj.artifact.is_none()
        && (count != 1 || mode & ODESC_PLURAL != 0);
    let known_artifact = object_is_known_artifact(obj, Some(known));
    let basename = obj_desc_get_basename(obj, kind, aware, known_artifact, mode, p);
    let modifier = obj_desc_get_modstr(data, kind);
    if mode & ODESC_PREFIX != 0 {
        obj_desc_name_prefix(out, basename, modifier, known_artifact, terse, count);
    }
    out.end = obj_desc_name_format(
        out.buf,
        out.buf.len(),
        out.end,
        Some(basename),
        Some(modifier),
        plural,
    );

    if known_artifact {
        let name = artifact_name.or_else(|| {
            obj.artifact
                .and_then(|id| data.artifacts.records.get(id.0 as usize))
                .and_then(|artifact| artifact.name.as_deref())
        });
        if let Some(name) = name {
            out.text(c" %s", name);
        }
    } else if (known.ego.is_some() && mode & ODESC_NOEGO == 0) || (store && obj.ego.is_some()) {
        if let Some(name) = obj
            .ego
            .and_then(|id| data.egos.records.get(id.0 as usize))
            .and_then(|ego| ego.name.as_deref())
        {
            out.text(c" %s", name);
        }
    } else if aware && obj.artifact.is_none() && (kind.flavor.is_some() || kind.tval == TV_SCROLL) {
        out.text(
            if terse { c" '%s'" } else { c" of %s" },
            kind.name.as_deref().unwrap_or_default(),
        );
    }
}

/// Append a chest trap label once the lock or trap is known.
/// `src/obj-desc.c:obj_desc_chest:356-368`.
fn obj_desc_chest(out: &mut Description<'_>, data: &GameData, obj: &Object, known: &Object) {
    if obj.pval != 0 && known.pval == 0 {
        return;
    }
    if let Some(label) = chest_trap_name(data, Some(obj)) {
        out.text(c" (%s)", label);
    }
}

/// Append combat properties from the remembered instance.
/// `src/obj-desc.c:obj_desc_combat:374-430` and `obj_desc_show_armor:347-351`.
fn obj_desc_combat(
    out: &mut Description<'_>,
    data: &GameData,
    obj: &Object,
    kind: &ObjectKind,
    mode: u32,
    p: Option<&Player>,
) {
    let learned = p.and_then(|player| player.obj_k.as_deref());
    let knows = |property: fn(&Object) -> bool| p.is_none() || learned.is_some_and(property);
    if flag_has(&kind.kind_flags, KF_SIZE, KF_SHOW_DICE) && knows(|obj| obj.dd != 0 && obj.ds != 0)
    {
        out.append(
            c" (%dd%d)",
            &[Signed(i64::from(obj.dd)), Signed(i64::from(obj.ds))],
        );
    }
    if flag_has(&kind.kind_flags, KF_SIZE, KF_SHOW_MULT) {
        out.number(
            c" (x%d)",
            i32::from(obj.pval) + i32::from(obj.modifiers[OBJ_MOD_MIGHT as usize]),
        );
    }
    if obj.notice & OBJ_NOTICE_ASSESSED as Bitflag == 0 && mode & ODESC_SPOIL == 0 {
        return;
    }

    let hit = object_to_hit(data, Some(obj));
    let damage = object_to_dam(data, Some(obj));
    let armor = object_to_ac(data, Some(obj));
    let standard_hit = object_has_standard_to_h(data, obj);
    if knows(|obj| obj.to_h != 0 && obj.to_d != 0)
        && (tval_is_weapon(Some(obj))
            || damage != 0
            || (hit != 0 && !tval_is_body_armor(Some(obj)))
            || ((!standard_hit || i32::from(obj.to_h) != hit)
                && obj.artifact.is_none()
                && obj.ego.is_none()))
    {
        out.append(
            c" (%+d,%+d)",
            &[Signed(i64::from(hit)), Signed(i64::from(damage))],
        );
    } else if obj.to_h < 0 && standard_hit {
        out.number(c" (%+d)", obj.to_h);
    } else if damage != 0 && knows(|obj| obj.to_d != 0) {
        out.number(c" (%+d)", damage);
    } else if hit != 0 && knows(|obj| obj.to_h != 0) {
        out.number(c" (%+d)", hit);
    }

    let show_armor = knows(|obj| obj.ac != 0) && (obj.ac != 0 || tval_is_armor(Some(obj)));
    match (knows(|obj| obj.to_a != 0), show_armor) {
        (true, true) => out.append(
            c" [%d,%+d]",
            &[Signed(i64::from(obj.ac)), Signed(i64::from(armor))],
        ),
        (true, false) if armor != 0 => out.number(c" [%+d]", armor),
        (false, true) => out.number(c" [%d]", obj.ac),
        _ => (),
    }
}

/// Append the remaining fuel for a light source.
/// `src/obj-desc.c:obj_desc_light:435-443`.
fn obj_desc_light(out: &mut Description<'_>, obj: &Object) {
    if !flag_has(&obj.flags, OF_SIZE, OF_NO_FUEL) {
        out.number(c" (%d turns)", obj.timeout);
    }
}

/// Append distinct nonzero modifiers in their first observed order.
/// `src/obj-desc.c:obj_desc_mods:449-486`.
fn obj_desc_mods(out: &mut Description<'_>, known: &Object) {
    let mut modifiers = [0; OBJ_MOD_MAX];
    let mut count = 0;
    for modifier in known.modifiers {
        if modifier != 0 && !modifiers[..count].contains(&modifier) {
            modifiers[count] = modifier;
            count += 1;
        }
    }
    if count > 0 {
        out.append(c" <", &[]);
        for (index, &modifier) in modifiers[..count].iter().enumerate() {
            out.number(if index == 0 { c"%+d" } else { c", %+d" }, modifier);
        }
        out.append(c">", &[]);
    }
}

/// Append known charges or the recharge status.
/// `src/obj-desc.c:obj_desc_charges:491-509`.
fn obj_desc_charges(out: &mut Description<'_>, obj: &Object, aware: bool, mode: u32) {
    if (aware || mode & ODESC_STORE != 0) && tval_can_have_charges(Some(obj)) {
        out.number(
            if obj.pval == 1 {
                c" (%d charge)"
            } else {
                c" (%d charges)"
            },
            obj.pval,
        );
    } else if obj.timeout > 0 {
        let rod = tval_is_rod(Some(obj));
        if rod && obj.number > 1 {
            // The average recharge time is deterministic and consumes no random draws.
            out.number(
                c" (%d charging)",
                number_charging(&mut Rng::default(), Some(obj)),
            );
        } else if rod || obj.activation.is_some() || obj.effect.is_some() {
            out.append(c" (charging)", &[]);
        }
    }
}

/// Append the user inscription and applicable status markers in order.
/// `src/obj-desc.c:obj_desc_inscrip:514-558`.
fn obj_desc_inscrip(
    out: &mut Description<'_>,
    data: &GameData,
    state: &GameState,
    obj: &Object,
    known: &Object,
    kind: &ObjectKind,
    p: Option<&Player>,
) {
    let notes = [
        quark_str(&state.quarks, obj.note),
        (!kind.aware && tval_can_have_charges(Some(obj)) && obj.pval == 0).then_some(c"empty"),
        (!kind.aware && kind.tried).then_some(c"tried"),
        (!known.curses.is_empty()).then_some(c"cursed"),
        ignore_item_ok(data, state, p, Some(obj), Some(known)).then_some(c"ignore"),
        (known.notice & OBJ_NOTICE_ASSESSED as Bitflag != 0
            && !object_runes_known(data, obj, Some(known)))
        .then_some(c"??"),
    ];
    let mut notes = notes.into_iter().flatten();
    if let Some(first) = notes.next() {
        out.text(c" {%s", first);
        for note in notes {
            out.text(c", %s", note);
        }
        out.append(c"}", &[]);
    }
}

/// Append the first applicable store status.
/// `src/obj-desc.c:obj_desc_aware:565-577`.
fn obj_desc_aware(
    out: &mut Description<'_>,
    data: &GameData,
    obj: &Object,
    known: &Object,
    aware: bool,
) {
    if !aware {
        out.append(c" {unseen}", &[]);
    } else if !object_runes_known(data, obj, Some(known)) {
        out.append(c" {??}", &[]);
    } else if !known.curses.is_empty() {
        out.append(c" {cursed}", &[]);
    }
}

/// Describes item `obj` into buffer `buf` of size `max`.
///
/// \param buf is the buffer for the description.  Must have space for at least
/// max bytes.
/// \param max is the size of the buffer, in bytes.
/// \param obj is the object to describe.
/// \param mode must be a bitwise-or of zero or one more of the following:
/// ODESC_PREFIX prepends a 'the', 'a' or number
/// ODESC_BASE results in a base description.
/// ODESC_COMBAT will add to-hit, to-dam and AC info.
/// ODESC_EXTRA will add pval/charge/inscription/ignore info.
/// ODESC_PLURAL will pluralise regardless of the number in the stack.
/// ODESC_STORE turns off ignore markers, for in-store display.
/// ODESC_SPOIL treats the object as fully identified.
/// ODESC_CAPITAL is accepted as a mode bit for compatibility with the pinned formatter.
/// ODESC_TERSE causes a terse name to be used.
/// ODESC_NOEGO omits ego names.
/// ODESC_ALTNUM causes the high 16 bits of mode to be used as the number
/// of objects instead of using obj->number.  Note that using ODESC_ALTNUM
/// is not fully compatible with ODESC_EXTRA:  the display of number of rods
/// charging does not account for the alternate number.
/// \param p is the player whose knowledge is factored into the description.
/// If p is NULL, the description is for an omniscient observer.
///
/// \returns The number of bytes used of the buffer.
/// Port of `src/obj-desc.c:object_desc:607-667`.
pub fn object_desc(
    game_data: &mut GameData,
    game_state: &GameState,
    buf: &mut [u8],
    max: usize,
    obj: Option<&Object>,
    known: Option<&Object>,
    mode: u32,
    p: Option<&Player>,
) -> usize {
    if mode & ODESC_SPOIL == 0 {
        let ordinary = obj
            .zip(known)
            .filter(|(obj, known)| obj.kind == known.kind && !tval_is_money(Some(obj)));
        if let Some((obj, known)) = ordinary {
            if let Some(kind) = obj
                .kind
                .and_then(|id| game_data.object_kinds.records.get_mut(id.0 as usize))
            {
                if let Some(ego) = known
                    .ego
                    .and(obj.ego)
                    .and_then(|id| game_data.egos.records.get_mut(id.0 as usize))
                {
                    ego.everseen = true;
                }
                if kind.aware {
                    kind.everseen = true;
                }
            }
        }
    }
    render_object_desc(game_data, game_state, buf, max, obj, known, mode, p, None)
}

/// Render a fully known artifact without changing object knowledge or its template.
pub(crate) fn describe_spoiled_object(
    game_data: &GameData,
    game_state: &GameState,
    buf: &mut [u8],
    obj: &Object,
    known: &Object,
    artifact_name: Option<&CStr>,
) -> usize {
    let max = buf.len();
    render_object_desc(
        game_data,
        game_state,
        buf,
        max,
        Some(obj),
        Some(known),
        ODESC_PREFIX | ODESC_FULL | ODESC_SPOIL,
        None,
        artifact_name,
    )
}

fn render_object_desc(
    game_data: &GameData,
    game_state: &GameState,
    buf: &mut [u8],
    max: usize,
    obj: Option<&Object>,
    known: Option<&Object>,
    mode: u32,
    p: Option<&Player>,
    artifact_name: Option<&CStr>,
) -> usize {
    let max = max.min(buf.len());
    let mut out = Description {
        buf: &mut buf[..max],
        end: 0,
    };
    let (Some(obj), Some(known)) = (obj, known) else {
        out.append(c"(nothing)", &[]);
        return out.end;
    };
    if obj.kind != known.kind {
        out.append(
            if mode & ODESC_PREFIX != 0 {
                c"an unknown item"
            } else {
                c"unknown item"
            },
            &[],
        );
        return out.end;
    }
    let Some(kind_id) = obj
        .kind
        .filter(|id| game_data.object_kinds.records.get(id.0 as usize).is_some())
    else {
        out.append(c"(nothing)", &[]);
        return out.end;
    };
    let kind_index = kind_id.0 as usize;
    if tval_is_money(Some(obj)) {
        let kind = &game_data.object_kinds.records[kind_index];
        let status = if ignore_item_ok(game_data, game_state, p, Some(obj), Some(known)) {
            c" {ignore}"
        } else {
            c""
        };
        out.append(
            c"%d gold pieces worth of %s%s",
            &[
                Signed(i64::from(obj.pval)),
                VariadicArg::Text(kind.name.as_deref().unwrap_or_default().to_owned()),
                VariadicArg::Text(status.to_owned()),
            ],
        );
        return out.end;
    }

    let kind = &game_data.object_kinds.records[kind_index];
    obj_desc_name(
        &mut out,
        game_data,
        obj,
        known,
        kind,
        mode,
        p,
        artifact_name,
    );
    if mode & ODESC_COMBAT != 0 {
        if tval_is_chest(Some(obj)) {
            obj_desc_chest(&mut out, game_data, obj, known);
        } else if tval_is_light(Some(obj)) {
            obj_desc_light(&mut out, obj);
        }
        obj_desc_combat(&mut out, game_data, known, kind, mode, p);
    }
    if mode & ODESC_EXTRA != 0 {
        obj_desc_mods(&mut out, known);
        obj_desc_charges(&mut out, obj, kind.aware, mode);
        if mode & ODESC_STORE != 0 {
            obj_desc_aware(&mut out, game_data, obj, known, kind.aware);
        } else {
            obj_desc_inscrip(&mut out, game_data, game_state, obj, known, kind, p);
        }
    }
    out.end
}

#[test]
fn description_bounds_and_unmapped_kinds_produce_terminated_output() {
    use crate::types::misc::ObjectKindId;

    let mut data = GameData::default();
    let state = GameState::default();
    let unmapped = Object {
        kind: Some(ObjectKindId(20)),
        ..Object::default()
    };
    let mut output = [b'?'; 8];
    assert_eq!(
        object_desc(
            &mut data,
            &state,
            &mut output,
            4,
            Some(&unmapped),
            Some(&unmapped),
            ODESC_FULL,
            None
        ),
        3,
    );
    assert_eq!(&output, b"(no\0????");

    let real_kind = ObjectKind {
        name: Some(c"& Crate~".into()),
        ..ObjectKind::default()
    };
    data.object_kinds.records.push(real_kind);
    let obj = Object {
        kind: Some(ObjectKindId(0)),
        tval: TV_CHEST as u8,
        number: 2,
        ..Object::default()
    };
    assert_eq!(
        object_desc(
            &mut data,
            &state,
            &mut output,
            20,
            Some(&obj),
            Some(&obj),
            ODESC_PREFIX | ODESC_COMBAT,
            None
        ),
        output.len() - 1,
    );
    assert_eq!(&output, b"2 Crate\0");
}
