#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Return the index of the curse with the given name
/// Rust ownership signature.
/// Port of `src/obj-curse.c:lookup_curse:34-44`.
pub fn lookup_curse(
    game_data: &crate::types::state::GameData,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Copy all the curses from a template to an actual object.
///
/// \param obj the object the curses are being attached to
/// \param source the curses being copied
/// Rust ownership signature.
/// Port of `src/obj-curse.c:copy_curses:52-69`.
pub fn copy_curses(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    obj: Option<&mut crate::obj::types::Object>,
    source: Option<&[i32]>,
) {
    todo!()
}
/// Check whether two objects have the exact same curses
///
/// \param obj1 the first object
/// \param obj2 the second object
/// Port of `src/obj-curse.c:curses_are_equal:77-90`.
pub fn curses_are_equal(
    game_data: &crate::types::state::GameData,
    obj1: Option<&crate::obj::types::Object>,
    obj2: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Append a given curse with a given power to an object
///
/// \param obj the object to curse
/// \param pick the index of the curse to append
/// \param power the power of the new curse
/// Rust ownership signature.
/// Port of `src/obj-curse.c:append_object_curse:143-208`.
pub fn append_object_curse(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    obj: Option<&mut crate::obj::types::Object>,
    pick: i32,
    power: i32,
) -> bool {
    todo!()
}
/// Remove a curse from an object.
///
/// \param obj is the object to manipulate
/// \param pick is the index of the curse to be removed
/// \param message if true, causes a message to be displayed if a curse was
/// removed
/// \return true if the object had the given curse; otherwise, return false
/// Port of `src/obj-curse.c:remove_object_curse:219-237`.
pub fn remove_object_curse(
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    obj: Option<&mut crate::obj::types::Object>,
    pick: i32,
    message: bool,
) -> bool {
    todo!()
}
/// Check an artifact template for active curses, remove conflicting curses, and
/// remove the "curses" field if no curses remain
/// Port of `src/obj-curse.c:check_artifact_curses:243-257`.
pub fn check_artifact_curses(
    game_data: &crate::types::state::GameData,
    art: Option<&mut crate::obj::types::Artifact>,
) {
    todo!()
}
/// Port of `src/obj-curse.c:artifact_curse_conflicts:262-308`.
pub fn artifact_curse_conflicts(
    game_data: &mut crate::types::state::GameData,
    art: Option<&mut crate::obj::types::Artifact>,
    pick: i32,
) -> bool {
    todo!()
}
/// Append a given curse with a given power to an artifact
///
/// \param art the artifact to curse
/// \param pick the index of the curse to append
/// \param power the power of the new curse
/// Port of `src/obj-curse.c:append_artifact_curse:317-345`.
pub fn append_artifact_curse(
    game_data: &mut crate::types::state::GameData,
    art: Option<&mut crate::obj::types::Artifact>,
    pick: i32,
    power: i32,
) -> bool {
    todo!()
}
/// Do a curse effect.
///
/// \param i the index into the curses array
/// \param obj the object with the curse
/// Port of `src/obj-curse.c:do_curse_effect:353-371`.
pub fn do_curse_effect(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    i: i32,
    obj: Option<&mut crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Modify the given weight for the ith curse.
///
/// \param i is the index of the curse; it must be greater than or equal to zero
/// and less than z_info->curse_max.
/// \param weight is the weight, in 1/10ths of a pound, to modify.  It will be
/// coerced to be non-negative.
/// \return the modified weight in 1/10ths of a pound.
/// Port of `src/obj-curse.c:modify_weight_for_curse:382-430`.
pub fn modify_weight_for_curse(
    game_data: &crate::types::state::GameData,
    i: i32,
    weight: i16,
) -> i16 {
    todo!()
}
/// Merge the attributes of active curses into the base attributes of an object.
///
/// \param i will, if non-negative, cause the ith curse in the curses array
/// (i >= 0 and i < z_info->curse_max) to be ignored when merging attributes
/// \param obj is the object record to modify.
///
/// The curses field of obj is left as is; the caller will likely want to clear
/// it (memfree(obj->curses); obj->curses == NULL;) since the curse attributes
/// are included directly in the other fields of obj.
/// If there is a reference to a known object in obj, its attributes are not
/// modified here.
/// The brands and slays are not modified: the logic in
/// improve_attack_modifier() does not look at curse objects for brands or
/// slays and the data file for curses does not allow them to be specified.
/// Object destruction code does not look at the element flags for curses so
/// those are not merged into the base attributes.
/// Port of `src/obj-curse.c:apply_curse_attributes:450-567`.
pub fn apply_curse_attributes(
    game_data: &crate::types::state::GameData,
    i: i32,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Port of `src/obj-curse.h:init_curse_knowledge:25-25`.
pub fn init_curse_knowledge() {
    todo!()
}
// END GENERATED SIGNATURE STUBS
