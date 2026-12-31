use std::ffi::{CStr, CString};
use std::sync::Mutex;

use angband::base::util::{Log, Quit};
use angband::game::event::event_add_handler;
use angband::game::save::load::rd_object_memory;
const PN_IGNORE: u32 = 0x0000_0002;

const IGNORE_IF_AWARE: u8 = 0x01;
const IGNORE_IF_UNAWARE: u8 = 0x02;
use angband::obj::types::{ObjectKind, ELEM_MAX, OBJ_MOD_MAX, OF_SIZE};
use angband::player::types::Player;
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::HostDataId;
use angband::types::savefile::{ObjectMemoryWidths, SaveCodecState, SaveReader};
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
        object_memory: ObjectMemoryWidths {
            flag_bytes: 91,
            modifiers: 92,
            elements: 93,
            brands: 94,
            slays: 95,
            curses: 96,
        },
        ..SaveReader::default()
    }
}

fn make_data() -> GameData {
    let mut data = GameData::default();
    data.constants.k_max = 3;
    data.constants.brand_max = 2;
    data.constants.slay_max = 3;
    data.constants.curse_max = 4;
    data.object_kinds.records = vec![
        ObjectKind {
            aware: true,
            tried: true,
            everseen: false,
            ignore: 0x80,
            ..ObjectKind::default()
        },
        ObjectKind {
            aware: false,
            tried: false,
            everseen: true,
            ignore: 0x40 | IGNORE_IF_AWARE,
            ..ObjectKind::default()
        },
        ObjectKind {
            aware: true,
            tried: false,
            everseen: true,
            ignore: 0x20 | IGNORE_IF_UNAWARE,
            ..ObjectKind::default()
        },
    ];
    data
}

fn expected_checksum(bytes: &[u8], count: usize) -> u32 {
    bytes[..count]
        .iter()
        .fold(0u32, |acc, &b| acc.wrapping_add(u32::from(b)))
}

