#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_off;
use crate::base::rand::rand_range;
use crate::base::types::{loc, loc_sum, rand_loc};
use crate::base::util::{quit, Log, Quit};
use crate::cave::map::cave_illuminate;
use crate::cave::square::{
    feat_is_shop, square_in_bounds, square_isfiery, square_isfloor, square_isperm, square_isrock,
    square_isshop, square_set_feat, square_set_mon, square_upgrade_mineral,
};
use crate::cave::{cave_free, cave_monster, cave_new, DDD, DDGRID};
use crate::game::world::is_daytime;
use crate::gen::chunk::{chunk_copy, chunk_find_name, chunk_list_remove};
use crate::gen::room::{draw_rectangle, fill_rectangle, generate_starburst_room};
use crate::gen::util::find_nearby_grid;
use crate::list::square_flags::{SQUARE_NONE, SQUARE_ROOM};
use crate::list::terrain::{
    FEAT_FLOOR, FEAT_GRANITE, FEAT_LAVA, FEAT_MAX, FEAT_MORE, FEAT_PASS_RUBBLE, FEAT_PERM,
    FEAT_RUBBLE,
};
use crate::mon::group::monster_group_start;
use crate::mon::make::pick_and_place_distant_monster;
use crate::mon::types::{Monster, MonsterGroupType::PRIMARY_GROUP};
use crate::mon::util::update_mon;
use crate::obj::types::Object;
use crate::player::types::{ChunkId, Player};
use crate::player::util::player_place;
use crate::types::cave::{Chunk, SQUARE_SIZE};
use crate::types::misc::{AngbandConstants, Loc, StreamerProfile};
use crate::types::state::{
    ChunkList, CommandQueue, EventBus, GameData, GameState, Messages, Paths, Rng,
};

/// Compute the inclusive northwest and southeast corners of a town lot.
/// Port of `src/gen-cave.c:get_lot_bounds:2263-2291`.
fn get_lot_bounds(
    constants: &AngbandConstants,
    crossroads: Loc,
    lot: Loc,
    lot_width: i32,
    lot_height: i32,
) -> (Loc, Loc) {
    if lot.x == 0 || lot.y == 0 {
        return (Loc::default(), Loc::default());
    }

    let (west, east) = if lot.x < 0 {
        (
            crossroads.x - 1 + lot.x * lot_width,
            crossroads.x - 2 + (lot.x + 1) * lot_width,
        )
    } else {
        (
            crossroads.x + 2 + (lot.x - 1) * lot_width,
            crossroads.x + 1 + lot.x * lot_width,
        )
    };
    let (north, south) = if lot.y < 0 {
        (
            crossroads.y + lot.y * lot_height,
            crossroads.y - 1 + (lot.y + 1) * lot_height,
        )
    } else {
        (
            crossroads.y + 2 + (lot.y - 1) * lot_height,
            crossroads.y + 1 + lot.y * lot_height,
        )
    };

    (
        Loc {
            x: west.max(2),
            y: north.max(2),
        },
        Loc {
            x: east.min(i32::from(constants.town_wid) - 3),
            y: south.min(i32::from(constants.town_hgt) - 3),
        },
    )
}

/// Port of `src/gen-cave.c:lot_is_clear:2293-2313`.
fn lot_is_clear(
    data: &GameData,
    chunk: &Chunk<Object, Monster>,
    crossroads: Loc,
    lot: Loc,
    lot_width: i32,
    lot_height: i32,
) -> bool {
    let (nw, se) = get_lot_bounds(&data.constants, crossroads, lot, lot_width, lot_height);
    if se.x - nw.x < lot_width - 1 || se.y - nw.y < lot_height - 1 {
        return false;
    }
    (nw.x..=se.x).all(|x| (nw.y..=se.y).all(|y| square_isfloor(data, chunk, Loc { x, y })))
}

/// Port of `src/gen-cave.c:lot_has_shop:2315-2331`.
fn lot_has_shop(
    data: &GameData,
    chunk: &Chunk<Object, Monster>,
    crossroads: Loc,
    lot: Loc,
    lot_width: i32,
    lot_height: i32,
) -> bool {
    let (nw, se) = get_lot_bounds(&data.constants, crossroads, lot, lot_width, lot_height);
    (nw.x..=se.x).any(|x| (nw.y..=se.y).any(|y| square_isshop(data, chunk, Loc { x, y })))
}

