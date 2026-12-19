#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use crate::base::file::Host;
use crate::base::util::Quit;
use crate::types::option::{PlayerOptions, OPT_PAGE_MAX};
use std::ffi::CStr;

/// The indexed, sentinel-terminated pages in `src/option.c:25-27,345-366`.
pub type OptionPages = [Vec<i32>; OPT_PAGE_MAX as usize];

// BEGIN GENERATED SIGNATURE STUBS

/// Given the option type, return a short name in all lower case.
///
/// Each name must be unique.  If SHORT_DEFAULT_OPTION_FILENAMES is set, each
/// name must be unique after truncating to the first five characters.
/// Rust ownership signature.
/// Port of `src/option.c:option_type_name:87-118`.
pub fn option_type_name(page: i32) -> &'static CStr {
    todo!()
}
/// Given an option index, return its name
/// Rust ownership signature.
/// Port of `src/option.c:option_name:123-127`.
pub fn option_name(opt: i32) -> Option<&'static CStr> {
    todo!()
}
/// Given an option index, return its description
/// Rust ownership signature.
/// Port of `src/option.c:option_desc:132-136`.
pub fn option_desc(opt: i32) -> Option<&'static CStr> {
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
/// Rust ownership signature.
/// Port of `src/option.c:options_init_defaults:193-209`.
pub fn options_init_defaults(
    context: &mut FileParserContext<'_>,
    opts: &mut PlayerOptions,
) -> Result<(), Quit> {
    todo!()
}
/// Record the options of type, page, for later recall.
///
/// Return true if successful.  Return false if the operation failed.
/// Rust ownership signature.
/// Port of `src/option.c:options_save_custom:216-264`.
pub fn options_save_custom(
    user_dir: &CStr,
    host: &mut dyn Host,
    opts: &PlayerOptions,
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
/// Rust ownership signature.
/// Port of `src/option.c:options_restore_custom:274-328`.
pub fn options_restore_custom(
    context: &mut FileParserContext<'_>,
    opts: &mut PlayerOptions,
    page: i32,
) -> Result<bool, Quit> {
    todo!()
}
/// Reset the options of type, page, to the maintainer's defaults.
/// Rust ownership signature.
/// Port of `src/option.c:options_restore_maintainer:333-340`.
pub fn options_restore_maintainer(opts: &mut PlayerOptions, page: i32) {
    todo!()
}
/// Initialise options package
/// Rust ownership signature.
/// Port of `src/option.c:init_options:345-366`.
pub fn init_options() -> OptionPages {
    todo!()
}
/// Cleanup options package
/// Rust ownership signature.
/// Port of `src/option.c:clean_options:371-379`.
pub fn clean_options(pages: &mut OptionPages) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
