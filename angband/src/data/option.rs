#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Given the option type, return a short name in all lower case.
///
/// Each name must be unique.  If SHORT_DEFAULT_OPTION_FILENAMES is set, each
/// name must be unique after truncating to the first five characters.
/// Port of `src/option.c:option_type_name:87-118`.
pub fn option_type_name<'a>(page: i32) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Given an option index, return its name
/// Port of `src/option.c:option_name:123-127`.
pub fn option_name<'a>(opt: i32) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Given an option index, return its description
/// Port of `src/option.c:option_desc:132-136`.
pub fn option_desc<'a>(opt: i32) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Determine the type of option (score, birth etc)
/// Port of `src/option.c:option_type:141-146`.
pub fn option_type(opt: i32) -> i32 {
    todo!()
}
/// Set an option, return true if successful
/// Port of `src/option.c:option_set:156-173`.
pub fn option_set(
    player: &mut crate::player::types::Player,
    name: Option<&std::ffi::CStr>,
    val: i32,
) -> bool {
    todo!()
}
/// Clear cheat options
/// Port of `src/option.c:options_init_cheat:178-188`.
pub fn options_init_cheat(player: &mut crate::player::types::Player) {
    todo!()
}
/// Set player default options
/// Port of `src/option.c:options_init_defaults:193-209`.
pub fn options_init_defaults(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    opts: Option<&mut crate::types::option::PlayerOptions>,
) {
    todo!()
}
/// Record the options of type, page, for later recall.
///
/// Return true if successful.  Return false if the operation failed.
/// Port of `src/option.c:options_save_custom:216-264`.
pub fn options_save_custom(
    paths: &crate::types::state::Paths,
    opts: Option<&mut crate::types::option::PlayerOptions>,
    page: i32,
) -> bool {
    todo!()
}
/// Reset the options of type, page, to the customized defaults.
///
/// Return true if successful.  That includes the case where no customized
/// defaults are available.  When that happens, the options are reset to the
/// maintainer's defaults.  Return false if the customized defaults are
/// present but unreadable.
/// Port of `src/option.c:options_restore_custom:274-328`.
pub fn options_restore_custom(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    opts: Option<&mut crate::types::option::PlayerOptions>,
    page: i32,
) -> bool {
    todo!()
}
/// Reset the options of type, page, to the maintainer's defaults.
/// Port of `src/option.c:options_restore_maintainer:333-340`.
pub fn options_restore_maintainer(
    opts: Option<&mut crate::types::option::PlayerOptions>,
    page: i32,
) {
    todo!()
}
/// Initialise options package
/// Port of `src/option.c:init_options:345-366`.
pub fn init_options(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// Cleanup options package
/// Port of `src/option.c:clean_options:371-379`.
pub fn clean_options(game_state: &mut crate::types::state::GameState) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
