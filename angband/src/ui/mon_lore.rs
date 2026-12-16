#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Place a monster recall title into a textblock.
///
/// If graphics are turned on, this appends the title with the appropriate tile.
/// Note: if the title is the only thing in the textblock, make sure to append a
/// newline so that the textui stuff works properly.
///
/// \param tb is the textblock we are placing the title into.
/// \param race is the monster race we are describing.
/// Port of `src/ui-mon-lore.c:lore_title:38-76`.
pub fn lore_title(
    player: &crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    tb: Option<&mut crate::types::state::OpaqueTextblock>,
    race: Option<&crate::mon::types::MonsterRace>,
) {
    todo!()
}
/// Place a full monster recall description (with title) into a textblock, with
/// or without spoilers.
///
/// \param tb is the textblock we are placing the description into.
/// \param race is the monster race we are describing.
/// \param original_lore is the known information about the monster race.
/// \param spoilers indicates what information is used; `true` will display full
/// information without subjective information and monster flavor,
/// while `false` only shows what the player knows.
/// Port of `src/ui-mon-lore.c:lore_description:89-151`.
pub fn lore_description(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    tb: Option<&mut crate::types::state::OpaqueTextblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    original_lore: Option<&crate::mon::types::MonsterLore>,
    spoilers: bool,
) {
    todo!()
}
/// Display monster recall modally and wait for a keypress.
///
/// This is intended to be called when the main window is active (hence the
/// message flushing).
///
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// Port of `src/ui-mon-lore.c:lore_show_interactive:162-174`.
pub fn lore_show_interactive(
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
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
) {
    todo!()
}
/// Display monster recall statically.
///
/// This is intended to be called in a subwindow, since it clears the entire
/// window before drawing, and has no interactivity.
///
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// Port of `src/ui-mon-lore.c:lore_show_subwindow:185-200`.
pub fn lore_show_subwindow(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
