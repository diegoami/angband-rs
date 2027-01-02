use std::cell::RefCell;

use angband::base::bitflag::{flag_has, flag_on};
use angband::cave::cave_new;
use angband::cave::square::square_disable_trap;
use angband::cave::trap::square_set_trap_timeout;
use angband::game::event::event_add_handler;
use angband::game::message::{message_count, message_str, messages_init, messages_num};
use angband::list::square_flags::{SQUARE_SEEN, SQUARE_TRAP};
use angband::list::trap_flags::{TRF_TRAP, TRF_VISIBLE};
use angband::player::types::{ChunkId, Player};
use angband::types::cave::SQUARE_SIZE;
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::{HostDataId, Loc, TrapKindId, TRF_SIZE};
use angband::types::state::{EventBus, GameData, GameState, Messages};
use angband::types::trap::{Trap, TrapKind};

const GRID: Loc = Loc { x: 1, y: 1 };

thread_local! {
    static EVENTS: RefCell<String> = const { RefCell::new(String::new()) };
}

fn observe(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let marker = match (event, data) {
        (GameEventType::EVENT_MAP, Some(GameEventData::Point(grid))) if *grid == GRID => 'r',
        (GameEventType::EVENT_MESSAGE, Some(GameEventData::Message(_))) => 'm',
        _ => panic!("unexpected trap timeout event {event:?}"),
    };
    EVENTS.with_borrow_mut(|events| events.push(marker));
}

fn push_trap(
    state: &mut GameState,
    chunk: ChunkId,
    kind: u8,
    timeout: u8,
    visible: bool,
    player_trap: bool,
) {
    let square = &mut state.chunk_mut(chunk).unwrap().squares[1][1];
    let mut flags = [0; TRF_SIZE];
    if visible {
        flag_on(&mut flags, TRF_SIZE, TRF_VISIBLE);
    }
    if player_trap {
        flag_on(&mut flags, TRF_SIZE, TRF_TRAP);
    }
    square.trap = Some(Box::new(Trap {
        t_idx: kind,
        kind: Some(TrapKindId(u16::from(kind))),
        next: square.trap.take(),
        grid: GRID,
        power: 0,
        timeout,
        flags,
    }));
    flag_on(&mut square.info, SQUARE_SIZE, SQUARE_TRAP);
}

fn timers(trap: Option<&Trap>) -> String {
    std::iter::successors(trap, |current| current.next.as_deref())
        .map(|current| format!("{}:{}", current.t_idx, current.timeout))
        .collect::<Vec<_>>()
        .join(",")
}

fn dash_if_empty(value: &str) -> &str {
    if value.is_empty() {
        "-"
    } else {
        value
    }
}

#[test]
fn trap_timeouts_and_the_square_caller_match_pinned_c() {
    let mut data = GameData::default();
    data.traps.records = vec![
        TrapKind::default(),
        TrapKind {
            name: Some(c"alpha mechanism".to_owned()),
            ..TrapKind::default()
        },
        TrapKind {
            name: Some(c"beta mechanism".to_owned()),
            ..TrapKind::default()
        },
    ];
    let rows = include_str!("fixtures/trap-timeouts.tsv").lines().skip(1);
    assert_eq!(rows.clone().count(), 9);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [caller, active, seen, visible, player_trap, occupied, notify, index, time, changed, expected_timers, expected_known, known_mark, redraw, events, expected_messages] =
            fields.as_slice()
        else {
            panic!("invalid oracle row {row}");
        };
        let mut state = GameState::default();
        let chunk = cave_new(&data, &mut state, 3, 3).unwrap();
        let known = cave_new(&data, &mut state, 3, 3).unwrap();
        state.cave = (*active == "1").then_some(chunk);
        let mut player = Player {
            cave: Some(known),
            ..Player::default()
        };
        if *seen == "1" {
            let tile = &mut state.chunk_mut(chunk).unwrap().squares[1][1];
            flag_on(&mut tile.info, SQUARE_SIZE, SQUARE_SEEN);
        }
        if *occupied == "1" {
            push_trap(&mut state, chunk, 1, 5, false, false);
            push_trap(&mut state, chunk, 2, 7, false, false);
            push_trap(
                &mut state,
                chunk,
                1,
                3,
                *visible == "1",
                *player_trap == "1",
            );
        }
        push_trap(&mut state, known, 2, 99, true, true);
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut bus = EventBus::default();
        event_add_handler(&mut bus, GameEventType::EVENT_MAP, observe, None);
        event_add_handler(&mut bus, GameEventType::EVENT_MESSAGE, observe, None);
        EVENTS.with_borrow_mut(String::clear);

        let actual_changed = if *caller == "1" {
            square_disable_trap(
                &data,
                &mut state,
                &mut player,
                &mut messages,
                &mut bus,
                chunk,
                GRID,
            );
            -1
        } else {
            i32::from(square_set_trap_timeout(
                &data,
                &mut state,
                &mut player,
                &mut messages,
                &mut bus,
                chunk,
                GRID,
                *notify == "1",
                index.parse().unwrap(),
                time.parse().unwrap(),
            ))
        };

        let actual = &state.chunk(chunk).unwrap().squares[1][1];
        let remembered = &state.chunk(known).unwrap().squares[1][1];
        assert_eq!(actual_changed, changed.parse::<i32>().unwrap(), "{row}");
        assert_eq!(
            dash_if_empty(&timers(actual.trap.as_deref())),
            *expected_timers,
            "{row}"
        );
        assert_eq!(
            dash_if_empty(&timers(remembered.trap.as_deref())),
            *expected_known,
            "{row}"
        );
        assert_eq!(
            flag_has(&remembered.info, SQUARE_SIZE, SQUARE_TRAP),
            *known_mark == "1",
            "{row}"
        );
        assert_eq!(
            player.upkeep.redraw,
            redraw.parse::<u32>().unwrap(),
            "{row}"
        );
        EVENTS.with_borrow(|observed| assert_eq!(dash_if_empty(observed), *events, "{row}"));
        let actual_messages = (0..messages_num(&messages))
            .map(|age| {
                format!(
                    "{}:{}",
                    message_count(&messages, age),
                    message_str(&messages, age).to_str().unwrap()
                )
            })
            .collect::<Vec<_>>()
            .join("|");
        assert_eq!(dash_if_empty(&actual_messages), *expected_messages, "{row}");
    }
}
