use std::cell::RefCell;
use std::ffi::CString;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::flag_on;
use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::game::event::event_add_handler;
use angband::game::message::{message_str, message_type, messages_init, messages_num};
use angband::game::paths::Paths;
use angband::list::object_flags::{OF_FREE_ACT, OF_REGEN, OF_SEE_INVIS, OF_TELEPATHY};
use angband::obj::knowledge::{player_learn_flag, shape_learn_on_assume};
use angband::obj::types::OF_SIZE;
use angband::player::types::PlayerShape;
use angband::types::event::GameEventType::{EVENT_EQUIPMENT, EVENT_INVENTORY, EVENT_MESSAGE};
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

struct TestLog;
impl Log for TestLog {}

thread_local! {
    static EVENTS: RefCell<String> = const { RefCell::new(String::new()) };
}

#[test]
fn direct_and_shape_flag_learning_match_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-flag-and-shape-runes-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let StockCharacter {
        mut data,
        mut state,
        mut player,
        mut rng,
        mut messages,
        mut events,
        ..
    } = create_stock_character(
        &paths,
        StockBirth {
            seed: 85,
            race: 0,
            class: 0,
            name: Some(c"Rune"),
        },
        &mut TestLog,
    )
    .unwrap();
    let mut mixed = PlayerShape {
        name: Some(c"Mixed control".to_owned()),
        sidx: i32::from(data.shapes.shape_max),
        ..PlayerShape::default()
    };
    for flag in [OF_TELEPATHY, OF_SEE_INVIS, OF_REGEN, OF_FREE_ACT] {
        flag_on(&mut mixed.flags, OF_SIZE, flag);
    }
    data.shapes.records.push(mixed);
    data.shapes.shape_max += 1;
    for event in [EVENT_MESSAGE, EVENT_INVENTORY, EVENT_EQUIPMENT] {
        event_add_handler(
            &mut events,
            event,
            |kind, _, _| {
                let mark = match kind {
                    EVENT_MESSAGE => 'M',
                    EVENT_INVENTORY => 'I',
                    EVENT_EQUIPMENT => 'E',
                    _ => unreachable!("unexpected rune learning event"),
                };
                EVENTS.with(|trace| trace.borrow_mut().push(mark));
            },
            None,
        );
    }

    let mut rows =
        include_str!("../../../parity/tests/fixtures/learn-flag-and-shape-runes.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("scenario\tinput\tshape\tknown_input\tevents\tnext_rng\tflags_hex\tmessages_oldest_first")
    );
    assert_eq!(rows.clone().count(), 14);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [scenario, input, shape, known_input, event_trace, next_rng, flags_hex, expected_messages @ ..] =
            fields.as_slice()
        else {
            panic!("invalid flag and shape rune row {row}");
        };
        let flags = &mut player.obj_k.as_mut().unwrap().flags;
        flags.fill(0);
        let known_input = known_input.parse().unwrap();
        if known_input > 0 {
            flag_on(flags, OF_SIZE, known_input);
        }
        messages_init(&mut messages);
        EVENTS.with(|trace| trace.borrow_mut().clear());
        rng.state_i = 0;
        rand_state_init(&mut rng, 103);
        rng.rand_quick = false;
        match *scenario {
            "direct-new" | "direct-known" => player_learn_flag(
                &mut data,
                &mut state,
                &mut messages,
                &mut events,
                &mut player,
                input.parse().unwrap(),
            ),
            "shape" => {
                let name = CString::new(*shape).unwrap();
                shape_learn_on_assume(
                    &mut data,
                    &mut state,
                    &mut messages,
                    &mut events,
                    &mut player,
                    Some(&name),
                );
            }
            _ => panic!("unknown flag learning scenario {scenario}"),
        }

        EVENTS.with(|trace| assert_eq!(trace.borrow().as_str(), *event_trace, "{row}"));
        let flags: String = player
            .obj_k
            .as_ref()
            .unwrap()
            .flags
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(flags, *flags_hex, "{row}");
        let observed_messages: Vec<_> = (0..messages_num(&messages))
            .rev()
            .map(|age| {
                format!(
                    "{}:{}",
                    message_type(&messages, age),
                    message_str(&messages, age).to_str().unwrap()
                )
            })
            .collect();
        assert_eq!(observed_messages.as_slice(), expected_messages, "{row}");
        assert_eq!(
            rng.randint0(1_000_000),
            next_rng.parse::<i32>().unwrap(),
            "{row}"
        );
    }
    std::fs::remove_dir_all(user).unwrap();
}
