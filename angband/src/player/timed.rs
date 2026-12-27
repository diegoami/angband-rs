#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::obj::source::EffectSource;
use crate::player::types::{ChunkId, Player};
use crate::types::misc::{EffectId, MonsterId};
use crate::types::state::{CommandQueue, EventBus, GameData, GameState, Rng};

/// The mutable game and player inputs used by timed effects.
pub struct PlayerTimedContext<'a> {
    pub data: &'a mut GameData,
    pub state: &'a mut GameState,
    pub player: &'a mut Player,
    pub rng: &'a mut Rng,
    pub commands: &'a mut CommandQueue,
    pub events: &'a mut EventBus,
}

/// Operations outside the timed-effect module that execute during a transition.
pub trait PlayerTimedHooks {
    /// Dispatch an onset or expiry chain from the player timed-effect table.
    /// The player's timer still holds its prior value during the call.
    fn run_effect(
        &mut self,
        context: &mut PlayerTimedContext<'_>,
        effect: EffectId,
        source: EffectSource<'static>,
    );

    /// Process pending player updates after the new duration and flags are set.
    fn handle_stuff(&mut self, context: &mut PlayerTimedContext<'_>);

    /// Expose the object property tested by a live resistance check.
    fn learn_flag(&mut self, context: &mut PlayerTimedContext<'_>, flag: i32);

    /// Expose the elemental property tested by a live resistance check.
    fn learn_element(&mut self, context: &mut PlayerTimedContext<'_>, element: i32);

    /// Let the acting monster learn about the tested object flag.
    fn smart_learn_flag(
        &mut self,
        context: &mut PlayerTimedContext<'_>,
        chunk: ChunkId,
        monster: MonsterId,
        flag: i32,
    );
}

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
/// Rust ownership signature.
/// Port of `src/player-timed.c:player_set_timed:789-913`.
pub fn player_set_timed(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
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
/// Rust ownership signature.
/// Port of `src/player-timed.c:player_inc_check:925-1031`.
pub fn player_inc_check(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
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
/// Rust ownership signature.
/// Port of `src/player-timed.c:player_inc_timed:1052-1075`.
pub fn player_inc_timed(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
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
/// Rust ownership signature.
/// Port of `src/player-timed.c:player_dec_timed:1095-1108`.
pub fn player_dec_timed(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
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
/// Rust ownership signature.
/// Port of `src/player-timed.c:player_clear_timed:1125-1132`.
pub fn player_clear_timed(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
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
