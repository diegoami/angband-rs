//! High score records and table operations (`score.c` and `score-util.c`).
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CStr;

use crate::base::file::{
    file_close, file_open, file_read, path_build, FileMode, FileType, StdHost,
};
use crate::game::paths::Paths;
use crate::types::score::HighScore;

// The sum of the fixed field widths in `src/score.h:49-64`.
const SCORE_RECORD_LEN: usize = 126;

/// The host's local calendar date at death (`src/score.c:236-240`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// Decode the on-disk fields in `src/score.h:49-64` order without relying on Rust layout.
fn decode_score_record(bytes: &[u8; SCORE_RECORD_LEN]) -> HighScore {
    let mut score = HighScore::default();
    let mut remaining = bytes.as_slice();
    for field in [
        &mut score.what.0[..],
        &mut score.pts.0,
        &mut score.gold.0,
        &mut score.turns.0,
        &mut score.day.0,
        &mut score.who.0,
        &mut score.uid.0,
        &mut score.p_r.0,
        &mut score.p_c.0,
        &mut score.cur_lev.0,
        &mut score.cur_dun.0,
        &mut score.max_lev.0,
        &mut score.max_dun.0,
        &mut score.how.0,
    ] {
        let (value, rest) = remaining.split_at(field.len());
        field.copy_from_slice(value);
        remaining = rest;
    }
    score
}

/// Read and regularize the configured score table, returning the number of records read.
/// Port of `src/score.c:highscore_read:37-66`.
pub fn highscore_read(paths: &Paths, scores: &mut [HighScore], sz: usize) -> usize {
    let scores = &mut scores[..sz];
    scores.fill(HighScore::default());

    let mut host = StdHost;
    let mut filename = [0; 1024];
    let capacity = filename.len();
    path_build(
        &host,
        &mut filename,
        capacity,
        Some(&paths.scores),
        Some(c"scores.raw"),
    );
    let filename = CStr::from_bytes_until_nul(&filename).expect("a terminated score file path");
    let Some(mut file) = file_open(&mut host, filename, FileMode::Read, FileType::Text) else {
        return 0;
    };

    let mut read = 0;
    for score in scores.iter_mut() {
        let mut bytes = [0; SCORE_RECORD_LEN];
        if file_read(&mut file, &mut bytes, SCORE_RECORD_LEN) <= 0 {
            break;
        }
        *score = decode_score_record(&bytes);
        read += 1;
    }
    file_close(file);
    util::highscore_regularize(scores, (read + 1).min(sz));
    read
}

/// Insert an entry in the bounded score table and return its row.
/// Port of `src/score.c:highscore_add:72-82`.
pub fn highscore_add(entry: Option<&HighScore>, scores: &mut [HighScore], sz: usize) -> usize {
    let slot = util::highscore_where(entry, scores, sz);
    scores.copy_within(slot..sz - 1, slot + 1);
    scores[slot] = *entry.expect("a score to insert");
    slot
}

pub mod util;

// BEGIN GENERATED SIGNATURE STUBS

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
