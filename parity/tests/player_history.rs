use std::collections::BTreeSet;
use std::ffi::{CStr, CString};

use angband::base::bitflag::{flag_has, flag_on};
use angband::base::rand::rand_state_init;
use angband::base::util::my_strcpy;
use angband::data::gamedata::GameSeeds;
use angband::data::history::HistoryTable;
use angband::list::history_types::{
    HIST_ARTIFACT_KNOWN, HIST_ARTIFACT_LOST, HIST_ARTIFACT_UNKNOWN, HIST_GENERIC, HIST_USER_INPUT,
};
use angband::obj::types::ArtifactId;
use angband::player::birth::get_history;
use angband::player::history::{
    expand_history_note, history_add, history_add_full, history_clear, history_entries,
    history_expand_user_input, history_find_artifact, history_get_list, history_is_artifact_known,
    history_lose_artifact, history_unmask_unknown,
};
use angband::player::types::{
    HistoryChart, HistoryChartId, HistoryEntry, HistoryEntryId, Player, HIST_SIZE,
};
use angband::types::state::{EventBus, GameData, GameState, Messages, Paths, Rng};

mod common;
use common::{repository_root, TempDir};

#[test]
fn the_pinned_history_suite_follows_ordered_branches() {
    // src/tests/player/history.c:26-80.
    let mut histories = HistoryTable {
        charts: [0, 2, 4]
            .into_iter()
            .map(|index| HistoryChart {
                entries: Some(HistoryEntryId(index)),
                ..HistoryChart::default()
            })
            .collect(),
        ..HistoryTable::default()
    };
    histories.entries = [
        (c"A0", Some(1)),
        (c"A1", Some(2)),
        (c"B0", Some(2)),
        (c"B1", None),
        (c"C0", None),
        (c"C1", None),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (text, successor))| HistoryEntry {
        next: (index % 2 == 0).then_some(HistoryEntryId(index + 1)),
        succ: successor.map(HistoryChartId),
        roll: if index % 2 == 0 { 50 } else { 100 },
        text: Some(text.to_owned()),
        ..HistoryEntry::default()
    })
    .collect();
    let mut rng = Rng::default();
    rand_state_init(&mut rng, 1);
    rng.rand_quick = false;
    let observed = (0..100)
        .map(|_| get_history(&histories, &mut rng, Some(HistoryChartId(0))).unwrap())
        .collect::<BTreeSet<_>>();
    let expected = ["A0B0C0", "A0B0C1", "A0B1", "A1C0", "A1C1"]
        .into_iter()
        .map(|text| std::ffi::CString::new(text).unwrap())
        .collect();
    assert_eq!(observed, expected);
}

