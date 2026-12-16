#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Creates a new textblock which has a description of the effect in *e (and
/// any linked to it because e->index == EF_RANDOM or e->index == EF_SELECT) if
/// only_first is true or has a description of *e and all the subsequent effects
/// if only_first is false.  If none of the effects has a description, will
/// return NULL.  If there is at least one effect with a description and prefix
/// is not NULL, the string pointed to by prefix will be added to the textblock
/// before the descriptions.  dev_skill_boost is the percent increase from the
/// device skill to show in the descriptions.
/// Port of `src/effects-info.c:effect_describe:319-572`.
pub fn effect_describe<'a>(
    game_data: &'a crate::types::state::GameData,
    player: &'a crate::player::types::Player,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    e: Option<&'a crate::obj::types::Effect>,
    prefix: Option<&'a std::ffi::CStr>,
    dev_skill_boost: i32,
    only_first: bool,
) -> Option<&'a mut crate::types::state::OpaqueTextblock> {
    todo!()
}
/// Fills a buffer with a short description, suitable for use a menu entry, of
/// an effect.
/// \param buf is the buffer to fill.
/// \param max is the maximum number of characters the buffer can hold.
/// \param e is the effect to describe.
/// \return the number of characters written to the buffer; will be zero if
/// the effect is invalid
/// Port of `src/effects-info.c:effect_get_menu_name:583-715`.
pub fn effect_get_menu_name(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    buf: Option<&mut std::ffi::CStr>,
    max: usize,
    e: Option<&crate::obj::types::Effect>,
) -> usize {
    todo!()
}
/// Returns a pointer to the next effect in the effect stack, skipping over
/// all the sub-effects from random or select effects
/// Port of `src/effects-info.c:effect_next:721-735`.
pub fn effect_next<'a>(
    rng: &'a mut crate::types::state::Rng,
    effect: Option<&'a mut crate::obj::types::Effect>,
) -> Option<&'a mut crate::obj::types::Effect> {
    todo!()
}
/// Checks if the effect deals damage, by checking the effect's info string.
/// Random or select effects are considered to deal damage if any sub-effect
/// deals damage.
/// Port of `src/effects-info.c:effect_damages:742-763`.
pub fn effect_damages(
    rng: &mut crate::types::state::Rng,
    effect: Option<&crate::obj::types::Effect>,
) -> bool {
    todo!()
}
/// Calculates the average damage of the effect. Random effects and select
/// effects return an average of all sub-effect averages.
///
/// \param effect is the effect to evaluate.
/// \param shared_dice is the dice set by a prior SET_VALUE effect.  Use
/// NULL if there wasn't a prior SET_VALUE effect to set the dice.
/// Port of `src/effects-info.c:effect_avg_damage:773-797`.
pub fn effect_avg_damage(
    rng: &mut crate::types::state::Rng,
    effect: Option<&crate::obj::types::Effect>,
    shared_dice: Option<&crate::types::state::OpaqueDiceT>,
) -> i32 {
    todo!()
}
/// Returns the projection of the effect, or an empty string if it has none.
/// Random or select effects only return a projection if all sub-effects have
/// the same projection.
/// Port of `src/effects-info.c:effect_projection:804-841`.
pub fn effect_projection<'a>(
    game_data: &'a crate::types::state::GameData,
    rng: &'a mut crate::types::state::Rng,
    effect: Option<&'a crate::obj::types::Effect>,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Return a summary of the object properties that match up with the effects in
/// an effect chain.
/// \param ef Is the pointer to the first effect in the chain.
/// \param unsummarized_count If not NULL, *unsummarized_count will be set to
/// the count of effects in the chain that do something which can't be summarized
/// by an object property.
/// \return Return a pointer to a linked list of the object properties implied
/// by the effect chain.  When no longer needed, each element of that linked
/// list should be released with mem_free().
/// Port of `src/effects-info.c:effect_summarize_properties:898-1087`.
pub fn effect_summarize_properties<'a>(
    game_data: &'a crate::types::state::GameData,
    rng: &'a mut crate::types::state::Rng,
    ef: Option<&'a crate::obj::types::Effect>,
    unsummarized_count: Option<&'a mut i32>,
) -> Option<&'a mut crate::types::state::OpaqueEffectObjectProperty> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
