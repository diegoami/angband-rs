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
use crate::base::form::strnfmt;
use crate::base::util::my_strcpy;
use crate::data::gamedata::{GameData, GameState};
use crate::game::paths::Paths;
use crate::player::types::Player;
use crate::types::misc::StrBuf;
use crate::types::score::HighScore;
use crate::types::state::VariadicArg;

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

/// Port of `src/score.c:total_points:28-31`.
fn total_points(player: &Player) -> i64 {
    i64::from(player.max_exp) + 100 * i64::from(player.max_depth)
}

fn score_number<const N: usize>(value: i64) -> StrBuf<N> {
    let mut field = StrBuf::default();
    strnfmt(
        &mut field.0,
        N,
        Some(c"%*ld"),
        &[
            VariadicArg::Signed((N - 1) as i64),
            VariadicArg::Signed(value),
        ],
    );
    field
}

fn score_text<const N: usize>(value: &CStr) -> StrBuf<N> {
    let mut field = StrBuf::default();
    my_strcpy(&mut field.0, value, N);
    field
}

fn score_day(date: Option<ScoreDate>) -> StrBuf<10> {
    let Some(ScoreDate { year, month, day }) = date else {
        return score_text(c"TODAY");
    };
    let mut field = StrBuf::default();
    field.0[0] = b'@';
    let mut end = 1;
    // The pinned strftime appends each complete field, keeping one byte for the NUL.
    for component in [year.to_string(), format!("{month:02}"), format!("{day:02}")] {
        let next = end + component.len();
        if next >= field.0.len() {
            break;
        }
        field.0[end..next].copy_from_slice(component.as_bytes());
        end = next;
    }
    field
}

/// Fill a score row from a player and a host-resolved optional calendar date.
/// Port of `src/score.c:build_score:216-256`.
pub fn build_score(
    game_data: &GameData,
    game_state: &GameState,
    build_id: &CStr,
    player_uid: u32,
    entry: &mut HighScore,
    p: &Player,
    died_from: &CStr,
    death_time: Option<ScoreDate>,
) {
    let race = &game_data.player_races[p.race.expect("the player's race").0 as usize];
    let class = &game_data.classes.records[p.r#class.expect("the player's class").0 as usize];
    let name = CStr::from_bytes_until_nul(&p.full_name.0).expect("a terminated player name");
    *entry = HighScore {
        what: score_text(build_id),
        pts: score_number(total_points(p)),
        gold: score_number(i64::from(p.au)),
        turns: score_number(i64::from(game_state.turn)),
        day: score_day(death_time),
        who: score_text(name),
        uid: score_number(i64::from(player_uid)),
        p_r: score_number(i64::from(race.ridx as i32)),
        p_c: score_number(i64::from(class.cidx as i32)),
        cur_lev: score_number(i64::from(p.lev)),
        cur_dun: score_number(i64::from(p.depth)),
        max_lev: score_number(i64::from(p.max_lev)),
        max_dun: score_number(i64::from(p.max_depth)),
        how: score_text(died_from),
    };
}

#[test]
fn score_record_construction_matches_pinned_c() {
    use std::ffi::CString;

    use crate::player::types::{PlayerClass, PlayerClassId, PlayerRace, PlayerRaceId};

    fn unhex(data: &str) -> Vec<u8> {
        let (pairs, remainder) = data.as_bytes().as_chunks::<2>();
        assert!(remainder.is_empty());
        pairs
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    let rows = include_str!("../../../../parity/tests/fixtures/score-record.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), 5);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [case, exp, gold, turn, max_depth, depth, level, max_level, race, class, uid, year, month, day, name, reason, build, record] =
            fields.as_slice()
        else {
            panic!("invalid score record fixture row");
        };
        let mut data = GameData::default();
        data.player_races.push(PlayerRace {
            ridx: race.parse().unwrap(),
            ..PlayerRace::default()
        });
        data.classes.records.push(PlayerClass {
            cidx: class.parse().unwrap(),
            ..PlayerClass::default()
        });
        let state = GameState {
            turn: turn.parse().unwrap(),
            ..GameState::default()
        };
        let player = Player {
            race: Some(PlayerRaceId(0)),
            r#class: Some(PlayerClassId(0)),
            max_exp: exp.parse().unwrap(),
            au: gold.parse().unwrap(),
            max_depth: max_depth.parse().unwrap(),
            depth: depth.parse().unwrap(),
            lev: level.parse().unwrap(),
            max_lev: max_level.parse().unwrap(),
            full_name: score_text(&CString::new(unhex(name)).unwrap()),
            ..Player::default()
        };
        let death_time = (*year != "0").then(|| ScoreDate {
            year: year.parse().unwrap(),
            month: month.parse().unwrap(),
            day: day.parse().unwrap(),
        });
        let mut actual = decode_score_record(&[b'Z'; SCORE_RECORD_LEN]);
        build_score(
            &data,
            &state,
            &CString::new(unhex(build)).unwrap(),
            uid.parse().unwrap(),
            &mut actual,
            &player,
            &CString::new(unhex(reason)).unwrap(),
            death_time,
        );
        let expected = decode_score_record(&unhex(record).try_into().unwrap());
        assert_eq!(actual, expected, "score record {case}");
    }
}

pub mod util;

// BEGIN GENERATED SIGNATURE STUBS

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
/// Rust ownership signature.
/// Port of `src/score.c:enter_score:272-318`.
pub fn enter_score(
    paths: &Paths,
    game_data: &GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &GameState,
    build_id: &CStr,
    player_uid: u32,
    p: &Player,
    death_time: Option<ScoreDate>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
