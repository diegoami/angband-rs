#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// This function takes a pointer to a grid info struct describing the
/// contents of a grid location (as obtained through the function map_info)
/// and fills in the character and attr pairs for display.
///
/// ap and cp are filled with the attr/char pair for the monster, object or
/// floor tile that is at the "top" of the grid (monsters covering objects,
/// which cover floor, assuming all are present).
///
/// tap and tcp are filled with the attr/char pair for the floor, regardless
/// of what is on it.  This can be used by graphical displays with
/// transparency to place an object onto a floor tile, is desired.
///
/// Any lighting effects are also applied to these pairs, clear monsters allow
/// the underlying colour or feature to show through (ATTR_CLEAR and
/// CHAR_CLEAR), multi-hued colour-changing (ATTR_MULTI) is applied, and so on.
/// Technically, the flag "CHAR_MULTI" is supposed to indicate that a monster
/// looks strange when examined, but this flag is currently ignored.
///
/// NOTES:
/// This is called pretty frequently, whenever a grid on the map display
/// needs updating, so don't overcomplicate it.
///
/// The "zero" entry in the feature/object/monster arrays are
/// used to provide "special" attr/char codes, with "monster zero" being
/// used for the player attr/char, "object zero" being used for the "pile"
/// attr/char, and "feature zero" being used for the "darkness" attr/char.
///
/// TODO:
/// The transformations for tile colors, or brightness for the 16x16
/// tiles should be handled differently.  One possibility would be to
/// extend feature_type with attr/char definitions for the different states.
/// This will probably be done outside of the current text->graphics mappings
/// though.
/// Port of `src/ui-map.c:grid_data_as_text:175-336`.
pub fn grid_data_as_text(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    g: Option<&mut crate::types::cave::GridData>,
    ap: Option<&mut i32>,
    cp: Option<&mut crate::types::misc::Wchar>,
    tap: Option<&mut i32>,
    tcp: Option<&mut crate::types::misc::Wchar>,
) {
    todo!()
}
/// Move the cursor to a given map location.
///
/// The main screen will always be at least 24x80 in size.
/// Port of `src/ui-map.c:move_cursor_relative:456-490`.
pub fn move_cursor_relative(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    y: i32,
    x: i32,
) {
    todo!()
}
/// Display an attr/char pair at the given map location
///
/// Note the inline use of "panel_contains()" for efficiency.
///
/// Note the use of "Term_queue_char()" for efficiency.
///
/// The main screen will always be at least 24x80 in size.
/// Port of `src/ui-map.c:print_rel:581-612`.
pub fn print_rel(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    c: crate::types::misc::Wchar,
    a: u8,
    y: i32,
    x: i32,
) {
    todo!()
}
/// Redraw (on the screen) the current map panel
///
/// Note the inline use of "light_spot()" for efficiency.
///
/// The main screen will always be at least 24x80 in size.
/// Port of `src/ui-map.c:prt_map:706-744`.
pub fn prt_map(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Display a "small-scale" map of the dungeon in the active Term.
///
/// Note that this function must "disable" the special lighting effects so
/// that the "priority" function will work.
///
/// Note the use of a specialized "priority" function to allow this function
/// to work with any graphic attr/char mappings, and the attempts to optimize
/// this function where possible.
///
/// If "cy" and "cx" are not NULL, then returns the screen location at which
/// the player was displayed, so the cursor can be moved to that location,
/// and restricts the horizontal map size to SCREEN_WID.  Otherwise, nothing
/// is returned (obviously), and no restrictions are enforced.
/// Port of `src/ui-map.c:display_map:761-886`.
pub fn display_map(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    cy: Option<&mut i32>,
    cx: Option<&mut i32>,
) {
    todo!()
}
/// Display a "small-scale" map of the dungeon.
///
/// Note that the "player" is always displayed on the map.
/// Port of `src/ui-map.c:do_cmd_view_map:894-939`.
pub fn do_cmd_view_map(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
