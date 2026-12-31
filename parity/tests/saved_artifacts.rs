use std::ffi::{CStr, CString};
use std::sync::Mutex;

use angband::base::util::{Log, Quit};
use angband::game::event::event_add_handler;
use angband::game::save::load::rd_artifacts;
use angband::obj::types::ArtifactUpkeep;
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::HostDataId;
use angband::types::savefile::{SaveCodecState, SaveReader};
use angband::types::state::{EventBus, GameData};

static LOADING_NOTES: Mutex<Vec<(i32, String)>> = Mutex::new(Vec::new());

#[derive(Default)]
struct TestLog(Option<CString>);

impl Log for TestLog {
    fn plog_aux(&mut self, _: &CStr) -> bool {
        true
    }

    fn quit_aux(&mut self, message: Option<&CStr>) {
        self.0 = message.map(CStr::to_owned);
    }
}

fn observe_note(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    assert_eq!(event, GameEventType::EVENT_INITSTATUS);
    let Some(GameEventData::Message(message)) = data else {
        panic!("expected a loading message");
    };
    LOADING_NOTES.lock().unwrap().push((
        message.r#type,
        message
            .msg
            .as_deref()
            .expect("loading note text")
            .to_owned(),
    ));
}

fn make_reader(bytes: Vec<u8>) -> SaveReader {
    SaveReader {
        codec: SaveCodecState {
            buffer: bytes,
            buffer_pos: 0,
            buffer_check: 0,
        },
        ..SaveReader::default()
    }
}

fn make_upkeep() -> Vec<ArtifactUpkeep> {
    vec![
        ArtifactUpkeep {
            aidx: 10,
            created: true,
            seen: true,
            everseen: true,
        },
        ArtifactUpkeep {
            aidx: 20,
            created: false,
            seen: true,
            everseen: false,
        },
        ArtifactUpkeep {
            aidx: 30,
            created: true,
            seen: false,
            everseen: true,
        },
    ]
}

fn expected_checksum(bytes: &[u8], count: usize) -> u32 {
    bytes[..count]
        .iter()
        .fold(0u32, |acc, &b| acc.wrapping_add(u32::from(b)))
}

#[test]
fn rd_artifacts_covers_limits_truncations_nonzero_flags_and_reserved_bytes() {
    let mut events = EventBus::default();
    event_add_handler(
        &mut events,
        GameEventType::EVENT_INITSTATUS,
        observe_note,
        None,
    );

    let mut data = GameData::default();
    data.constants.a_max = 3;

    let full_bytes = vec![
        3, 0, // count = 3
        0, 2, 0x80, 0xfe, // entry 0: false, true, true, reserved
        7, 0, 1, 0x7f, // entry 1: true, false, true, reserved
        0, 0, 0, 0xff, // entry 2: false, false, false, reserved
        0xaa, // trailing byte must remain unread
    ];

    // 1. All 14 truncated prefixes return Err(Quit::Fatal(_)) and preserve partial overlay.
    for prefix_len in 0..14 {
        LOADING_NOTES.lock().unwrap().clear();
        let mut upkeep = make_upkeep();
        let mut reader = make_reader(full_bytes[..prefix_len].to_vec());
        let mut log = TestLog::default();

        let result = rd_artifacts(&data, &mut upkeep, &mut events, &mut reader, &mut log);
        assert!(
            matches!(result, Err(Quit::Fatal(_))),
            "prefix_len={prefix_len}"
        );
        assert!(LOADING_NOTES.lock().unwrap().is_empty());
        assert_eq!(upkeep[0].aidx, 10);
        assert_eq!(upkeep[1].aidx, 20);
        assert_eq!(upkeep[2].aidx, 30);

        if prefix_len >= 3 {
            assert!(!upkeep[0].created);
        } else {
            assert!(upkeep[0].created);
        }
        if prefix_len >= 4 {
            assert!(upkeep[0].seen);
        }
        assert!(upkeep[0].everseen);
        if prefix_len >= 7 {
            assert!(upkeep[1].created);
        } else {
            assert!(!upkeep[1].created);
        }
        if prefix_len >= 8 {
            assert!(!upkeep[1].seen);
        } else {
            assert!(upkeep[1].seen);
        }
        if prefix_len >= 9 {
            assert!(upkeep[1].everseen);
        } else {
            assert!(!upkeep[1].everseen);
        }
        if prefix_len >= 11 {
            assert!(!upkeep[2].created);
        } else {
            assert!(upkeep[2].created);
        }
    }

    // 2. Full block with trailing byte and nonzero flag values.
    LOADING_NOTES.lock().unwrap().clear();
    let mut upkeep = make_upkeep();
    let mut reader = make_reader(full_bytes.clone());
    let mut log = TestLog::default();
    assert_eq!(
        rd_artifacts(&data, &mut upkeep, &mut events, &mut reader, &mut log),
        Ok(true)
    );
    assert_eq!(reader.codec.buffer_pos, 14);
    assert_eq!(
        reader.codec.buffer_check,
        expected_checksum(&full_bytes, 14)
    );
    assert_eq!(
        upkeep,
        vec![
            ArtifactUpkeep {
                aidx: 10,
                created: false,
                seen: true,
                everseen: true,
            },
            ArtifactUpkeep {
                aidx: 20,
                created: true,
                seen: false,
                everseen: true,
            },
            ArtifactUpkeep {
                aidx: 30,
                created: false,
                seen: false,
                everseen: false,
            },
        ]
    );

    // 3. Empty block preserves all existing entries.
    LOADING_NOTES.lock().unwrap().clear();
    let mut upkeep = make_upkeep();
    let empty_bytes = vec![0, 0, 0xee];
    let mut reader = make_reader(empty_bytes.clone());
    let mut log = TestLog::default();
    assert_eq!(
        rd_artifacts(&data, &mut upkeep, &mut events, &mut reader, &mut log),
        Ok(true)
    );
    assert_eq!(reader.codec.buffer_pos, 2);
    assert_eq!(
        reader.codec.buffer_check,
        expected_checksum(&empty_bytes, 2)
    );
    assert_eq!(upkeep, make_upkeep());

    // 4. Oversized count rejects with exact C notice and leaves entries untouched.
    LOADING_NOTES.lock().unwrap().clear();
    let mut upkeep = make_upkeep();
    let oversized_bytes = vec![4, 0, 0, 0, 0, 0];
    let mut reader = make_reader(oversized_bytes.clone());
    let mut log = TestLog::default();
    assert_eq!(
        rd_artifacts(&data, &mut upkeep, &mut events, &mut reader, &mut log),
        Ok(false)
    );
    assert_eq!(reader.codec.buffer_pos, 2);
    assert_eq!(
        reader.codec.buffer_check,
        expected_checksum(&oversized_bytes, 2)
    );
    assert_eq!(
        *LOADING_NOTES.lock().unwrap(),
        vec![(1, "Too many (4) artifacts!".to_owned())]
    );
    assert_eq!(upkeep, make_upkeep());
}
