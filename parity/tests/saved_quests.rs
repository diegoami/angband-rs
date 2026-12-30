use std::ffi::{CStr, CString};
use std::sync::Mutex;

use angband::base::util::{Log, Quit};
use angband::game::event::event_add_handler;
use angband::game::save::load::rd_quests;
use angband::list::message::MSG_BIRTH;
use angband::player::types::{Player, Quest};
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::{AngbandConstants, HostDataId, MonsterRaceId};
use angband::types::savefile::{SaveCodecState, SaveReader};
use angband::types::state::{EventBus, GameData};

static LOADING_NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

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
    assert_eq!(message.r#type, MSG_BIRTH);
    LOADING_NOTES.lock().unwrap().push(
        message
            .msg
            .as_deref()
            .expect("loading note text")
            .to_owned(),
    );
}

fn decode_quest(record: &str) -> Quest {
    let fields: Vec<_> = record.split(':').collect();
    let [name, level, progress, required, race] = fields.as_slice() else {
        panic!("invalid quest fixture record: {record}");
    };
    Quest {
        name: Some(CString::new(*name).unwrap()),
        level: level.parse().unwrap(),
        cur_num: progress.parse().unwrap(),
        max_num: required.parse().unwrap(),
        race: Some(MonsterRaceId(race.parse().unwrap())),
        ..Quest::default()
    }
}

#[test]
fn saved_quests_match_pinned_c_on_complete_and_short_blocks() {
    let definitions = ["Alpha:19:0:3:7", "Beta:48:0:6:19", "Gamma:99:0:11:41"].map(decode_quest);
    let previous = [
        "Old quest:150:20:3:7",
        "Beta:151:21:6:19",
        "Gamma:152:22:11:41",
    ]
    .map(decode_quest);
    let game_data = GameData {
        constants: AngbandConstants {
            quest_max: definitions.len() as u16,
            ..AngbandConstants::default()
        },
        quests: definitions.to_vec(),
        ..GameData::default()
    };
    let mut events = EventBus::default();
    event_add_handler(
        &mut events,
        GameEventType::EVENT_INITSTATUS,
        observe_note,
        None,
    );
    let mut rows = include_str!("fixtures/saved-quests.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("block\tcase\tinput\tresult\tposition\tchecksum\tstatus_notes\tstatus_text\tstate")
    );
    assert_eq!(rows.clone().count(), 17);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let ["quests", case, input, result, position, checksum, notes, text, state] =
            fields.as_slice()
        else {
            panic!("invalid saved quest fixture row: {row}");
        };
        let label = format!("{case} ({input})");
        let buffer: Vec<_> = (0..input.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&input[index..index + 2], 16).unwrap())
            .collect();
        let mut reader = SaveReader {
            codec: SaveCodecState {
                buffer: buffer.clone(),
                buffer_pos: 0,
                buffer_check: u32::MAX - 100,
            },
        };
        let mut player = Player {
            quests: previous.to_vec(),
            ..Player::default()
        };
        let mut log = TestLog::default();
        let observed = rd_quests(&game_data, &mut player, &mut events, &mut reader, &mut log);
        let broken = c"Broken savefile - probably from a development version";
        let expected = match *result {
            "ok" => Ok(true),
            "oversized" => Ok(false),
            "broken" => Err(Quit::Fatal(broken.to_owned())),
            _ => panic!("unknown save result: {result}"),
        };
        assert_eq!(observed, expected, "{label}");
        assert_eq!(
            log.0.as_deref(),
            expected.is_err().then_some(broken),
            "{label}"
        );
        assert_eq!(
            reader.codec.buffer_pos,
            position.parse::<u32>().unwrap(),
            "{label}"
        );
        assert_eq!(
            reader.codec.buffer_check,
            checksum.parse::<u32>().unwrap(),
            "{label}"
        );
        assert_eq!(reader.codec.buffer, buffer, "{label}");
        let observed_notes = std::mem::take(&mut *LOADING_NOTES.lock().unwrap());
        assert_eq!(
            observed_notes.len(),
            notes.parse::<usize>().unwrap(),
            "{label}"
        );
        assert_eq!(observed_notes.join(";"), *text, "{label}");
        assert_eq!(
            player.quests,
            state.split(';').map(decode_quest).collect::<Vec<_>>(),
            "{label}"
        );
        assert_eq!(game_data.quests, definitions, "{label}");
    }
}
