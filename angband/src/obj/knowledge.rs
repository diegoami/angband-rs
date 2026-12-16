#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// The number of runes
/// Port of `src/obj-knowledge.c:max_runes:234-237`.
pub fn max_runes(game_state: &crate::types::state::GameState) -> i32 {
    todo!()
}
/// The variety of a rune
/// Port of `src/obj-knowledge.c:rune_variety:242-245`.
pub fn rune_variety(
    game_state: &crate::types::state::GameState,
    i: usize,
) -> crate::types::state::OpaqueRuneVariety {
    todo!()
}
/// Reports if the player knows a given rune
///
/// \param p is the player
/// \param i is the rune's number in the rune list
/// Port of `src/obj-knowledge.c:player_knows_rune:253-320`.
pub fn player_knows_rune(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    i: usize,
) -> bool {
    todo!()
}
/// The name of a rune
/// Port of `src/obj-knowledge.c:rune_name:325-341`.
pub fn rune_name(
    game_state: &mut crate::types::state::GameState,
    i: usize,
) -> Option<&std::ffi::CStr> {
    todo!()
}
/// The description of a rune
/// Port of `src/obj-knowledge.c:rune_desc:346-401`.
pub fn rune_desc<'a>(
    game_data: &'a crate::types::state::GameData,
    game_state: &'a mut crate::types::state::GameState,
    i: usize,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// The autoinscription index (if any) of a rune
