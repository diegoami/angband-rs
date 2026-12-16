#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Dump monsters
/// Port of `src/ui-prefs.c:dump_monsters:178-192`.
pub fn dump_monsters(
    game_data: &mut crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
/// Dump objects
/// Port of `src/ui-prefs.c:dump_objects:197-213`.
pub fn dump_objects(
    game_data: &mut crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
/// Dump autoinscriptions
/// Port of `src/ui-prefs.c:dump_autoinscriptions:218-234`.
pub fn dump_autoinscriptions(
    game_data: &mut crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    f: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
/// Dump features
/// Port of `src/ui-prefs.c:dump_features:239-274`.
pub fn dump_features(
    game_data: &mut crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
/// Dump flavors
/// Port of `src/ui-prefs.c:dump_flavors:279-290`.
pub fn dump_flavors(
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
/// Dump colors
/// Port of `src/ui-prefs.c:dump_colors:295-316`.
pub fn dump_colors(
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
/// Dump the customizable attributes for renderers used in the character
/// screen.
/// Port of `src/ui-prefs.c:dump_ui_entry_renderers:323-346`.
pub fn dump_ui_entry_renderers(
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
/// Write all current options to a user preference file.
/// Port of `src/ui-prefs.c:option_dump:352-379`.
pub fn option_dump(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    fff: Option<&mut crate::types::state::OpaqueAngFile>,
) {
    todo!()
}
/// Save a set of preferences to file, overwriting any old preferences with the
/// same title.
///
/// \param path is the filename to dump to
/// \param dump is a pointer to the function that does the writing to file
/// \param title is the name of this set of preferences
///
/// \returns true on success, false otherwise.
/// Port of `src/ui-prefs.c:prefs_save:391-414`.
pub fn prefs_save(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    path: Option<&std::ffi::CStr>,
    dump: Option<&dyn Fn(Option<&mut crate::types::state::OpaqueAngFile>)>,
    title: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Port of `src/ui-prefs.c:parse_prefs_dummy:1124-1127`.
pub fn parse_prefs_dummy(
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/ui-prefs.c:process_pref_file_command:1185-1192`.
pub fn process_pref_file_command(s: Option<&std::ffi::CStr>) -> crate::types::misc::Errr {
    todo!()
}
/// Look for a pref file at its base location (falling back to another path if
/// needed) and then in the user location. This effectively will layer a user
/// pref file on top of a default pref file.
///
/// Because of the way this function works, there might be some unexpected
/// effects when a pref file triggers another pref file to be loaded.
/// For example, lib/customize/pref.prf causes message.prf to load. This means
/// that the game will load lib/customize/pref.prf, then
/// lib/customize/message.prf, then message.prf from the user location, and
/// finally pref.prf from the user location.
///
/// \param name is the name of the pref file.
/// \param quiet means "don't complain about not finding the file".
/// \param user should be true if the pref file is user-specific and not a game
/// default.
/// \returns true if everything worked OK, false otherwise.
/// Port of `src/ui-prefs.c:process_pref_file:1308-1341`.
pub fn process_pref_file(
    paths: &crate::types::state::Paths,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    name: Option<&std::ffi::CStr>,
    quiet: bool,
    user: bool,
) -> bool {
    todo!()
}
/// Reset the "visual" lists
///
/// This involves resetting various things to their "default" state.
///
/// If the "prefs" flag is true, then we will also load the appropriate
/// "user pref file" based on the current setting of the "use_graphics"
/// flag.  This is useful for switching "graphics" on/off.
/// Port of `src/ui-prefs.c:reset_visuals:1352-1422`.
pub fn reset_visuals(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    load_prefs: bool,
) {
    todo!()
}
/// Initialise the glyphs for monsters, objects, traps, flavors and terrain
/// Port of `src/ui-prefs.c:textui_prefs_init:1427-1451`.
pub fn textui_prefs_init(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Free the glyph arrays for monsters, objects, traps, flavors and terrain
/// Port of `src/ui-prefs.c:textui_prefs_free:1456-1474`.
pub fn textui_prefs_free(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// Ask for a "user pref line" and process it
/// Port of `src/ui-prefs.c:do_cmd_pref:1479-1491`.
pub fn do_cmd_pref() {
    todo!()
}
/// Return the first active subwindow with the given flag enabled or NULL if
/// there isn't an active subwindow with that flag enabled.
///
/// \param flag is the flag to test.
/// Port of `src/ui-prefs.c:find_first_subwindow:1504-1517`.
pub fn find_first_subwindow(
    terminals: &mut crate::types::state::Terminals,
    flag: u32,
) -> Option<&mut crate::ui::types::Term> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
