//! Synthetic artifact discovery and reveal cases shared with the pinned C fixture.

use std::ffi::{CStr, CString};

use angband::base::bitflag::flag_on;
use angband::base::rand::randcalc;
use angband::game::message::{messages_init, messages_num};
use angband::list::history_types::{
    HIST_ARTIFACT_KNOWN, HIST_ARTIFACT_LOST, HIST_ARTIFACT_UNKNOWN, HIST_USER_INPUT,
};
use angband::list::tvals::TV_LIGHT;
use angband::obj::types::{
    Artifact, ArtifactId, Curse, Object, ObjectBase, ObjectBaseId, ObjectKind,
};
use angband::player::history::{history_add_full, history_find_artifact};
use angband::player::types::{HistoryInfo, Player, HIST_SIZE};
use angband::types::misc::{Aspect, Bitflag, ObjectId, RandomValue};
use angband::types::state::{EventBus, GameData, GameState, Messages, Rng};

const CURSED: ArtifactId = ArtifactId(1);
const LONG_NAME: ArtifactId = ArtifactId(2);
const WIDE_INDEX: ArtifactId = ArtifactId(263);

fn flags(indices: &[i32]) -> [Bitflag; HIST_SIZE] {
    let mut flags = [0; HIST_SIZE];
    for &flag in indices {
        flag_on(&mut flags, HIST_SIZE, flag);
    }
    flags
}

fn text(entry: &HistoryInfo) -> &[u8] {
    CStr::from_bytes_until_nul(&entry.event.0)
        .unwrap()
        .to_bytes()
}

fn assert_entry(
    entry: &HistoryInfo,
    metadata: (u8, i16, i16, i32),
    expected_flags: &[i32],
    expected_text: &[u8],
) {
    assert_eq!((entry.a_idx, entry.dlev, entry.clev, entry.turn), metadata);
    assert_eq!(entry.r#type, flags(expected_flags));
    assert_eq!(text(entry), expected_text);
}

struct Fixture {
    data: GameData,
    state: GameState,
    rng: Rng,
    messages: Messages,
    events: EventBus,
    player: Player,
}

impl Fixture {
    fn new() -> Self {
        let mut data = GameData::default();
        data.object_bases.push(ObjectBase::default());
        data.object_kinds.records = vec![
            ObjectKind::default(),
            ObjectKind {
                kidx: 1,
                tval: TV_LIGHT,
                sval: 1,
                base: Some(ObjectBaseId(0)),
                name: Some(c"& Test frame~".into()),
                aware: true,
                curses: vec![0, 7],
                ..ObjectKind::default()
            },
            ObjectKind {
                kidx: 2,
                tval: TV_LIGHT,
                sval: 2,
                base: Some(ObjectBaseId(0)),
                name: Some(c"& Test frame~".into()),
                aware: true,
                ..ObjectKind::default()
            },
        ];
        data.curses.records = vec![
            Curse::default(),
            Curse {
                obj: Some(ObjectId(0)),
                ..Curse::default()
            },
        ];
        data.curses.objects.push(Object {
            time: RandomValue {
                base: 20,
                dice: 1,
                sides: 4,
                m_bonus: 0,
            },
            ..Object::default()
        });
        let mut long_name = vec![b'q'; 57];
        long_name.extend_from_slice(b"\xc3\xa9 followed by more synthetic text");
        data.artifacts
            .records
            .resize_with(WIDE_INDEX.0 as usize + 1, Artifact::default);
        for (id, name, sval, curses) in [
            (CURSED, c"Cobalt One".into(), 1, vec![0, 9]),
            (LONG_NAME, CString::new(long_name).unwrap(), 2, Vec::new()),
            (WIDE_INDEX, c"Far index".into(), 2, Vec::new()),
        ] {
            data.artifacts.records[id.0 as usize] = Artifact {
                aidx: id.0,
                name: Some(name),
                tval: TV_LIGHT,
                sval,
                curses,
                ..Artifact::default()
            };
        }
        let mut messages = Messages::default();
        messages_init(&mut messages);
        Self {
            data,
            state: GameState::default(),
            rng: Rng::default(),
            messages,
            events: EventBus::default(),
            player: Player {
                depth: -7,
                lev: 33,
                total_energy: 1_299,
                ..Player::default()
            },
        }
    }

    fn find(&mut self, seed: u32, artifact: ArtifactId) {
        self.rng.rand_value = seed;
        history_find_artifact(
            &mut self.data,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            &self.state,
            &mut self.player,
            artifact,
        );
        assert_eq!(messages_num(&self.messages), 0);
        assert!(!self.data.object_kinds.records[1].everseen);
        assert!(!self.data.object_kinds.records[2].everseen);
    }

    fn report(&self, case: &str, index: usize) {
        let entry = &self.player.hist.entries[index];
        print!(
            "artifact-discovery-history {case} {} {index} {} {} {} {} {} ",
            self.player.hist.next,
            entry.a_idx,
            entry.dlev,
            entry.clev,
            entry.turn,
            self.rng.rand_value
        );
        for byte in entry.r#type {
            print!("{byte:02x}");
        }
        print!(" ");
        for byte in text(entry) {
            print!("{byte:02x}");
        }
        println!();
    }
}

