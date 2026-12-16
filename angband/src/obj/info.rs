#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Gets information about the average damage/turn that can be inflicted if
/// the player uses the given weapon.  Uses the standard (not O) damage
/// calculations.
///
/// \param obj is the melee weapon or launched/thrown missile to evaluate.
/// \param normal_damage is dereferenced and set to the average damage per
/// turn times ten if no brands or slays are effective.
/// \param brand_damage must point to z_info->brand_max ints.  brand_damage[i]
/// is set to the average damage per turn times ten with the ith brand from the
/// global brands array if that brand is present and is not overridden by a
/// more powerful brand that is also present for the same element; otherwise,
/// brand_damage[i] is not modified.
/// \param slay_damage must point to z_info->slay_max ints.  slay_damage[i]
/// is set to the average damage per turn times ten with the ith slay from the
/// global slays array if that slay is present and is not overridden by a
/// more powerful slay that is also present for the same monsters; otherwise,
/// slay_damage[i] is not modified.
/// \param nonweap_slay is dereferenced and set to true if an off-weapon slay
/// or brand affects the damage or to false if no off-weapon slay or brand
/// affects the damage.
/// \param throw causes, if true, the damage to be calculated as if obj is
/// thrown.
/// \return true if there is at least one known brand or slay that could
/// affect the damage; otherwise, return false.
///
/// Note that the results are meaningless if called on a fake ego object as
/// the actual ego may have different properties.
/// Port of `src/obj-info.c:obj_known_damage:1046-1256`.
pub fn obj_known_damage(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    normal_damage: Option<&mut i32>,
    brand_damage: Option<&mut i32>,
    slay_damage: Option<&mut i32>,
    nonweap_slay: Option<&mut bool>,
    throw: bool,
) -> bool {
    todo!()
}
/// Gets information about the average damage/turn that can be inflicted if
/// the player uses the given weapon.  Uses the OAngband damage calculations.
///
/// \param obj is the melee weapon or launched/thrown missile to evaluate.
/// \param normal_damage is dereferenced and set to the average damage per
/// turn times ten if no brands or slays are effective.
/// \param brand_damage must point to z_info->brand_max ints.  brand_damage[i]
/// is set to the average damage per turn times ten with the ith brand from the
/// global brands array if that brand is present and is not overridden by a
/// more power brand that is also present for the same element; otherwise,
/// brand_damage[i] is not modified.
/// \param slay_damage must point to z_info->slay_max ints.  slay_damage[i]
/// is set to the average damage times ten per turn with the ith slay from the
/// global slays array if that slay is present and is not overridden by a
/// more powerful slay that is also present for the same monsters; otherwise,
/// slay_damage[i] is not modified.
/// \param nonweap_slay is dereferenced and set to true if an off-weapon slay
/// or brand affects the damage or to false if no off-weapon slay or brand
/// affects the damage.
/// \param throw causes, if true, the damage to be calculated as if obj is
/// thrown.
/// \return true if there is at least one known brand or slay that could
/// affect the damage; otherwise, return false.
///
/// Note that the results are meaningless if called on a fake ego object as
/// the actual ego may have different properties.
/// Port of `src/obj-info.c:o_obj_known_damage:1287-1537`.
pub fn o_obj_known_damage(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    normal_damage: Option<&mut i32>,
    brand_damage: Option<&mut i32>,
    slay_damage: Option<&mut i32>,
    nonweap_slay: Option<&mut bool>,
    throw: bool,
) -> bool {
    todo!()
}
/// Provide information on an item, including how it would affect the current
/// player's state.
///
/// returns true if anything is printed.
/// Port of `src/obj-info.c:object_info:2417-2421`.
pub fn object_info<'a>(
    game_data: &'a mut crate::types::state::GameData,
    player: &'a mut crate::player::types::Player,
    stores: &'a mut crate::types::state::Stores,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    obj: Option<&'a crate::obj::types::Object>,
    mode: crate::types::state::OpaqueOinfoDetailT,
) -> Option<&'a mut crate::types::state::OpaqueTextblock> {
    todo!()
}
/// Provide information on an ego-item type
/// Port of `src/obj-info.c:object_info_ego:2426-2469`.
pub fn object_info_ego<'a>(
    game_data: &'a mut crate::types::state::GameData,
    player: &'a mut crate::player::types::Player,
    stores: &'a mut crate::types::state::Stores,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    ego: Option<&'a mut crate::obj::types::EgoItem>,
) -> Option<&'a mut crate::types::state::OpaqueTextblock> {
    todo!()
}
/// Provide information on an item suitable for writing to the character dump
/// - keep it brief.
/// Port of `src/obj-info.c:object_info_chardump:2477-2483`.
pub fn object_info_chardump(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    f: Option<&mut crate::types::state::OpaqueAngFile>,
    obj: Option<&crate::obj::types::Object>,
    indent: i32,
    wrap: i32,
) {
    todo!()
}
/// Provide spoiler information on an item.
///
/// Practically, this means that we should not print anything which relies upon
/// the player's current state, since that is not suitable for spoiler material.
/// Port of `src/obj-info.c:object_info_spoil:2492-2497`.
pub fn object_info_spoil(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    f: Option<&mut crate::types::state::OpaqueAngFile>,
    obj: Option<&crate::obj::types::Object>,
    wrap: i32,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
