#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::obj::types::Object;
use crate::player::types::{Player, PlayerBody, PlayerState, PlayerUpkeep, SKILL_DIGGING};
use crate::types::misc::{ObjectId, ObjectRef};
use crate::types::state::GameData;

/// Write the five digging chances out of 1600 in terrain order.
/// Port of `src/player-calcs.c:calc_digging_chances:1651-1665`.
pub fn calc_digging_chances(state: &PlayerState, chances: &mut [i32]) {
    let skill = state.skills[SKILL_DIGGING];
    // Rubble, magma, quartz, granite, and doors (player.h:106-112).
    let values = [
        skill * 8,
        (skill - 10) * 4,
        (skill - 20) * 2,
        skill - 40,
        (skill * 4 - 119) / 3,
    ];
    chances[..values.len()].copy_from_slice(&values.map(|value| value.max(0)));
}

// BEGIN GENERATED SIGNATURE STUBS

/// Decide which object comes earlier in the standard inventory listing,
/// defaulting to the first if nothing separates them.
///
/// \return whether to replace the original object with the new one
/// Port of `src/player-calcs.c:earlier_object:939-1003`.
pub fn earlier_object(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    orig: Option<&mut crate::obj::types::Object>,
    new: Option<&mut crate::obj::types::Object>,
    store: bool,
) -> bool {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/player-calcs.c:equipped_item_slot:1005-1017`.
pub fn equipped_item_slot(body: &PlayerBody, item: ObjectId) -> i32 {
    todo!()
}
/// Put the player's inventory and quiver into easily accessible arrays.  The
/// pack may be overfull by one item
/// Port of `src/player-calcs.c:calc_inventory:1023-1238`.
pub fn calc_inventory(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Return the chance, out of 100, for unlocking a locked door with the given
/// lock power.
///
/// \param p is the player trying to unlock the door.
/// \param lock_power is the power of the lock.
/// \param lock_unseen, if true, assumes the player does not have sufficient
/// light to work with the lock.
/// Port of `src/player-calcs.c:calc_unlocking_chance:1676-1690`.
pub fn calc_unlocking_chance(
    p: Option<&crate::player::types::Player>,
    lock_power: i32,
    lock_unseen: bool,
) -> i32 {
    todo!()
}
/// Calculate the blows a player would get.
///
/// \param p is the player of interest
/// \param obj is the object for which we are calculating blows
/// \param state is the player state for which we are calculating blows
/// \param extra_blows is the number of +blows available from this object and
/// this state
///
/// N.B. state->num_blows is now 100x the number of blows.
/// Rust ownership signature.
/// Port of `src/player-calcs.c:calc_blows:1703-1735`.
pub fn calc_blows(
    game_data: &GameData,
    p: &Player,
    obj: Option<&Object>,
    state: &PlayerState,
    extra_blows: i32,
) -> i32 {
    todo!()
}
/// Computes weight remaining before burdened.
/// Port of `src/player-calcs.c:weight_remaining:1756-1766`.
pub fn weight_remaining(p: Option<&mut crate::player::types::Player>) -> i32 {
    todo!()
}
/// Calculate the players current "state", taking into account
/// not only race/class intrinsics, but also objects being worn
/// and temporary spell effects.
///
/// See also calc_mana() and calc_hitpoints().
///
/// Take note of the new "speed code", in particular, a very strong
/// player will start slowing down as soon as he reaches 150 pounds,
/// but not until he reaches 450 pounds will he be half as fast as
/// a normal kobold.  This both hurts and helps the player, hurts
/// because in the old days a player could just avoid 300 pounds,
/// and helps because now carrying 300 pounds is not very painful.
///
/// The "weapon" and "bow" do *not* add to the bonuses to hit or to
/// damage, since that would affect non-combat things.  These values
/// are actually added in later, at the appropriate place.
///
/// If known_only is true, calc_bonuses() will only use the known
/// information of objects; thus it returns what the player _knows_
/// the character state to be.
/// Rust ownership signature.
/// Port of `src/player-calcs.c:calc_bonuses:1877-2331`.
pub fn calc_bonuses(
    game_data: &GameData,
    weapon_override: Option<(&Object, Option<&Object>)>,
    p: &mut Player,
    state: &mut PlayerState,
    known_only: bool,
    update: bool,
) {
    todo!()
}
/// Track the given monster
/// Port of `src/player-calcs.c:health_track:2470-2474`.
pub fn health_track(
    upkeep: Option<&mut crate::player::types::PlayerUpkeep>,
    mon: Option<&mut crate::mon::types::Monster>,
) {
    todo!()
}
/// Track the given monster race
/// Port of `src/player-calcs.c:monster_race_track:2479-2486`.
pub fn monster_race_track(
    upkeep: Option<&mut crate::player::types::PlayerUpkeep>,
    race: Option<&mut crate::mon::types::MonsterRace>,
) {
    todo!()
}
/// Track the given object
/// Rust ownership signature.
/// Port of `src/player-calcs.c:track_object:2491-2496`.
pub fn track_object(upkeep: &mut PlayerUpkeep, obj: Option<ObjectRef>) {
    todo!()
}
/// Track the given object kind
/// Port of `src/player-calcs.c:track_object_kind:2501-2506`.
pub fn track_object_kind(
    upkeep: Option<&mut crate::player::types::PlayerUpkeep>,
    kind: Option<&mut crate::obj::types::ObjectKind>,
) {
    todo!()
}
/// Cancel all object tracking
/// Port of `src/player-calcs.c:track_object_cancel:2511-2516`.
pub fn track_object_cancel(upkeep: Option<&mut crate::player::types::PlayerUpkeep>) {
    todo!()
}
/// Is the given item tracked?
/// Rust ownership signature.
/// Port of `src/player-calcs.c:tracked_object_is:2521-2524`.
pub fn tracked_object_is(upkeep: &PlayerUpkeep, obj: ObjectRef) -> bool {
    todo!()
}
/// Handle "player->upkeep->notice"
/// Port of `src/player-calcs.c:notice_stuff:2536-2560`.
pub fn notice_stuff(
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
/// Handle "player->upkeep->update"
/// Port of `src/player-calcs.c:update_stuff:2565-2630`.
pub fn update_stuff(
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
) {
    todo!()
}
/// Handle "player->upkeep->redraw"
/// Port of `src/player-calcs.c:redraw_stuff:2678-2723`.
pub fn redraw_stuff(
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Handle "player->upkeep->update" and "player->upkeep->redraw"
/// Port of `src/player-calcs.c:handle_stuff:2729-2733`.
pub fn handle_stuff(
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
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
