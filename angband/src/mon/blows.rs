#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Print a monster blow message.
///
/// We fill in the monster name and/or pronoun where necessary in
/// the message to replace instances of {name} or {pronoun}.
/// Port of `src/mon-blows.c:monster_blow_method_action:74-168`.
pub fn monster_blow_method_action<'a>(
    chunk: &'a crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &'a mut crate::types::state::Rng,
    game_state: &'a mut crate::types::state::GameState,
    ui: &'a mut dyn crate::types::state::Ui,
    method: Option<&'a crate::mon::types::BlowMethod>,
    midx: i32,
) -> Option<&'a mut std::ffi::CStr> {
    todo!()
}
/// ------------------------------------------------------------------------
/// Monster blow effect helper functions
/// ------------------------------------------------------------------------
/// Port of `src/mon-blows.c:blow_index:174-184`.
pub fn blow_index(
    game_data: &mut crate::types::state::GameData,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// ------------------------------------------------------------------------
/// Monster blow melee handler selection
/// ------------------------------------------------------------------------
/// Port of `src/mon-blows.c:melee_handler_for_blow_effect:1193-1241`.
pub fn melee_handler_for_blow_effect(
    name: Option<&std::ffi::CStr>,
) -> Option<&dyn Fn(Option<&mut crate::types::state::OpaqueMeleeEffectHandlerContextT>)> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