#[test]
fn town_lots_match_pinned_c_bounds_and_terrain_checks() {
    use crate::base::bitflag::flag_on;
    use crate::cave::cave_new;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_GRANITE, FEAT_STORE_GENERAL};
    use crate::list::terrain_flags::{TF_FLOOR, TF_SHOP};
    use crate::types::cave::Feature;
    use crate::types::cave::TF_SIZE;
    use crate::types::state::GameState;

    let mut data = GameData::default();
    data.constants.town_hgt = 20;
    data.constants.town_wid = 30;
    data.features = vec![Feature::default(); FEAT_GRANITE as usize + 1];
    flag_on(
        &mut data.features[FEAT_FLOOR as usize].flags,
        TF_SIZE,
        TF_FLOOR,
    );
    flag_on(
        &mut data.features[FEAT_STORE_GENERAL as usize].flags,
        TF_SIZE,
        TF_SHOP,
    );

    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 20, 30).unwrap();
    let chunk = state.chunk_mut(chunk).unwrap();
    let crossroads = Loc { x: 15, y: 10 };
    let mut rows = include_str!("../../../parity/tests/fixtures/town-lots.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("mode	x	y	west	north	east	south	clear	shop")
    );
    for mode in 0..3 {
        for row in &mut chunk.squares {
            for square in row {
                square.feat = FEAT_FLOOR as u8;
            }
        }
        if mode == 1 {
            chunk.squares[7][10].feat = FEAT_GRANITE as u8;
        }
        if mode == 2 {
            chunk.squares[12][17].feat = FEAT_STORE_GENERAL as u8;
        }
        for y in -4..=4 {
            for x in -4..=4 {
                let lot = Loc { x, y };
                let (nw, se) = get_lot_bounds(&data.constants, crossroads, lot, 6, 4);
                let actual = format!(
                    "{mode}	{x}	{y}	{}	{}	{}	{}	{}	{}",
                    nw.x,
                    nw.y,
                    se.x,
                    se.y,
                    i32::from(lot_is_clear(&data, chunk, crossroads, lot, 6, 4)),
                    i32::from(lot_has_shop(&data, chunk, crossroads, lot, 6, 4))
                );
                assert_eq!(rows.next(), Some(actual.as_str()));
            }
        }
    }
    assert_eq!(rows.next(), None);
}

/// Build a town store and place its entrance at the selected grid.
/// Port of `src/gen-cave.c:build_store:2342-2479`.
fn build_store(
    data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    events: &mut EventBus,
    state: &mut GameState,
    chunk: ChunkId,
    shop: i32,
    crossroads: Loc,
    lot: Loc,
    lot_width: i32,
    lot_height: i32,
) {
    // The pinned MIN/MAX macros evaluate the random operand again when it wins.
    macro_rules! min_draw {
        ($bound:expr, $draw:expr) => {{
            let bound = $bound;
            if bound > $draw {
                $draw
            } else {
                bound
            }
        }};
    }
    macro_rules! max_draw {
        ($bound:expr, $draw:expr) => {{
            let bound = $bound;
            if bound < $draw {
                $draw
            } else {
                bound
            }
        }};
    }

    let (nw, se) = get_lot_bounds(&data.constants, crossroads, lot, lot_width, lot_height);
    let chunk_ref = state.chunk(chunk).expect("the town chunk");
    let floor_at = |x, y| square_isfloor(data, chunk_ref, loc(x, y));
    let mut door = Loc::default();
    let (mut west, mut north, mut east, mut south);

    if lot.x < -1 || lot.x > 1 {
        if lot.y == -1 {
            door.y = max_draw!(nw.y + 1, se.y - rng.randint0(2));
            south = door.y;
            north = door.y - 2;
        } else {
            door.y = min_draw!(se.y - 1, nw.y + rng.randint0(2));
            north = door.y;
            south = door.y + 2;
        }
        door.x = rand_range(rng, nw.x + 1, se.x - 2);
        west = rand_range(rng, nw.x.max(door.x - 2), door.x);
        if !floor_at(west - 1, door.y) {
            west += 1;
            door.x = door.x.max(west);
        }
        east = rand_range(rng, west + 2, (door.x + 2).min(se.x));
        if east - west > 1 && !floor_at(east + 1, door.y) {
            east -= 1;
            door.x = door.x.min(east);
        }
    } else if lot.y < -1 || lot.y > 1 {
        if lot.x == -1 {
            door.x = max_draw!(nw.x + 1, se.x - rng.randint0(2) - rng.randint0(2));
            east = door.x;
            west = door.x - 2;
        } else {
            door.x = min_draw!(se.x - 1, nw.x + rng.randint0(2) + rng.randint0(2));
            west = door.x;
            east = door.x + 2;
        }
        door.y = rand_range(rng, nw.y, se.y - 1);
        north = rand_range(rng, nw.y.max(door.y - 2), door.y);
        if !floor_at(door.x, north - 1) {
            north += 1;
            door.y = door.y.max(north);
        }
        south = rand_range(rng, (north + 1).max(door.y), se.y.min(door.y + 2));
        if south - north > 1 && !floor_at(door.x, south + 1) {
            south -= 1;
            door.y = door.y.min(south);
        }
    } else {
        if lot.x < 0 {
            door.x = se.x - 1 - rng.randint0(2);
            east = min_draw!(se.x, door.x + rng.randint0(2));
            west = rand_range(rng, nw.x.max(door.x - 2), east - 2);
        } else {
            door.x = nw.x + 1 + rng.randint0(2);
            west = max_draw!(nw.x, door.x - rng.randint0(2));
            east = rand_range(rng, west + 2, se.x.min(door.x + 2));
        }
        if lot.y < 0 {
            door.y = se.y - rng.randint0(2);
            south = door.y;
            if east == door.x || west == door.x {
                south += rng.randint0(2);
            }
            north = nw.y.max(door.y - 2);
            if south - north > 1 && !floor_at(door.x, north - 1) {
                north += 1;
                door.y = north.max(door.y);
            }
        } else {
            door.y = nw.y + rng.randint0(2);
            north = door.y;
            if east == door.x || west == door.x {
                north -= rng.randint0(2);
            }
            south = se.y.min(door.y + 2);
            if south - north > 1 && !floor_at(door.x, south + 1) {
                south -= 1;
                door.y = south.min(door.y);
            }
        }
        if lot.x < 0 && east - west > 1 && !floor_at(west - 1, door.y) {
            west += 1;
            door.x = west.max(door.x);
        } else if lot.x > 0 && east - west > 1 && !floor_at(east + 1, door.y) {
            east -= 1;
            door.x = east.min(door.x);
        }
    }

    fill_rectangle(
        data,
        player,
        rng,
        messages,
        events,
        state,
        chunk,
        north.max(nw.y),
        west.max(nw.x),
        south.min(se.y),
        east.min(se.x),
        FEAT_PERM,
        SQUARE_NONE,
    );
    for feat in 0..FEAT_MAX {
        if feat_is_shop(data, feat) && i32::from(data.features[feat as usize].shopnum) == shop + 1 {
            square_set_feat(
                data, player, rng, messages, events, state, chunk, door, feat,
            );
        }
    }
}

