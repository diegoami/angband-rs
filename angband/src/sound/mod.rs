#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::data::parser::{parser_reg, Parser};
use crate::types::misc::Errr;
use crate::ui::prefs::parse_prefs_dummy;

/// Register the sound directive for a frontend without a sound backend.
/// Port of `src/sound-core.c:register_sound_pref_parser:297-304`.
pub fn register_sound_pref_parser<T>(parser: &mut Parser<T>) -> Errr {
    parser_reg(parser, c"sound sym type str sounds", |_, _| {
        Ok(parse_prefs_dummy(None))
    })
}

// BEGIN GENERATED SIGNATURE STUBS

/// Set whether all sounds are loaded when the sound preferences are loaded or
/// a sound is loaded when it is needed.
///
/// \param new_setting will, if true, causes all sounds to be preloaded when
/// the sound preferences are loaded next.  If false, a sound will be loaded
/// just before it is first played..
/// \return the previous setting for whether sounds are preloaded.
/// Port of `src/sound-core.c:set_preloaded_sounds:345-351`.
pub fn set_preloaded_sounds(
    game_state: &mut crate::types::state::GameState,
    new_setting: bool,
) -> bool {
    todo!()
}
/// Init the sound "module".
/// Port of `src/sound-core.c:init_sound:356-387`.
pub fn init_sound(
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    soundstr: Option<&std::ffi::CStr>,
    argc: i32,
    argv: &mut [Option<&mut std::ffi::CStr>],
) -> crate::types::misc::Errr {
    todo!()
}
/// Shut down the sound "module".
/// Port of `src/sound-core.c:close_sound:392-417`.
pub fn close_sound(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// Return true if there has been a succesful call to init_sound() without
/// a later call to close_sound().  Otherwse, return false.
/// Port of `src/sound-core.c:is_sound_inited:423-426`.
pub fn is_sound_inited(game_state: &crate::types::state::GameState) -> bool {
    todo!()
}
/// Print out the 'help' information for the sound module.
/// Port of `src/sound-core.c:print_sound_help:431-438`.
pub fn print_sound_help() {
    todo!()
}
// END GENERATED SIGNATURE STUBS
