#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Destroys a type of item on a given percent chance.
/// The chance 'cperc' is in hundredths of a percent (1-in-10000)
/// Note that missiles are no longer necessarily all destroyed
///
/// Returns number of items destroyed.
/// Port of `src/project-obj.c:inven_damage:42-167`.
pub fn inven_damage(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    r#type: i32,
    cperc: i32,
) -> i32 {
    todo!()
}
/// Called from project() to affect objects
///
/// Called for projections with the PROJECT_ITEM flag set, which includes
/// beam, ball and breath effects.
///
/// \param origin describes what generated the projection
/// \param centre is the location of the centre of the projection; it may be
/// different than origin_get_loc(origin)
/// \param r is the distance from the centre of the effect
/// \param grid is the coordinates of the grid being handled
/// \param dam is the "damage" from the effect at distance r from the centre
/// \param typ is the projection (PROJ_) type
/// \param protected_obj is an object that should not be affected by the
/// projection, typically the object that created it
/// \return whether the effects were obvious
///
/// Note that this function determines if the player can see anything that
/// happens by taking into account: blindness, line-of-sight, and illumination.
///
/// Effects on objects which are memorized but not in view are also seen.
/// Port of `src/project-obj.c:project_o:509-593`.
pub fn project_o(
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
    log: &mut dyn crate::types::state::Log,
    origin: crate::types::state::OpaqueSource,
    centre: crate::types::misc::Loc,
    r: i32,
    grid: crate::types::misc::Loc,
    dam: i32,
    typ: i32,
    protected_obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