/// Place a ruined building and rubble in a town lot.
/// Port of `src/gen-cave.c:build_ruin:2481-2528`.
fn build_ruin(
    data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    events: &mut EventBus,
    state: &mut GameState,
    chunk: ChunkId,
    crossroads: Loc,
    lot: Loc,
    lot_width: i32,
    lot_height: i32,
) {
    let (nw, se) = get_lot_bounds(&data.constants, crossroads, lot, lot_width, lot_height);
    if se.x - nw.x < 1 || se.y - nw.y < 1 {
        return;
    }
    let width = rand_range(rng, 1, lot_width - 2);
    let height = rand_range(rng, 1, lot_height - 2);
    let offset_x = rand_range(rng, 1, lot_width - 1 - width);
    let offset_y = rand_range(rng, 1, lot_height - 1 - height);
    let west = nw.x + offset_x;
    let north = nw.y + offset_y;
    let south = se.y - (lot_height - (height + offset_y));
    let east = se.x - (lot_width - (width + offset_x));
    fill_rectangle(
        data,
        player,
        rng,
        messages,
        events,
        state,
        chunk,
        north,
        west,
        south,
        east,
        FEAT_GRANITE,
        SQUARE_NONE,
    );

    for x in nw.x..=se.x {
        for y in nw.y..=se.y {
            let grid = loc(x, y);
            let feature = if (west..=east).contains(&x) && (north..=south).contains(&y) {
                (rng.randint0(4) == 0).then_some(FEAT_RUBBLE)
            } else {
                let c = state.chunk(chunk).expect("the town chunk");
                let perm_at = |x, y| square_isperm(data, c, loc(x, y));
                (rng.randint0(3) == 0
                    && square_isfloor(data, c, grid)
                    && (x > nw.x || x == 2 || !perm_at(x - 1, y))
                    && (x < se.x
                        || x == i32::from(data.constants.town_wid) - 2
                        || !perm_at(x + 1, y))
                    && (y > nw.y || y == 2 || !perm_at(x, y - 1))
                    && (y < se.y
                        || y == i32::from(data.constants.town_hgt) - 2
                        || !perm_at(x, y + 1)))
                .then_some(FEAT_PASS_RUBBLE)
            };
            if let Some(feature) = feature {
                square_set_feat(
                    data, player, rng, messages, events, state, chunk, grid, feature,
                );
            }
        }
    }
}

