#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Thrust the player or a monster away from the source of a projection.
///
/// Monsters and players can be pushed past monsters or players weaker than
/// they are.
/// Port of `src/project-mon.c:thrust_away:87-236`.
pub fn thrust_away(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    centre: crate::types::misc::Loc,
    target: crate::types::misc::Loc,
    grids_away: i32,
) {
    todo!()
}
/// Called from project() to affect monsters
///
/// Called for projections with the PROJECT_KILL flag set, which includes
/// bolt, beam, ball and breath effects.
///
/// \param origin describes what generated the projection
/// \param centre is the location of the centre of the projection; it may be
/// different than origin_get_loc(origin)
/// \param r is the distance from the centre of the effect
/// \param grid is the coordinates of the grid being handled
/// \param dam is the "damage" from the effect at distance r from the centre
/// \param typ is the projection (PROJ_) type
/// \param flg consists of any relevant PROJECT_ flags
/// \param did_hit is dereferenced and set to true if there is a monster in
/// grid and the projection could affect it (note that does not account for
/// things like a monster resistance).  Otherwise, did_hit is dereferenced and
/// set to false.
/// \param was_obvious is dereferenced and set to true if the effects of the
/// projection on a monster in grid were obvious to the player.  Otherwise,
/// was_obvious is dereferenced and set to false.
///
/// Note that this routine can handle "no damage" attacks (like teleport) by
/// taking a zero damage, and can even take parameters to attacks (like
/// confuse) by accepting a "damage", using it to calculate the effect, and
/// then setting the damage to zero.  Note that actual damage should be already
/// adjusted for distance from the "epicenter" when passed in, but other effects
/// may be influenced by r.
///
/// Note that "polymorph" is dangerous, since a failure in "place_monster()"'
/// may result in a dereference of an invalid pointer.  XXX XXX XXX
///
/// Various messages are produced, and damage is applied.
///
/// Just casting an element (e.g. plasma) does not make you immune, you must
/// actually be made of that substance, or breathe big balls of it.
///
/// We assume that "Plasma" monsters, and "Plasma" breathers, are immune
/// to plasma.
///
/// We assume "Nether" is an evil, necromantic force, so it doesn't hurt undead,
/// and hurts evil less.  If can breath nether, then it resists it as well.
/// This should actually be coded into monster records rather than aasumed - NRM
///
/// Damage reductions use the following formulas:
/// Note that "dam = dam * 6 / (randint1(6) + 6);"
/// gives avg damage of .655, ranging from .858 to .500
/// Note that "dam = dam * 5 / (randint1(6) + 6);"
/// gives avg damage of .544, ranging from .714 to .417
/// Note that "dam = dam * 4 / (randint1(6) + 6);"
/// gives avg damage of .444, ranging from .556 to .333
/// Note that "dam = dam * 3 / (randint1(6) + 6);"
/// gives avg damage of .327, ranging from .427 to .250
/// Note that "dam = dam * 2 / (randint1(6) + 6);"
/// gives something simple.
///
/// In this function, "result" messages are postponed until the end, where
/// the "note" string is appended to the monster name, if not NULL.  So,
/// to make a spell have no effect just set "note" to NULL.  You should
/// also set "notice" to false, or the player will learn what the spell does.
///
/// Note that this function determines if the player can see anything that
/// happens by taking into account: blindness, line-of-sight, and illumination.
///
/// Effects on grids which are memorized but not in view are also seen.
/// Port of `src/project-mon.c:project_m:1365-1514`.
pub fn project_m(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    origin: crate::types::state::OpaqueSource,
    centre: crate::types::misc::Loc,
    r: i32,
    grid: crate::types::misc::Loc,
    dam: i32,
    typ: i32,
    flg: i32,
    did_hit: Option<&mut bool>,
    was_obvious: Option<&mut bool>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
