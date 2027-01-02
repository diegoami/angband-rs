//! The seven pinned monster/desc cases with synthetic names and unchanged buffer sizes.

use std::ffi::CString;

use angband::base::bitflag::flag_on;
use angband::list::mon_race_flags::{RF_FEMALE, RF_MALE, RF_NAME_COMMA, RF_UNIQUE};
use angband::list::mon_temp_flags::MFLAG_VISIBLE;
use angband::mon::desc::{get_mon_name, monster_desc, plural_aux};
use angband::mon::types::{Monster, MonsterRace, MFLAG_SIZE, RF_SIZE};
use angband::types::misc::MonsterRaceId;
use angband_parity::reference::read_text;

mod common;

fn populated_buffer(capacity: usize) -> Vec<u8> {
    [0xde, 0xad, 0xbe, 0xef]
        .into_iter()
        .cycle()
        .take(capacity)
        .collect()
}

fn write_output(buffer: &mut [u8], text: &str) {
    buffer[..text.len()].copy_from_slice(text.as_bytes());
    buffer[text.len()] = 0;
}

fn replay(case: &str, expected_count: usize) {
    let fixture =
        common::repository_root().join("parity/tests/fixtures/monster-description-replay.tsv.xz");
    let data = read_text(&fixture).expect("read the captured monster description fixture");
    let mut matched = 0;
    for (index, row) in data.lines().skip(1).enumerate() {
        let fields: Vec<_> = row.split('\t').collect();
        let [suite_case, operation, capacity, max, argument, flags, visible, in_panel, name, plural, expected] =
            fields.as_slice()
        else {
            panic!("bad fixture row {}: {row}", index + 2);
        };
        if *suite_case != case {
            continue;
        }
        matched += 1;
        let capacity: usize = capacity.parse().unwrap();
        let max: usize = max.parse().unwrap();
        let argument: i32 = argument.parse().unwrap();
        let flags: u8 = flags.parse().unwrap();
        let mut buffer = populated_buffer(capacity);

        if *operation == "plural" {
            write_output(&mut buffer, name);
            plural_aux(&mut buffer, max);
        } else {
            let mut race = MonsterRace {
                name: Some(CString::new(*name).unwrap()),
                plural: (!plural.is_empty()).then(|| CString::new(*plural).unwrap()),
                ..Default::default()
            };
            for (shift, flag) in [RF_UNIQUE, RF_MALE, RF_FEMALE, RF_NAME_COMMA]
                .into_iter()
                .enumerate()
            {
                if flags & (1 << shift) != 0 {
                    flag_on(&mut race.flags, RF_SIZE, flag);
                }
            }
            match *operation {
                "name" => get_mon_name(&mut buffer, max, Some(&race), argument),
                "description" => {
                    let mut monster = Monster {
                        race: Some(MonsterRaceId(0)),
                        ..Default::default()
                    };
                    if *visible == "1" {
                        flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
                    }
                    monster_desc(
                        &[race],
                        *in_panel == "1",
                        &mut buffer,
                        max,
                        Some(&monster),
                        argument,
                    );
                }
                _ => panic!("unknown fixture operation {operation}"),
            }
        }

        let mut expected_buffer = populated_buffer(capacity);
        write_output(&mut expected_buffer, expected);
        assert_eq!(buffer, expected_buffer, "fixture row {}: {row}", index + 2);
    }
    assert_eq!(matched, expected_count, "{case}");
}

#[test]
fn plural_suffixes() {
    replay("test_plural_aux_0", 4);
}

#[test]
fn counted_nonunique_names() {
    replay("test_get_mon_name_nonunique_0", 9);
}

#[test]
fn counted_unique_names() {
    replay("test_get_mon_name_unique_0", 3);
}

#[test]
fn hidden_definite_descriptions() {
    replay("test_monster_desc_hidden_def_0", 192);
}

#[test]
fn hidden_indefinite_descriptions() {
    replay("test_monster_desc_hidden_indef_0", 240);
}

#[test]
fn visible_definite_descriptions() {
    replay("test_monster_desc_seen_def_0", 224);
}

#[test]
fn visible_indefinite_descriptions() {
    replay("test_monster_desc_seen_indef_0", 256);
}