#[test]
fn discovery_appends_once_and_reveals_latest_matching_entries() {
    let mut fixture = Fixture::new();
    const CURSED_SEED: u32 = 7_693;
    fixture.find(CURSED_SEED, CURSED);
    fixture.report("new-cursed", 0);
    let mut expected_rng = Rng::default();
    expected_rng.rand_value = CURSED_SEED;
    // Both the kind and artifact roll a curse timeout during materialization.
    let curse_time = fixture.data.curses.objects[0].time;
    randcalc(&mut expected_rng, curse_time, 0, Aspect::RANDOMISE);
    randcalc(&mut expected_rng, curse_time, 0, Aspect::RANDOMISE);
    assert_ne!(expected_rng.rand_value, CURSED_SEED);
    assert_eq!(fixture.rng, expected_rng);
    assert_eq!(fixture.player.hist.next, 1);
    assert_entry(
        &fixture.player.hist.entries[0],
        (1, -7, 33, 12),
        &[HIST_ARTIFACT_KNOWN],
        b"Found the Test frame Cobalt One",
    );

    fixture.player.depth = 28;
    fixture.player.lev = 43;
    fixture.player.total_energy = 2_578;
    fixture.find(21, CURSED);
    fixture.report("already-visible", 0);
    assert_eq!(fixture.player.hist.next, 1);
    assert_eq!(fixture.rng.rand_value, 21);
    assert_entry(
        &fixture.player.hist.entries[0],
        (1, -7, 33, 12),
        &[HIST_ARTIFACT_KNOWN],
        b"Found the Test frame Cobalt One",
    );

    for (id, depth, level, turn, prior_flags, description) in [
        (
            1,
            10,
            12,
            31,
            &[HIST_ARTIFACT_UNKNOWN][..],
            c"earlier match",
        ),
        (
            1,
            14,
            18,
            54,
            &[HIST_ARTIFACT_UNKNOWN, HIST_ARTIFACT_LOST, HIST_USER_INPUT][..],
            c"latest match",
        ),
        (
            7,
            21,
            22,
            87,
            &[HIST_ARTIFACT_UNKNOWN][..],
            c"unrelated entry",
        ),
    ] {
        assert!(history_add_full(
            Some(&mut fixture.player),
            &mut flags(prior_flags),
            id,
            depth,
            level,
            turn,
            Some(description)
        ));
    }
    fixture.find(32, CURSED);
    fixture.report("older-duplicate", 1);
    fixture.report("revealed-duplicate", 2);
    fixture.report("unrelated", 3);
    assert_eq!(fixture.player.hist.next, 4);
    assert_eq!(fixture.rng.rand_value, 32);
    assert_entry(
        &fixture.player.hist.entries[1],
        (1, 10, 12, 31),
        &[HIST_ARTIFACT_UNKNOWN],
        b"earlier match",
    );
    assert_entry(
        &fixture.player.hist.entries[2],
        (1, 14, 18, 54),
        &[HIST_ARTIFACT_KNOWN, HIST_ARTIFACT_LOST, HIST_USER_INPUT],
        b"latest match",
    );
    assert_entry(
        &fixture.player.hist.entries[3],
        (7, 21, 22, 87),
        &[HIST_ARTIFACT_UNKNOWN],
        b"unrelated entry",
    );

    fixture.find(43, LONG_NAME);
    fixture.report("bounded-bytes", 4);
    assert_eq!(fixture.player.hist.next, 5);
    assert_eq!(fixture.rng.rand_value, 43);
    let mut expected = b"Found the Test frame ".to_vec();
    expected.extend_from_slice(&[b'q'; 57]);
    expected.push(0xc3);
    assert_eq!(expected.len(), 79);
    assert_entry(
        &fixture.player.hist.entries[4],
        (2, 28, 43, 25),
        &[HIST_ARTIFACT_KNOWN],
        &expected,
    );
    assert_eq!(fixture.player.hist.entries[4].event.0[79], 0);

    fixture.find(54, WIDE_INDEX);
    fixture.report("wide-index", 5);
    fixture.report("low-index-unchanged", 3);
    assert_eq!(fixture.player.hist.next, 6);
    assert_eq!(fixture.rng.rand_value, 54);
    assert_entry(
        &fixture.player.hist.entries[5],
        (7, 28, 43, 25),
        &[HIST_ARTIFACT_KNOWN],
        b"Found the Test frame Far index",
    );
    assert_entry(
        &fixture.player.hist.entries[3],
        (7, 21, 22, 87),
        &[HIST_ARTIFACT_UNKNOWN],
        b"unrelated entry",
    );
}
