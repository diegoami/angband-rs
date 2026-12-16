#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Return the "attr" for a given item kind.
/// Use "flavor" if available.
/// Default to user definitions.
/// Port of `src/ui-object.c:object_kind_attr:97-101`.
pub fn object_kind_attr(
    game_state: &crate::types::state::GameState,
    kind: Option<&crate::obj::types::ObjectKind>,
) -> u8 {
    todo!()
}
/// Return the "char" for a given item kind.
/// Use "flavor" if available.
/// Default to user definitions.
/// Port of `src/ui-object.c:object_kind_char:108-112`.
pub fn object_kind_char(
    game_state: &crate::types::state::GameState,
    kind: Option<&crate::obj::types::ObjectKind>,
) -> crate::types::misc::Wchar {
    todo!()
}
/// Return the "attr" for a given item.
/// Use "flavor" if available.
/// Default to user definitions.
/// Port of `src/ui-object.c:object_attr:119-122`.
pub fn object_attr(
    game_state: &crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
) -> u8 {
    todo!()
}
/// Return the "char" for a given item.
/// Use "flavor" if available.
/// Default to user definitions.
/// Port of `src/ui-object.c:object_char:129-132`.
pub fn object_char(
    game_state: &crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
) -> crate::types::misc::Wchar {
    todo!()
}
/// Display the inventory.  Builds a list of objects and passes them
/// off to show_obj_list() for display.  Mode flags documented in
/// object.h
/// Port of `src/ui-object.c:show_inven:476-511`.
pub fn show_inven(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    mode: i32,
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
) {
    todo!()
}
/// Display the quiver.  Builds a list of objects and passes them
/// off to show_obj_list() for display.  Mode flags documented in
/// object.h
/// Port of `src/ui-object.c:show_quiver:519-536`.
pub fn show_quiver(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    mode: i32,
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
) {
    todo!()
}
/// Display the equipment.  Builds a list of objects and passes them
/// off to show_obj_list() for display.  Mode flags documented in
/// object.h
/// Port of `src/ui-object.c:show_equip:544-575`.
pub fn show_equip(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    mode: i32,
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
) {
    todo!()
}
/// Display the floor.  Builds a list of objects and passes them
/// off to show_obj_list() for display.  Mode flags documented in
/// object.h
/// Port of `src/ui-object.c:show_floor:583-598`.
pub fn show_floor(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    floor_list: Option<&mut Option<&mut crate::obj::types::Object>>,
    floor_num: i32,
    mode: i32,
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
) {
    todo!()
}
/// Prevent certain choices depending on the inscriptions on the item.
///
/// The item can be negative to mean "item on floor".
/// Port of `src/ui-object.c:get_item_allow:633-678`.
pub fn get_item_allow(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    ch: u8,
    cmd: crate::types::state::OpaqueCmdCode,
    is_harmless: bool,
) -> bool {
    todo!()
}
/// Let the user select an object, save its address
///
/// Return true only if an acceptable item was chosen by the user.
///
/// The user is allowed to choose acceptable items from the equipment,
/// inventory, quiver, or floor, respectively, if the proper flag was given,
/// and there are any acceptable items in that location.
///
/// The equipment, inventory or quiver are displayed (even if no acceptable
/// items are in that location) if the proper flag was given.
///
/// If there are no acceptable items available anywhere, and "str" is
/// not NULL, then it will be used as the text of a warning message
/// before the function returns.
///
/// If a legal item is selected , we save it in "choice" and return true.
///
/// If no item is available, we do nothing to "choice", and we display a
/// warning message, using "str" if available, and return false.
///
/// If no item is selected, we do nothing to "choice", and return false.
///
/// Global "player->upkeep->command_wrk" is used to choose between
/// equip/inven/quiver/floor listings.  It is equal to USE_INVEN or USE_EQUIP or
/// USE_QUIVER or USE_FLOOR, except when this function is first called, when it
/// is equal to zero, which will cause it to be set to USE_INVEN.
///
/// We always erase the prompt when we are done, leaving a blank line,
/// or a warning message, if appropriate, if no items are available.
///
/// Note that only "acceptable" floor objects get indexes, so between two
/// commands, the indexes of floor objects may change.  XXX XXX XXX
/// Port of `src/ui-object.c:textui_get_item:1322-1595`.
pub fn textui_get_item(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    choice: Option<&mut Option<&mut crate::obj::types::Object>>,
    pmt: Option<&std::ffi::CStr>,
    str: Option<&std::ffi::CStr>,
    cmd: crate::types::state::OpaqueCmdCode,
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
    mode: i32,
) -> bool {
    todo!()
}
/// This draws the Object Recall subwindow when displaying a particular object
/// (e.g. a helmet in the backpack, or a scroll on the ground)
/// Port of `src/ui-object.c:display_object_recall:1608-1619`.
pub fn display_object_recall(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// This draws the Object Recall subwindow when displaying a recalled item kind
/// (e.g. a generic ring of acid or a generic blade of chaos)
/// Port of `src/ui-object.c:display_object_kind_recall:1626-1638`.
pub fn display_object_kind_recall(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    kind: Option<&mut crate::obj::types::ObjectKind>,
) {
    todo!()
}
/// Display object recall modally and wait for a keypress.
///
/// This is set up for use in look mode (see target_set_interactive_aux()).
///
/// \param obj is the object to be described.
/// Port of `src/ui-object.c:display_object_recall_interactive:1647-1659`.
pub fn display_object_recall_interactive(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Examine an object
/// Port of `src/ui-object.c:textui_obj_examine:1664-1688`.
pub fn textui_obj_examine(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Port of `src/ui-object.c:textui_cmd_ignore_menu:1706-1818`.
pub fn textui_cmd_ignore_menu(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Port of `src/ui-object.c:textui_cmd_ignore:1820-1832`.
pub fn textui_cmd_ignore(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Port of `src/ui-object.c:textui_cmd_toggle_ignore:1834-1839`.
pub fn textui_cmd_toggle_ignore(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
