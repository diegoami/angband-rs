#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::dice::Dice;
use crate::mon::types::Summon;
use crate::obj::types::Effect;
use crate::player::types::PlayerShape;
use crate::types::misc::EffectId;
use crate::types::state::{EventBus, Messages};
use std::ffi::CStr;

/// The effects and dice that belong to one table of loaded records.
#[derive(Default)]
pub struct EffectStore {
    effects: Vec<Option<Effect>>,
    dice: Vec<Option<Dice>>,
}

/// The data used to resolve effect subtype names while reading a file.
pub struct EffectLookupContext<'a> {
    pub shapes: &'a [PlayerShape],
    pub summons: &'a [Summon],
    pub messages: &'a mut Messages,
    pub event_bus: &'a mut EventBus,
}

// BEGIN GENERATED SIGNATURE STUBS

/// Free all the effects in a structure
///
/// \param source the effects being freed
/// Rust ownership signature.
/// Port of `src/effects.c:free_effect:68-80`.
pub fn free_effect(source: Option<EffectId>, store: &mut EffectStore) {
    todo!()
}
/// Port of `src/effects.c:effect_valid:82-86`.
pub fn effect_valid(effect: Option<&crate::obj::types::Effect>) -> bool {
    todo!()
}
/// Port of `src/effects.c:effect_aim:88-101`.
pub fn effect_aim(effect: Option<&crate::obj::types::Effect>) -> bool {
    todo!()
}
/// Port of `src/effects.c:effect_info:103-109`.
pub fn effect_info(effect: Option<&crate::obj::types::Effect>) -> Option<&std::ffi::CStr> {
    todo!()
}
/// Port of `src/effects.c:effect_desc:111-117`.
pub fn effect_desc(effect: Option<&crate::obj::types::Effect>) -> Option<&std::ffi::CStr> {
    todo!()
}
/// Port of `src/effects.c:effect_lookup:119-132`.
pub fn effect_lookup(name: Option<&std::ffi::CStr>) -> crate::types::state::OpaqueEffectIndex {
    todo!()
}
/// Translate a string to an effect parameter subtype index
/// Rust ownership signature.
/// Port of `src/effects.c:effect_subtype:137-277`.
pub fn effect_subtype(
    index: i32,
    r#type: Option<&CStr>,
    context: &mut EffectLookupContext<'_>,
) -> i32 {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/effects.c:effect_value_base_by_name:330-356`.
pub fn effect_value_base_by_name(name: Option<&CStr>) -> Option<&'static CStr> {
    todo!()
}
/// Execute an effect chain.
///
/// \param effect is the effect chain
/// \param origin is the origin of the effect (player, monster etc.)
/// \param obj    is the object making the effect happen (or NULL)
/// \param ident  will be updated if the effect is identifiable
/// (NB: no effect ever sets *ident to false)
/// \param aware  indicates whether the player is aware of the effect already
/// \param dir    is the direction the effect will go in
/// \param beam   is the base chance out of 100 that a BOLT_OR_BEAM effect will beam
/// \param boost  is the extent to which skill surpasses difficulty, used as % boost. It
/// ranges from 0 to 138.
/// \param cmd    If the effect is invoked as part of a command, this is the
/// the command structure - used primarily so repeating the
/// command can use the same information without prompting the
/// player again.  Use NULL for this if not invoked as part of
/// a command.
/// Port of `src/effects.c:effect_do:381-515`.
pub fn effect_do(
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    effect: Option<&mut crate::obj::types::Effect>,
    origin: crate::types::state::OpaqueSource,
    obj: Option<&mut crate::obj::types::Object>,
    ident: Option<&mut bool>,
    aware: bool,
    dir: i32,
    beam: i32,
    boost: i32,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) -> bool {
    todo!()
}
/// Perform a single effect with a simple dice string and parameters
/// Calling with ident a valid pointer will (depending on effect) give success
/// information; ident = NULL will ignore this
/// Port of `src/effects.c:effect_simple:522-558`.
pub fn effect_simple(
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    index: i32,
    origin: crate::types::state::OpaqueSource,
    dice_string: Option<&std::ffi::CStr>,
    subtype: i32,
    radius: i32,
    other: i32,
    y: i32,
    x: i32,
    ident: Option<&mut bool>,
) {
    todo!()
}
/// Returns N which is the 1 in N chance for recharging to fail.
/// Port of `src/effects.c:recharge_failure_chance:563-569`.
pub fn recharge_failure_chance(obj: Option<&crate::obj::types::Object>, strength: i32) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
