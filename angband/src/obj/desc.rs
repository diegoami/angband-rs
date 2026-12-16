#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Puts the object base kind's name into buf.
/// Port of `src/obj-desc.c:object_base_name:31-38`.
pub fn object_base_name(
    game_data: &mut crate::types::state::GameData,
    buf: Option<&mut std::ffi::CStr>,
    max: usize,
    tval: i32,
    plural: bool,
) {
    todo!()
}
/// Puts a very stripped-down version of an object's name into buf.
/// If easy_know is true, then the IDed names are used, otherwise
/// flavours, scroll names, etc will be used.
///
/// Just truncates if the buffer isn't big enough.
/// Port of `src/obj-desc.c:object_kind_name:48-58`.
pub fn object_kind_name(
    buf: Option<&mut std::ffi::CStr>,
    max: usize,
    kind: Option<&crate::obj::types::ObjectKind>,
    easy_know: bool,
) {
    todo!()
}
/// Formats 'fmt' into 'buf', with the following formatting characters:
///
/// '~' at the end of a word (e.g. "fridge~") will pluralise
///
/// '|x|y|' will be output as 'x' if singular or 'y' if plural
/// (e.g. "kni|fe|ves|")
///
/// '#' will be replaced with 'modstr' (which may contain the pluralising
/// formats given above).
/// Port of `src/obj-desc.c:obj_desc_name_format:231-293`.
pub fn obj_desc_name_format(
    buf: Option<&mut std::ffi::CStr>,
    max: usize,
    end: usize,
    fmt: Option<&std::ffi::CStr>,
    modstr: Option<&std::ffi::CStr>,
    pluralise: bool,
) -> usize {
    todo!()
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
/// Port of `src/obj-desc.c:object_desc:607-667`.
pub fn object_desc(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    buf: Option<&mut std::ffi::CStr>,
    max: usize,
    obj: Option<&crate::obj::types::Object>,
    mode: u32,
    p: Option<&crate::player::types::Player>,
) -> usize {
    todo!()
}
// END GENERATED SIGNATURE STUBS
