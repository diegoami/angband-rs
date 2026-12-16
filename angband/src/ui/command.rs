#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Redraw the screen
///
/// This command performs various low level updates, clears all the "extra"
/// windows, does a total redraw of the main window, and requests all of the
/// interesting updates and redraws that I can think of.
///
/// This command is also used to "instantiate" the results of the user
/// selecting various things, such as graphics mode, so it must call
/// the "TERM_XTRA_REACT" hook before redrawing the windows.
/// Port of `src/ui-command.c:do_cmd_redraw:64-117`.
pub fn do_cmd_redraw(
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
/// Display the options and redraw afterward.
/// Port of `src/ui-command.c:do_cmd_xxx_options:124-128`.
pub fn do_cmd_xxx_options(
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
/// Invoked when the command isn't recognised.
/// Port of `src/ui-command.c:do_cmd_unknown:134-137`.
pub fn do_cmd_unknown(terminals: &mut crate::types::state::Terminals) {
    todo!()
}
/// Print the version and copyright notice.
/// Port of `src/ui-command.c:do_cmd_version:143-157`.
pub fn do_cmd_version(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Verify the retire command
/// Port of `src/ui-command.c:textui_cmd_retire:162-186`.
pub fn textui_cmd_retire(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Get input for the rest command
/// Port of `src/ui-command.c:textui_cmd_rest:191-225`.
pub fn textui_cmd_rest(
    player: &crate::player::types::Player,
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
/// Quit the game.
/// Port of `src/ui-command.c:textui_quit:231-234`.
pub fn textui_quit(player: &mut crate::player::types::Player) {
    todo!()
}
/// Take an html screenshot
/// Port of `src/ui-command.c:html_screenshot:298-484`.
pub fn html_screenshot(
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    log: &mut dyn crate::types::state::Log,
    path: Option<&std::ffi::CStr>,
    mode: i32,
    other_term: Option<&mut crate::ui::types::Term>,
) {
    todo!()
}
/// Save a screen dump to a file
/// Port of `src/ui-command.c:do_cmd_save_screen:543-564`.
pub fn do_cmd_save_screen(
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
