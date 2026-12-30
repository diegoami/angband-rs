//! High score records and table operations (`score.c` and `score-util.c`).
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::{CStr, CString};

use crate::base::file::{
    file_close, file_delete, file_exists, file_lock, file_move, file_open, file_read, file_write,
    path_build, FileMode, FileType, StdHost,
};
use crate::base::form::strnfmt;
use crate::base::util::my_strcpy;
use crate::data::gamedata::{GameData, GameState};
use crate::data::option::option_type;
use crate::game::event::event_signal;
use crate::game::message::msg;
use crate::game::paths::Paths;
use crate::player::types::Player;
use crate::types::event::GameEventType::EVENT_MESSAGE_FLUSH;
use crate::types::misc::StrBuf;
use crate::types::option::OP_SCORE;
use crate::types::score::{HighScore, MAX_HISCORES};
use crate::types::state::{EventBus, Messages, VariadicArg};

// The sum of the fixed field widths in `src/score.h:49-64`.
const SCORE_RECORD_LEN: usize = 126;
// Score disqualification flags in `src/player.h:95-96`.
const NOSCORE_WIZARD: u16 = 0x0002;
pub(crate) const NOSCORE_DEBUG: u16 = 0x0008;
pub(crate) const NOSCORE_JUMPING: u16 = 0x0010;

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

fn score_path(paths: &Paths, leaf: &CStr) -> CString {
    let mut filename = [0; 1024];
    let capacity = filename.len();
    path_build(
        &StdHost,
        &mut filename,
        capacity,
        Some(&paths.scores),
        Some(leaf),
    );
    CStr::from_bytes_until_nul(&filename)
        .expect("a terminated score file path")
        .to_owned()
}

/// Read and regularize the configured score table, returning the number of records read.
/// Port of `src/score.c:highscore_read:37-66`.
pub fn highscore_read(paths: &Paths, scores: &mut [HighScore], sz: usize) -> usize {
    let scores = &mut scores[..sz];
    scores.fill(HighScore::default());

    let filename = score_path(paths, c"scores.raw");
    let Some(mut file) = file_open(&mut StdHost, &filename, FileMode::Read, FileType::Text) else {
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

/// Count the populated prefix of a regularized score table.
/// Port of `src/score.c:highscore_count:84-92`.
fn highscore_count(scores: &[HighScore]) -> usize {
    scores
        .iter()
        .take_while(|score| score.what.0[0] != 0)
        .count()
}

/// Encode one record in `src/score.h:49-64` field order.
fn score_record_bytes(record: &HighScore) -> impl Iterator<Item = u8> + '_ {
    [
        &record.what.0[..],
        &record.pts.0,
        &record.gold.0,
        &record.turns.0,
        &record.day.0,
        &record.who.0,
        &record.uid.0,
        &record.p_r.0,
        &record.p_c.0,
        &record.cur_lev.0,
        &record.cur_dun.0,
        &record.max_lev.0,
        &record.max_dun.0,
        &record.how.0,
    ]
    .into_iter()
    .flatten()
    .copied()
}

/// Write a replacement while the caller owns the score lock.
/// Port of `src/score.c:highscore_write:98-198`.
fn highscore_write(paths: &Paths, scores: &[HighScore]) -> Result<(), &'static CStr> {
    let raw = score_path(paths, c"scores.raw");
    let backup = score_path(paths, c"scores.old");
    let new = score_path(paths, c"scores.new");
    let Some(mut file) = file_open(&mut StdHost, &new, FileMode::Write, FileType::Raw) else {
        return Err(c"Failed to open new scorefile for writing.");
    };

    let data: Vec<_> = scores[..highscore_count(scores)]
        .iter()
        .flat_map(score_record_bytes)
        .collect();
    let wrote = file_write(Some(&mut file), &data, data.len());
    let closed = file_close(file);
    if !wrote || !closed {
        file_delete(&new);
        return Err(if wrote {
            c"Failed to close new scores."
        } else {
            c"Failed to write new scores."
        });
    }

    if file_exists(&backup) && !file_delete(&backup) {
        file_delete(&new);
        return Err(c"Couldn't delete old scorefile");
    }
    let had_current = file_exists(&raw);
    if had_current && !file_move(&raw, &backup) {
        file_delete(&new);
        return Err(c"Couldn't move old scores.raw out of the way");
    }
    if !file_move(&new, &raw) {
        if had_current {
            file_move(&backup, &raw);
        }
        file_delete(&new);
        return Err(c"Couldn't rename new scorefile to scores.raw");
    }
    Ok(())
}

