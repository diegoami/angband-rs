#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Generate different forms of the source for projection and effect
/// functions
/// Port of `src/source.c:source_none:21-26`.
pub fn source_none() -> crate::types::state::OpaqueSource {
    todo!()
}
/// Port of `src/source.c:source_trap:28-34`.
pub fn source_trap(
    trap: Option<&mut crate::types::trap::Trap>,
) -> crate::types::state::OpaqueSource {
    todo!()
}
/// Port of `src/source.c:source_monster:36-42`.
pub fn source_monster(who: i32) -> crate::types::state::OpaqueSource {
    todo!()
}
/// Port of `src/source.c:source_player:44-49`.
pub fn source_player() -> crate::types::state::OpaqueSource {
    todo!()
}
/// Port of `src/source.c:source_object:51-57`.
pub fn source_object(
    object: Option<&mut crate::obj::types::Object>,
) -> crate::types::state::OpaqueSource {
    todo!()
}
/// Port of `src/source.c:source_chest_trap:59-65`.
pub fn source_chest_trap(
    chest_trap: Option<&mut crate::obj::types::ChestTrap>,
) -> crate::types::state::OpaqueSource {
    todo!()
}
// END GENERATED SIGNATURE STUBS
