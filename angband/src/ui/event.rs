#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CStr;

use crate::ui::types::{Keycode, Keypress, UiEventType};

pub(super) const KEY_ENTER: Keycode = 0x9c;
pub(super) const KEY_TAB: Keycode = 0x9d;
pub(super) const KEY_BACKSPACE: Keycode = 0x9f;
pub(super) const KEY_ESCAPE: Keycode = 0xe000;

/// Ordered names from `src/ui-event.c:mappings`, using codes from `ui-event.h`.
const KEY_NAMES: &[(Keycode, &[u8])] = &[
    (KEY_ESCAPE, b"Escape"),
    (KEY_ENTER, b"Enter"),
    (KEY_TAB, b"Tab"),
    (0x9e, b"Delete"),
    (KEY_BACKSPACE, b"Backspace"),
    (0x80, b"Down"),
    (0x81, b"Left"),
    (0x82, b"Right"),
    (0x83, b"Up"),
    (0x84, b"F1"),
    (0x85, b"F2"),
    (0x86, b"F3"),
    (0x87, b"F4"),
    (0x88, b"F5"),
    (0x89, b"F6"),
    (0x8a, b"F7"),
    (0x8b, b"F8"),
    (0x8c, b"F9"),
    (0x8d, b"F10"),
    (0x8e, b"F11"),
    (0x8f, b"F12"),
    (0x90, b"F13"),
    (0x91, b"F14"),
    (0x92, b"F15"),
    (0x93, b"Help"),
    (0x94, b"Home"),
    (0x95, b"PageUp"),
    (0x96, b"End"),
    (0x97, b"PageDown"),
    (0x98, b"Insert"),
    (0x99, b"Pause"),
    (0x9a, b"Break"),
    (0x9b, b"Begin"),
];

const KC_MOD_CONTROL: u8 = 0x01;
const KC_MOD_SHIFT: u8 = 0x02;
const KC_MOD_ALT: u8 = 0x04;
const KC_MOD_META: u8 = 0x08;
const KC_MOD_KEYPAD: u8 = 0x10;

fn find_key_prefix(prefix: &[u8]) -> Keycode {
    KEY_NAMES
        .iter()
        .find(|(_, name)| name.starts_with(prefix))
        .map_or(0, |&(code, _)| code)
}

/// Find the first matching textual keycode.
/// Port of `src/ui-event.c:keycode_find_code:67-75`.
pub fn keycode_find_code(text: Option<&CStr>, len: usize) -> Keycode {
    let Some(text) = text else {
        return 0;
    };
    let bytes = text.to_bytes();
    if let Some(prefix) = bytes.get(..len) {
        find_key_prefix(prefix)
    } else {
        KEY_NAMES
            .iter()
            .find(|&&(_, name)| name == bytes)
            .map_or(0, |&(code, _)| code)
    }
}

/// Convert one ASCII hexadecimal digit.
/// Port of `src/ui-event.c:dehex:108-113`.
fn dehex(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'z' | b'A'..=b'Z' => byte.to_ascii_lowercase() - b'a' + 10,
        _ => 0,
    }
}

/// Convert an encoding of a set of keypresses into actual keypresses.
/// Port of `src/ui-event.c:keypress_from_text:118-228`.
pub fn keypress_from_text(buf: &mut [Keypress], len: usize, text: Option<&CStr>) {
    let len = len.min(buf.len());
    let buf = &mut buf[..len];
    if buf.is_empty() {
        return;
    }
    buf.fill(Keypress::default());
    let mut remaining = text.map_or(&[] as &[u8], CStr::to_bytes);
    let mut current = 0;
    let mut modifiers = 0;
    while let Some((&byte, rest)) = remaining.split_first() {
        if current == buf.len() {
            break;
        }
        remaining = rest;
        buf[current].r#type = UiEventType::EVT_KBRD;
        let mut code = match byte {
            b'\\' => {
                let Some((&escaped, rest)) = remaining.split_first() else {
                    break;
                };
                remaining = rest;
                match escaped {
                    b'x' => match remaining {
                        [first, second, rest @ ..]
                            if first.is_ascii_hexdigit() && second.is_ascii_hexdigit() =>
                        {
                            remaining = rest;
                            u32::from(dehex(*first) * 16 + dehex(*second))
                        }
                        _ => u32::from(b'?'),
                    },
                    b'a' => 7,
                    _ => i32::from(escaped as i8) as u32,
                }
            }
            b'[' => {
                let Some(end) = remaining.iter().position(|&b| b == b']') else {
                    return;
                };
                let code = find_key_prefix(&remaining[..end]);
                if code == 0 {
                    return;
                }
                remaining = &remaining[end + 1..];
                code
            }
            b'{' => {
                let Some(end) = remaining.iter().position(|&b| b == b'}') else {
                    return;
                };
                for modifier in &remaining[..end] {
                    modifiers |= match modifier {
                        b'^' => KC_MOD_CONTROL,
                        b'S' => KC_MOD_SHIFT,
                        b'A' => KC_MOD_ALT,
                        b'M' => KC_MOD_META,
                        b'K' => KC_MOD_KEYPAD,
                        _ => return,
                    };
                }
                remaining = &remaining[end + 1..];
                continue;
            }
            b'^' => {
                modifiers |= KC_MOD_CONTROL;
                continue;
            }
            // The pinned C oracle reads plain and escaped input through signed char.
            _ => i32::from(byte as i8) as u32,
        };
        if modifiers & KC_MOD_CONTROL != 0 && matches!(code, 0x40..=0x5f | 0x61..=0x7a) {
            modifiers &= !KC_MOD_CONTROL;
            code &= 0x1f;
        }
        buf[current].code = code;
        buf[current].mods = modifiers;
        current += 1;
        modifiers = 0;
    }
    buf[current.min(len - 1)].r#type = UiEventType::EVT_NONE;
}

