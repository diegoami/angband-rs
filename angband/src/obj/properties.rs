#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Functions
/// ------------------------------------------------------------------------
/// Port of `src/obj-properties.c:lookup_obj_property:24-44`.
pub fn lookup_obj_property<'a>(
    game_data: &'a crate::types::state::GameData,
    game_state: &'a mut crate::types::state::GameState,
    r#type: i32,
    index: i32,
) -> Option<&'a mut crate::obj::types::ObjProperty> {
    todo!()
}
/// Create a "mask" of object flags of a specific type or ID threshold.
///
/// \param f is the flag array we're filling
/// \param id is whether we're masking by ID level
/// \param ... is the list of flags or ID types we're looking for
///
/// N.B. OFT_MAX must be the last item in the ... list
/// Port of `src/obj-properties.c:create_obj_flag_mask:55-78`.
pub fn create_obj_flag_mask(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    f: Option<&mut crate::types::misc::Bitflag>,
    id: i32,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
/// Print a message when an object flag is identified by use.
///
/// \param flag is the flag being noticed
/// \param name is the object name
/// Port of `src/obj-properties.c:flag_message:86-139`.
pub fn flag_message(
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    flag: i32,
    name: Option<&mut std::ffi::CStr>,
) {
    todo!()
}
/// Return the sustain flag of a given stat.
/// Port of `src/obj-properties.c:sustain_flag:144-149`.
pub fn sustain_flag(stat: i32) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