#[test]
fn losing_an_artifact_changes_the_latest_record_and_retirement_reveals_it() {
    fn snapshot(p: &Player) -> Vec<[u8; 6]> {
        history_entries(p)
            .iter()
            .map(|entry| {
                let flag = |flag| u8::from(flag_has(&entry.r#type, HIST_SIZE, flag));
                [
                    entry.a_idx,
                    flag(HIST_ARTIFACT_UNKNOWN),
                    flag(HIST_ARTIFACT_KNOWN),
                    flag(HIST_ARTIFACT_LOST),
                    flag(HIST_USER_INPUT),
                    u8::from(entry.event.0.starts_with(b"Missed ")),
                ]
            })
            .collect()
    }

    let data_dir = repository_root().join("engine/angband/lib/gamedata");
    let user = TempDir::new("m6-player-history");
    let paths = Paths {
        gamedata: CString::new(data_dir.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let item = data.artifacts.records[1].clone();
    let other = data.artifacts.records[2].clone();
    let mut p = Player {
        depth: 8,
        lev: 3,
        total_energy: 1249,
        ..Player::default()
    };
    let mut flags = [0; HIST_SIZE];
    flag_on(&mut flags, HIST_SIZE, HIST_ARTIFACT_KNOWN);
    history_add_full(Some(&mut p), &mut flags, 1, 1, 1, 10, Some(c"older"));
    flags.fill(0);
    flag_on(&mut flags, HIST_SIZE, HIST_ARTIFACT_UNKNOWN);
    flag_on(&mut flags, HIST_SIZE, HIST_USER_INPUT);
    history_add_full(Some(&mut p), &mut flags, 1, 2, 2, 20, Some(c"later"));
    history_add(Some(&mut p), Some(c"generic"), HIST_GENERIC);

    let older = [1, 0, 1, 0, 0, 0];
    let generic = [0, 0, 0, 0, 0, 0];
    assert_eq!(snapshot(&p), [older, [1, 1, 0, 0, 1, 0], generic]);
    assert!(history_is_artifact_known(Some(&mut p), Some(&item)));
    assert!(!history_is_artifact_known(Some(&mut p), Some(&other)));

    let mut rng = Rng::default();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    for artifact in [&item, &other] {
        history_lose_artifact(
            &mut data,
            &mut rng,
            &mut messages,
            &mut events,
            &mut state,
            Some(&mut p),
            Some(artifact),
        );
    }
    let lost = [2, 1, 0, 1, 0, 1];
    let revealed = [1, 0, 1, 1, 1, 0];
    assert_eq!(snapshot(&p), [older, [1, 1, 0, 1, 1, 0], generic, lost]);
    let recorded = &history_entries(&p)[3];
    assert_eq!((recorded.dlev, recorded.clev, recorded.turn), (8, 3, 12));

    history_find_artifact(
        &mut data,
        &mut rng,
        &mut messages,
        &mut events,
        &state,
        &mut p,
        ArtifactId(item.aidx),
    );
    assert_eq!(snapshot(&p), [older, revealed, generic, lost]);

    history_unmask_unknown(Some(&mut p));
    assert_eq!(snapshot(&p), [older, revealed, generic, [2, 0, 1, 1, 0, 1]]);
    assert!(history_is_artifact_known(Some(&mut p), Some(&other)));

    let mut list = Vec::new();
    assert_eq!(history_get_list(Some(&mut p), &mut list), 4);
    assert_eq!(list, history_entries(&p));
    history_clear(Some(&mut p));
    assert_eq!((p.hist.next, p.hist.length), (0, 0));
    assert_eq!(history_get_list(Some(&mut p), &mut list), 0);
    assert!(list.is_empty());
    assert!(!history_is_artifact_known(Some(&mut p), Some(&item)));
    history_add(Some(&mut p), Some(c"restarted"), HIST_GENERIC);
    assert_eq!(snapshot(&p), [generic]);
    assert_eq!(
        CStr::from_bytes_until_nul(&history_entries(&p)[0].event.0)
            .unwrap()
            .to_bytes(),
        b"restarted"
    );
}

#[test]
fn history_notes_match_the_pinned_prefixes_and_buffer_limits() {
    let mut p = Player::default();
    let capacity = p.full_name.0.len();
    my_strcpy(&mut p.full_name.0, c"Tester", capacity);
    let mut state = GameState::default();
    let mut buf = [0; 128];
    for (note, prefix, expected) in [
        (c"hello", true, c"-- Note: hello"),
        (c"/say eep", false, c"Tester says: \"eep\""),
        (c"/me points", true, c"-- Tester points"),
        (c"/memo", false, c"Testermo"),
        (c"/say", true, c"-- Note: /say"),
        (c"", false, c"Note: "),
    ] {
        let capacity = buf.len();
        assert_eq!(
            history_expand_user_input(
                &mut state,
                Some(note),
                Some(&p),
                Some(&mut buf),
                capacity,
                prefix
            ),
            Some(expected)
        );
        assert_eq!(expand_history_note(note, &p, prefix).as_c_str(), expected);
    }
    assert_eq!(
        history_expand_user_input(
            &mut state,
            Some(c"/say eep"),
            Some(&p),
            Some(&mut buf),
            9,
            true
        ),
        Some(c"-- Teste")
    );
    let long_note = CString::new([b'x'; 200]).unwrap();
    let expanded = expand_history_note(&long_note, &p, true);
    assert_eq!(expanded.to_bytes().len(), 117);
    assert!(expanded.to_bytes().starts_with(b"-- Note: "));
}
