//! Compare live buried-ore detection against the pinned C handler.

use angband::base::bitflag::flag_on;
use angband::cave::cave_new;
use angband::game::event::event_add_handler;
use angband::game::message::{message_str, messages_init, messages_num};
use angband::list::terrain_flags::TF_GOLD;
use angband::obj::source::{source_monster, source_none, source_player};
use angband::player::timed::PlayerTimedContext;
use angband::player::types::{ChunkId, Player};
use angband::rules::handler_general::effect_handler_detect_ore;
use angband::types::cave::{Feature, TF_SIZE};
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::{HostDataId, Loc, MonsterId};
use angband::types::state::{CommandQueue, EventBus, GameData, GameState, Messages, Rng};
use std::cell::RefCell;

const SIDE: i32 = 7;
const FLOOR: u8 = 1;
const VEIN: u8 = 2;
const GOLD_MAGMA: u8 = 3;
const GOLD_QUARTZ: u8 = 4;

thread_local! {
    static MAP_CHANGES: RefCell<Vec<Loc>> = const { RefCell::new(Vec::new()) };
}

fn map_changed(_: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let Some(GameEventData::Point(grid)) = data else {
        panic!("expected a map point");
    };
    MAP_CHANGES.with_borrow_mut(|changes| changes.push(*grid));
}

fn terrain(state: &mut GameState, cave: ChunkId, x: usize, y: usize, feature: u8) {
    state.chunk_mut(cave).unwrap().squares[y][x].feat = feature;
}

#[test]
fn buried_ore_detection_matches_pinned_c() {
    let mut rows = include_str!("fixtures/buried-ore-effect.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("case\torigin\taware\tident_in\tpx\tpy\tx\ty\ttreasures\treturned\tident\tredraw\trng\tnext\tmemory\tmap\tmessage_count\tmessage\tend")
    );
    for row in rows {
        let fields = row.split('\t').collect::<Vec<_>>();
        let [name, origin, aware, ident_in, px, py, width, height, treasures, ..] =
            fields.as_slice()
        else {
            panic!("invalid reference row: {row}");
        };
        let number = |value: &str| value.parse::<i32>().unwrap();
        let origin = match *origin {
            "0" => source_none(),
            "2" => source_player(),
            "3" => source_monster(MonsterId(1)),
            _ => panic!("unknown origin in {name}"),
        };

        let mut data = GameData {
            features: vec![Feature::default(); 5],
            ..GameData::default()
        };
        for gold in [GOLD_MAGMA, GOLD_QUARTZ] {
            flag_on(
                &mut data.features[usize::from(gold)].flags,
                TF_SIZE,
                TF_GOLD,
            );
        }
        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, SIDE, SIDE).unwrap();
        let known = cave_new(&data, &mut state, SIDE, SIDE).unwrap();
        state.cave = Some(live);
        for id in [live, known] {
            for row in &mut state.chunk_mut(id).unwrap().squares {
                for square in row {
                    square.feat = FLOOR;
                }
            }
        }
        terrain(&mut state, live, 2, 3, VEIN);
        terrain(&mut state, known, 2, 2, GOLD_MAGMA);
        terrain(&mut state, known, 5, 5, GOLD_QUARTZ);
        if *treasures == "1" {
            for (x, y, feature) in [
                (1, 0, GOLD_MAGMA),
                (1, 1, GOLD_MAGMA),
                (3, 1, GOLD_QUARTZ),
                (4, 4, GOLD_MAGMA),
                (5, 3, GOLD_QUARTZ),
                (3, 5, GOLD_QUARTZ),
                (5, 5, GOLD_MAGMA),
                (5, 6, GOLD_QUARTZ),
            ] {
                terrain(&mut state, live, x, y, feature);
            }
        }
        let mut player = Player {
            cave: Some(known),
            grid: Loc {
                x: number(px),
                y: number(py),
            },
            ..Player::default()
        };
        player.upkeep.redraw = 0x42;
        let mut rng = Rng::default();
        rng.rand_quick = true;
        rng.rand_value = 386719;
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut commands = CommandQueue::default();
        let mut events = EventBus::default();
        event_add_handler(&mut events, GameEventType::EVENT_MAP, map_changed, None);
        let mut ident = *ident_in == "1";
        let returned = effect_handler_detect_ore(
            &mut PlayerTimedContext {
                data: &mut data,
                state: &mut state,
                player: &mut player,
                rng: &mut rng,
                commands: &mut commands,
                events: &mut events,
            },
            &mut messages,
            &origin,
            *aware == "1",
            number(width),
            number(height),
            &mut ident,
        );
        let saved_rng = rng.rand_value;
        let next = rng.randint0(100000);
        let remembered = state
            .chunk(known)
            .unwrap()
            .squares
            .iter()
            .flatten()
            .map(|square| char::from(b'0' + square.feat))
            .collect::<String>();
        let changed = MAP_CHANGES
            .with_borrow_mut(std::mem::take)
            .into_iter()
            .map(|grid| format!("{},{}", grid.x, grid.y))
            .collect::<Vec<_>>()
            .join(";");
        let count = messages_num(&messages);
        let message = if count == 0 {
            "".into()
        } else {
            message_str(&messages, 0).to_string_lossy()
        };
        let actual = format!(
            "{}\t{}\t{}\t{}\t{saved_rng}\t{next}\t{remembered}\t{changed}\t{count}\t{message}\t!",
            fields[..9].join("\t"),
            u8::from(returned),
            u8::from(ident),
            player.upkeep.redraw,
        );
        assert_eq!(actual, row, "buried-ore case {name}");
    }
}
