use std::ffi::CString;
use std::fs;

use angband::game::paths::Paths;
use angband::game::score::{highscore_add, highscore_read};
use angband::types::misc::StrBuf;
use angband::types::score::{HighScore, WINNING_HOW};

mod common;

fn field<const N: usize>(value: &[u8]) -> StrBuf<N> {
    let mut field = StrBuf::default();
    field.0[..value.len()].copy_from_slice(value);
    field
}

fn score(name: u8, points: &[u8], winner: bool) -> HighScore {
    HighScore {
        what: field(b"4.2"),
        pts: field(points),
        gold: field(b"12"),
        turns: field(b"345"),
        day: field(b"20261229"),
        who: field(&[name]),
        uid: field(b"67"),
        p_r: field(b"1"),
        p_c: field(b"2"),
        cur_lev: field(b"3"),
        cur_dun: field(b"4"),
        max_lev: field(b"5"),
        max_dun: field(b"6"),
        how: field(if winner {
            WINNING_HOW.as_bytes()
        } else {
            b"test"
        }),
    }
}

fn bytes(record: &HighScore) -> impl Iterator<Item = u8> + '_ {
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

fn unhex(data: &str) -> Vec<u8> {
    let (pairs, remainder) = data.as_bytes().as_chunks::<2>();
    assert!(remainder.is_empty());
    pairs
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn highscore_file_reads_and_insertions_match_pinned_c() {
    let directory = common::TempDir::new("score-table");
    let filename = directory.path().join("scores.raw");
    let paths = Paths {
        scores: CString::new(directory.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let rows = include_str!("fixtures/score-table.tsv").lines().skip(1);
    assert_eq!(rows.clone().count(), 13);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [operation, case, capacity, expected_result, input, expected_output] =
            fields.as_slice()
        else {
            panic!("invalid score table fixture row");
        };
        let capacity = capacity.parse().unwrap();
        let sentinel = score(b'S', b"99", false);
        let (result, table) = if *operation == "read" {
            if *input == "-" {
                assert!(!filename.exists());
            } else {
                fs::write(&filename, unhex(input)).unwrap();
            }
            let mut table = [sentinel; 5];
            (highscore_read(&paths, &mut table, capacity), table)
        } else {
            assert_eq!(*operation, "add");
            let mut table = [
                score(b'A', b"40", true),
                score(b'B', b"30", false),
                score(b'C', b"10", false),
                HighScore::default(),
                sentinel,
            ];
            let (points, winner): (&[u8], _) = match *case {
                "0" => (b"30", false),
                "1" => (b"3", true),
                "2" => (b"1", false),
                "3" | "4" => (b"2", false),
                _ => panic!("unknown insertion case {case}"),
            };
            let entry = score(b'X', points, winner);
            (highscore_add(Some(&entry), &mut table, capacity), table)
        };
        assert_eq!(
            result,
            expected_result.parse::<usize>().unwrap(),
            "{operation} {case}"
        );
        let expected = unhex(expected_output);
        if capacity == 0 {
            // T6.111 follows the regularizer's zero-record contract. At the
            // pin, the C cleanup clears slot zero even when capacity is zero.
            let first = bytes(&sentinel).count();
            assert!(expected[..first].iter().all(|&byte| byte == 0));
            assert_eq!(table, [sentinel; 5]);
            assert!(table[1..]
                .iter()
                .flat_map(bytes)
                .eq(expected[first..].iter().copied()));
        } else {
            assert!(
                table.iter().flat_map(bytes).eq(expected),
                "{operation} {case}"
            );
        }
    }
}