#[test]
fn preference_keypress_parser_matches_pinned_c_buffers() {
    let source = include_str!("../../../parity/tests/fixtures/keypress-text.tsv");
    let sentinel = Keypress {
        r#type: UiEventType::EVT_MOUSE,
        code: 123,
        mods: 63,
    };
    for row in source.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let capacity = fields[0].parse().unwrap();
        let bytes: Vec<_> = (0..fields[1].len() / 2)
            .map(|index| u8::from_str_radix(&fields[1][index * 2..index * 2 + 2], 16).unwrap())
            .collect();
        let text = std::ffi::CString::new(bytes).unwrap();
        let mut keys = [sentinel; 12];
        keypress_from_text(&mut keys, capacity, Some(&text));
        let rendered = keys
            .iter()
            .map(|key| format!("{}:{}:{}", key.r#type as i32, key.code, key.mods))
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(rendered, fields[3], "{row}");
        assert_eq!(
            keycode_find_code(Some(&text), text.as_bytes().len()),
            fields[2].parse::<u32>().unwrap(),
            "{row}"
        );
    }

    assert_eq!(keycode_find_code(Some(c"Enter"), 10), 0x9c);
    assert_eq!(keycode_find_code(Some(c"Ent"), 10), 0);
    let mut keys = [sentinel];
    keypress_from_text(&mut keys, 0, Some(c"x"));
    assert_eq!(keys, [sentinel]);
}

// BEGIN GENERATED SIGNATURE STUBS

/// Given a keycode, return its textual mapping.
/// Port of `src/ui-event.c:keycode_find_desc:81-89`.
pub fn keycode_find_desc<'a>(kc: crate::ui::types::Keycode) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Given a keycode, return whether it corresponds to a printable character.
/// Port of `src/ui-event.c:keycode_isprint:95-102`.
pub fn keycode_isprint(kc: crate::ui::types::Keycode) -> bool {
    todo!()
}
/// Convert a string of keypresses into their textual equivalent.
/// Port of `src/ui-event.c:keypress_to_text:233-296`.
pub fn keypress_to_text(
    buf: &mut [u8],
    len: usize,
    src: &[crate::ui::types::Keypress],
    expand_backslash: bool,
) {
    todo!()
}
/// Convert a keypress into something readable.
/// Port of `src/ui-event.c:keypress_to_readable:302-344`.
pub fn keypress_to_readable(buf: &mut [u8], len: usize, src: crate::ui::types::Keypress) {
    todo!()
}
/// Return whether the given display char matches an entered symbol
/// Port of `src/ui-event.c:char_matches_key:350-359`.
pub fn char_matches_key(c: crate::types::misc::Wchar, key: crate::ui::types::Keycode) -> bool {
    todo!()
}
/// Check if a UI event matches a certain keycode ('a', 'b', etc)
/// Port of `src/ui-event.c:event_is_key:364-367`.
pub fn event_is_key(e: crate::ui::types::UiEvent, key: crate::ui::types::Keycode) -> bool {
    todo!()
}
/// Check if a UI event matches a certain mouse button (1, 2, 3)
/// Port of `src/ui-event.c:event_is_mouse:372-375`.
pub fn event_is_mouse(e: crate::ui::types::UiEvent, button: u8) -> bool {
    todo!()
}
/// Check if a UI event matches a certain mouse button (1, 2, 3) and has
/// specific modifiers (KC_MOD_*)
/// Port of `src/ui-event.c:event_is_mouse_m:381-384`.
pub fn event_is_mouse_m(e: crate::ui::types::UiEvent, button: u8, mods: u8) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
