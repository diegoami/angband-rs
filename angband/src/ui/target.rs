#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Extract a direction (or zero) from a character
/// Port of `src/ui-target.c:target_dir:71-74`.
pub fn target_dir(
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    ch: crate::ui::types::Keypress,
) -> i32 {
    todo!()
}
/// Extract, with finer control, a direction (or zero) from a character.
///
/// \param ch is the keypress to examine.
/// \param allow_5 will, if true, allow 5 to be returned as a direction.
/// If false, zero will be returned when 5 is extracted.
/// \param allow_esc will, if true, test if ch is the trigger for a keymap
/// whose first character in the action is ESCAPE and, when that happens,
/// return ESCAPE.
/// \return an integer that is either in 0 to 4, inclusive, or 6 to 9, inclusive,
/// indicating the direction extracted.  If it was not possible to extract a
/// direction, return 0.  If allow_5 is true, the returned value can be 5 as
/// well when the extracted direction is 5.  If allow_esc is true, the returned
/// value can be ESCAPE as well if ch is the trigger for a keymap whose first
/// character in the action is ESCAPE.
///
/// When examining a keymap, should any '(' or ')' be skipped over since they
/// do nothing but toggle how more prompts are handled?
/// Port of `src/ui-target.c:target_dir_allow:95-158`.
pub fn target_dir_allow(
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    ch: crate::ui::types::Keypress,
    allow_5: bool,
    allow_esc: bool,
) -> i32 {
    todo!()
}
/// Target command
/// Port of `src/ui-target.c:textui_target:1032-1038`.
pub fn textui_target(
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
/// Target closest monster.
///
/// XXX: Move to using CMD_TARGET_CLOSEST at some point instead of invoking
/// target_set_closest() directly.
/// Port of `src/ui-target.c:textui_target_closest:1046-1063`.
pub fn textui_target_closest(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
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
/// Handle "target" and "look". May be called from commands or "get_aim_dir()".
///
/// \param mode is either TARGET_LOOK (the list of interesting targets can
/// include the player, monsters, objects, traps, and interesting terrain) or
/// TARGET_KILL (the list of interesting targets only includes targetable
/// monsters).
/// \param x is the initial x position of the targeting cursor.  Use -1 to
/// have this function determine the initial position.
/// \param y is the initial y position of the targeting cursor.  Use -1 to
/// have this function determine the initial position.
/// \param allow_pathfinding will, if true, allow the player to initiate
/// pathfinding to a location.
/// \return true if a target has been successfully set, false otherwise.
///
/// Currently, when "interesting" grids are being used, and a directional key is
/// pressed, we only scroll by a single panel, in the direction requested, and
/// check for any interesting grids on that panel.  The "correct" solution would
/// actually involve scanning a larger set of grids, including ones in panels
/// which are adjacent to the one currently scanned, but this is overkill for
/// this function.
///
/// Targetting/observing an "outer border grid" may induce problems, so this is
/// not currently allowed.
///
/// The player can use the direction keys to move among "interesting"
/// grids in a heuristic manner, or the "space", "+", and "-" keys to
/// move through the "interesting" grids in a sequential manner, or
/// can enter "location" mode, and use the direction keys to move one
/// grid at a time in any direction.  The "t" (set target) command will
/// only target a monster (as opposed to a location) if the monster is
/// target_able and the "interesting" mode is being used.
///
/// The current grid is described using the "look" method above, and
/// a new command may be entered at any time, but note that if the
/// "TARGET_LOOK" bit flag is set (or if we are in "location" mode,
/// where "space" has no obvious meaning) then "space" will scan
/// through the description of the current grid until done, instead
/// of immediately jumping to the next "interesting" grid.  This
/// allows the "target" command to retain its old semantics.
///
/// The "*", "+", and "-" keys may always be used to jump immediately
/// to the next (or previous) interesting grid, in the proper mode.
///
/// The "return" key may always be used to scan through a complete
/// grid description (forever).
///
/// This command will cancel any old target, even if used from
/// inside the "look" command.
/// Port of `src/ui-target.c:target_set_interactive:1273-1670`.
pub fn target_set_interactive(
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
    mode: i32,
    x: i32,
    y: i32,
    allow_pathfinding: bool,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
