#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/player-timed.c:timed_name_to_idx:69-78`.
pub fn timed_name_to_idx(
    game_data: &crate::types::state::GameData,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_name:90-111`.
pub fn parse_player_timed_name(
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_desc:113-124`.
pub fn parse_player_timed_desc(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_end_message:126-137`.
pub fn parse_player_timed_end_message(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_increase_message:139-151`.
pub fn parse_player_timed_increase_message(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_decrease_message:153-165`.
pub fn parse_player_timed_decrease_message(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_message_type:167-179`.
pub fn parse_player_timed_message_type(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_fail:181-242`.
pub fn parse_player_timed_fail(
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_grade:244-341`.
pub fn parse_player_timed_grade(
    game_data: &mut crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_resist:343-359`.
pub fn parse_player_timed_resist(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_brand:361-382`.
pub fn parse_player_timed_brand(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_slay:384-405`.
pub fn parse_player_timed_slay(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_flag_synonym:407-425`.
pub fn parse_player_timed_flag_synonym(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_on_begin_effect:427-448`.
pub fn parse_player_timed_on_begin_effect(
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_on_end_effect:450-471`.
pub fn parse_player_timed_on_end_effect(
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_effect_yx:473-485`.
pub fn parse_player_timed_effect_yx(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_effect_dice:487-511`.
pub fn parse_player_timed_effect_dice(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_effect_expr:513-548`.
pub fn parse_player_timed_effect_expr(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_effect_msg:550-561`.
pub fn parse_player_timed_effect_msg(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_effect_flags:563-591`.
pub fn parse_player_timed_effect_flags(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:parse_player_timed_effect_lower_bound:593-614`.
pub fn parse_player_timed_effect_lower_bound(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-timed.c:init_parse_player_timed:616-650`.
pub fn init_parse_player_timed<'a>() -> Option<&'a mut crate::types::state::OpaqueParser> {
    todo!()
}
/// Port of `src/player-timed.c:run_parse_player_timed:652-655`.
pub fn run_parse_player_timed(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/player-timed.c:finish_parse_player_timed:657-665`.
pub fn finish_parse_player_timed(
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/player-timed.c:cleanup_player_timed:667-722`.
pub fn cleanup_player_timed(game_data: &mut crate::types::state::GameData) {
    todo!()
}
/// Return true if the player timed effect matches the given string
/// Port of `src/player-timed.c:player_timed_grade_eq:736-747`.
pub fn player_timed_grade_eq(
    game_data: &crate::types::state::GameData,
    p: Option<&mut crate::player::types::Player>,
    idx: i32,
    r#match: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Set a timed effect.
///
/// \param p is the player to affect.
/// \param idx is the index, greater than equal to zero and less than TMD_MAX,
/// for the effect.
/// \param v is the new value for the effect.  Internally, v is coerced to lie
/// within the range of acceptable values for the effect.
/// \param notify allows, if true for messages, updates to the user interface,
/// and player disturbance if setting the effect doesn't duplicate an effect
/// already present.  If false, prevents messages, updates to the user interface,
/// and player disturbance unless setting the effect increases the effect's
/// gradation or decreases the effect's gradation when the effect has messages
/// for the gradations that lapse.
/// \param can_disturb allows, if true, for setting the effect to disturb the
/// player.
/// \return whether setting the effect caused the player to be notified.
/// Port of `src/player-timed.c:player_set_timed:789-913`.
pub fn player_set_timed(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    idx: i32,
    v: i32,
    notify: bool,
    can_disturb: bool,
) -> bool {
    todo!()
}
/// Check whether a timed effect will affect the player
///
/// \param p is the player to check.
/// \param idx is the index, greater than equal to zero and less than TMD_MAX,
/// for the effect.
/// \param lore modifies, if true, the check so it is appropriate for filling
/// in details of monster recall.
/// \return whether the player can be affected by the effect.
/// Port of `src/player-timed.c:player_inc_check:925-1031`.
pub fn player_inc_check(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    idx: i32,
    lore: bool,
) -> bool {
    todo!()
}
/// Increase the timed effect `idx` by `v`.
///
/// \param p is the player to affect.
/// \param idx is the index, greater than equal to zero and less than TMD_MAX,
/// for the effect.
/// \param v is the amount by which to increase the effect's duration.
/// \param notify allows, if true, for messages, updates to the user interface,
/// and player disturbance if increasing the duration doesn't duplicate an effect
/// already present.  If false, prevents messages, updates to the user interface,
/// and player disturbance unless increasing the duration increases the effect's
/// gradation or decreases the effect's gradation when the effect has messages
/// for the gradations that lapse.
/// \param can_disturb allows, if true for setting the effect to disturb the
/// player.
/// \param check allows, if true, for the player to resist the effect if
/// player_inc_check(p, idx, false) is true.
/// \return whether increasing the duration caused the player to be notified.
/// Port of `src/player-timed.c:player_inc_timed:1052-1075`.
pub fn player_inc_timed(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    idx: i32,
    v: i32,
    notify: bool,
    can_disturb: bool,
    check: bool,
) -> bool {
    todo!()
}
/// Decrease the timed effect `idx` by `v`.
///
/// \param p is the player to affect.
/// \param idx is the index, greater than equal to zero and less than TMD_MAX,
/// for the effect.
/// \param v is the amount to subtract from the effect's duration.
/// \param notify allows, if true or v is greater than or equal to the effect's
/// current duration, for messages, updates to the user interface, and player
/// disturbance.  If false and v is less than the effect's current duration,
/// prevents messages, updates to the user interface, and player disturbance
/// unless the change to the duration increases the effect's gradation or
/// decreases the effect's gradation when the effect has messages for the
/// gradations that lapse.
/// \param can_disturb allows, if true, for the change to the duration to disturb
/// the player.
/// \return whether changing the duration caused the player to be notified.
/// Port of `src/player-timed.c:player_dec_timed:1095-1108`.
pub fn player_dec_timed(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    idx: i32,
    v: i32,
    notify: bool,
    can_disturb: bool,
) -> bool {
    todo!()
}
/// Clear the timed effect `idx`.
///
/// \param p is the player to affect.
/// \param idx is the index, greater than equal to zero and less than TMD_MAX,
/// for the effect.
/// \param notify allows, if true, for messages, updates to the user interface,
/// and player disturbance if clearing the effect doesn't duplicate an effect
/// already present.  If false, prevents messages, updates to the user interface,
/// and player disturbance unless clearing the effect decreases the effect's
/// gradation and the effect has messages for the gradations that lapse.
/// \param can_disturb allows, if true, for setting the effect to disturb the
/// player.
/// \return whether clearing the effect caused the player to be notified.
/// Port of `src/player-timed.c:player_clear_timed:1125-1132`.
pub fn player_clear_timed(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    idx: i32,
    notify: bool,
    can_disturb: bool,
) -> bool {
    todo!()
}
/// Is the given player affected by any timed effect that necessitates
/// continuing a complete rest?
///
/// \param p is the player of interest.
/// \return true if p is affected by any timed effect which has the
/// COMPLETE_REST flag.  Otherwise, return false.
/// Port of `src/player-timed.c:player_timed_continues_rest:1142-1153`.
pub fn player_timed_continues_rest(
    game_data: &crate::types::state::GameData,
    p: Option<&crate::player::types::Player>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
