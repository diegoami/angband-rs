#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Check if two slays affect the same set of monsters
/// Rust ownership signature.
/// Port of `src/obj-slays.c:same_monsters_slain:40-48`.
pub fn same_monsters_slain(
    game_data: &crate::types::state::GameData,
    slay1: i32,
    slay2: i32,
) -> bool {
    todo!()
}
/// Add all the slays from one structure to another
///
/// \param dest the address the slays are going to
/// \param source the slays being copied
/// Rust ownership signature.
/// Port of `src/obj-slays.c:copy_slays:56-83`.
pub fn copy_slays(
    game_data: &crate::types::state::GameData,
    dest: &mut Vec<bool>,
    source: Option<&[bool]>,
) {
    todo!()
}
/// Add all the brands from one structure to another
///
/// \param dest the address the brands are going to
/// \param source the brands being copied
/// Rust ownership signature.
/// Port of `src/obj-slays.c:copy_brands:91-117`.
pub fn copy_brands(
    game_data: &crate::types::state::GameData,
    dest: &mut Vec<bool>,
    source: Option<&[bool]>,
) {
    todo!()
}
/// Append a given brand to a list of brands
///
/// \param current the list of brands to modify
/// \param pick is the index, greater than or equal to zero and less than
/// z_info->brand_max, of the brand to append
/// \return true if the given brand is not present in the list or is stronger
/// than any brand present for the same element; return false and do not
/// append the given brand if it is weaker than any brand already present in
/// the list for the same element
///
/// Internally assumes that current has no redundant brands.
/// Rust ownership signature.
/// Port of `src/obj-slays.c:append_brand:132-165`.
pub fn append_brand(
    game_data: &crate::types::state::GameData,
    current: &mut Vec<bool>,
    pick: i32,
) -> bool {
    todo!()
}
/// Append a given slay to a list of slays
///
/// \param current the list of slays to modify
/// \param pick is the index, greater than or equal to zero and less than
/// z_info->slay_max, of the slay to append
/// \return true if the given slay is not present in the list or is stronger
/// than any slay present affecting the same set of creatures; return false and
/// do not append the given slay if it is weaker than any slay already present
/// and affecting the same set of creatures
///
/// Internally assumes that current has no redundant slays.
/// Rust ownership signature.
/// Port of `src/obj-slays.c:append_slay:180-215`.
pub fn append_slay(
    game_data: &crate::types::state::GameData,
    current: &mut Vec<bool>,
    pick: i32,
) -> bool {
    todo!()
}
/// Return the number of brands present
///
/// \param brands_on is an array of z_info->brand_max booleans indicating
/// whether each brand is present
/// Port of `src/obj-slays.c:brand_count:223-235`.
pub fn brand_count(game_data: &crate::types::state::GameData, brands_on: &[bool]) -> i32 {
    todo!()
}
/// Return the number of slays present
///
/// \param slays_on is an array of z_info->slay_max booleans indicating whether
/// each slay is present
/// Port of `src/obj-slays.c:slay_count:244-256`.
pub fn slay_count(game_data: &crate::types::state::GameData, slays_on: &[bool]) -> i32 {
    todo!()
}
/// Player has a temporary brand
///
/// \param p is the player
/// \param idx is the index of the brand
/// Rust ownership signature.
/// Port of `src/obj-slays.c:player_has_temporary_brand:287-298`.
pub fn player_has_temporary_brand(
    game_data: &crate::types::state::GameData,
    p: Option<&crate::player::types::Player>,
    idx: i32,
) -> bool {
    todo!()
}
/// Player has a temporary slay
///
/// \param p is the player
/// \param idx is the index of the slay
/// Rust ownership signature.
/// Port of `src/obj-slays.c:player_has_temporary_slay:306-317`.
pub fn player_has_temporary_slay(
    game_data: &crate::types::state::GameData,
    p: Option<&crate::player::types::Player>,
    idx: i32,
) -> bool {
    todo!()
}
/// Return the multiplicative factor for a brand hitting a given monster.
/// Account for any elemental vulnerabilities but not for resistances.
/// Rust ownership signature.
/// Port of `src/obj-slays.c:get_monster_brand_multiplier:323-341`.
pub fn get_monster_brand_multiplier(
    game_data: &crate::types::state::GameData,
    mon: Option<&crate::mon::types::Monster>,
    b: Option<&crate::obj::types::Brand>,
    is_o_combat: bool,
) -> i32 {
    todo!()
}
/// Extract the multiplier from a given object hitting a given monster.
///
/// \param p is the player performing the attack
/// \param obj is the object being used to attack
/// \param mon is the monster being attacked
/// \param brand_used is the brand that gave the best multiplier, or NULL
/// \param slay_used is the slay that gave the best multiplier, or NULL
/// \param verb is the verb used in the attack ("smite", etc)
/// \param range is whether or not this is a ranged attack
/// Rust ownership signature.
/// Port of `src/obj-slays.c:improve_attack_modifier:354-426`.
pub fn improve_attack_modifier(
    game_data: &crate::types::state::GameData,
    p: Option<&crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
    mon: Option<&crate::mon::types::Monster>,
    brand_used: Option<&mut i32>,
    slay_used: Option<&mut i32>,
    verb: &mut [u8],
    range: bool,
) {
    todo!()
}
/// React to slays which hurt a monster
///
/// \param obj is the object we're testing for slays
/// \param mon is the monster we're testing for being slain
/// Rust ownership signature.
/// Port of `src/obj-slays.c:react_to_slay:435-449`.
pub fn react_to_slay(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
    mon: Option<&crate::mon::types::Monster>,
) -> bool {
    todo!()
}
/// Learn about object and monster properties related to slays and brands from
/// a melee attack.
///
/// \param p is the player learning from the experience.
/// \param weapon is the equipped weapon used in the attack; this is a parameter
/// to allow for the possibility of dual-wielding or body types with multiple
/// equipped weapons.  May be NULL for an unarmed attack.
/// \param mon is the monster being attacked.
/// Port of `src/obj-slays.c:learn_brand_slay_from_melee:597-601`.
pub fn learn_brand_slay_from_melee(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    weapon: Option<&mut crate::obj::types::Object>,
    mon: Option<&crate::mon::types::Monster>,
) {
    todo!()
}
/// Learn about object and monster properties related to slays and brands
/// from a ranged attack with a missile launcher.
///
/// \param p is the player learning from the experience.
/// \param missile is the missile used in the attack.  Must not be NULL.
/// \param launcher is the launcher used in the attack; this is a parameter
/// to allow for body types with multiple equipped launchers.  Must not be NULL.
/// \param mon is the monster being attacked.
/// Port of `src/obj-slays.c:learn_brand_slay_from_launch:614-619`.
pub fn learn_brand_slay_from_launch(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    missile: Option<&mut crate::obj::types::Object>,
    launcher: Option<&mut crate::obj::types::Object>,
    mon: Option<&crate::mon::types::Monster>,
) {
    todo!()
}
/// Learn about object and monster properties related to slays and brands
/// from a ranged attack with a thrown object.
///
/// \param p is the player learning from the experience.
/// \param missile is the thrown object used in the attack.  Must not be NULL.
/// \param mon is the monster being attacked.
/// Port of `src/obj-slays.c:learn_brand_slay_from_throw:630-635`.
pub fn learn_brand_slay_from_throw(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    missile: Option<&mut crate::obj::types::Object>,
    mon: Option<&crate::mon::types::Monster>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