#[test]
fn rd_object_memory_covers_limits_truncations_and_kind_state() {
    let mut events = EventBus::default();
    event_add_handler(
        &mut events,
        GameEventType::EVENT_INITSTATUS,
        observe_note,
        None,
    );

    let full_bytes = vec![
        3,
        0,
        OF_SIZE as u8,
        OBJ_MOD_MAX as u8,
        ELEM_MAX as u8,
        2,
        3,
        4,
        0x15, // aware, ignore_when_aware, ignore_when_unaware
        0x0a, // tried, everseen
        0x00, // clears aware/tried/everseen, preserves existing ignore bits
        0xee, // trailing byte must stay unread
    ];

    // 1. All 11 truncated prefixes of the full block return Err(Quit) and retain widths already read.
    for prefix_len in 0..11 {
        LOADING_NOTES.lock().unwrap().clear();
        let mut data = make_data();
        let mut player = Player::default();
        player.upkeep.notice = 0x1000;
        let mut reader = make_reader(full_bytes[..prefix_len].to_vec());
        let mut log = TestLog::default();

        let result = rd_object_memory(&mut data, &mut player, &mut events, &mut reader, &mut log);
        assert!(
            matches!(result, Err(Quit::Fatal(_))),
            "prefix_len={prefix_len}"
        );
        assert!(LOADING_NOTES.lock().unwrap().is_empty());
        assert_eq!(
            player.upkeep.notice,
            if prefix_len >= 9 {
                0x1000 | PN_IGNORE
            } else {
                0x1000
            }
        );
        if prefix_len >= 3 {
            assert_eq!(reader.object_memory.flag_bytes, OF_SIZE as u8);
        } else {
            assert_eq!(reader.object_memory.flag_bytes, 91);
        }
        if prefix_len >= 4 {
            assert_eq!(reader.object_memory.modifiers, OBJ_MOD_MAX as u8);
        } else {
            assert_eq!(reader.object_memory.modifiers, 92);
        }
        if prefix_len >= 5 {
            assert_eq!(reader.object_memory.elements, ELEM_MAX as u8);
        } else {
            assert_eq!(reader.object_memory.elements, 93);
        }
        if prefix_len >= 6 {
            assert_eq!(reader.object_memory.brands, 2);
        } else {
            assert_eq!(reader.object_memory.brands, 94);
        }
        if prefix_len >= 7 {
            assert_eq!(reader.object_memory.slays, 3);
        } else {
            assert_eq!(reader.object_memory.slays, 95);
        }
        if prefix_len >= 8 {
            assert_eq!(reader.object_memory.curses, 4);
        } else {
            assert_eq!(reader.object_memory.curses, 96);
        }
    }

    // 2. Full block with trailing byte.
    LOADING_NOTES.lock().unwrap().clear();
    let mut data = make_data();
    let mut player = Player::default();
    player.upkeep.notice = 0x2000;
    let mut reader = make_reader(full_bytes.clone());
    let mut log = TestLog::default();
    assert_eq!(
        rd_object_memory(&mut data, &mut player, &mut events, &mut reader, &mut log),
        Ok(true)
    );
    assert_eq!(reader.codec.buffer_pos, 11);
    assert_eq!(
        reader.codec.buffer_check,
        expected_checksum(&full_bytes, 11)
    );
    assert_eq!(
        reader.object_memory,
        ObjectMemoryWidths {
            flag_bytes: OF_SIZE as u8,
            modifiers: OBJ_MOD_MAX as u8,
            elements: ELEM_MAX as u8,
            brands: 2,
            slays: 3,
            curses: 4,
        }
    );
    assert_eq!(player.upkeep.notice, 0x2000 | PN_IGNORE);
    assert!(data.object_kinds.records[0].aware);
    assert!(!data.object_kinds.records[0].tried);
    assert!(!data.object_kinds.records[0].everseen);
    assert_eq!(
        data.object_kinds.records[0].ignore,
        0x80 | IGNORE_IF_AWARE | IGNORE_IF_UNAWARE
    );
    assert!(!data.object_kinds.records[1].aware);
    assert!(data.object_kinds.records[1].tried);
    assert!(data.object_kinds.records[1].everseen);
    assert_eq!(data.object_kinds.records[1].ignore, 0x40 | IGNORE_IF_AWARE);
    assert!(!data.object_kinds.records[2].aware);
    assert!(!data.object_kinds.records[2].tried);
    assert!(!data.object_kinds.records[2].everseen);
    assert_eq!(
        data.object_kinds.records[2].ignore,
        0x20 | IGNORE_IF_UNAWARE
    );

    // 3. Empty list.
    LOADING_NOTES.lock().unwrap().clear();
    let mut data = make_data();
    let mut player = Player::default();
    player.upkeep.notice = 0x4000;
    let empty_bytes = vec![0, 0, 1, 1, 1, 1, 1, 1];
    let mut reader = make_reader(empty_bytes.clone());
    let mut log = TestLog::default();
    assert_eq!(
        rd_object_memory(&mut data, &mut player, &mut events, &mut reader, &mut log),
        Ok(true)
    );
    assert_eq!(reader.codec.buffer_pos, 8);
    assert_eq!(
        reader.codec.buffer_check,
        expected_checksum(&empty_bytes, 8)
    );
    assert_eq!(player.upkeep.notice, 0x4000);
    assert!(data.object_kinds.records[0].aware);

    // 4. Partial list leaves trailing kinds untouched.
    LOADING_NOTES.lock().unwrap().clear();
    let mut data = make_data();
    let mut player = Player::default();
    let partial_bytes = vec![1, 0, 0, 0, 0, 0, 0, 0, 0x09]; // aware + everseen
    let mut reader = make_reader(partial_bytes);
    let mut log = TestLog::default();
    assert_eq!(
        rd_object_memory(&mut data, &mut player, &mut events, &mut reader, &mut log),
        Ok(true)
    );
    assert!(data.object_kinds.records[0].aware);
    assert!(!data.object_kinds.records[0].tried);
    assert!(data.object_kinds.records[0].everseen);
    assert_eq!(data.object_kinds.records[0].ignore, 0x80);
    assert!(data.object_kinds.records[1].everseen);
    assert!(data.object_kinds.records[2].aware);
    assert_eq!(player.upkeep.notice, 0);

    // 5. Each of the 7 limit rejections emits the exact C notice and retains widths already read.
    let limit_cases = [
        (
            vec![4, 0],
            "Too many (4) object kinds!",
            91,
            92,
            93,
            94,
            95,
            96,
        ),
        (
            vec![0, 0, OF_SIZE as u8 + 1],
            &format!("Too many ({}) object flags!", OF_SIZE + 1),
            OF_SIZE as u8 + 1,
            92,
            93,
            94,
            95,
            96,
        ),
        (
            vec![0, 0, 1, OBJ_MOD_MAX as u8 + 1],
            &format!("Too many ({}) object modifiers allowed!", OBJ_MOD_MAX + 1),
            1,
            OBJ_MOD_MAX as u8 + 1,
            93,
            94,
            95,
            96,
        ),
        (
            vec![0, 0, 1, 2, ELEM_MAX as u8 + 1],
            &format!("Too many ({}) elements allowed!", ELEM_MAX + 1),
            1,
            2,
            ELEM_MAX as u8 + 1,
            94,
            95,
            96,
        ),
        (
            vec![0, 0, 1, 2, 3, 3],
            "Too many (3) brands allowed!",
            1,
            2,
            3,
            3,
            95,
            96,
        ),
        (
            vec![0, 0, 1, 2, 3, 2, 4],
            "Too many (4) slays allowed!",
            1,
            2,
            3,
            2,
            4,
            96,
        ),
        (
            vec![0, 0, 1, 2, 3, 2, 3, 5],
            "Too many (5) curses allowed!",
            1,
            2,
            3,
            2,
            3,
            5,
        ),
    ];

    for (bytes, expected_msg, fb, mo, el, br, sl, cu) in limit_cases {
        LOADING_NOTES.lock().unwrap().clear();
        let mut data = make_data();
        let mut player = Player::default();
        let mut reader = make_reader(bytes);
        let mut log = TestLog::default();
        assert_eq!(
            rd_object_memory(&mut data, &mut player, &mut events, &mut reader, &mut log),
            Ok(false),
            "expected rejection for {expected_msg}"
        );
        assert_eq!(
            *LOADING_NOTES.lock().unwrap(),
            vec![(1, expected_msg.to_owned())]
        );
        assert_eq!(
            reader.object_memory,
            ObjectMemoryWidths {
                flag_bytes: fb,
                modifiers: mo,
                elements: el,
                brands: br,
                slays: sl,
                curses: cu,
            }
        );
    }
}
