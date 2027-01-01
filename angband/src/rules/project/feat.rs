#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Called from project() to affect terrain features
///
/// Called for projections with the PROJECT_GRID flag set, which includes
/// beam, ball and breath effects.
///
/// \param origin describes what generated the projection
/// \param centre is location of the centre of the projection.  It may be
/// different than origin_get_loc(origin).
/// \param r is the distance from the centre of the effect
/// \param grid is the coordinates of the grid being handled
/// \param dam is the "damage" from the effect at distance r from the centre
/// \param typ is the projection (PROJ_) type
/// \return whether the effects were obvious
///
/// Note that this function determines if the player can see anything that
/// happens by taking into account: blindness, line-of-sight, and illumination.
///
/// Effects on grids which are memorized but not in view are also seen.
/// Rust ownership signature.
/// Port of `src/project-feat.c:project_f:708-729`.
pub fn project_f(
    runtime: &mut crate::rules::effects::EffectRuntime<'_, '_>,
    origin: &crate::obj::source::EffectSource<'_>,
    centre: crate::types::misc::Loc,
    r: i32,
    grid: crate::types::misc::Loc,
    dam: i32,
    typ: i32,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
