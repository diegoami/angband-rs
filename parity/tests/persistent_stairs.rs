//! Ordinary and persistent staircase choices against the pinned C.

use std::ffi::{CStr, CString};

use angband::base::rand::{rand_state_init, Rng};
use angband::cave::{cave_new, random_staircase_terrain};
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::data::world::WorldLevel;
use angband::game::paths::Paths;
use angband::gen::chunk::chunk_list_add;
use angband::gen::ChunkList;
use angband::list::terrain::{FEAT_LESS, FEAT_MORE};
use angband::types::cave::{Connector, SQUARE_SIZE};
use angband::types::misc::{ConnectorId, Loc};

mod common;

fn save_level(
    data: &GameData,
    state: &mut GameState,
    levels: &mut ChunkList,
    name: &CStr,
    feature: i32,
    grid: Loc,
) {
    let id = cave_new(data, state, 7, 7).unwrap();
    let link = ConnectorId(state.connectors.len() as u32);
    state.connectors.push(Some(Connector {
        grid,
        feat: feature as u8,
        info: [0; SQUARE_SIZE],
        next: None,
    }));
    let chunk = state.chunk_mut(id).unwrap();
    chunk.name = Some(name.to_str().unwrap().to_owned());
    chunk.join = Some(link);
    chunk_list_add(levels, id);
}

#[test]
fn ordinary_staircase_selection_matches_the_pinned_c_levels_and_rng() {
    let user = common::TempDir::new("m6-persistent-stairs");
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
    let mut rows = include_str!("fixtures/persistent-stairs.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("seed\tmode\tdepth\tpersist\tquest\tforced\tfeature\tnext_rng")
    );
    let grid = Loc { x: 3, y: 3 };
    let offset = Loc { x: 3, y: 4 };
    for seed in [1, 17, 101, 2026, 65_535] {
        for mode in 0..15 {
            let depth = match mode {
                1 => 0,
                2 => i32::from(data.constants.max_depth) - 1,
                _ => 10,
            };
            let persist = mode >= 6;
            let quest = matches!(mode, 4 | 5);
            let forced = matches!(mode, 3 | 5);
            let above = matches!(mode, 6 | 8 | 9 | 11..=14);
            let below = matches!(mode, 7 | 8 | 10..=12);
            let above_depth = if matches!(mode, 6 | 8) { 9 } else { 8 };
            let below_depth = if matches!(mode, 7 | 8) { 11 } else { 12 };
            let connector_grid = if mode == 12 { offset } else { grid };
            let mut state = GameState::default();
            let mut saved = ChunkList::default();
            data.world.clear();
            if above {
                data.world.push(WorldLevel {
                    depth: above_depth,
                    name: c"above".into(),
                    up: None,
                    down: None,
                });
                if above_depth == 8 && mode != 13 {
                    let feat = if mode == 14 { FEAT_LESS } else { FEAT_MORE };
                    save_level(
                        &data,
                        &mut state,
                        &mut saved,
                        c"above",
                        feat,
                        connector_grid,
                    );
                }
            }
            if below {
                data.world.push(WorldLevel {
                    depth: below_depth,
                    name: c"below".into(),
                    up: None,
                    down: None,
                });
                if below_depth == 12 {
                    save_level(
                        &data,
                        &mut state,
                        &mut saved,
                        c"below",
                        FEAT_LESS,
                        connector_grid,
                    );
                }
            }
            let mut rng = Rng::default();
            rand_state_init(&mut rng, seed);
            rng.rand_quick = false;
            let feature = random_staircase_terrain(
                &data, &mut saved, &mut rng, &state, depth, persist, quest, forced, grid,
            );
            let actual = format!(
                "{seed}\t{mode}\t{depth}\t{}\t{}\t{}\t{feature}\t{}",
                u8::from(persist),
                u8::from(quest),
                u8::from(forced),
                rng.randint0(100_000)
            );
            assert_eq!(
                Some(actual.as_str()),
                rows.next(),
                "seed {seed}, mode {mode}"
            );
        }
    }
    assert_eq!(rows.next(), None);
}
