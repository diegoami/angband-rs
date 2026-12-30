use std::ffi::{CStr, CString};
use std::fmt::Write as _;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::color::Colors;
use angband::base::file::StdHost;
use angband::base::util::{Log, Quit, TextHooks};
use angband::data::artifact::ArtifactLookups;
use angband::data::datafile::{FileParseError, FileParserContext};
use angband::game::event::EventBus;
use angband::obj::randart::load_archived_randarts;
use angband::obj::types::{Artifact, ArtifactUpkeep, Curse, Object};
use angband::types::misc::{ObjectId, ObjectKindId};
use angband::types::state::{GameData, GameState};

struct ProbeLog;
impl Log for ProbeLog {
    fn plog_aux(&mut self, _: &CStr) -> bool {
        true
    }
}

fn text(value: Option<&CStr>) -> &str {
    value.unwrap_or(c"-").to_str().unwrap()
}

#[test]
fn archived_parser_matches_c_records_upkeep_and_missing_file() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let user = std::env::temp_dir().join(format!(
        "angband-randart-reader-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir(&user).unwrap();
    let user_dir = CString::new(user.as_os_str().as_encoded_bytes()).unwrap();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: &user_dir,
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut ProbeLog,
        error_limit: 0,
    };
    let mut data = GameData::default();
    let mut state = GameState::default();
    let mut events = EventBus::default();
    data.artifacts.records.extend([
        Artifact::default(),
        Artifact {
            aidx: 1,
            name: Some(c"Existing".to_owned()),
            ..Artifact::default()
        },
    ]);
    state.artifact_upkeep.extend([
        ArtifactUpkeep::default(),
        ArtifactUpkeep {
            aidx: 1,
            created: true,
            ..ArtifactUpkeep::default()
        },
    ]);
    data.constants.a_max = 2;
    data.artifacts.unknown_item_kind = Some(ObjectKindId(1));
    data.artifacts.unknown_gold_kind = Some(ObjectKindId(2));
    data.artifacts.pile_kind = Some(ObjectKindId(3));
    data.artifacts.curse_object_kind = Some(ObjectKindId(4));
    data.curses.records.push(Curse {
        obj: Some(ObjectId(0)),
        ..Curse::default()
    });
    data.curses.objects.push(Object {
        kind: Some(ObjectKindId(4)),
        ..Object::default()
    });
    let mut actual = String::new();
    let input = include_bytes!("../../parity/tests/fixtures/archived-randart-input.txt");
    for (case, input) in [
        ("missing", None),
        ("loaded", Some(input.as_slice())),
        ("empty", Some(b"".as_slice())),
    ] {
        if let Some(input) = input {
            fs::write(user.join("randart.txt"), input).unwrap();
        }
        let result = load_archived_randarts(
            &mut data.artifacts,
            &mut state.artifact_upkeep,
            ArtifactLookups {
                constants: &mut data.constants,
                object_bases: &mut data.object_bases,
                object_kinds: &mut data.object_kinds.records,
                activations: &data.activations.records,
                brands: &data.brands,
                slays: &data.slays,
                curses: &mut data.curses,
                colors: &Colors::default(),
                messages: &mut state.messages,
                event_bus: &mut events,
            },
            &mut context,
        );
        if case == "missing" {
            let Err(FileParseError::Quit(Quit::Fatal(message))) = result else {
                panic!("missing archive should report the normal file error: {result:?}");
            };
            writeln!(actual, "missing\t{}", text(Some(&message))).unwrap();
            assert_eq!(data.constants.a_max, 2);
            assert_eq!(data.artifacts.records[1].name.as_deref(), Some(c"Existing"));
            assert!(state.artifact_upkeep[1].created);
            continue;
        }
        result.unwrap();
        assert_eq!(
            usize::from(data.constants.a_max),
            data.artifacts.records.len()
        );
        assert_eq!(data.artifacts.records.len(), state.artifact_upkeep.len());
        assert!(data.artifacts.upkeep.is_empty());
        let generic = data.artifacts.unknown_item_kind == Some(ObjectKindId(1))
            && data.artifacts.unknown_gold_kind == Some(ObjectKindId(2))
            && data.artifacts.pile_kind == Some(ObjectKindId(3))
            && data.artifacts.curse_object_kind == Some(ObjectKindId(4));
        let curse = data.curses.records[0].obj == Some(ObjectId(0))
            && data.curses.objects[0].kind == Some(ObjectKindId(4));
        writeln!(
            actual,
            "{case}\t{}\t{}\t{}",
            data.constants.a_max,
            u8::from(generic),
            u8::from(curse)
        )
        .unwrap();
        for (art, upkeep) in data.artifacts.records.iter().zip(&state.artifact_upkeep) {
            writeln!(
                actual,
                "A\t{}\t{}\t{}\t{},{},{}\t{}\t{}\t{}",
                art.aidx,
                art.next.map_or(0, |id| id.0),
                upkeep.aidx,
                u8::from(upkeep.created),
                u8::from(upkeep.seen),
                u8::from(upkeep.everseen),
                art.level,
                text(art.name.as_deref()),
                text(art.text.as_deref()),
            )
            .unwrap();
        }
    }
    fs::remove_dir_all(user).unwrap();
    assert_eq!(
        actual,
        include_str!("../../parity/tests/fixtures/archived-randart-parser.tsv")
    );
}
