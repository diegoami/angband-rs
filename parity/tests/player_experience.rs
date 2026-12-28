//! Experience transitions from an initialized pinned C player.

use std::ffi::CString;

use angband::data::gamedata::GameSeeds;
use angband::game::message::{message_add, message_str, messages_init};
use angband::list::history_types::{HIST_GAIN_LEVEL, HIST_PLAYER_BIRTH};
use angband::list::message::MSG_GENERIC;
use angband::player::birth::{player_generate, player_init};
use angband::player::calcs::PlayerDisplay;
use angband::player::history::history_add;
use angband::player::types::Player;
use angband::player::{player_exp_gain, player_exp_lose};
use angband::types::state::{CommandQueue, EventBus, GameData, Paths, Rng};

mod common;

#[test]
fn experience_matches_the_pinned_gain_and_drain_sequence() {
    let path = common::repository_root().join("engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(path.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut player = Player::default();
    let mut rng = Rng::default();
    let mut events = EventBus::default();
    let mut commands = CommandQueue::default();
    let display = PlayerDisplay {
        character_generated: false,
        map_is_visible: &|| false,
    };
    player_init(&mut data, &mut state, &mut events, &mut player);
    player_generate(&data, &mut rng, &mut player, None, None, false);
    player.expfact = 120;
    player.stat_max.fill(12);
    player.stat_cur.fill(12);
    player.stat_cur[0] = 7;
    player.player_hp.fill(10);
    history_add(
        Some(&mut player),
        Some(c"Began the quest to destroy Morgoth."),
        HIST_PLAYER_BIRTH,
    );
    let mut messages = std::mem::take(&mut state.messages);
    messages_init(&mut messages);
    message_add(&mut messages, c" ", MSG_GENERIC as u16);

    // Amount, whether draining experience permanently or temporarily, and the
    // C result: exp, maximum exp, level, highest level, strength, history size.
    let cases = [
        (84, None, (84, 84, 5, 5, 12, 5), "Welcome to level 5."),
        (54, Some(true), (30, 30, 3, 5, 12, 5), "Welcome to level 5."),
        (60, None, (90, 90, 5, 5, 12, 7), "Welcome to level 5."),
        (
            72,
            Some(false),
            (18, 90, 2, 5, 12, 7),
            "Welcome to level 5.",
        ),
        (20, None, (38, 92, 3, 5, 12, 8), "Welcome to level 3."),
        (
            -1,
            None,
            (38, 92, 3, 5, 12, 8),
            "That triggered a negative experience gain.  Please report this bug.",
        ),
        (
            -1,
            Some(true),
            (38, 92, 3, 5, 12, 8),
            "That triggered a negative experience drain.  Please report this bug.",
        ),
        (
            i32::MAX,
            None,
            (99_999_999, 99_999_999, 50, 50, 12, 8),
            "That triggered a negative experience drain.  Please report this bug.",
        ),
        (
            i32::MAX,
            Some(true),
            (0, 0, 1, 50, 12, 8),
            "That triggered a negative experience drain.  Please report this bug.",
        ),
    ];
    let before_rng = rng.clone();
    for (case, (amount, drain, expected, message)) in cases.into_iter().enumerate() {
        if case == 7 {
            player.lev = 50;
            player.max_lev = 50;
            player.exp = 99_999_997;
            player.max_exp = player.exp;
        }
        if let Some(permanent) = drain {
            player_exp_lose(
                &mut data,
                &mut state,
                &mut rng,
                &mut messages,
                &mut commands,
                &mut events,
                &display,
                &mut player,
                amount,
                permanent,
            );
        } else {
            player_exp_gain(
                &mut data,
                &mut state,
                &mut rng,
                &mut messages,
                &mut commands,
                &mut events,
                &display,
                &mut player,
                amount,
            );
        }
        let actual = (
            player.exp,
            player.max_exp,
            player.lev,
            player.max_lev,
            player.stat_cur[0],
            player.hist.next,
        );
        assert_eq!(actual, expected, "case {case}");
        assert_eq!(
            message_str(&messages, 0).to_str().unwrap(),
            message,
            "case {case}"
        );
    }
    assert_eq!(rng, before_rng);
    let level_entries = &player.hist.entries[1..];
    let levels: Vec<_> = level_entries.iter().map(|entry| entry.clev).collect();
    assert_eq!(levels, [2, 3, 4, 5, 4, 5, 3]);
    assert!(level_entries
        .iter()
        .all(|entry| angband::base::bitflag::flag_has(
            &entry.r#type,
            angband::player::types::HIST_SIZE,
            HIST_GAIN_LEVEL
        )));
}
