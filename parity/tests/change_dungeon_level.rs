//! Compare live level transitions with the pinned C player and shop state.

use std::fmt::Write;

use angband::base::rand::{rand_state_init, Rng};
use angband::base::util::Log;
use angband::game::event::EventBus;
use angband::game::message::{message_count, message_str, messages_init, messages_num, Messages};
use angband::list::options::OPT_CHEAT_XTRA;
use angband::list::terrain::{FEAT_HOME, FEAT_STORE_ARMOR, FEAT_STORE_GENERAL};
use angband::player::types::Player;
use angband::player::util::dungeon_change_level;
use angband::types::misc::OwnerId;
use angband::types::state::{GameData, GameState};
use angband::types::store::{Owner, Store};

struct TestLog;
impl Log for TestLog {}

#[test]
fn dungeon_level_changes_match_pinned_c() {
    let mut rows = include_str!("fixtures/change-dungeon-level.tsv").lines();
    assert_eq!(
        rows.next(),
        Some(concat!(
            "scenario\tstart\tdestination\tstores\tdays\tfrequency\tdebug\tseed\tdepth\t",
            "generate\tautosave\tdays_left\tnext_draw\towners_and_messages"
        ))
    );
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let start = fields[1].parse().unwrap();
        let destination = fields[2].parse().unwrap();
        let count = fields[3].parse().unwrap();
        let mut daycount = fields[4].parse().unwrap();
        let frequency = fields[5].parse().unwrap();
        let debug = fields[6] == "1";
        let seed = fields[7].parse().unwrap();

        let mut data = GameData::default();
        data.constants.store_max = count;
        data.constants.store_shuffle = frequency;
        let stores = [FEAT_HOME, FEAT_STORE_GENERAL, FEAT_STORE_ARMOR]
            .into_iter()
            .take(usize::from(count))
            .enumerate()
            .map(|(index, feat)| {
                let owners = (0..3).rev().fold(None, |next, oidx| {
                    Some(Box::new(Owner {
                        oidx,
                        next,
                        ..Owner::default()
                    }))
                });
                Store {
                    owners,
                    owner: Some(OwnerId(0)),
                    feat,
                    turnover: 3 + index as i32,
                    ..Store::default()
                }
            })
            .collect();
        let mut state = GameState {
            stores,
            ..GameState::default()
        };
        let mut player = Player {
            depth: start,
            ..Player::default()
        };
        player.opts.opt[OPT_CHEAT_XTRA as usize] = debug;
        let mut rng = Rng::default();
        rand_state_init(&mut rng, seed);
        rng.rand_quick = false;
        let mut messages = Messages::default();
        messages_init(&mut messages);

        dungeon_change_level(
            &mut data,
            &mut state,
            &mut player,
            &mut rng,
            &mut messages,
            &mut EventBus::default(),
            &mut TestLog,
            &mut daycount,
            destination,
        )
        .unwrap();

        let mut actual = format!(
            "{}\t{}\t{}\t{daycount}\t{}",
            player.depth,
            u8::from(player.upkeep.generate_level),
            u8::from(player.upkeep.autosave),
            rng.randint0(1_000_000),
        );
        for store in &state.stores {
            write!(actual, "\t{}", store.owner.unwrap().0).unwrap();
        }
        for age in 0..messages_num(&messages) {
            let repeats = message_count(&messages, age);
            let message = message_str(&messages, age).to_str().unwrap();
            write!(actual, "\t{repeats}:{message}").unwrap();
        }
        assert_eq!(actual, fields[8..].join("\t"), "{}", fields[0]);
    }
}
