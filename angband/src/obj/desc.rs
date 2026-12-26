#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::util::my_strcpy;
use crate::obj::types::Object;
use crate::player::types::Player;
use crate::types::state::{GameData, GameState};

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
    use crate::base::form::strnfcat;
    use crate::types::state::VariadicArg;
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

// BEGIN GENERATED SIGNATURE STUBS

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
/// ODESC_CAPITAL capitalises the object name.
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
/// Rust ownership signature.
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
    todo!()
}
// END GENERATED SIGNATURE STUBS