/// Submit an eligible score and replace the on-disk table.
/// Port of `src/score.c:enter_score:272-318`.
pub fn enter_score(
    paths: &Paths,
    game_data: &GameData,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &GameState,
    build_id: &CStr,
    player_uid: u32,
    p: &Player,
    death_time: Option<ScoreDate>,
) {
    let died_from = CStr::from_bytes_until_nul(&p.died_from.0).expect("a terminated score reason");
    let rejection = if p
        .opts
        .opt
        .iter()
        .enumerate()
        .any(|(index, &enabled)| enabled && option_type(index as i32) == OP_SCORE)
    {
        Some(c"Score not registered for cheaters.")
    } else if p.noscore & (NOSCORE_WIZARD | NOSCORE_DEBUG) != 0 {
        Some(c"Score not registered for wizards.")
    } else if p.total_winner == 0 && died_from == c"Interrupting" {
        Some(c"Score not registered due to interruption.")
    } else if p.total_winner == 0 && died_from == c"Retiring" {
        Some(c"Score not registered due to retiring.")
    } else {
        None
    };
    if let Some(reason) = rejection {
        msg(
            messages,
            event_bus,
            Some(c"%s"),
            &[VariadicArg::Text(reason.to_owned())],
        );
        event_signal(event_bus, EVENT_MESSAGE_FLUSH);
        return;
    }

    let mut entry = HighScore::default();
    build_score(
        game_data, game_state, build_id, player_uid, &mut entry, p, died_from, death_time,
    );

    let lock_path = score_path(paths, c"scores.lok");
    // Reserve the path exclusively before reading so concurrent submissions cannot both
    // replace the same snapshot. FileType::Save uses create_new for the reservation.
    let Some(mut lock) = file_open(&mut StdHost, &lock_path, FileMode::Write, FileType::Save)
    else {
        if file_exists(&lock_path) {
            msg(
                messages,
                event_bus,
                Some(c"Lock file in place for scorefile; not writing."),
                &[],
            );
        } else {
            msg(
                messages,
                event_bus,
                Some(c"Failed to create lock for scorefile; not writing."),
                &[],
            );
        }
        return;
    };
    file_lock(&mut lock);

    let mut scores = [HighScore::default(); MAX_HISCORES];
    highscore_read(paths, &mut scores, MAX_HISCORES);
    highscore_add(Some(&entry), &mut scores, MAX_HISCORES);
    let result = highscore_write(paths, &scores);
    file_close(lock);
    file_delete(&lock_path);
    if let Err(message) = result {
        msg(
            messages,
            event_bus,
            Some(c"%s"),
            &[VariadicArg::Text(message.to_owned())],
        );
    }
}

