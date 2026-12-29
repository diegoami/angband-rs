//! Validation and ordering of the fixed-width high score records.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::data::parser::parse_long;
use crate::types::score::{HighScore, WINNING_HOW};
use std::cmp::Ordering;

fn text(field: &[u8]) -> Option<&[u8]> {
    let end = field.iter().position(|&byte| byte == 0)?;
    Some(&field[..end])
}

fn points(score: &HighScore) -> i64 {
    parse_long(text(&score.pts.0).expect("a valid score"), 0)
        .expect("a valid point count")
        .0
}

fn won(score: &HighScore) -> bool {
    text(&score.how.0) == Some(WINNING_HOW.as_bytes())
}

/// Compare valid records. The stable caller keeps the existing order on ties.
/// Port of `src/score-util.c:highscore_cmp:43-86`.
fn highscore_cmp(a: &HighScore, b: &HighScore) -> Ordering {
    match (a.what.0[0] == 0, b.what.0[0] == 0) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => won(b).cmp(&won(a)).then_with(|| points(b).cmp(&points(a))),
    }
}

/// Check string termination and the integer fields of a score record.
/// Port of `src/score-util.c:highscore_valid:95-188`.
pub fn highscore_valid(score: Option<&HighScore>) -> bool {
    let score = score.expect("a score record");
    let strings = [&score.what.0[..], &score.day.0, &score.who.0, &score.how.0];
    let numbers = [
        &score.pts.0[..],
        &score.gold.0,
        &score.turns.0,
        &score.uid.0,
        &score.p_r.0,
        &score.p_c.0,
        &score.cur_lev.0,
        &score.cur_dun.0,
        &score.max_lev.0,
        &score.max_dun.0,
    ];
    if score.what.0[0] == 0 {
        return strings
            .into_iter()
            .chain(numbers)
            .all(|field| field[0] == 0);
    }
    strings.into_iter().all(|field| text(field).is_some())
        && numbers.into_iter().all(|field| {
            text(field)
                .and_then(|bytes| parse_long(bytes, 0))
                .is_some_and(|(_, rest)| rest.is_empty())
        })
}

/// Clear invalid records, compact the list and restore score order if needed.
/// Port of `src/score-util.c:highscore_regularize:199-262`.
pub fn highscore_regularize(scores: &mut [HighScore], sz: usize) -> bool {
    let scores = &mut scores[..sz];
    let mut irregular = false;
    let mut out_of_order = false;
    let mut last_not_empty = None;
    let mut first_copied = sz;
    let mut last_copied = 0;
    let mut output = 0;

    for input in 0..sz {
        if !highscore_valid(Some(&scores[input])) {
            scores[input] = HighScore::default();
            irregular = true;
            continue;
        }
        if scores[input].what.0[0] == 0 {
            continue;
        }
        let current = scores[input];
        if last_not_empty.is_some_and(|last| highscore_cmp(&scores[last], &current).is_gt()) {
            out_of_order = true;
        }
        if output != input {
            scores[output] = current;
            if first_copied > input {
                first_copied = input;
            } else if first_copied == output {
                first_copied += 1;
            }
            last_copied = input;
            irregular = true;
        }
        last_not_empty = Some(input);
        output += 1;
    }
    if out_of_order {
        scores[..output].sort_by(highscore_cmp);
        irregular = true;
    }
    if first_copied < sz && first_copied <= last_copied {
        scores[first_copied..=last_copied].fill(HighScore::default());
    }
    irregular
}

/// Find the insertion slot, preferring the new score on equal keys.
/// Port of `src/score-util.c:highscore_where:276-322`.
pub fn highscore_where(entry: Option<&HighScore>, scores: &[HighScore], sz: usize) -> usize {
    let entry = entry.expect("a score to insert");
    assert!(sz > 0);
    scores[..sz]
        .iter()
        .position(|score| highscore_cmp(entry, score).is_le())
        .unwrap_or(sz - 1)
}

#[test]
fn highscore_records_match_pinned_c_regularization() {
    use crate::types::misc::StrBuf;

    fn field<const N: usize>(value: &[u8]) -> StrBuf<N> {
        let mut out = StrBuf::default();
        out.0[..value.len()].copy_from_slice(value);
        out
    }

    fn score(name: u8, points: &[u8], winner: bool) -> HighScore {
        if name == 0 {
            return HighScore::default();
        }
        HighScore {
            what: field(b"4.2"),
            pts: field(points),
            who: field(&[name]),
            how: field(if winner {
                WINNING_HOW.as_bytes()
            } else {
                b"slain"
            }),
            gold: field(b"1"),
            turns: field(b"1"),
            uid: field(b"1"),
            p_r: field(b"1"),
            p_c: field(b"1"),
            cur_lev: field(b"1"),
            cur_dun: field(b"1"),
            max_lev: field(b"1"),
            max_dun: field(b"1"),
            ..HighScore::default()
        }
    }

    let empty = HighScore::default();
    let mut cases = [
        vec![
            score(b'A', b"15", true),
            score(b'B', b"12", false),
            score(b'C', b"3", false),
            empty,
        ],
        vec![
            empty,
            score(b'D', b"0xC", false),
            score(b'E', b"14", true),
            score(b'F', b"014", false),
            empty,
        ],
        vec![
            score(b'G', b"09", false),
            score(b'H', b" -5", false),
            score(b'I', b"11", true),
            score(b'J', b"13", false),
            score(b'K', b"10x", false),
        ],
        vec![
            score(b'L', b"12", false),
            score(b'M', b"-2", false),
            score(b'N', b"54", true),
            score(b'O', b"54", true),
            score(b'P', b"+12", false),
        ],
        vec![
            empty,
            empty,
            score(b'Q', b"  ", false),
            score(b'R', b"10", false),
        ],
    ];
    cases[0][3].who.0[5] = b'q';
    cases[1][0].who.0[5] = b'r';
    cases[1][4].who.0[5] = b's';
    cases[2][2].how.0.fill(b'!');
    cases[4][1].gold.0[0] = b'2';
    cases[4][3].who.0[5] = b't';
    assert!(!highscore_regularize(&mut [], 0));
    let near = score(b'X', b"12", false);
    let winner = score(b'Y', b"12", true);
    let low = score(b'Z', b"-9", false);
    let mut expected =
        include_str!("../../../../parity/tests/fixtures/highscore-regularization.tsv").lines();
    assert_eq!(
        expected.next(),
        Some("case\tvalid\tchanged\tagain\twhere12\twhere_win12\twhere_low\torder\tsuffix")
    );
    for (index, scores) in cases.iter_mut().enumerate() {
        let size = scores.len();
        let valid: String = scores
            .iter()
            .map(|score| {
                if highscore_valid(Some(score)) {
                    '1'
                } else {
                    '0'
                }
            })
            .collect();
        let changed = i32::from(highscore_regularize(scores, size));
        let again = i32::from(highscore_regularize(scores, size));
        let field = |i| -> String {
            scores
                .iter()
                .map(|score| match score.who.0[i] {
                    0 => '-',
                    byte => char::from(byte),
                })
                .collect()
        };
        let line = format!(
            "{index}\t{valid}\t{changed}\t{again}\t{}\t{}\t{}\t{}\t{}",
            highscore_where(Some(&near), scores, size),
            highscore_where(Some(&winner), scores, size),
            highscore_where(Some(&low), scores, size),
            field(0),
            field(5)
        );
        assert_eq!(Some(line.as_str()), expected.next());
    }
    assert_eq!(expected.next(), None);
}
