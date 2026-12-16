#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Adds to the message queue a message describing a monster's reaction
/// to damage.
/// Port of `src/mon-msg.c:message_pain:123-126`.
pub fn message_pain(
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    mon: Option<&mut crate::mon::types::Monster>,
    dam: i32,
) {
    todo!()
}
/// Adds to the message queue a message describing a monster's reaction
/// to damage which also includes a numerical indication of the damage amount.
/// Port of `src/mon-msg.c:message_pain_show_damage:132-141`.
pub fn message_pain_show_damage(
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    mon: Option<&mut crate::mon::types::Monster>,
    dam: i32,
) {
    todo!()
}
/// Stack a codified message for the given monster race.
///
/// Return true on success.
/// Port of `src/mon-msg.c:add_monster_message:252-280`.
pub fn add_monster_message(
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    mon: Option<&mut crate::mon::types::Monster>,
    msg_code: i32,
    delay: bool,
) -> bool {
    todo!()
}
/// Stack a codified message with a numerical damage notification for the
/// given monster race.
///
/// Return true on success.
/// Port of `src/mon-msg.c:add_monster_message_show_damage:288-315`.
pub fn add_monster_message_show_damage(
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    mon: Option<&mut crate::mon::types::Monster>,
    msg_code: i32,
    delay: bool,
    damage: i32,
) -> bool {
    todo!()
}
/// Show and then cler all stacked monster messages.
/// Port of `src/mon-msg.c:show_monster_messages:511-526`.
pub fn show_monster_messages(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