#[test]
fn town_store_and_ruin_placement_matches_pinned_c_changes() {
    use crate::base::bitflag::flag_on;
    use crate::base::rand::rand_state_init;
    use crate::cave::cave_new;
    use crate::list::square_flags::SQUARE_WALL_OUTER;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_HOME, FEAT_STORE_GENERAL};
    use crate::list::terrain_flags::{TF_FLOOR, TF_PERMANENT, TF_ROCK, TF_SHOP};
    use crate::types::cave::{Feature, SQUARE_SIZE, TF_SIZE};

    const WIDTH: i32 = 38;
    const HEIGHT: i32 = 24;
    let mut data = GameData {
        features: vec![Feature::default(); FEAT_MAX as usize],
        ..GameData::default()
    };
    data.constants.town_wid = WIDTH as u16;
    data.constants.town_hgt = HEIGHT as u16;
    flag_on(
        &mut data.features[FEAT_FLOOR as usize].flags,
        TF_SIZE,
        TF_FLOOR,
    );
    flag_on(
        &mut data.features[FEAT_PERM as usize].flags,
        TF_SIZE,
        TF_PERMANENT,
    );
    for feat in [FEAT_GRANITE, FEAT_PERM, FEAT_RUBBLE, FEAT_PASS_RUBBLE] {
        flag_on(&mut data.features[feat as usize].flags, TF_SIZE, TF_ROCK);
    }
    for feat in FEAT_STORE_GENERAL..=FEAT_HOME {
        let entry = &mut data.features[feat as usize];
        flag_on(&mut entry.flags, TF_SIZE, TF_SHOP);
        flag_on(&mut entry.flags, TF_SIZE, TF_PERMANENT);
        entry.shopnum = (feat - FEAT_STORE_GENERAL + 1) as u8;
    }
    let mut rng = Rng::default();
    let mut player = Player::default();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let crossroads = loc(18, 11);
    let lots = [
        (-2, -1),
        (2, 1),
        (-1, -2),
        (1, 2),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (1, 1),
        (-2, 1),
        (2, -1),
        (-4, -1),
        (3, 1),
    ];
    let expected = include_str!("../../../parity/tests/fixtures/town-buildings.tsv");
    let mut rows = expected.lines();
    assert_eq!(rows.next(), Some("case\ty\tx\tvalue\tflags"));
    let mut case = 0;
    for seed in [1, 17, 101, 2026, 65535] {
        for (shop, (x, y)) in lots.into_iter().enumerate() {
            let lot = loc(x, y);
            let (nw, se) = get_lot_bounds(&data.constants, crossroads, lot, 6, 4);
            for blocked in [false, true] {
                let mut state = GameState::default();
                let id = cave_new(&data, &mut state, HEIGHT, WIDTH).unwrap();
                let chunk = state.chunk_mut(id).unwrap();
                for y in 0..HEIGHT {
                    for x in 0..WIDTH {
                        let neighbor = ((x == nw.x - 1 || x == se.x + 1) && y == (nw.y + se.y) / 2)
                            || ((y == nw.y - 1 || y == se.y + 1) && x == (nw.x + se.x) / 2);
                        let feat = if blocked && neighbor {
                            FEAT_PERM
                        } else {
                            FEAT_FLOOR
                        };
                        let tile = &mut chunk.squares[y as usize][x as usize];
                        tile.feat = feat as u8;
                        chunk.feat_count[feat as usize] += 1;
                        if (x + y) % 3 == 0 {
                            flag_on(&mut tile.info, SQUARE_SIZE, SQUARE_WALL_OUTER);
                        }
                    }
                }
                let before = chunk.squares.clone();
                rand_state_init(&mut rng, seed);
                rng.rand_quick = false;
                if shop < 8 {
                    build_store(
                        &mut data,
                        &mut player,
                        &mut rng,
                        &mut messages,
                        &mut events,
                        &mut state,
                        id,
                        shop as i32,
                        crossroads,
                        lot,
                        6,
                        4,
                    );
                } else {
                    build_ruin(
                        &mut data,
                        &mut player,
                        &mut rng,
                        &mut messages,
                        &mut events,
                        &mut state,
                        id,
                        crossroads,
                        lot,
                        6,
                        4,
                    );
                }
                let chunk = state.chunk(id).unwrap();
                let context = format!("seed {seed}, lot {lot:?}, blocked {blocked}");
                check_town_terrain_snapshot(
                    &mut rows,
                    case,
                    rng.randint0(100000),
                    chunk,
                    &before,
                    &context,
                );
                case += 1;
            }
        }
    }
    assert_eq!(rows.next(), None);
}

/// Cut a vein through granite using the current generation profile.
/// Port of `src/gen-cave.c:build_streamer:107-143`.
fn build_streamer(
    data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    events: &mut EventBus,
    state: &mut GameState,
    chunk: ChunkId,
    profile: &StreamerProfile,
    feat: i32,
    chance: i32,
) {
    let c = state.chunk(chunk).expect("the generation chunk");
    let mut grid = rand_loc(rng, loc(c.width / 2, c.height / 2), 15, 10);
    let direction = DDD[rng.randint0(8) as usize] as usize;
    loop {
        let mut change = Loc::default();
        for _ in 0..profile.den {
            let c = state.chunk(chunk).expect("the generation chunk");
            find_nearby_grid(rng, c, Some(&mut change), grid, profile.rng, profile.rng);
            if square_in_bounds(c, change) && square_isrock(data, c, change) {
                square_set_feat(
                    data, player, rng, messages, events, state, chunk, change, feat,
                );
                if rng.one_in_(chance) {
                    square_upgrade_mineral(
                        data, player, rng, messages, events, state, chunk, change,
                    );
                }
            }
        }
        grid = loc_sum(grid, DDGRID[direction]);
        if !square_in_bounds(state.chunk(chunk).expect("the generation chunk"), grid) {
            break;
        }
    }
}

#[cfg(test)]
fn check_town_terrain_snapshot(
    rows: &mut std::str::Lines<'_>,
    case: i32,
    next_draw: i32,
    chunk: &Chunk<Object, Monster>,
    before: &[Vec<crate::types::cave::Square>],
    context: &str,
) {
    use std::fmt::Write;

    let mut check = |actual: String| {
        assert_eq!(Some(actual.as_str()), rows.next(), "{context}");
    };
    check(format!("{case}\t-2\t-2\t{next_draw}\t-"));
    for (feat, count) in chunk.feat_count.iter().take(FEAT_MAX as usize).enumerate() {
        if *count > 0 {
            check(format!("{case}\t-1\t{feat}\t{count}\t-"));
        }
    }
    for (y, (current, old)) in chunk.squares.iter().zip(before).enumerate() {
        for (x, (tile, old_tile)) in current.iter().zip(old).enumerate() {
            if tile.feat == old_tile.feat && tile.info == old_tile.info {
                continue;
            }
            let mut record = format!("{case}\t{y}\t{x}\t{}\t", tile.feat);
            for flag in tile.info {
                write!(record, "{flag:02x}").unwrap();
            }
            check(record);
        }
    }
}

