use std::cell::Cell;

use angband::game::event::event_add_handler;
use angband::game::message::{message_str, messages_init};
use angband::list::message::MSG_GENERIC;
use angband::player::player_restore_mana;
use angband::player::types::{Player, PlayerUpkeep};
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::HostDataId;
use angband::types::state::{EventBus, Messages};

thread_local! {
    static NOTICES: Cell<usize> = const { Cell::new(0) };
}

fn observe_message(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    assert_eq!(event, GameEventType::EVENT_MESSAGE);
    let Some(GameEventData::Message(message)) = data else {
        panic!("expected a mana restoration message");
    };
    assert_eq!(message.r#type, MSG_GENERIC);
    NOTICES.with(|notices| notices.set(notices.get() + 1));
}

#[test]
fn integer_mana_restore_matches_pinned_c_state_and_notice() {
    let mut rows = include_str!("fixtures/mana-restore.tsv").lines();
    assert_eq!(rows.next(), Some(
        "mana\tmax\tfraction\tredraw\tamount\tchanged\tnew_mana\tnew_fraction\tnew_redraw\tnotices\tmessage"
    ));
    let mut events = EventBus::default();
    event_add_handler(
        &mut events,
        GameEventType::EVENT_MESSAGE,
        observe_message,
        None,
    );
    let mut cases = 0;
    for row in rows {
        let fields: Vec<&str> = row.split('\t').collect();
        let mut player = Player {
            csp: fields[0].parse().unwrap(),
            msp: fields[1].parse().unwrap(),
            csp_frac: fields[2].parse().unwrap(),
            upkeep: Box::new(PlayerUpkeep {
                redraw: fields[3].parse().unwrap(),
                ..PlayerUpkeep::default()
            }),
            ..Player::default()
        };
        let mut messages = Messages::default();
        messages_init(&mut messages);
        NOTICES.with(|notices| notices.set(0));
        let changed = player_restore_mana(
            &mut messages,
            &mut events,
            Some(&mut player),
            fields[4].parse().unwrap(),
        );
        assert_eq!(
            i32::from(changed),
            fields[5].parse::<i32>().unwrap(),
            "{row}"
        );
        assert_eq!(player.csp, fields[6].parse::<i16>().unwrap(), "{row}");
        assert_eq!(player.csp_frac, fields[7].parse::<u16>().unwrap(), "{row}");
        assert_eq!(
            player.upkeep.redraw,
            fields[8].parse::<u32>().unwrap(),
            "{row}"
        );
        assert_eq!(
            NOTICES.with(Cell::get),
            fields[9].parse::<usize>().unwrap(),
            "{row}"
        );
        assert_eq!(
            message_str(&messages, 0).to_bytes(),
            fields[10].as_bytes(),
            "{row}"
        );
        cases += 1;
    }
    assert_eq!(cases, 80);
}
