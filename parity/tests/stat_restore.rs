//! Stat restoration and live level advancement at the pinned C boundary.

use std::cell::Cell;
use std::ffi::CString;
use std::fmt::Write;

use angband::base::file::StdHost;
use angband::base::rand::{rand_state_init, Rng};
use angband::base::util::{Log, TextHooks};
use angband::data::datafile::FileParserContext;
use angband::data::gamedata::GameSeeds;
use angband::data::option::options_init_defaults;
use angband::game::cmd::core::CommandQueue;
use angband::game::event::{event_add_handler, EventBus};
use angband::game::message::{message_str, message_type, messages_init, messages_num, Messages};
use angband::player::birth::{player_init, try_make_simple_player, BirthContext};
use angband::player::calcs::PlayerDisplay;
use angband::player::player_exp_gain;
use angband::player::timed::PlayerTimedContext;
use angband::player::types::Player;
use angband::rules::handler_general::effect_handler_restore_stat;
use angband::rules::store::store_reset;
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::HostDataId;
use angband::types::state::{GameData, Paths};

mod common;
use common::{repository_root, TempDir};

struct TestLog;
impl Log for TestLog {}

thread_local! {
    static MESSAGE_EVENTS: Cell<u16> = const { Cell::new(0) };
}

fn observe_message(_: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
    MESSAGE_EVENTS.set(MESSAGE_EVENTS.get() + 1);
}

fn seed_rng(seed: u32) -> Rng {
    let mut rng = Rng::default();
    rand_state_init(&mut rng, seed);
    rng.rand_value = seed;
    rng.rand_quick = false;
    rng
}

#[test]
fn live_stat_restoration_matches_pinned_c() {
    let data_dir = repository_root().join("engine/angband/lib/gamedata");
    let user = TempDir::new("m6-stat-restore");
    let paths = Paths {
        gamedata: CString::new(data_dir.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut player = Player::default();
    options_init_defaults(
        &mut FileParserContext {
            user_dir: &paths.user,
            gamedata_dir: &paths.gamedata,
            text: &TextHooks::default(),
            host: &mut StdHost,
            log: &mut TestLog,
            error_limit: 0,
        },
        &mut player.opts,
    )
    .unwrap();
    let mut events = EventBus::default();
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut commands = CommandQueue::default();
    player_init(&mut data, &mut state, &mut events, &mut player);
    try_make_simple_player(
        &mut BirthContext {
            data: &mut data,
            state: &mut state,
            player: &mut player,
            rng: &mut seed_rng(85),
            messages: &mut messages,
            commands: &mut commands,
            events: &mut events,
        },
        &paths,
        &mut TestLog,
        Some(c"Human"),
        Some(c"Warrior"),
        Some(c"Restore"),
        |context, log| {
            store_reset(
                context.data,
                context.state,
                context.player,
                context.rng,
                context.messages,
                context.events,
                log,
            )
        },
    )
    .unwrap();
    event_add_handler(
        &mut events,
        GameEventType::EVENT_MESSAGE,
        observe_message,
        None,
    );
    let display = PlayerDisplay {
        character_generated: true,
        map_is_visible: &|| true,
    };

    let mut rows = include_str!("fixtures/stat-restore.tsv").lines();
    assert_eq!(
        rows.next(),
        Some(concat!(
            "scenario\tinput\tdrained\tresult\tident\tlevel\tmax_level\texperience\tupdate\t",
            "redraw\tmessage_count\tevents\tnext_rng\tstats_cur_max\tmessages_oldest_first"
        ))
    );
    for row in rows {
        let mut columns = row.split('\t');
        let scenario = columns.next().unwrap();
        let input: i32 = columns.next().unwrap().parse().unwrap();
        let drained: u32 = columns.next().unwrap().parse().unwrap();
        for (index, (current, maximum)) in player
            .stat_cur
            .iter_mut()
            .zip(&mut player.stat_max)
            .enumerate()
        {
            *maximum = 12 + index as i16;
            *current = if drained & (1 << index) != 0 {
                5 + index as i16
            } else {
                *maximum
            };
        }
        player.upkeep.update = 0;
        player.upkeep.redraw = 0;
        messages = Messages::default();
        messages_init(&mut messages);
        MESSAGE_EVENTS.set(0);
        let mut rng = seed_rng(1701);
        let mut ident = false;
        let result = if matches!(scenario, "direct-drained" | "direct-unchanged") {
            effect_handler_restore_stat(
                &mut PlayerTimedContext {
                    data: &mut data,
                    state: &mut state,
                    player: &mut player,
                    rng: &mut rng,
                    commands: &mut commands,
                    events: &mut events,
                },
                &mut messages,
                &display,
                input,
                &mut ident,
            )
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
                input,
            );
            true
        };

        let count = messages_num(&messages);
        let mut observation = format!(
            "{scenario}\t{input}\t{drained}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{count}\t{}\t{}\t",
            u8::from(result),
            u8::from(ident),
            player.lev,
            player.max_lev,
            player.exp,
            player.upkeep.update,
            player.upkeep.redraw,
            MESSAGE_EVENTS.get(),
            rng.randint0(1_000_000),
        );
        for (index, (current, maximum)) in player.stat_cur.iter().zip(&player.stat_max).enumerate()
        {
            if index != 0 {
                observation.push(',');
            }
            write!(observation, "{current}:{maximum}").unwrap();
        }
        for age in (0..count).rev() {
            write!(
                observation,
                "\t{}:{}",
                message_type(&messages, age),
                message_str(&messages, age).to_str().unwrap(),
            )
            .unwrap();
        }
        assert_eq!(observation, row, "{scenario} {input}");
    }
}