#[test]
fn town_streamers_match_the_pinned_c_changes_and_rng() {
    use crate::base::bitflag::flag_on;
    use crate::base::rand::rand_state_init;
    use crate::cave::cave_new;
    use crate::list::square_flags::SQUARE_WALL_OUTER;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_LAVA, FEAT_MAGMA, FEAT_QUARTZ, FEAT_SECRET};
    use crate::list::terrain_flags::{TF_BRIGHT, TF_DOOR_ANY, TF_GRANITE};
    use crate::types::cave::{Feature, SQUARE_SIZE, TF_SIZE};

    let mut data = GameData {
        features: vec![Feature::default(); FEAT_MAX as usize],
        ..GameData::default()
    };
    for feat in [FEAT_GRANITE, FEAT_SECRET] {
        flag_on(&mut data.features[feat as usize].flags, TF_SIZE, TF_GRANITE);
    }
    flag_on(
        &mut data.features[FEAT_SECRET as usize].flags,
        TF_SIZE,
        TF_DOOR_ANY,
    );
    flag_on(
        &mut data.features[FEAT_LAVA as usize].flags,
        TF_SIZE,
        TF_BRIGHT,
    );

    let mut rng = Rng::default();
    let mut player = Player::default();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let expected = include_str!("../../../parity/tests/fixtures/terrain-streamers.tsv");
    let mut rows = expected.lines();
    assert_eq!(rows.next(), Some("case\ty\tx\tvalue\tflags"));
    let mut case = 0;
    for seed in [1, 17, 101, 2026, 65535] {
        for (feat, chance) in [(FEAT_LAVA, 0), (FEAT_MAGMA, 3), (FEAT_QUARTZ, 1)] {
            for (den, spread) in [(1, 0), (1, 1), (3, 2), (7, 3)] {
                let mut state = GameState::default();
                let id = cave_new(&data, &mut state, 24, 38).unwrap();
                let c = state.chunk_mut(id).unwrap();
                for y in 0..24 {
                    for x in 0..38 {
                        let feature = if x == 0 || y == 0 || x == 37 || y == 23 {
                            FEAT_PERM
                        } else if (x + 2 * y) % 13 == 0 {
                            FEAT_SECRET
                        } else if y == 8 || x % 9 == 0 {
                            FEAT_FLOOR
                        } else {
                            FEAT_GRANITE
                        };
                        let tile = &mut c.squares[y][x];
                        tile.feat = feature as u8;
                        c.feat_count[feature as usize] += 1;
                        if (x + y) % 3 == 0 {
                            flag_on(&mut tile.info, SQUARE_SIZE, SQUARE_WALL_OUTER);
                        }
                    }
                }
                let before = c.squares.clone();
                let profile = StreamerProfile {
                    den,
                    rng: spread,
                    ..StreamerProfile::default()
                };
                rand_state_init(&mut rng, seed);
                rng.rand_quick = false;
                build_streamer(
                    &mut data,
                    &mut player,
                    &mut rng,
                    &mut messages,
                    &mut events,
                    &mut state,
                    id,
                    &profile,
                    feat,
                    chance,
                );
                let context =
                    format!("seed {seed}, terrain {feat}, density {den}, spread {spread}");
                check_town_terrain_snapshot(
                    &mut rows,
                    case,
                    rng.randint0(100000),
                    state.chunk(id).unwrap(),
                    &before,
                    &context,
                );
                case += 1;
            }
        }
    }
    assert_eq!(rows.next(), None);
}

