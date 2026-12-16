#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Display a menu to select an effect from the given list.
/// \param prompt is the string to use as the prompt for the menu.  May be NULL
/// to use a default prompt.
/// \param effect is the pointer to the first element in the linked list of
/// effects.
/// \param count is the number of effects to take from the linked list.
/// \param allow_random if true, also include an option to get a random element
/// from the list.
/// \return the index of the selected item, -2 if the user selected the random
/// option enabled by allow_random, or -1 to indicate that the selection was
/// canceled or invalid
/// Port of `src/ui-effect.c:textui_get_effect_from_list:162-187`.
pub fn textui_get_effect_from_list(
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
    prompt: Option<&std::ffi::CStr>,
    effect: Option<&mut crate::obj::types::Effect>,
    count: i32,
    allow_random: bool,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
