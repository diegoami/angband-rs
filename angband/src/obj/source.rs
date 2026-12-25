#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::obj::types::ChestTrapId;
use crate::types::misc::{MonsterId, ObjectRef};
use crate::types::trap::Trap;

/// One arm of the source tag and union in `source.h`.
/// A listed object uses its container and slot. The trap borrow is scoped to
/// the operation using it, since traps live in an owning linked list.
pub enum EffectSource<'a> {
    None,
    Trap(Option<&'a Trap>),
    Monster(MonsterId),
    Player,
    Object(Option<ObjectRef>),
    ChestTrap(Option<ChestTrapId>),
}

// BEGIN GENERATED SIGNATURE STUBS

/// Generate different forms of the source for projection and effect
/// functions
/// Rust ownership signature.
/// Port of `src/source.c:source_none:21-26`.
pub fn source_none() -> EffectSource<'static> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/source.c:source_trap:28-34`.
pub fn source_trap(trap: Option<&Trap>) -> EffectSource<'_> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/source.c:source_monster:36-42`.
pub fn source_monster(who: MonsterId) -> EffectSource<'static> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/source.c:source_player:44-49`.
pub fn source_player() -> EffectSource<'static> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/source.c:source_object:51-57`.
pub fn source_object(object: Option<ObjectRef>) -> EffectSource<'static> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/source.c:source_chest_trap:59-65`.
pub fn source_chest_trap(chest_trap: Option<ChestTrapId>) -> EffectSource<'static> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
