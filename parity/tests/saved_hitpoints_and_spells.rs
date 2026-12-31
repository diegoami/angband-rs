use std::ffi::{CStr, CString};
use std::sync::Mutex;

use angband::base::util::{Log, Quit};
use angband::game::event::event_add_handler;
use angband::game::save::load::{rd_player_hp, rd_player_spells};
use angband::player::types::{ClassMagic, Player, PlayerClass, PlayerClassId};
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

fn decode_hex(input: &str) -> Vec<u8> {
    (0..input.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&input[index..index + 2], 16).unwrap())
        .collect()
}

#[test]
fn saved_hitpoints_and_spells_match_pinned_c_on_complete_and_short_blocks() {
    let mut rows = include_str!("fixtures/saved-hitpoints-and-spells.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("block\tcase\tclass_spells\tinput\tresult\tposition\tchecksum\tstatus_notes\tstatus_kind\tstatus_text\tstate")
    );
    assert_eq!(rows.clone().count(), 29);
    let mut events = EventBus::default();
    event_add_handler(
        &mut events,
        GameEventType::EVENT_INITSTATUS,
        observe_note,
        None,
    );
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [block, case, class_spells, input, result, position, checksum, notes, kind, message, state] =
            fields.as_slice()
        else {
            panic!("invalid saved hitpoint or spell fixture row: {row}");
        };
        let label = format!("{block}/{case} ({input})");
        let buffer = decode_hex(input);
        let mut reader = SaveReader {
            codec: SaveCodecState {
                buffer: buffer.clone(),
                buffer_pos: 0,
                buffer_check: u32::MAX - 100,
            },
            ..SaveReader::default()
        };
        let mut game_data = GameData::default();
        game_data.classes.records.push(PlayerClass {
            magic: ClassMagic {
                total_spells: class_spells.parse().unwrap(),
                ..ClassMagic::default()
            },
            ..PlayerClass::default()
        });
        let mut player = Player {
            r#class: Some(PlayerClassId(0)),
            player_hp: std::array::from_fn(|level| 1777 + level as i16),
            spell_flags: vec![7, 80],
            spell_order: vec![82, 9],
            ..Player::default()
        };
        let flags_before = player.spell_flags.as_ptr();
        let order_before = player.spell_order.as_ptr();
        let mut log = TestLog::default();
        let observed = match *block {
            "hitpoints" => rd_player_hp(&mut player, &mut events, &mut reader, &mut log),
            "spells" => {
                rd_player_spells(&game_data, &mut player, &mut events, &mut reader, &mut log)
            }
            _ => panic!("unknown saved player block: {block}"),
        };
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
        if *notes != "0" {
            assert_eq!(
                observed_notes,
                [(kind.parse().unwrap(), (*message).to_owned())],
                "{label}"
            );
        }

        if *block == "hitpoints" {
            let hitpoints: Vec<i16> = state
                .split(',')
                .map(|value| value.parse().unwrap())
                .collect();
            assert_eq!(player.player_hp.as_slice(), hitpoints, "{label}");
        } else {
            let state_fields: Vec<_> = state.split(':').collect();
            let [allocated, flags, order] = state_fields.as_slice() else {
                panic!("invalid spell state: {state}");
            };
            assert_eq!(
                flags_before != player.spell_flags.as_ptr(),
                *allocated == "1",
                "{label}"
            );
            assert_eq!(
                order_before != player.spell_order.as_ptr(),
                *allocated == "1",
                "{label}"
            );
            assert_eq!(player.spell_flags, decode_hex(flags), "{label}");
            assert_eq!(player.spell_order, decode_hex(order), "{label}");
        }
    }
}