/// Build the first town on a new chunk, then place the character on its stairs.
/// Port of `src/gen-cave.c:town_gen_layout:2534-2674`.
fn town_gen_layout(
    data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    events: &mut EventBus,
    state: &mut GameState,
    chunk: ChunkId,
    profile: &StreamerProfile,
) {
    const MAX_ATTEMPTS: i32 = 100;
    const LOT_WIDTH: i32 = 6;
    const LOT_HEIGHT: i32 = 4;
    const RUINS_PERCENT: i32 = 80;

    let lava = 3 + rng.randint0(3);
    let mut max_store_y = 0;
    let mut min_store_x = i32::from(data.constants.town_wid);
    let mut max_store_x = 0;
    let town_width = i32::from(data.constants.town_wid);
    let town_height = i32::from(data.constants.town_hgt);
    let cave = state.chunk(chunk).expect("a town chunk");
    let (width, height) = (cave.width, cave.height);

    draw_rectangle(
        data,
        player,
        rng,
        messages,
        events,
        state,
        chunk,
        0,
        0,
        height - 1,
        width - 1,
        FEAT_PERM,
        SQUARE_NONE,
        true,
    );
    let (stairs, crossroads) = loop {
        fill_rectangle(
            data,
            player,
            rng,
            messages,
            events,
            state,
            chunk,
            1,
            1,
            height - 2,
            width - 2,
            FEAT_GRANITE,
            SQUARE_NONE,
        );
        for _ in 0..3 + lava {
            build_streamer(
                data, player, rng, messages, events, state, chunk, profile, FEAT_LAVA, 0,
            );
        }
        generate_starburst_room(
            data,
            player,
            rng,
            messages,
            events,
            state,
            chunk,
            0,
            0,
            height - 1,
            width - 1,
            false,
            FEAT_FLOOR,
            false,
        );
        let cave = state.chunk_mut(chunk).expect("a town chunk");
        for row in &mut cave.squares[1..height as usize - 1] {
            for square in &mut row[1..width as usize - 1] {
                flag_off(&mut square.info, SQUARE_SIZE, SQUARE_ROOM);
            }
        }

        let mut stairs = loc(rng.rand_spread(town_width / 2, town_width / 6), 1);
        while !square_isfloor(data, cave, stairs) && stairs.y < town_height / 4 {
            stairs.y += 1;
        }
        if stairs.y >= town_height / 4 {
            continue;
        }
        for x in stairs.x - 1..=stairs.x + 1 {
            for y in stairs.y - 1..=stairs.y + 1 {
                let grid = loc(x, y);
                let cave = state.chunk(chunk).expect("a town chunk");
                if square_isfiery(data, cave, grid) {
                    square_set_feat(
                        data,
                        player,
                        rng,
                        messages,
                        events,
                        state,
                        chunk,
                        grid,
                        FEAT_GRANITE,
                    );
                }
            }
        }
        let crossroads = loc(
            stairs.x,
            town_height / 2 - rng.randint0(town_height / 4) + rng.randint0(town_height / 8),
        );
        let min_lot_x = -crossroads.x / LOT_WIDTH;
        let max_lot_x = (town_width - crossroads.x) / LOT_WIDTH;
        let min_lot_y = -crossroads.y / LOT_HEIGHT;
        let max_lot_y = (town_height - crossroads.y) / LOT_HEIGHT;

        let mut attempts = 0;
        for store in 0..i32::from(data.constants.store_max) {
            let mut lot = Loc::default();
            while attempts < MAX_ATTEMPTS {
                attempts += 1;
                lot = if rng.randint0(2) != 0 {
                    loc(
                        rand_range(rng, min_lot_x, max_lot_x),
                        if rng.randint0(2) != 0 { 1 } else { -1 },
                    )
                } else {
                    loc(
                        if rng.randint0(2) != 0 { 1 } else { -1 },
                        rand_range(rng, min_lot_y, max_lot_y),
                    )
                };
                if lot.y == 0 || lot.x == 0 {
                    continue;
                }
                let cave = state.chunk(chunk).expect("a town chunk");
                if lot_is_clear(data, cave, crossroads, lot, LOT_WIDTH, LOT_HEIGHT) {
                    break;
                }
            }
            if attempts >= MAX_ATTEMPTS {
                break;
            }

            max_store_y = max_store_y.max(crossroads.y + LOT_HEIGHT * lot.y);
            min_store_x = min_store_x.min(crossroads.x + LOT_WIDTH * lot.x);
            max_store_x = max_store_x.max(crossroads.x + LOT_WIDTH * lot.x);
            build_store(
                data, player, rng, messages, events, state, chunk, store, crossroads, lot,
                LOT_WIDTH, LOT_HEIGHT,
            );
        }
        if attempts >= MAX_ATTEMPTS {
            // The street extents accumulate across attempts in the pinned generator.
            continue;
        }

        for x in (min_lot_x..=max_lot_x).filter(|&x| x != 0) {
            for y in (min_lot_y..=max_lot_y).filter(|&y| y != 0) {
                if rng.randint0(100) > RUINS_PERCENT {
                    continue;
                }
                let cave = state.chunk(chunk).expect("a town chunk");
                if rng.one_in_(2)
                    && !lot_has_shop(data, cave, crossroads, loc(x, y), LOT_WIDTH, LOT_HEIGHT)
                {
                    build_ruin(
                        data,
                        player,
                        rng,
                        messages,
                        events,
                        state,
                        chunk,
                        crossroads,
                        loc(x, y),
                        LOT_WIDTH,
                        LOT_HEIGHT,
                    );
                }
            }
        }
        break (stairs, crossroads);
    };

    square_set_feat(
        data,
        player,
        rng,
        messages,
        events,
        state,
        chunk,
        loc(stairs.x, stairs.y + 1),
        FEAT_FLOOR,
    );
    fill_rectangle(
        data,
        player,
        rng,
        messages,
        events,
        state,
        chunk,
        stairs.y + 2,
        stairs.x - 1,
        max_store_y,
        stairs.x + 1,
        FEAT_FLOOR,
        SQUARE_NONE,
    );
    fill_rectangle(
        data,
        player,
        rng,
        messages,
        events,
        state,
        chunk,
        crossroads.y,
        min_store_x,
        crossroads.y + 1,
        max_store_x,
        FEAT_FLOOR,
        SQUARE_NONE,
    );
    square_set_feat(
        data, player, rng, messages, events, state, chunk, stairs, FEAT_MORE,
    );
    player_place(state.chunk_mut(chunk), Some(player), stairs);
}

