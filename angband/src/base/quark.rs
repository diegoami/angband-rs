#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Return a quark for the string 'str'
/// Port of `src/z-quark.c:quark_add:31-49`.
pub fn quark_add(
    game_state: &mut crate::types::state::GameState,
    str: Option<&std::ffi::CStr>,
) -> crate::types::state::OpaqueQuarkT {
    todo!()
}
/// Return the string corresponding to the quark
/// Port of `src/z-quark.c:quark_str:51-54`.
pub fn quark_str(
    game_state: &crate::types::state::GameState,
    q: crate::types::state::OpaqueQuarkT,
) -> Option<&std::ffi::CStr> {
    todo!()
}
/// Initialise the quarks package
/// Port of `src/z-quark.c:quarks_init:56-61`.
pub fn quarks_init(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// De-initialise the quarks package
/// Port of `src/z-quark.c:quarks_free:63-72`.
pub fn quarks_free(game_state: &mut crate::types::state::GameState) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
