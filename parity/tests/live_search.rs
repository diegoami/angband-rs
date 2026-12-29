use std::cell::Cell;
use std::ffi::CString;

use angband::base::bitflag::flag_on;
use angband::base::rand::{rand_state_init, Rng};
use angband::base::types::loc;
use angband::cave::cave_new;
use angband::cave::square::square_set_feat;
use angband::cave::trap::square_door_power;
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::game::cmd::core::CommandQueue;
use angband::game::event::{event_add_handler, EventBus};
use angband::game::message::{messages_init, Messages};
use angband::game::paths::Paths;
use angband::list::player_timed::{TMD_BLIND, TMD_CONFUSED, TMD_IMAGE};
use angband::list::square_flags::SQUARE_SEEN;
use angband::list::terrain::{FEAT_FLOOR, FEAT_SECRET};
use angband::list::tvals::TV_CHEST;
use angband::obj::types::{Object, OBJ_NOTICE_IGNORE};
use angband::player::types::{Player, TMD_MAX};
use angband::player::util::search;
use angband::types::cave::SQUARE_SIZE;
use angband::types::event::{GameEventData, EVENT_MESSAGE};
use angband::types::misc::{ObjectId, ObjectKindId};

mod common;

thread_local! {
    static MESSAGES: Cell<(i32, i32, i32)> = const { Cell::new((0, 0, 0)) };
}

#[test]
fn live_search_matches_pinned_c() {
    let user = common::TempDir::new("m6-live-search");
    let paths = Paths {
        gamedata: CString::new(
            common::repository_root()
                .join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let chest_kind = data
        .object_kinds
        .records
        .iter()
        .find(|kind| i32::from(kind.tval) == TV_CHEST)
        .unwrap();
    let (chest_kind_id, chest_sval) = (ObjectKindId(chest_kind.kidx), chest_kind.sval);
    let start = loc(3, 3);
    let hiding = loc(4, 3);
    let other_door = loc(2, 2);
    let rows = include_str!("fixtures/live-search.tsv").lines().skip(1);
    assert_eq!(rows.clone().count(), 120);

    for row in rows {
        let fields: Vec<i32> = row
            .split('\t')
            .map(|value| value.parse().unwrap())
            .collect();
        let [seed, condition, expected @ ..] = fields.as_slice() else {
            panic!("invalid search oracle row {row}");
        };
        let mut player = Player {
            depth: 30,
            grid: start,
            timed: vec![0; TMD_MAX],
            unignoring: u8::from(*condition == 11),
            ..Player::default()
        };
        player.upkeep.running = 3;
        let blocked = match condition {
            1 => Some(TMD_BLIND),
            2 => Some(TMD_CONFUSED),
            3 => Some(TMD_IMAGE),
            _ => None,
        };
        if let Some(effect) = blocked {
            player.timed[effect as usize] = 4;
        }

        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, 7, 7).unwrap();
        let memory = cave_new(&data, &mut state, 7, 7).unwrap();
        state.chunk_mut(live).unwrap().depth = 30;
        player.cave = Some(memory);
        let mut rng = Rng::default();
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut events = EventBus::default();
        let mut commands = CommandQueue::default();
        {
            let mut set_feature = |grid, feature| {
                square_set_feat(
                    &mut data,
                    &mut player,
                    &mut rng,
                    &mut messages,
                    &mut events,
                    &mut state,
                    live,
                    grid,
                    feature,
                );
            };
            for y in 0..7 {
                for x in 0..7 {
                    set_feature(loc(x, y), FEAT_FLOOR);
                }
            }
            if *condition < 7 || matches!(condition, 10 | 13 | 14) {
                set_feature(hiding, FEAT_SECRET);
            }
            if *condition == 14 {
                set_feature(other_door, FEAT_SECRET);
            }
        }
        let cave = state.chunk_mut(live).unwrap();
        if !matches!(condition, 4 | 12) {
            flag_on(&mut cave.squares[3][3].info, SQUARE_SIZE, SQUARE_SEEN);
        }
        if (5..=13).contains(condition) {
            let chest_grid = loc(2, if *condition == 13 { 2 } else { 4 });
            let pval = match condition {
                9 => -4,
                10 => 1,
                _ => 4,
            };
            let known = (*condition != 6).then_some(ObjectId(1));
            cave.objects[1] = Some(Object {
                kind: Some(chest_kind_id),
                tval: TV_CHEST as u8,
                sval: chest_sval,
                grid: chest_grid,
                oidx: 1,
                pval,
                known,
                ..Object::default()
            });
            cave.squares[chest_grid.y as usize][chest_grid.x as usize].obj = Some(ObjectId(1));
            if let Some(id) = known {
                state.chunk_mut(memory).unwrap().objects[usize::from(id.0)] = Some(Object {
                    kind: Some(chest_kind_id),
                    pval: if *condition == 8 { pval } else { 0 },
                    notice: if matches!(condition, 7 | 11) {
                        OBJ_NOTICE_IGNORE
                    } else {
                        0
                    },
                    ..Object::default()
                });
            }
        }
        state.cave = Some(live);
        state.character_dungeon = true;
        rand_state_init(&mut rng, *seed as u32);
        rng.rand_quick = false;
        MESSAGES.set((0, 0, 0));
        event_add_handler(
            &mut events,
            EVENT_MESSAGE,
            |_, data, _| {
                let Some(GameEventData::Message(message)) = data else {
                    return;
                };
                let (doors, chests, order) = MESSAGES.get();
                match message.msg.as_deref() {
                    Some(text) if text == c"You have found a secret door." => {
                        MESSAGES.set((doors + 1, chests, order * 10 + 1));
                    }
                    Some(text) if text == c"You have discovered a trap on the chest!" => {
                        MESSAGES.set((doors, chests + 1, order * 10 + 2));
                    }
                    _ => {}
                }
            },
            None,
        );

        search(
            &mut data,
            &mut state,
            &mut player,
            &mut rng,
            &mut messages,
            &mut commands,
            &mut events,
        );

        let cave = state.chunk(live).unwrap();
        let known_chest_pval = state
            .chunk(memory)
            .unwrap()
            .object(ObjectId(1))
            .map_or(-1, |object| i32::from(object.pval));
        let (door_messages, chest_messages, order) = MESSAGES.get();
        let actual = [
            i32::from(cave.squares[3][4].feat),
            square_door_power(&data, cave, hiding),
            player.upkeep.running,
            player.upkeep.update as i32,
            player.upkeep.redraw as i32,
            rng.randint0(100_000),
            known_chest_pval,
            door_messages,
            chest_messages,
            order,
            i32::from(cave.squares[2][2].feat),
            square_door_power(&data, cave, other_door),
        ];
        assert_eq!(actual.as_slice(), expected, "{row}");
    }
}