#[test]
fn first_town_layout_matches_pinned_c_tiles_player_and_rng() {
    use crate::base::rand::rand_state_init;
    use crate::cave::cave_new;
    use crate::data::gamedata::GameSeeds;
    use crate::types::state::Paths;
    use std::ffi::CString;
    use std::path::Path;

    let gamedata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let user = std::env::temp_dir().join(format!("angband-town-layout-{}", std::process::id()));
    std::fs::create_dir_all(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
    std::fs::remove_dir_all(user).unwrap();
    let profile = data
        .cave_profiles
        .iter()
        .find(|profile| profile.name.as_deref() == Some(c"town"))
        .unwrap()
        .str
        .clone();

    let mut rng = Rng::default();
    let mut messages = Messages::default();
    crate::game::message::messages_init(&mut messages);
    let mut events = EventBus::default();
    let fixture = include_str!("../../../parity/tests/fixtures/town-layout.tsv");
    let mut cases = 0;
    for line in fixture.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let seed = fields[0].parse().unwrap();
        let number = |column: usize| fields[column].parse::<i32>().unwrap();
        let (width, height) = (number(1), number(2));
        assert_eq!(
            (width, height),
            (
                i32::from(data.constants.town_wid),
                i32::from(data.constants.town_hgt)
            )
        );
        let mut player = Player::default();
        let mut state = GameState::default();
        let id = cave_new(&data, &mut state, height, width).unwrap();
        rng.rand_quick = false;
        rand_state_init(&mut rng, seed);
        town_gen_layout(
            &mut data,
            &mut player,
            &mut rng,
            &mut messages,
            &mut events,
            &mut state,
            id,
            &profile,
        );
        assert_eq!(
            player.grid,
            loc(number(3), number(4)),
            "seed {seed}: player grid"
        );
        assert_eq!(
            rng.randint0(100000),
            number(5),
            "seed {seed}: next RNG draw"
        );

        let chunk = state.chunk(id).unwrap();
        let mut cells = chunk.squares.iter().flatten().enumerate();
        let mut totals = vec![0; chunk.feat_count.len()];
        for run in fields[6].split(',') {
            let mut fields = run.split(':');
            let count = fields.next().unwrap().parse::<i32>().unwrap();
            let terrain = fields.next().unwrap().parse::<u8>().unwrap();
            let monster = fields.next().unwrap().parse::<i16>().unwrap();
            let hex = fields.next().unwrap();
            let flags: [u8; SQUARE_SIZE] = std::array::from_fn(|byte| {
                u8::from_str_radix(&hex[2 * byte..2 * byte + 2], 16).unwrap()
            });
            for _ in 0..count {
                let (index, square) = cells.next().expect("a tile for every oracle tile");
                assert_eq!(
                    (square.feat, square.mon, square.info),
                    (terrain, monster, flags),
                    "seed {seed}, grid ({}, {})",
                    index % width as usize,
                    index / width as usize,
                );
            }
            totals[terrain as usize] += count;
        }
        assert!(cells.next().is_none(), "seed {seed}: extra tiles");
        assert_eq!(chunk.feat_count, totals, "seed {seed}: terrain counts");
        cases += 1;
    }
    assert_eq!(cases, 10);
}

/// Generate a new town or restore the saved terrain, then light and populate it.
/// Port of `src/gen-cave.c:town_gen:2684-2736`.
pub fn town_gen(
    paths: &Paths,
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    profile: &StreamerProfile,
    chunk_list: &mut ChunkList,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    log: &mut dyn Log,
    _min_height: i32,
    _min_width: i32,
    _p_error: Option<&mut Option<&'static std::ffi::CStr>>,
    seasonal_allowed: bool,
) -> Result<Option<ChunkId>, Quit> {
    let daytime = is_daytime(game_data, game_state);
    let residents = if daytime {
        game_data.constants.town_monsters_day
    } else {
        game_data.constants.town_monsters_night
    };
    let saved = chunk_find_name(chunk_list, game_state, Some(c"Town"));
    let town = cave_new(
        game_data,
        game_state,
        i32::from(game_data.constants.town_hgt),
        i32::from(game_data.constants.town_wid),
    )
    .ok_or_else(|| quit(log, Some(c"Out of memory!")))?;

    let depth = saved.map_or(i32::from(player.depth), |old| {
        game_state.chunk(old).expect("the saved town").depth
    });
    game_state.chunk_mut(town).expect("the new town").depth = depth;
    if let Some(old) = saved {
        let saved_town = game_state.chunk(old).expect("the saved town");
        let stairs = saved_town.squares.iter().enumerate().find_map(|(y, row)| {
            row.iter()
                .position(|tile| i32::from(tile.feat) == FEAT_MORE)
                .map(|x| loc(x as i32, y as i32))
        });
        let Some(stairs) = stairs else {
            cave_free(game_state, Some(player), town);
            return Err(quit(log, Some(c"Saved town is missing its down stair.")));
        };
        if !chunk_copy(
            game_data,
            game_state,
            log,
            town,
            Some(player),
            old,
            0,
            0,
            0,
            false,
        ) {
            cave_free(game_state, Some(player), town);
            return Err(quit(log, Some(c"chunk_copy() level bounds failed!")));
        }
        chunk_list_remove(chunk_list, game_state, Some(c"Town"));
        cave_free(game_state, Some(player), old);
        player_place(game_state.chunk_mut(town), Some(player), stairs);
    } else {
        town_gen_layout(
            game_data, player, rng, messages, event_bus, game_state, town, profile,
        );
    }

    cave_illuminate(game_data, game_state, player, town, daytime);
    for _ in 0..residents {
        pick_and_place_distant_monster(
            paths,
            game_data,
            player,
            rng,
            messages,
            command_queue,
            event_bus,
            game_state,
            log,
            town,
            player.grid,
            3,
            true,
            depth,
            seasonal_allowed,
        );
    }
    Ok(Some(town))
}

