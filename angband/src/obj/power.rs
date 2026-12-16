#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Evaluate the object's overall power level.
/// Port of `src/obj-power.c:object_power:1005-1049`.
pub fn object_power(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    verbose: bool,
    log_file: Option<&mut crate::types::state::OpaqueAngFile>,
) -> i32 {
    todo!()
}
/// Return the real price of a known (or partly known) item.
///
/// Wand and staffs get cost for each charge.
///
/// Wearable items (weapons, launchers, jewelry, lights, armour) and ammo
/// are priced according to their power rating. All ammo, and normal (non-ego)
/// torches are scaled down by AMMO_RESCALER to reflect their impermanence.
/// Port of `src/obj-power.c:object_value_real:1099-1247`.
pub fn object_value_real(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    qty: i32,
) -> i32 {
    todo!()
}
/// Return the price of an item including plusses (and charges).
///
/// This function returns the "value" of the given item (qty one).
///
/// Never notice unknown bonuses or properties, including curses,
/// since that would give the player information they did not have.
/// Port of `src/obj-power.c:object_value:1258-1275`.
pub fn object_value(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    qty: i32,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