/// Port of `src/obj-knowledge.c:rune_note:406-409`.
pub fn rune_note(
    game_state: &crate::types::state::GameState,
    i: usize,
) -> crate::types::state::OpaqueQuarkT {
    todo!()
}
/// Set an autoinscription on a rune
/// Port of `src/obj-knowledge.c:rune_set_note:414-422`.
pub fn rune_set_note(
    game_state: &mut crate::types::state::GameState,
    i: usize,
    inscription: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Check if a brand is known to the player
///
/// \param p is the player
/// \param i is the index of the brand
/// Port of `src/obj-knowledge.c:player_knows_brand:436-439`.
pub fn player_knows_brand(p: Option<&mut crate::player::types::Player>, i: i32) -> bool {
    todo!()
}
/// Check if a slay is known to the player
///
/// \param p is the player
/// \param i is the index of the slay
/// Port of `src/obj-knowledge.c:player_knows_slay:447-450`.
pub fn player_knows_slay(p: Option<&mut crate::player::types::Player>, i: i32) -> bool {
    todo!()
}
/// Check if a curse is known to the player
///
/// \param p is the player
/// \param index is the index of the curse
/// Port of `src/obj-knowledge.c:player_knows_curse:458-461`.
pub fn player_knows_curse(p: Option<&mut crate::player::types::Player>, index: i32) -> bool {
    todo!()
}
/// Check if an ego item type is known to the player
///
/// \param p is the player
/// \param ego is the ego item type
/// \param obj may be NULL to test whether the player knows the ego in general;
/// if obj is not NULL, the test is for whether the ego is known for that
/// specific object (allows for the ego to be known for the object in the
/// case where an ego has range of at least two values, including zero, for
/// a modifier, the player doesn't know that modifier, and the object has
/// zero for that modifier)
/// Port of `src/obj-knowledge.c:player_knows_ego:475-533`.
pub fn player_knows_ego(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    p: Option<&mut crate::player::types::Player>,
    ego: Option<&mut crate::obj::types::EgoItem>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Checks whether the player is aware of the object's effect when used
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_effect_is_known:540-545`.
pub fn object_effect_is_known(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Checks whether the object is known to be an artifact
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_is_known_artifact:552-556`.
pub fn object_is_known_artifact(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Checks whether the object is in a store (not the home)
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_is_in_store:563-577`.
pub fn object_is_in_store(
    game_data: &crate::types::state::GameData,
    stores: &mut crate::types::state::Stores,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Checks whether the object has the usual to-hit value
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_has_standard_to_h:584-595`.
pub fn object_has_standard_to_h(
    rng: &mut crate::types::state::Rng,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Check if an object has a rune
///
/// \param obj is the object
/// \param rune_no is the rune's number in the rune list
/// Port of `src/obj-knowledge.c:object_has_rune:603-671`.
pub fn object_has_rune(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    rune_no: i32,
) -> bool {
    todo!()
}
/// Check if all the runes on an object are known to the player
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_runes_known:734-746`.
pub fn object_runes_known(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Check if an object is fully known to the player
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_fully_known:754-763`.
pub fn object_fully_known(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Checks whether a player knows whether an object has a given flag
///
/// \param p is the player
/// \param obj is the object
/// \param flag is the flag
/// Port of `src/obj-knowledge.c:object_flag_is_known:773-786`.
pub fn object_flag_is_known(
    game_data: &crate::types::state::GameData,
    p: Option<&crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
    flag: i32,
) -> bool {
    todo!()
}
/// Checks whether a player knows the given element properties of an object
///
/// \param p is the player
/// \param obj is the object
/// \param element is the element
/// Port of `src/obj-knowledge.c:object_element_is_known:795-810`.
pub fn object_element_is_known(
    game_data: &crate::types::state::GameData,
    p: Option<&crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
    element: i32,
) -> bool {
    todo!()
}
/// Sets the basic details on a known object
/// Port of `src/obj-knowledge.c:object_set_base_known:820-857`.
pub fn object_set_base_known(
    rng: &mut crate::types::state::Rng,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Gain knowledge based on sensing an object on the floor
/// Port of `src/obj-knowledge.c:object_sense:862-898`.
pub fn object_sense(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Gain knowledge based on seeing an object on the floor
/// Port of `src/obj-knowledge.c:object_see:903-955`.
pub fn object_see(
    paths: &crate::types::state::Paths,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Gain knowledge based on being an the same square as an object
/// Port of `src/obj-knowledge.c:object_touch:960-972`.
pub fn object_touch(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Gain knowledge based on grabbing an object from a monster
/// Port of `src/obj-knowledge.c:object_grab:978-1013`.
pub fn object_grab(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Transfer player object knowledge to an object
///
/// \param p is the player
/// \param obj is the object
/// Port of `src/obj-knowledge.c:player_know_object:1022-1211`.
pub fn player_know_object(
    game_data: &crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Propagate player knowledge of objects to all objects
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:update_player_object_knowledge:1218-1250`.
pub fn update_player_object_knowledge(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn a flag
/// Port of `src/obj-knowledge.c:player_learn_flag:1379-1383`.
pub fn player_learn_flag(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    flag: i32,
) {
    todo!()
}
/// Learn a slay.
/// Port of `src/obj-knowledge.c:player_learn_slay:1388-1406`.
pub fn player_learn_slay(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    index: i32,
) {
    todo!()
}
/// Learn a brand.
/// Port of `src/obj-knowledge.c:player_learn_brand:1411-1429`.
pub fn player_learn_brand(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    index: i32,
) {
    todo!()
}
/// Learn a curse
/// Port of `src/obj-knowledge.c:player_learn_curse:1435-1442`.
pub fn player_learn_curse(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    curse: Option<&mut crate::obj::types::Curse>,
) {
    todo!()
}
/// Learn all innate runes
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:player_learn_innate:1449-1467`.
pub fn player_learn_innate(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn absolutely everything
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:player_learn_all_runes:1474-1480`.
pub fn player_learn_all_runes(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn a random unknown rune from an object
///
/// \param p is the player
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_learn_unknown_rune:1798-1812`.
pub fn object_learn_unknown_rune(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Learn object properties that become obvious on wielding or wearing
///
/// \param p is the player
/// \param obj is the wielded object
/// Port of `src/obj-knowledge.c:object_learn_on_wield:1820-1883`.
pub fn object_learn_on_wield(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Learn object properties that become obvious on making a shapechange
///
/// \param p is the player
/// \param name is the name of the assumed shape
/// Port of `src/obj-knowledge.c:shape_learn_on_assume:1891-1911`.
pub fn shape_learn_on_assume(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    name: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Learn object properties that become obvious on use, mark it as
/// aware and reward the player with some experience.
///
/// \param p is the player
/// \param obj is the used object
/// Port of `src/obj-knowledge.c:object_learn_on_use:1920-1931`.
pub fn object_learn_on_use(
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
) {
    todo!()
}
/// Learn attack bonus on making a ranged attack.
/// Can be applied to the missile or the missile launcher
///
/// \param p is the player
/// \param obj is the missile or launcher
/// Port of `src/obj-knowledge.c:missile_learn_on_ranged_attack:1940-1956`.
pub fn missile_learn_on_ranged_attack(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Learn things which happen on defending.
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:equip_learn_on_defend:1969-1994`.
pub fn equip_learn_on_defend(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn to-hit bonus on making a ranged attack.
/// Does not apply to weapon or bow
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:equip_learn_on_ranged_attack:2002-2029`.
pub fn equip_learn_on_ranged_attack(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn things which happen on making a melee attack.
/// Does not apply to bow
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:equip_learn_on_melee_attack:2038-2074`.
pub fn equip_learn_on_melee_attack(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn a given object flag of wielded items or shape.
///
/// \param p is the player
/// \param flag is the flag to notice
/// Port of `src/obj-knowledge.c:equip_learn_flag:2083-2123`.
pub fn equip_learn_flag(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    flag: i32,
) {
    todo!()
}
/// Learn the elemental resistance properties of wielded items or shape.
///
/// \param p is the player
/// \param element is the element to notice
/// Port of `src/obj-knowledge.c:equip_learn_element:2131-2172`.
pub fn equip_learn_element(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    element: i32,
) {
    todo!()
}
/// Learn things that would be noticed in time.
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:equip_learn_after_time:2179-2234`.
pub fn equip_learn_after_time(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Checks whether an object counts as "known" due to EASY_KNOW status
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:easy_know:2247-2254`.
pub fn easy_know(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Checks whether the player is aware of the object's flavour
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_flavor_is_aware:2261-2265`.
pub fn object_flavor_is_aware(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Checks whether the player has tried to use other objects of the same kind
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_flavor_was_tried:2272-2276`.
pub fn object_flavor_was_tried(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Mark an object's flavour as as one the player is aware of.
///
/// \param p is the player becoming aware of the flavor
/// \param obj is the object whose flavour should be marked as aware
/// Port of `src/obj-knowledge.c:object_flavor_aware:2284-2331`.
pub fn object_flavor_aware(
    game_data: &crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    event_bus: &mut crate::types::state::EventBus,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Mark an object's flavour as tried.
///
/// \param obj is the object whose flavour should be marked
/// Port of `src/obj-knowledge.c:object_flavor_tried:2338-2347`.
pub fn object_flavor_tried(
    game_data: &crate::types::state::GameData,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
