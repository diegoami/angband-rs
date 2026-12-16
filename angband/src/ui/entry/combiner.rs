#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Return zero if the given name is not recognized.  Otherwise, return the
/// index to use ui_entry_combiner_get_funcs().
/// Port of `src/ui-entry-combiner.c:ui_entry_combiner_lookup:111-133`.
pub fn ui_entry_combiner_lookup(
    game_state: &crate::types::state::GameState,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Return zero and set *funcs to the functions for that combiner if ind is
/// valid.  Otherwise, return a nonzero value.
/// Port of `src/ui-entry-combiner.c:ui_entry_combiner_get_funcs:140-147`.
pub fn ui_entry_combiner_get_funcs(
    game_state: &crate::types::state::GameState,
    ind: i32,
    funcs: Option<&mut crate::ui::types::UiEntryCombinerFuncs>,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