/// Generate the arena around the player and a copy of the tracked opponent.
/// Port of `src/gen-cave.c:arena_gen:4010-4046`.
pub fn arena_gen(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    events: &mut EventBus,
    min_height: i32,
    min_width: i32,
) -> Option<ChunkId> {
    if min_height < 3 || min_width < 3 {
        return None;
    }
    let target = player.upkeep.health_who?;
    let slot = u16::try_from(target.0).ok()?;
    if slot >= game_data.constants.level_monster_max {
        return None;
    }
    let old_level = game_state.chunk(game_state.cave?)?;
    let mut opponent = cave_monster(old_level, i32::from(target.0))
        .filter(|monster| monster.race.is_some())?
        .clone();

    let arena = cave_new(game_data, game_state, min_height, min_width)?;
    let chunk = game_state.chunk_mut(arena).expect("new arena exists");
    chunk.depth = i32::from(player.depth);
    chunk.name = Some("arena".to_owned());

    fill_rectangle(
        game_data,
        player,
        rng,
        messages,
        events,
        game_state,
        arena,
        0,
        0,
        min_height - 1,
        min_width - 1,
        FEAT_FLOOR,
        SQUARE_NONE,
    );
    draw_rectangle(
        game_data,
        player,
        rng,
        messages,
        events,
        game_state,
        arena,
        0,
        0,
        min_height - 1,
        min_width - 1,
        FEAT_PERM,
        SQUARE_NONE,
        true,
    );

    let chunk = game_state.chunk_mut(arena).expect("new arena exists");
    player_place(Some(chunk), Some(player), loc(1, min_height - 2));
    opponent.grid = loc(min_width - 2, 1);
    square_set_mon(chunk, opponent.grid, i32::from(target.0));
    chunk.monsters[usize::from(slot)] = Some(opponent);
    chunk.mon_max = slot + 1;
    chunk.mon_cnt = 1;

    update_mon(
        game_data,
        player,
        command_queue,
        events,
        game_state,
        target,
        arena,
        true,
    );

    // Health tracking uses the same slot number on both levels. The original
    // monster and its held objects remain in the old chunk.
    let chunk = game_state.chunk_mut(arena).expect("new arena exists");
    chunk.monsters[usize::from(slot)]
        .as_mut()
        .expect("copied monster")
        .held_obj = None;
    monster_group_start(game_data, chunk, target, PRIMARY_GROUP);
    Some(arena)
}

// BEGIN GENERATED SIGNATURE STUBS

/// Generate a new dungeon level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// This level builder ignores the minimum height and width.
/// Port of `src/gen-cave.c:classic_gen:1139-1331`.
pub fn classic_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Build a labyrinth level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:labyrinth_gen:1523-1619`.
pub fn labyrinth_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    dun: &'a crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Make sure that all the regions of the dungeon are connected.
/// \param c is the current chunk
/// \param allow_vault_disconnect will, if true, allows vaults to be included in
/// path planning which can leave regions disconnected
///
/// This function colors each connected region of the dungeon, then uses that
/// information to join them into one conected region.
/// Port of `src/gen-cave.c:ensure_connectedness:2086-2096`.
pub fn ensure_connectedness(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    allow_vault_disconnect: bool,
) {
    todo!()
}
/// Make a cavern level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:cavern_gen:2187-2248`.
pub fn cavern_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a new dungeon level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
///
/// This is sample code to illustrate some of the new dungeon generation
/// methods; I think it actually produces quite nice levels.  New stuff:
///
/// - different sized levels
/// - independence from block size: the block size can be set to any number
/// from 1 (no blocks) to about 15; beyond that it struggles to generate
/// enough floor space
/// - the find_space function, called from the room builder functions, allows
/// the room to find space for itself rather than the generation algorithm
/// allocating it; this helps because the room knows better what size it is
/// - a count is now kept of grids of the various terrains, allowing dungeon
/// generation to terminate when enough floor is generated
/// - there are three new room types - huge rooms, rooms of chambers
/// and interesting rooms - as well as many new vaults
/// - there is the ability to place specific monsters and objects in vaults and
/// interesting rooms, as well as to make general monster restrictions in
/// areas or the whole dungeon
/// Port of `src/gen-cave.c:modified_gen:2892-2982`.
pub fn modified_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate an Oangband-style moria level.
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
///
/// Most rooms on these levels are large, ragged-edged and roughly oval-shaped.
///
/// Monsters are mostly "Moria dwellers" - orcs, ogres, trolls and giants.
///
/// Apart from the room and monster changes, generation is similar to modified
/// levels.  A good way of selecting these instead of modified (similar to
/// labyrinth levels are selected) would be
/// if ((c->depth >= 10) && (c->depth < 40) && one_in_(40))
/// Port of `src/gen-cave.c:moria_gen:3130-3223`.
pub fn moria_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a hard centre level - a greater vault surrounded by caverns
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// This level builder ignores the minimum height and width.
/// Port of `src/gen-cave.c:hard_centre_gen:3311-3544`.
pub fn hard_centre_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a lair level - a regular cave generated with the modified
/// algorithm, connected to a cavern with themed monsters
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// Port of `src/gen-cave.c:lair_gen:3559-3741`.
pub fn lair_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &'a mut crate::types::state::ChunkList,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    target: &'a mut crate::types::target::Target,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Generate a gauntlet level - two separate caverns with an unmappable labyrinth
/// between them, and no teleport and only upstairs from the side where the
/// player starts.
///
/// \param p is the player
/// \param min_height is the minimum expected height, in grids, for the level.
/// \param min_width is the minimum expected width, in grids, for the level.
/// \param p_error will be dereferenced and set to a the address of a constant
/// string describing the failure when the returned chunk is NULL.
/// \return a pointer to the generated chunk
/// This level builder ignores the minimum height and width.
/// Port of `src/gen-cave.c:gauntlet_gen:3759-3998`.
pub fn gauntlet_gen<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    dun: &'a mut crate::types::state::Dun,
    stores: &'a mut crate::types::state::Stores,
    lore: &'a mut crate::types::state::Lore,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    min_height: i32,
    min_width: i32,
    p_error: Option<&'a mut Option<&'a std::ffi::CStr>>,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
// END GENERATED SIGNATURE STUBS
