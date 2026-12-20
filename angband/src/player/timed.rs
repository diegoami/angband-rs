#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Port of `src/player-timed.c:timed_name_to_idx:69-78`.
pub fn timed_name_to_idx(name: Option<&std::ffi::CStr>) -> i32 {
    use crate::list::player_timed::TMD_COUNT;

    const NAMES: [&str; TMD_COUNT] = {
        let mut names = [""; TMD_COUNT];
        let mut index = 0;
        macro_rules! add_name {
            ($name:ident, $($metadata:tt)*) => {
                names[index] = stringify!($name);
                index += 1;
            };
        }
        crate::list_player_timed_entries!(add_name);
        assert!(index == TMD_COUNT);
        names
    };
    let Some(name) = name else {
        return -1;
    };
    NAMES
        .iter()
        .position(|candidate| name.to_bytes().eq_ignore_ascii_case(candidate.as_bytes()))
        .map_or(-1, |index| index as i32)
}

/// Return true if the player timed effect matches the given string
/// Port of `src/player-timed.c:player_timed_grade_eq:736-747`.
pub fn player_timed_grade_eq(
    table: &crate::data::player_timed::TimedTable,
    p: &crate::player::types::Player,
    idx: i32,
    r#match: Option<&std::ffi::CStr>,
) -> bool {
    let duration = i32::from(p.timed[idx as usize]);
    if duration == 0 {
        return false;
    }
    let mut grade = table.records[idx as usize]
        .grade
        .expect("active timed effect grade");
    while duration > table.grades[grade.0].max {
        grade = table.grades[grade.0]
            .next
            .expect("timed duration exceeds grade maximum");
    }
    table.grades[grade.0]
        .name
        .as_deref()
        .is_some_and(|name| Some(name) == r#match)
}

// BEGIN GENERATED SIGNATURE STUBS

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
