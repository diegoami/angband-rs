#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// These functions are used for manipulating regions on the screen, used
/// mostly (but not exclusively) by the menu functions.
/// Port of `src/ui-output.c:region_calculate:35-50`.
pub fn region_calculate(
    terminals: &mut crate::types::state::Terminals,
    loc: crate::ui::types::Region,
) -> crate::ui::types::Region {
    todo!()
}
/// Erase the contents of a region + 1 char each way
/// Port of `src/ui-output.c:region_erase_bordered:52-64`.
pub fn region_erase_bordered(
    terminals: &mut crate::types::state::Terminals,
    loc: Option<&crate::ui::types::Region>,
) {
    todo!()
}
/// Erase the contents of a region
/// Port of `src/ui-output.c:region_erase:66-73`.
pub fn region_erase(
    terminals: &mut crate::types::state::Terminals,
    loc: Option<&crate::ui::types::Region>,
) {
    todo!()
}
/// Check whether a (mouse) event is inside a region
/// Port of `src/ui-output.c:region_inside:75-85`.
pub fn region_inside(
    loc: Option<&crate::ui::types::Region>,
    key: Option<&crate::ui::types::UiEvent>,
) -> bool {
    todo!()
}
/// Plonk a textblock on the screen in a certain bounding box.
/// Port of `src/ui-output.c:textui_textblock_place:133-159`.
pub fn textui_textblock_place(
    terminals: &mut crate::types::state::Terminals,
    tb: Option<&mut crate::base::textblock::Textblock>,
    orig_area: crate::ui::types::Region,
    header: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Show a textblock interactively
/// Port of `src/ui-output.c:textui_textblock_show:164-239`.
pub fn textui_textblock_show(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    tb: Option<&mut crate::base::textblock::Textblock>,
    orig_area: crate::ui::types::Region,
    header: Option<&std::ffi::CStr>,
) -> crate::ui::types::Keypress {
    todo!()
}
/// Print some (colored) text to the screen at the current cursor position,
/// automatically "wrapping" existing text (at spaces) when necessary to
/// avoid placing any text into the last column, and clearing every line
/// before placing any text in that line.  Also, allow "newline" to force
/// a "wrap" to the next line.  Advance the cursor as needed so sequential
/// calls to this function will work correctly.
///
/// Once this function has been called, the cursor should not be moved
/// until all the related "text_out()" calls to the window are complete.
///
/// This function will correctly handle strings that convert to wide character
/// strings which are 1024 characters long or less.  Strings converting to more
/// than 1024 wide characters will be truncated to 1024 wide characters.
/// Port of `src/ui-output.c:text_out_to_screen:262-378`.
pub fn text_out_to_screen(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    a: u8,
    str: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Display a string on the screen using an attribute.
///
/// At the given location, using the given attribute, if allowed,
/// add the given string.  Do not clear the line.
/// Port of `src/ui-output.c:c_put_str:392-395`.
pub fn c_put_str(
    terminals: &mut crate::types::state::Terminals,
    attr: u8,
    str: Option<&std::ffi::CStr>,
    row: i32,
    col: i32,
) {
    todo!()
}
/// As above, but in white
/// Port of `src/ui-output.c:put_str:401-403`.
pub fn put_str(
    terminals: &mut crate::types::state::Terminals,
    str: Option<&std::ffi::CStr>,
    row: i32,
    col: i32,
) {
    todo!()
}
/// Display a string on the screen using an attribute, and clear to the
/// end of the line.
/// Rust ownership signature.
/// Port of `src/ui-output.c:c_prt:409-415`.
pub fn c_prt(
    terminals: &mut crate::types::state::Terminals,
    hooks: &crate::base::util::TextHooks,
    attr: u8,
    str: Option<&std::ffi::CStr>,
    row: i32,
    col: i32,
) {
    todo!()
}
/// As above, but in white
/// Rust ownership signature.
/// Port of `src/ui-output.c:prt:420-422`.
pub fn prt(
    terminals: &mut crate::types::state::Terminals,
    hooks: &crate::base::util::TextHooks,
    str: Option<&std::ffi::CStr>,
    row: i32,
    col: i32,
) {
    todo!()
}
/// Save the screen, and increase the "icky" depth.
/// Port of `src/ui-output.c:screen_save:450-457`.
pub fn screen_save(
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Load the screen, and decrease the "icky" depth.
/// Port of `src/ui-output.c:screen_load:462-467`.
pub fn screen_load(
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Load the screen by replaying all the saves in reverse order with a redraw
/// for each and decrease the "icky" depth.
/// Port of `src/ui-output.c:screen_load_all:473-478`.
pub fn screen_load_all(
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Port of `src/ui-output.c:textui_map_is_visible:480-483`.
pub fn textui_map_is_visible(game_state: &mut crate::types::state::GameState) -> bool {
    todo!()
}
/// A Hengband-like 'window' function, that draws a surround box in ASCII art.
/// Port of `src/ui-output.c:window_make:493-519`.
pub fn window_make(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    origin_x: i32,
    origin_y: i32,
    end_x: i32,
    end_y: i32,
) {
    todo!()
}
/// Port of `src/ui-output.c:panel_should_modify:521-540`.
pub fn panel_should_modify(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    t: Option<&mut crate::ui::types::Term>,
    wy: i32,
    wx: i32,
) -> bool {
    todo!()
}
/// Modify the current panel to the given coordinates, adjusting only to
/// ensure the coordinates are legal, and return true if anything done.
///
/// The town should never be scrolled around.
///
/// Note that monsters are no longer affected in any way by panel changes.
///
/// As a total hack, whenever the current panel changes, we assume that
/// the "overhead view" window should be updated.
/// Port of `src/ui-output.c:modify_panel:553-585`.
pub fn modify_panel(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    t: Option<&mut crate::ui::types::Term>,
    wy: i32,
    wx: i32,
) -> bool {
    todo!()
}
/// Change the current panel to the panel lying in the given direction.
///
/// Return true if the panel was changed.
/// Port of `src/ui-output.c:change_panel:647-677`.
pub fn change_panel(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    dir: i32,
) -> bool {
    todo!()
}
/// Verify the current panel (relative to the player location).
///
/// By default, when the player gets "too close" to the edge of the current
/// panel, the map scrolls one panel in that direction so that the player
/// is no longer so close to the edge.
///
/// The "OPT(player, center_player)" option allows the current panel to always be
/// centered around the player, which is very expensive, and also has some
/// interesting gameplay ramifications.
/// Port of `src/ui-output.c:verify_panel:691-694`.
pub fn verify_panel(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Port of `src/ui-output.c:center_panel:696-699`.
pub fn center_panel(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Port of `src/ui-output.c:textui_get_panel:701-711`.
pub fn textui_get_panel(
    min_y: Option<&mut i32>,
    min_x: Option<&mut i32>,
    max_y: Option<&mut i32>,
    max_x: Option<&mut i32>,
) {
    todo!()
}
/// Port of `src/ui-output.c:textui_panel_contains:713-727`.
pub fn textui_panel_contains(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    y: u32,
    x: u32,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