#[cfg(test)]
fn unhex(data: &str) -> Vec<u8> {
    let (pairs, remainder) = data.as_bytes().as_chunks::<2>();
    assert!(remainder.is_empty());
    pairs
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn score_submission_matches_pinned_c_files_and_notices() {
    use std::{cell::Cell, fs};

    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::options::OPT_SCORE_HEAR;
    use crate::player::types::{PlayerClass, PlayerClassId, PlayerRace, PlayerRaceId};
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::HostDataId;

    thread_local! { static FLUSHES: Cell<usize> = const { Cell::new(0) }; }

    fn observe_flush(event: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
        assert_eq!(event, EVENT_MESSAGE_FLUSH);
        FLUSHES.with(|flushes| flushes.set(flushes.get() + 1));
    }

    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn compare_file(directory: &std::path::Path, leaf: &str, expected: &str, index: usize) {
        let path = directory.join(leaf);
        if expected == "-" {
            assert!(
                !path.exists(),
                "{leaf} unexpectedly exists after case {index}"
            );
        } else {
            assert_eq!(
                fs::read(path).unwrap(),
                unhex(expected),
                "{leaf} after case {index}"
            );
        }
    }

    let directory = Scratch(
        std::env::temp_dir().join(format!("angband-score-submission-{}", std::process::id())),
    );
    fs::create_dir(&directory.0).unwrap();
    let lock = directory.0.join("scores.lok");
    let new = directory.0.join("scores.new");
    let paths = Paths {
        scores: CString::new(directory.0.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let mut data = GameData::default();
    data.player_races.push(PlayerRace {
        ridx: 3,
        ..PlayerRace::default()
    });
    data.classes.records.push(PlayerClass {
        cidx: 4,
        ..PlayerClass::default()
    });
    let mut events = EventBus::default();
    event_add_handler(&mut events, EVENT_MESSAGE_FLUSH, observe_flush, None);

    let mut fixture =
        include_str!("../../../../parity/tests/fixtures/score-submission.tsv").lines();
    let build = CString::new(fixture.next().unwrap()).unwrap();
    assert_eq!(
        fixture.next(),
        Some("case\tmessage\tflushes\traw\told\tlock\tnew_exists")
    );
    assert_eq!(fixture.clone().count(), 9);
    let gold = [27, 45, 33, 26, 17, 15, 14, 21, 24];
    for (index, row) in fixture.enumerate() {
        let fields: Vec<_> = row.split('\t').collect();
        let [case, message, flushes, raw, old, expected_lock, new_exists] = fields.as_slice()
        else {
            panic!("invalid score submission row");
        };
        assert_eq!(index, case.parse::<usize>().unwrap());
        let reason = match index {
            4 => c"Interrupting",
            5 | 6 => c"Retiring",
            _ => c"test",
        };
        let name = CString::new(format!("Fixture {index}")).unwrap();
        let mut player = Player {
            race: Some(PlayerRaceId(0)),
            r#class: Some(PlayerClassId(0)),
            max_exp: 200 + index as i32,
            au: gold[index],
            lev: 6,
            max_lev: 7,
            depth: 8,
            max_depth: 9,
            total_winner: u16::from(index == 6),
            noscore: if index == 3 { NOSCORE_DEBUG } else { 0 },
            full_name: score_text(&name),
            died_from: score_text(reason),
            ..Player::default()
        };
        if index == 2 {
            player.opts.opt[OPT_SCORE_HEAR as usize] = true;
        }
        if index == 7 {
            fs::write(&lock, b"external").unwrap();
        }
        if index == 8 {
            fs::create_dir(&new).unwrap();
        }
        let state = GameState {
            turn: 100 + index as i32,
            ..GameState::default()
        };
        let mut messages = Messages::default();
        messages_init(&mut messages);
        FLUSHES.with(|flushes| flushes.set(0));
        enter_score(
            &paths,
            &data,
            &mut messages,
            &mut events,
            &state,
            &build,
            87,
            &player,
            None,
        );

        assert_eq!(
            FLUSHES.with(Cell::get),
            flushes.parse::<usize>().unwrap(),
            "case {index}"
        );
        if *message == "-" {
            assert_eq!(messages_num(&messages), 0, "case {index}");
        } else {
            assert_eq!(messages_num(&messages), 1, "case {index}");
            assert_eq!(
                message_str(&messages, 0).to_bytes(),
                message.as_bytes(),
                "case {index}"
            );
        }
        compare_file(&directory.0, "scores.raw", raw, index);
        compare_file(&directory.0, "scores.old", old, index);
        compare_file(&directory.0, "scores.lok", expected_lock, index);
        assert_eq!(new.exists(), *new_exists == "1", "case {index}");
        if index == 7 {
            fs::remove_file(&lock).unwrap();
        }
        if index == 8 {
            fs::remove_dir(&new).unwrap();
        }
    }
}

pub mod util;
