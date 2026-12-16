#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Return the slot number for a given name, or quit game
/// Port of `src/obj-gear.c:slot_by_name:51-66`.
pub fn slot_by_name(
    p: Option<&mut crate::player::types::Player>,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Indicate whether a slot is of a given type.
///
/// \param p is the player to test; if NULL, will assume the default body plan.
/// \param slot is the slot index for the player.
/// \param type is one of the EQUIP_* constants from list-equip-slots.h.
/// \return true if the slot can hold that type; otherwise false
/// Port of `src/obj-gear.c:slot_type_is:103-109`.
pub fn slot_type_is(
    game_data: &crate::types::state::GameData,
    p: Option<&mut crate::player::types::Player>,
    slot: i32,
    r#type: i32,
) -> bool {
    todo!()
}
/// Get the object in a specific slot (if any).  Quit if slot index is invalid.
/// Port of `src/obj-gear.c:slot_object:114-125`.
pub fn slot_object(
    p: Option<&mut crate::player::types::Player>,
    slot: i32,
) -> Option<&mut crate::obj::types::Object> {
    todo!()
}
/// Port of `src/obj-gear.c:equipped_item_by_slot_name:127-135`.
pub fn equipped_item_by_slot_name<'a>(
    p: Option<&'a mut crate::player::types::Player>,
    name: Option<&'a std::ffi::CStr>,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Port of `src/obj-gear.c:object_slot:137-148`.
pub fn object_slot(
    body: crate::player::types::PlayerBody,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Port of `src/obj-gear.c:object_is_equipped:150-153`.
pub fn object_is_equipped(
    body: crate::player::types::PlayerBody,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Port of `src/obj-gear.c:object_is_carried:155-158`.
pub fn object_is_carried(
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Check if an object is in the quiver
/// Port of `src/obj-gear.c:object_is_in_quiver:163-174`.
pub fn object_is_in_quiver(
    game_data: &crate::types::state::GameData,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Get the total number of objects in the pack or quiver that are like the
/// given object.
///
/// \param p is the player whose inventory is used for the calculation.
/// \param obj is the template for the objects to look for.
/// \param ignore_inscrip if true, ignore the inscriptions when testing whether
/// an object is similar; otherwise, test the inscriptions as well.
/// \param first if not NULL, set to the first stack like obj (by ordering in
/// the quiver or pack with quiver taking precedence over pack; if the pack
/// and quiver haven't been computed, it will be the first non-equipped stack
/// in the gear).
/// Port of `src/obj-gear.c:object_pack_total:189-249`.
pub fn object_pack_total(
    game_data: &crate::types::state::GameData,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
    ignore_inscrip: bool,
    first: Option<&mut Option<&mut crate::obj::types::Object>>,
) -> u16 {
    todo!()
}
/// Calculate the number of pack slots used by the current gear.
///
/// Note that this function does not check that there are adequate slots in the
/// quiver, just the total quantity of missiles.
/// Port of `src/obj-gear.c:pack_slots_used:257-296`.
pub fn pack_slots_used(
    game_data: &crate::types::state::GameData,
    p: Option<&crate::player::types::Player>,
) -> i32 {
    todo!()
}
/// Return a string mentioning how a given item is carried
/// Port of `src/obj-gear.c:equip_mention:301-313`.
pub fn equip_mention<'a>(
    game_state: &'a mut crate::types::state::GameState,
    p: Option<&'a mut crate::player::types::Player>,
    slot: i32,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Return a string describing how a given item is being worn.
/// Currently, only used for items in the equipment, not inventory.
/// Port of `src/obj-gear.c:equip_describe:320-332`.
pub fn equip_describe<'a>(
    game_state: &'a mut crate::types::state::GameState,
    p: Option<&'a mut crate::player::types::Player>,
    slot: i32,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Determine which equipment slot (if any) an item likes. The slot might (or
/// might not) be open, but it is a slot which the object could be equipped in.
///
/// For items where multiple slots could work (e.g. rings), the function
/// will try to return an open slot if possible.
/// Port of `src/obj-gear.c:wield_slot:341-367`.
pub fn wield_slot(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Acid has hit the player, attempt to affect some armor.
///
/// Note that the "base armor" of an object never changes.
/// If any armor is damaged (or resists), the player takes less damage.
/// Port of `src/obj-gear.c:minus_ac:376-438`.
pub fn minus_ac(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) -> bool {
    todo!()
}
/// Convert a gear object into a one character label.
/// Port of `src/obj-gear.c:gear_to_label:443-470`.
pub fn gear_to_label(
    game_data: &crate::types::state::GameData,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) -> i8 {
    todo!()
}
/// Port of `src/obj-gear.c:gear_last_item:507-510`.
pub fn gear_last_item<'a>(
    paths: &'a crate::types::state::Paths,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Port of `src/obj-gear.c:gear_insert_end:512-516`.
pub fn gear_insert_end(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Remove an amount of an object from the inventory or quiver, returning
/// a detached object which can be used.
///
/// Optionally describe what remains.
/// Port of `src/obj-gear.c:gear_object_for_use:524-634`.
pub fn gear_object_for_use<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    obj: Option<&'a mut crate::obj::types::Object>,
    num: i32,
    message: bool,
    none_left: Option<&'a mut bool>,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Calculate how much of an item is can be carried in the inventory or quiver.
/// Port of `src/obj-gear.c:inven_carry_num:749-780`.
pub fn inven_carry_num(
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    p: Option<&crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Check if we have space for some of an item in the pack.
/// Port of `src/obj-gear.c:inven_carry_okay:785-788`.
pub fn inven_carry_okay(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Describe the charges on an item in the inventory.
/// Port of `src/obj-gear.c:inven_item_charges:793-801`.
pub fn inven_item_charges(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Add an item to the players inventory.
///
/// If the new item can combine with an existing item in the inventory,
/// it will do so, using object_mergeable() and object_absorb(), else,
/// the item will be placed into the first available gear array index.
///
/// This function can be used to "over-fill" the player's pack, but only
/// once, and such an action must trigger the "overflow" code immediately.
/// Note that when the pack is being "over-filled", the new item must be
/// placed into the "overflow" slot, and the "overflow" must take place
/// before the pack is reordered, but (optionally) after the pack is
/// combined.  This may be tricky.  See "dungeon.c" for info.
///
/// Note that this code removes any location information from the object once
/// it is placed into the inventory, but takes no responsibility for removing
/// the object from any other pile it was in.
/// Port of `src/obj-gear.c:inven_carry:821-925`.
pub fn inven_carry(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
    absorb: bool,
    message: bool,
) {
    todo!()
}
/// Wield or wear a single item from the pack or floor
/// Port of `src/obj-gear.c:inven_wield:931-1021`.
pub fn inven_wield(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    obj: Option<&mut crate::obj::types::Object>,
    slot: i32,
) {
    todo!()
}
/// Take off a non-cursed equipment item
///
/// Note that taking off an item when "full" may cause that item
/// to fall to the ground.
///
/// Note also that this function does not try to combine the taken off item
/// with other inventory items - that must be done by the calling function.
/// Port of `src/obj-gear.c:inven_takeoff:1033-1068`.
pub fn inven_takeoff(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Drop (some of) a non-cursed inventory/equipment item "near" the current
/// location
///
/// There are two cases here - a single object or entire stack is being dropped,
/// or part of a stack is being split off and dropped
/// Port of `src/obj-gear.c:inven_drop:1078-1177`.
pub fn inven_drop(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    obj: Option<&mut crate::obj::types::Object>,
    amt: i32,
) {
    todo!()
}
/// Combine items in the pack, confirming no blank objects or gold
/// Port of `src/obj-gear.c:combine_pack:1242-1323`.
pub fn combine_pack(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Returns whether the pack is holding the maximum number of items.
/// Port of `src/obj-gear.c:pack_is_full:1328-1331`.
pub fn pack_is_full(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
) -> bool {
    todo!()
}
/// Returns whether the pack is holding the more than the maximum number of
/// items. If this is true, calling pack_overflow() will trigger a pack overflow.
/// Port of `src/obj-gear.c:pack_is_overfull:1337-1340`.
pub fn pack_is_overfull(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
) -> bool {
    todo!()
}
/// Overflow an item from the pack, if it is overfull.
/// Port of `src/obj-gear.c:pack_overflow:1345-1389`.
pub fn pack_overflow(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Look at an item's inscription to determine where it wants to be placed in
/// the quiver.  If the item is not appropriate for the quiver or is not
/// appropriately inscribed, return -1.
/// Port of `src/obj-gear.c:preferred_quiver_slot:1396-1427`.
pub fn preferred_quiver_slot(
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
