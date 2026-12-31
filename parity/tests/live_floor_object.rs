mod common;

use std::cell::Cell;
use std::ffi::CString;
use std::fmt::Write;

use angband::base::bitflag::flag_on;
use angband::cave::square::{square_in_bounds, square_object, square_set_mon};
use angband::cave::{cave_free, cave_new, object_lists_check_integrity};
use angband::data::gamedata::GameSeeds;
use angband::game::event::event_add_handler;
use angband::gen::util::place_object;
use angband::list::options::{OPT_BIRTH_NO_ARTIFACTS, OPT_BIRTH_STACKING};
use angband::list::origins::ORIGIN_RUBBLE;
use angband::list::square_flags::SQUARE_TRAP;
use angband::list::terrain::{FEAT_FLOOR, FEAT_NONE};
use angband::obj::make::object_prep;
use angband::obj::pile::floor_carry;
use angband::obj::types::{DetachedObject, Object};
use angband::player::types::{Player, PlayerClassId};
use angband::types::cave::SQUARE_SIZE;
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::{Aspect, HostDataId, Loc};
use angband::types::state::{EventBus, GameData, Paths, Rng};
use common::{repository_root, TempDir};

const GRID: Loc = Loc { x: 2, y: 2 };
const HEADER: &str = "case\tseed\tlevel\tdepth\ttval\tmode\tinitial_rating\tgood\tgreat\tartifacts\tlisted\tkind\tnumber\tindex\torigin\torigin_depth\tx\ty\tto_h\tto_d\tto_a\tartifact\tcreated\tmap_events\trating\tgood_item\trng\tnext";

thread_local! {
    static MAP_EVENTS: Cell<u32> = const { Cell::new(0) };
}

fn observe_map(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    assert_eq!(event, GameEventType::EVENT_MAP);
    assert!(matches!(data, Some(GameEventData::Point(grid)) if *grid == GRID));
    MAP_EVENTS.update(|count| count + 1);
}

#[test]
fn live_object_floor_placement_matches_pinned_c() {
    let user = TempDir::new("live-floor-object");
    let gamedata = repository_root().join("engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(
        &paths,
        GameSeeds {
            flavor: 0x5eed,
            randart: 0,
        },
    )
    .unwrap();
    let warrior = data
        .classes
        .records
        .iter()
        .position(|class| class.name.as_deref() == Some(c"Warrior"))
        .unwrap();
    let mut messages = std::mem::take(&mut state.messages);
    let mut events = EventBus::default();
    event_add_handler(&mut events, GameEventType::EVENT_MAP, observe_map, None);

    let reference = include_str!("fixtures/live-floor-object.tsv");
    let (header, expected) = reference.split_once('\n').unwrap();
    assert_eq!(header, HEADER);
    assert_eq!(expected.lines().count(), 13);
    let mut actual = format!("{HEADER}\n");
    for row in expected.lines() {
        let last_input_tab = row.match_indices('\t').nth(9).unwrap().0;
        let input = &row[..last_input_tab];
        let values = input.split('\t').collect::<Vec<_>>();
        let [_, seed, level, depth, tval, mode, rating, good, great, artifacts] = values[..] else {
            panic!("invalid placement inputs: {input}");
        };
        let depth: i32 = depth.parse().unwrap();
        data.constants.floor_size = if mode == "5" { 0 } else { 2 };
        for upkeep in &mut state.artifact_upkeep {
            upkeep.created = false;
        }
        let live = cave_new(&data, &mut state, 5, 5).unwrap();
        let memory = cave_new(&data, &mut state, 5, 5).unwrap();
        state.cave = Some(live);
        let mut player = Player {
            r#class: Some(PlayerClassId(warrior as u32)),
            cave: Some(memory),
            depth: depth as i16,
            obj_k: Some(Box::default()),
            ..Player::default()
        };
        player.opts.opt[OPT_BIRTH_STACKING as usize] = true;
        player.opts.opt[OPT_BIRTH_NO_ARTIFACTS as usize] = artifacts != "1";
        let chunk = state.chunk_mut(live).unwrap();
        chunk.depth = depth;
        chunk.obj_rating = rating.parse().unwrap();
        chunk.squares[2][2].feat = if mode == "2" { FEAT_NONE } else { FEAT_FLOOR } as u8;

        let mut grid = GRID;
        let mut rng = Rng::default();
        match mode {
            "1" => grid.x = -1,
            "3" => {
                flag_on(&mut chunk.squares[2][2].info, SQUARE_SIZE, SQUARE_TRAP);
            }
            "4" => {
                let mut existing = Object::default();
                object_prep(
                    &data,
                    &mut rng,
                    &mut existing,
                    &data.object_kinds.records[1],
                    0,
                    Aspect::MINIMISE,
                );
                let mut item = Some(DetachedObject {
                    real: existing,
                    known: None,
                });
                let mut note = true;
                assert!(floor_carry(
                    &mut data,
                    &mut state,
                    &mut player,
                    &mut rng,
                    &mut messages,
                    &mut events,
                    live,
                    grid,
                    &mut item,
                    Some(&mut note)
                ));
            }
            "6" => square_set_mon(chunk, grid, -1),
            _ => {}
        }
        MAP_EVENTS.set(0);
        rng.rand_value = seed.parse().unwrap();
        place_object(
            &mut data,
            &mut state,
            &mut player,
            &mut rng,
            &mut messages,
            &mut events,
            live,
            grid,
            level.parse().unwrap(),
            good == "1",
            great == "1",
            ORIGIN_RUBBLE as u8,
            tval.parse().unwrap(),
        );
        let continuation = rng.rand_value;
        let next = rng.randint0(100_000);

        object_lists_check_integrity(&state, &player, live, Some(memory));
        let chunk = state.chunk(live).unwrap();
        let listed = chunk.objects.iter().flatten().count();
        let result = if square_in_bounds(chunk, grid) {
            square_object(chunk, grid).and_then(|id| chunk.object(id))
        } else {
            None
        };
        let (kind, number, index, origin, origin_depth, x, y, to_h, to_d, to_a, artifact) = result
            .map_or((0, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0), |item| {
                (
                    item.kind.unwrap().0,
                    item.number,
                    item.oidx,
                    item.origin,
                    item.origin_depth,
                    item.grid.x,
                    item.grid.y,
                    item.to_h,
                    item.to_d,
                    item.to_a,
                    item.artifact.map_or(0, |id| id.0),
                )
            });
        let created = state
            .artifact_upkeep
            .iter()
            .filter(|upkeep| upkeep.created)
            .count();
        let map_events = MAP_EVENTS.get();
        let rating = chunk.obj_rating;
        let good_item = u8::from(chunk.good_item);
        writeln!(actual, "{input}\t{listed}\t{kind}\t{number}\t{index}\t{origin}\t{origin_depth}\t{x}\t{y}\t{to_h}\t{to_d}\t{to_a}\t{artifact}\t{created}\t{map_events}\t{rating}\t{good_item}\t{continuation}\t{next}").unwrap();
        cave_free(&mut state, Some(&mut player), memory);
        player.cave = None;
        cave_free(&mut state, Some(&mut player), live);
        state.cave = None;
    }
    assert_eq!(actual, reference);
}
