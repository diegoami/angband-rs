#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Display a menu.
/// If reset_screen is true, it will reset the screen to the previously saved
/// state before displaying.
/// Port of `src/ui-menu.c:menu_refresh:588-617`.
pub fn menu_refresh(
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    menu: Option<&mut crate::ui::types::Menu>,
    reset_screen: bool,
) {
    todo!()
}
/// Handle mouse input in a menu.
///
/// Mouse output is either moving, selecting, escaping, or nothing.  Returns
/// true if something changes as a result of the click.
/// Port of `src/ui-menu.c:menu_handle_mouse:628-662`.
pub fn menu_handle_mouse(
    menu: Option<&mut crate::ui::types::Menu>,
    r#in: Option<&crate::ui::types::UiEvent>,
    out: Option<&mut crate::ui::types::UiEvent>,
) -> bool {
    todo!()
}
/// Handle navigation keypresses.
///
/// Returns true if they key was intelligible as navigation, regardless of
/// whether any action was taken.
/// Port of `src/ui-menu.c:menu_handle_keypress:691-757`.
pub fn menu_handle_keypress(
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    menu: Option<&mut crate::ui::types::Menu>,
    r#in: Option<&crate::ui::types::UiEvent>,
    out: Option<&mut crate::ui::types::UiEvent>,
) -> bool {
    todo!()
}
/// Run a menu.
///
/// If popup is true, the screen is saved before the menu is drawn, and
/// restored afterwards. Each time a popup menu is redrawn, it resets the
/// screen before redrawing.
/// Port of `src/ui-menu.c:menu_select:767-837`.
pub fn menu_select(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    menu: Option<&mut crate::ui::types::Menu>,
    notify: i32,
    popup: bool,
) -> crate::ui::types::UiEvent {
    todo!()
}
/// Return the menu iter struct for a given iter ID.
/// Port of `src/ui-menu.c:menu_find_iter:845-857`.
pub fn menu_find_iter<'a>(
    id: crate::ui::types::MenuIterId,
) -> Option<&'a crate::ui::types::MenuIter> {
    todo!()
}
/// Set a filter on what items a menu can display.
///
/// Use this if your menu private data has 100 items, but you want to choose
/// which ones of those to display at any given time, e.g. in an inventory menu.
/// object_list[] should be an array of indexes to display, and n should be its
/// length.
/// Port of `src/ui-menu.c:menu_set_filter:880-886`.
pub fn menu_set_filter(
    menu: Option<&mut crate::ui::types::Menu>,
    filter_list: Option<&i32>,
    n: i32,
) {
    todo!()
}
/// Remove any filters set on a menu by menu_set_filer().
/// Port of `src/ui-menu.c:menu_release_filter:888-895`.
pub fn menu_release_filter(menu: Option<&mut crate::ui::types::Menu>) {
    todo!()
}
/// Set the menu cursor to the next valid row.
/// Port of `src/ui-menu.c:menu_ensure_cursor_valid:897-912`.
pub fn menu_ensure_cursor_valid(m: Option<&mut crate::ui::types::Menu>) {
    todo!()
}
/// Ready a menu for display in the region specified.
///
/// XXX not ready for dynamic resizing just yet
/// Port of `src/ui-menu.c:menu_layout:945-949`.
pub fn menu_layout(
    terminals: &mut crate::types::state::Terminals,
    m: Option<&mut crate::ui::types::Menu>,
    loc: Option<&crate::ui::types::Region>,
) -> bool {
    todo!()
}
/// Set menu private data and the number of menu items.
///
/// Menu private data is then available from inside menu callbacks using
/// menu_priv().
/// Port of `src/ui-menu.c:menu_setpriv:951-957`.
pub fn menu_setpriv(
    menu: Option<&mut crate::ui::types::Menu>,
    count: i32,
    data: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Return menu private data, set with menu_setpriv().
/// Port of `src/ui-menu.c:menu_priv:959-962`.
pub fn menu_priv(menu: Option<&mut crate::ui::types::Menu>) -> Option<&mut dyn std::any::Any> {
    todo!()
}
/// Initialise a menu, using the skin and iter functions specified.
/// Port of `src/ui-menu.c:menu_init:964-978`.
pub fn menu_init(
    menu: Option<&mut crate::ui::types::Menu>,
    id: crate::ui::types::SkinId,
    iter: Option<&crate::ui::types::MenuIter>,
) {
    todo!()
}
/// Allocate and return a new, initialised, menu.
/// Port of `src/ui-menu.c:menu_new:980-985`.
pub fn menu_new(
    id: crate::ui::types::SkinId,
    iter: Option<&crate::ui::types::MenuIter>,
) -> Option<&mut crate::ui::types::Menu> {
    todo!()
}
/// Port of `src/ui-menu.c:menu_new_action:987-992`.
pub fn menu_new_action(
    acts: Option<&mut crate::ui::types::MenuAction>,
    n: usize,
) -> Option<&mut crate::ui::types::Menu> {
    todo!()
}
/// Port of `src/ui-menu.c:menu_free:994-997`.
pub fn menu_free(m: Option<&mut crate::ui::types::Menu>) {
    todo!()
}
/// Allow adjustment of the cursor's default x offset.
/// Port of `src/ui-menu.c:menu_set_cursor_x_offset:999-1003`.
pub fn menu_set_cursor_x_offset(m: Option<&mut crate::ui::types::Menu>, offset: i32) {
    todo!()
}
/// Dynamic menu handling **
/// Port of `src/ui-menu.c:menu_dynamic_new:1056-1061`.
pub fn menu_dynamic_new<'a>() -> Option<&'a mut crate::ui::types::Menu> {
    todo!()
}
/// Port of `src/ui-menu.c:menu_dynamic_add_valid:1063-1088`.
pub fn menu_dynamic_add_valid(
    m: Option<&mut crate::ui::types::Menu>,
    text: Option<&std::ffi::CStr>,
    value: i32,
    valid: crate::ui::types::MenuRowValidityT,
) {
    todo!()
}
/// Port of `src/ui-menu.c:menu_dynamic_add:1090-1093`.
pub fn menu_dynamic_add(
    m: Option<&mut crate::ui::types::Menu>,
    text: Option<&std::ffi::CStr>,
    value: i32,
) {
    todo!()
}
/// Port of `src/ui-menu.c:menu_dynamic_add_label_valid:1095-1101`.
pub fn menu_dynamic_add_label_valid(
    m: Option<&mut crate::ui::types::Menu>,
    text: Option<&std::ffi::CStr>,
    label: i8,
    value: i32,
    label_list: Option<&mut std::ffi::CStr>,
    valid: crate::ui::types::MenuRowValidityT,
) {
    todo!()
}
/// Port of `src/ui-menu.c:menu_dynamic_add_label:1103-1106`.
pub fn menu_dynamic_add_label(
    m: Option<&mut crate::ui::types::Menu>,
    text: Option<&std::ffi::CStr>,
    label: i8,
    value: i32,
    label_list: Option<&mut std::ffi::CStr>,
) {
    todo!()
}
/// Port of `src/ui-menu.c:menu_dynamic_longest_entry:1108-1122`.
pub fn menu_dynamic_longest_entry(m: Option<&mut crate::ui::types::Menu>) -> usize {
    todo!()
}
/// Port of `src/ui-menu.c:menu_dynamic_calc_location:1124-1149`.
pub fn menu_dynamic_calc_location(
    terminals: &mut crate::types::state::Terminals,
    m: Option<&mut crate::ui::types::Menu>,
    mx: i32,
    my: i32,
) {
    todo!()
}
/// Port of `src/ui-menu.c:menu_dynamic_select:1151-1166`.
pub fn menu_dynamic_select(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    m: Option<&mut crate::ui::types::Menu>,
) -> i32 {
    todo!()
}
/// Port of `src/ui-menu.c:menu_dynamic_free:1168-1178`.
pub fn menu_dynamic_free(m: Option<&mut crate::ui::types::Menu>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
