//! High scores (`score.c` and `score-util.c`, M9).
//!
//! The root receives `score.c`'s generated functions and T1.20 adds `util`.
//! No score file is read or written by this M1 skeleton.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// The host's local calendar date at death (`src/score.c:236-240`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

pub mod util;

// BEGIN GENERATED SIGNATURE STUBS

/// Read in a highscore file.
/// Port of `src/score.c:highscore_read:37-66`.
pub fn highscore_read(
    paths: &crate::types::state::Paths,
    scores: &mut [crate::types::score::HighScore],
    sz: usize,
) -> usize {
    todo!()
}
/// Place an entry into a high score array
/// Port of `src/score.c:highscore_add:72-82`.
pub fn highscore_add(
    entry: Option<&crate::types::score::HighScore>,
    scores: &mut [crate::types::score::HighScore],
    sz: usize,
) -> usize {
    todo!()
}
/// Fill in a score record for the given player.
///
/// \param entry points to the record to fill in.
/// \param p is the player whose score should be recorded.
/// \param died_from is the reason for death.  In typical use, that will be
/// p->died_from, but when the player isn't dead yet, the caller may want to
/// use something else:  "nobody (yet!)" is traditional.
/// \param death_time points to the time at which the player died.  May be NULL
/// when the player isn't dead.
///
/// Bug:  takes a player argument, but still accesses a bit of global state,
/// player_uid, referring to the player
/// Rust ownership signature.
/// Port of `src/score.c:build_score:216-256`.
pub fn build_score(
    game_data: &crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    build_id: &std::ffi::CStr,
    player_uid: u32,
    entry: &mut crate::types::score::HighScore,
    p: &crate::player::types::Player,
    died_from: &std::ffi::CStr,
    death_time: Option<ScoreDate>,
) {
    todo!()
}
/// Enter a player's name on a hi-score table, if "legal".
///
/// \param p is the player to enter
/// \param death_time points to the time at which the player died; may be NULL
/// for a player that's not dead yet
///
/// To reduce opportunities for corruption of the high score file or leaving a
/// lock file in place, this function should only be called if user-requested
/// suspends or interruptions have been disabled.  With the textui interface,
/// that can be done by calling signals_protect(true).
/// Port of `src/score.c:enter_score:272-318`.
pub fn enter_score(
    paths: &crate::types::state::Paths,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    p: Option<&crate::player::types::Player>,
    death_time: Option<&i64>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
