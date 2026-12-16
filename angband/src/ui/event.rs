#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Given a string, try and find it in "mappings".
/// Port of `src/ui-event.c:keycode_find_code:67-75`.
pub fn keycode_find_code(str: Option<&std::ffi::CStr>, len: usize) -> crate::ui::types::Keycode {
    todo!()
}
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
/// Convert an encoding of a set of keypresses into actual keypresses.
/// Port of `src/ui-event.c:keypress_from_text:118-228`.
pub fn keypress_from_text(
    buf: Option<&mut crate::ui::types::Keypress>,
    len: usize,
    str: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Convert a string of keypresses into their textual equivalent.
/// Port of `src/ui-event.c:keypress_to_text:233-296`.
pub fn keypress_to_text(
    buf: Option<&mut std::ffi::CStr>,
    len: usize,
    src: Option<&crate::ui::types::Keypress>,
    expand_backslash: bool,
) {
    todo!()
}
/// Convert a keypress into something readable.
/// Port of `src/ui-event.c:keypress_to_readable:302-344`.
pub fn keypress_to_readable(
    buf: Option<&mut std::ffi::CStr>,
    len: usize,
    src: crate::ui::types::Keypress,
) {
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
