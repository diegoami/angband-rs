use std::ffi::{CStr, CString};
use std::sync::Mutex;

use angband::base::bitflag::flag_on;
use angband::base::util::{Log, Quit};
use angband::data::lore::LoreTable;
use angband::game::event::event_add_handler;
use angband::game::save::load::rd_monster_memory;
use angband::list::mon_race_flags::RF_UNIQUE;
use angband::mon::types::{MonsterLore, MonsterRace, MFLAG_SIZE, RF_SIZE};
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
        mflag_size: 99,
        ..SaveReader::default()
    }
}

fn make_world() -> (GameData, LoreTable) {
    let mut data = GameData::default();
    let mut unique = MonsterRace {
        ridx: 2,
        name: Some(CString::new("Smaug").unwrap()),
        max_num: 7,
        ..MonsterRace::default()
    };
    flag_on(&mut unique.flags, RF_SIZE, RF_UNIQUE);

    data.monsters.records = vec![
        MonsterRace {
            ridx: 0,
            max_num: 42,
            ..MonsterRace::default()
        },
        MonsterRace {
            ridx: 1,
            name: Some(CString::new("Kobold").unwrap()),
            max_num: 5,
            ..MonsterRace::default()
        },
        unique,
        MonsterRace {
            ridx: 3,
            name: Some(CString::new("Giant Kobold").unwrap()),
            max_num: 5,
            ..MonsterRace::default()
        },
    ];
    data.constants.r_max = 4;

    let lore = LoreTable {
        records: vec![
            MonsterLore::default(),
            MonsterLore {
                pkills: 9,
                thefts: 8,
                sights: 77,
                ..MonsterLore::default()
            },
            MonsterLore {
                pkills: 1,
                thefts: 2,
                sights: 88,
                ..MonsterLore::default()
            },
            MonsterLore {
                pkills: 3,
                thefts: 4,
                sights: 99,
                ..MonsterLore::default()
            },
        ],
        drops: Vec::new(),
        friends: Vec::new(),
        friends_bases: Vec::new(),
        mimics: Vec::new(),
    };
    (data, lore)
}

fn push_cstr(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(s.as_bytes());
    out.push(0);
}

#[test]
fn rd_monster_memory_covers_guards_lookups_uniques_and_unknown_name() {
    let mut events = EventBus::default();
    event_add_handler(
        &mut events,
        GameEventType::EVENT_INITSTATUS,
        observe_note,
        None,
    );

    // 1. Oversized mflag_size rejects with exact notice and retains mflag_size.
    LOADING_NOTES.lock().unwrap().clear();
    let (mut data, mut lore) = make_world();
    let mut reader = make_reader(vec![MFLAG_SIZE as u8 + 1]);
    let mut log = TestLog::default();
    assert_eq!(
        rd_monster_memory(&mut data, &mut lore, &mut events, &mut reader, &mut log),
        Ok(false)
    );
    assert_eq!(reader.mflag_size, MFLAG_SIZE as u8 + 1);
    assert_eq!(
        *LOADING_NOTES.lock().unwrap(),
        vec![(
            1,
            format!("Too many ({}) monster temporary flags!", MFLAG_SIZE + 1)
        )]
    );
    assert_eq!(data.monsters.records[1].max_num, 5);

    // 2. Empty list resets race caps (leaving index 0 untouched) and succeeds.
    LOADING_NOTES.lock().unwrap().clear();
    let (mut data, mut lore) = make_world();
    let mut bytes = vec![MFLAG_SIZE as u8];
    push_cstr(&mut bytes, "No more monsters");
    bytes.push(0xee); // trailing byte untouched
    let mut reader = make_reader(bytes);
    let mut log = TestLog::default();
    assert_eq!(
        rd_monster_memory(&mut data, &mut lore, &mut events, &mut reader, &mut log),
        Ok(true)
    );
    assert_eq!(reader.mflag_size, MFLAG_SIZE as u8);
    assert_eq!(data.monsters.records[0].max_num, 42);
    assert_eq!(data.monsters.records[1].max_num, 100);
    assert_eq!(data.monsters.records[2].max_num, 1);
    assert_eq!(data.monsters.records[3].max_num, 100);
    assert_eq!(reader.codec.buffer_pos, 18);

    // 3. Exact/substring lookup, duplicate unique keeps max_num=0, wider lore preserved.
    LOADING_NOTES.lock().unwrap().clear();
    let (mut data, mut lore) = make_world();
    let mut bytes = vec![MFLAG_SIZE as u8];
    push_cstr(&mut bytes, "Smaug");
    bytes.extend_from_slice(&[1, 0, 2, 0]);
    push_cstr(&mut bytes, "smaug");
    bytes.extend_from_slice(&[0, 0, 5, 0]); // nkill=0 must NOT revive max_num
    push_cstr(&mut bytes, "giant"); // substring -> Giant Kobold (ridx 3)
    bytes.extend_from_slice(&[12, 0, 3, 0]);
    push_cstr(&mut bytes, "No more monsters");
    let mut reader = make_reader(bytes);
    let mut log = TestLog::default();
    assert_eq!(
        rd_monster_memory(&mut data, &mut lore, &mut events, &mut reader, &mut log),
        Ok(true)
    );
    assert_eq!(data.monsters.records[2].max_num, 0);
    assert_eq!(lore.records[2].pkills, 0);
    assert_eq!(lore.records[2].thefts, 5);
    assert_eq!(lore.records[2].sights, 88);
    assert_eq!(lore.records[3].pkills, 12);
    assert_eq!(lore.records[3].thefts, 3);
    assert_eq!(lore.records[3].sights, 99);

    // 4. Unknown monster name reproduces C's loop reading u16 pairs until EOF.
    LOADING_NOTES.lock().unwrap().clear();
    let (mut data, mut lore) = make_world();
    let mut bytes = vec![MFLAG_SIZE as u8];
    push_cstr(&mut bytes, "Missing monster");
    bytes.extend_from_slice(&[1, 0, 2, 0, 3, 0, 4, 0]);
    let mut reader = make_reader(bytes);
    let mut log = TestLog::default();
    let result = rd_monster_memory(&mut data, &mut lore, &mut events, &mut reader, &mut log);
    assert!(matches!(result, Err(Quit::Fatal(_))));
    assert_eq!(reader.codec.buffer_pos, 25);
}
