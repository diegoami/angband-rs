#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// This function selects monsters by monster base symbol
/// (may be any of the characters allowed)
/// \param race the monster race being tested for suitability
/// \return true if the race is accepted
///
/// Uniques may be forbidden, or allowed on rare occasions.
///
/// This is a hook called as an argument to get_mon_num_prep()
/// Port of `src/gen-monster.c:mon_select:70-92`.
pub fn mon_select(
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    race: Option<&mut crate::mon::types::MonsterRace>,
) -> bool {
    todo!()
}
/// Accept characters representing a race or group of monsters and
/// an (adjusted) depth, and use these to set values for required
/// monster base symbol.
///
/// \param monster_type the monster type to be selected, as described below
/// \param depth the native depth to choose monsters
/// \param current_depth is the depth at which the monsters will be placed
/// \param unique_ok whether to allow uniques to be chosen
/// \return success if the monster allocation table has been rebuilt
///
/// This code has been adapted from Oangband code to make use of monster bases.
///
/// This function is called to set restrictions, point the monster
/// allocation function to mon_select() or mon_pit_hook(), and remake monster
/// allocation.
/// It undoes all of this things when called with monster_type NULL.
/// If called with a pit profile name, it will get monsters from that profile.
/// If called with monster_type "random", it will get a random monster base and
/// describe the monsters by its name (for use by cheat_room).
/// Port of `src/gen-monster.c:mon_restrict:115-178`.
pub fn mon_restrict(
    game_data: &mut crate::types::state::GameData,
    dun: &mut crate::types::state::Dun,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    monster_type: Option<&std::ffi::CStr>,
    depth: i32,
    current_depth: i32,
    unique_ok: bool,
) -> bool {
    todo!()
}
/// Place monsters, up to the number asked for, in a rectangle centered on
/// y0, x0.  Accept values for monster depth, symbol, and maximum vertical
/// and horizontal displacement.  Call monster restriction functions if
/// needed.
/// \param c the current chunk being generated
/// \param type the type of monster (see comments to mon_restrict())
/// \param depth selection depth
/// \param num the number of monsters to try and place - inexact due to groups
/// \param y0 the centre of the rectangle for monster placement
/// \param x0 the centre of the rectangle for monster placement
/// \param dy the dimensions of the rectangle
/// \param dx the dimensions of the rectangle
/// \param origin the origin for monster drops
///
/// Return prematurely if the code starts looping too much (this may happen
/// if y0 or x0 are out of bounds, or the area is already occupied).
/// Port of `src/gen-monster.c:spread_monsters:199-261`.
pub fn spread_monsters(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    r#type: Option<&std::ffi::CStr>,
    depth: i32,
    num: i32,
    y0: i32,
    x0: i32,
    dy: i32,
    dx: i32,
    origin: u8,
) {
    todo!()
}
/// To avoid rebuilding the monster list too often (which can quickly
/// get expensive), we handle monsters of a specified race separately.
///
/// \param c the current chunk being generated
/// \param racial_symbol the allowable monster_base symbols
/// \param vault_type the type of vault, which affects monster selection depth
/// \param data the vault text description, which contains the racial symbol
/// \param y1 the limits of the vault
/// \param y2 the limits of the vault
/// \param x1 the limits of the vault
/// \param x2 the limits of the vault
/// Port of `src/gen-monster.c:get_vault_monsters:277-331`.
pub fn get_vault_monsters(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    racial_symbol: Option<&mut std::ffi::CStr>,
    vault_type: Option<&mut std::ffi::CStr>,
    data: Option<&std::ffi::CStr>,
    y1: i32,
    y2: i32,
    x1: i32,
    x2: i32,
) {
    todo!()
}
/// Function for placing appropriate monsters in a room of chambers
///
/// \param c the current chunk being generated
/// \param y1 the limits of the vault
/// \param x1 the limits of the vault
/// \param y2 the limits of the vault
/// \param x2 the limits of the vault
/// \param name the name of the monster type for use in mon_restrict()
/// \param area the total room area, used for scaling monster quantity
/// Port of `src/gen-monster.c:get_chamber_monsters:344-418`.
pub fn get_chamber_monsters(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    y1: i32,
    x1: i32,
    y2: i32,
    x2: i32,
    name: Option<&mut std::ffi::CStr>,
    area: i32,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
