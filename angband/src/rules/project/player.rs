#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Adjust damage according to resistance or vulnerability.
///
/// \param p is the player
/// \param type is the attack type we are checking.
/// \param dam is the unadjusted damage.
/// \param dam_aspect is the calc we want (min, avg, max, random).
/// \param resist is the degree of resistance (-1 = vuln, 3 = immune).
/// \param actual will, if true, cause the player to learn about resistances
/// that affected the damage.  If actual is false, the player's knowledge
/// is not changed by the damage calculation.
/// Port of `src/project-player.c:adjust_dam:48-98`.
pub fn adjust_dam(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    r#type: i32,
    dam: i32,
    dam_aspect: crate::types::state::OpaqueAspect,
    resist: i32,
    actual: bool,
) -> i32 {
    todo!()
}
/// Called from project() to affect the player
///
/// Called for projections with the PROJECT_PLAY flag set, which includes
/// bolt, beam, ball and breath effects.
///
/// \param origin describes what generated the projection
/// \param centre is the location of the centre of projection; it may be
/// different than origin_get_loc(origin).
/// \param r is the distance from the centre of the effect
/// \param grid is the coordinates of the grid being handled
/// \param dam is the "damage" from the effect at distance r from the centre
/// \param typ is the projection (PROJ_) type
/// \param power is, if the origin of the projection is a monster, the spell
/// power of that monster
/// \param self will, if true, allows the caster of a projection to be affected
/// by the projection.  If self is false, the caster of the projection is not
/// affected by the projection.
/// \return whether the effects were obvious
///
/// If "r" is non-zero, then the blast was centered elsewhere; the damage
/// is reduced in project() before being passed in here.  This can happen if a
/// monster breathes at the player and hits a wall instead.
///
/// We assume the player is aware of some effect, and always return "true".
/// Port of `src/project-player.c:project_p:795-932`.
pub fn project_p(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    origin: crate::types::state::OpaqueSource,
    centre: crate::types::misc::Loc,
    r: i32,
    grid: crate::types::misc::Loc,
    dam: i32,
    typ: i32,
    power: i32,
    self_arg: bool,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
