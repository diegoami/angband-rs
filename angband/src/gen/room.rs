#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_off, flag_on};
use crate::cave::square::{
    feat_is_bright, feat_is_floor, feat_is_passable, feat_is_smooth, square_in_bounds,
    square_isfloor, square_isperm, square_isvault, square_monster, square_object, square_set_feat,
};
use crate::cave::view::distance;
use crate::cave::DDGRID_DDD;
use crate::gen::angles::ANGLE_TO_GRID;
use crate::list::square_flags::{
    SQUARE_GLOW, SQUARE_NONE, SQUARE_NO_STAIRS, SQUARE_ROOM, SQUARE_WALL_OUTER,
};
use crate::list::terrain::FEAT_GRANITE;
use crate::types::cave::SQUARE_SIZE;
use crate::types::misc::Loc;
use crate::types::state::{GameState, Rng};

/// Mark a rectangle with a sqinfo flag
/// \param c the current chunk
/// \param y1 inclusive room boundaries
/// \param x1 inclusive room boundaries
/// \param y2 inclusive room boundaries
/// \param x2 inclusive room boundaries
/// \param flag the SQUARE_* flag we are marking with
/// Port of `src/gen-room.c:generate_mark:168-176`.
pub fn generate_mark(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    y1: i32,
    x1: i32,
    y2: i32,
    x2: i32,
    flag: i32,
) {
    if let Some(chunk) = c {
        for y in y1..=y2 {
            for x in x1..=x2 {
                flag_on(
                    &mut chunk.squares[y as usize][x as usize].info,
                    SQUARE_SIZE,
                    flag,
                );
            }
        }
    }
}
/// Fill a rectangle with a feature.
/// \param c the current chunk
/// \param y1 inclusive room boundaries
/// \param x1 inclusive room boundaries
/// \param y2 inclusive room boundaries
/// \param x2 inclusive room boundaries
/// \param feat the terrain feature
/// \param flag the SQUARE_* flag we are marking with
/// Rust ownership signature.
/// Port of `src/gen-room.c:fill_rectangle:188-196`.
pub fn fill_rectangle(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    c: crate::player::types::ChunkId,
    y1: i32,
    x1: i32,
    y2: i32,
    x2: i32,
    feat: i32,
    flag: i32,
) {
    for y in y1..=y2 {
        for x in x1..=x2 {
            square_set_feat(
                game_data,
                player,
                rng,
                messages,
                event_bus,
                game_state,
                c,
                Loc { x, y },
                feat,
            );
        }
    }
    if flag != SQUARE_NONE {
        generate_mark(game_state.chunk_mut(c), y1, x1, y2, x2, flag);
    }
}
/// Fill the edges of a rectangle with a feature.
/// \param c the current chunk
/// \param y1 inclusive room boundaries
/// \param x1 inclusive room boundaries
/// \param y2 inclusive room boundaries
/// \param x2 inclusive room boundaries
/// \param feat the terrain feature
/// \param flag the SQUARE_* flag we are marking with
/// \param overwrite_perm whether to overwrite features already marked as
/// permanent
/// Rust ownership signature.
/// Port of `src/gen-room.c:draw_rectangle:210-239`.
pub fn draw_rectangle(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    c: crate::player::types::ChunkId,
    y1: i32,
    x1: i32,
    y2: i32,
    x2: i32,
    feat: i32,
    flag: i32,
    overwrite_perm: bool,
) {
    let mut draw = |game_state: &mut GameState, grid: Loc| {
        if overwrite_perm
            || !square_isperm(
                game_data,
                game_state.chunk(c).expect("a generation chunk"),
                grid,
            )
        {
            square_set_feat(
                game_data, player, rng, messages, event_bus, game_state, c, grid, feat,
            );
        }
    };
    for y in y1..=y2 {
        draw(game_state, Loc { x: x1, y });
        draw(game_state, Loc { x: x2, y });
    }
    if flag != SQUARE_NONE {
        generate_mark(game_state.chunk_mut(c), y1, x1, y2, x1, flag);
        generate_mark(game_state.chunk_mut(c), y1, x2, y2, x2, flag);
    }
    for x in x1..=x2 {
        draw(game_state, Loc { x, y: y1 });
        draw(game_state, Loc { x, y: y2 });
    }
    if flag != SQUARE_NONE {
        generate_mark(game_state.chunk_mut(c), y1, x1, y1, x2, flag);
        generate_mark(game_state.chunk_mut(c), y2, x1, y2, x2, flag);
    }
}

#[test]
fn generation_rectangles_match_the_pinned_c_changes() {
    use crate::cave::cave_new;
    use crate::list::square_flags::{
        SQUARE_GLOW, SQUARE_MARK, SQUARE_NO_STAIRS, SQUARE_ROOM, SQUARE_WALL_OUTER,
    };
    use crate::list::terrain::{FEAT_FLOOR, FEAT_GRANITE, FEAT_LAVA, FEAT_MAX, FEAT_PERM};
    use crate::list::terrain_flags::{TF_BRIGHT, TF_PERMANENT, TF_ROCK};
    use crate::player::types::Player;
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::state::{EventBus, GameData, Messages, Rng};
    use std::fmt::Write;

    let mut data = GameData {
        features: vec![Feature::default(); FEAT_MAX as usize],
        ..GameData::default()
    };
    flag_on(
        &mut data.features[FEAT_PERM as usize].flags,
        TF_SIZE,
        TF_PERMANENT,
    );
    flag_on(
        &mut data.features[FEAT_LAVA as usize].flags,
        TF_SIZE,
        TF_BRIGHT,
    );
    flag_on(
        &mut data.features[FEAT_PERM as usize].flags,
        TF_SIZE,
        TF_ROCK,
    );
    let mut player = Player::default();
    let mut rng = Rng::default();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let mut state = GameState::default();
    let cave = cave_new(&data, &mut state, 7, 8).unwrap();
    let chunk = state.chunk_mut(cave).unwrap();
    for row in &mut chunk.squares {
        for sq in row {
            sq.feat = FEAT_FLOOR as u8;
        }
    }
    chunk.squares[1][1].feat = FEAT_PERM as u8;
    chunk.squares[4][1].feat = FEAT_PERM as u8;
    chunk.feat_count[FEAT_FLOOR as usize] = 54;
    chunk.feat_count[FEAT_PERM as usize] = 2;
    flag_on(
        &mut chunk.squares[3][3].info,
        SQUARE_SIZE,
        SQUARE_WALL_OUTER,
    );
    let mut rows = include_str!("../../../parity/tests/fixtures/town-rectangles.tsv").lines();
    assert_eq!(rows.next(), Some("step\ty\tx\tvalue\tflags_hex"));

    for step in 0..6 {
        let args = (
            &mut data,
            &mut player,
            &mut rng,
            &mut messages,
            &mut events,
            &mut state,
        );
        match step {
            0 => (),
            1 => draw_rectangle(
                args.0,
                args.1,
                args.2,
                args.3,
                args.4,
                args.5,
                cave,
                1,
                1,
                4,
                6,
                FEAT_GRANITE,
                SQUARE_MARK,
                false,
            ),
            2 => fill_rectangle(
                args.0,
                args.1,
                args.2,
                args.3,
                args.4,
                args.5,
                cave,
                2,
                2,
                4,
                4,
                FEAT_LAVA,
                SQUARE_ROOM,
            ),
            3 => draw_rectangle(
                args.0,
                args.1,
                args.2,
                args.3,
                args.4,
                args.5,
                cave,
                1,
                1,
                4,
                1,
                FEAT_FLOOR,
                SQUARE_NONE,
                true,
            ),
            4 => draw_rectangle(
                args.0,
                args.1,
                args.2,
                args.3,
                args.4,
                args.5,
                cave,
                3,
                2,
                3,
                6,
                FEAT_PERM,
                SQUARE_NO_STAIRS,
                true,
            ),
            5 => generate_mark(state.chunk_mut(cave), 0, 0, 6, 7, SQUARE_GLOW),
            _ => unreachable!(),
        }

        let chunk = state.chunk(cave).unwrap();
        for (y, row) in chunk.squares.iter().enumerate() {
            for (x, sq) in row.iter().enumerate() {
                let mut actual = format!("{step}\t{y}\t{x}\t{}\t", sq.feat);
                for byte in sq.info {
                    write!(&mut actual, "{byte:02x}").unwrap();
                }
                assert_eq!(rows.next(), Some(actual.as_str()));
            }
        }
        for (feat, count) in chunk.feat_count[..FEAT_MAX as usize].iter().enumerate() {
            let actual = format!("{step}\t-1\t{feat}\t{count}\t-");
            assert_eq!(rows.next(), Some(actual.as_str()));
        }
    }
    assert_eq!(rows.next(), None);
}

/// Place a square of granite with a flag
/// \param c the current chunk
/// \param grid is the coordinates for the grid to be modified
/// \param flag the SQUARE_* flag we are marking with
/// Rust ownership signature.
/// Port of `src/gen-room.c:set_marked_granite:425-429`.
pub fn set_marked_granite(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    c: crate::player::types::ChunkId,
    grid: crate::types::misc::Loc,
    flag: i32,
) {
    square_set_feat(
        game_data,
        player,
        rng,
        messages,
        event_bus,
        game_state,
        c,
        grid,
        FEAT_GRANITE,
    );
    if flag != SQUARE_NONE {
        generate_mark(
            game_state.chunk_mut(c),
            grid.y,
            grid.x,
            grid.y,
            grid.x,
            flag,
        );
    }
}
/// Make a starburst room. -LM-
///
/// \param c the current chunk
/// \param y1 boundaries which will contain the starburst
/// \param x1 boundaries which will contain the starburst
/// \param y2 boundaries which will contain the starburst
/// \param x2 boundaries which will contain the starburst
/// \param light lit or not
/// \param feat the terrain feature to make the starburst of
/// \param special_ok allow wacky cloverleaf rooms
/// \return success
///
/// Starburst rooms are made in three steps:
/// 1: Choose a room size-dependent number of arcs.  Large rooms need to
/// look less granular and alter their shape more often, so they need
/// more arcs.
/// 2: For each of the arcs, calculate the portion of the full circle it
/// includes, and its maximum effect range (how far in that direction
/// we can change features in).  This depends on room size, shape, and
/// the maximum effect range of the previous arc.
/// 3: Use the table "get_angle_to_grid" to supply angles to each grid in
/// the room.  If the distance to that grid is not greater than the
/// maximum effect range that applies at that angle, change the feature
/// if appropriate (this depends on feature type).
///
/// Usage notes:
/// - This function uses a table that cannot handle distances larger than
/// 20, so it calculates a distance conversion factor for larger rooms.
/// - This function is not good at handling rooms much longer along one axis
/// than the other, so it divides such rooms up, and calls itself to handle
/// each section.
/// - It is safe to call this function on areas that might contain vaults or
/// pits, because "icky" and occupied grids are left untouched.
///
/// - Mixing these rooms (using normal floor) with rectangular ones on a
/// regular basis produces a somewhat chaotic looking dungeon.  However,
/// this code does works well for lakes, etc.
/// Rust ownership signature.
/// Port of `src/gen-room.c:generate_starburst_room:569-893`.
pub fn generate_starburst_room(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    c: crate::player::types::ChunkId,
    y1: i32,
    x1: i32,
    y2: i32,
    x2: i32,
    light: bool,
    feat: i32,
    special_ok: bool,
) -> bool {
    let chunk = game_state.chunk(c).expect("a generation chunk");
    let low = Loc { x: x1, y: y1 };
    let high = Loc { x: x2, y: y2 };
    if !square_in_bounds(chunk, low)
        || !square_in_bounds(chunk, high)
        || y1 + 2 >= y2
        || x1 + 2 >= x2
    {
        return false;
    }

    let height = 1 + y2 - y1;
    let width = 1 + x2 - x1;
    let floor = feat_is_floor(game_data, feat);
    if height > 5 * width / 2 || width > 5 * height / 2 {
        let (end_first, start_second) = if height > width {
            (
                Loc {
                    x: x2,
                    y: y1 + 2 * height / 3,
                },
                Loc {
                    x: x1,
                    y: y1 + height / 3,
                },
            )
        } else {
            (
                Loc {
                    x: x1 + 2 * width / 3,
                    y: y2,
                },
                Loc {
                    x: x1 + width / 3,
                    y: y1,
                },
            )
        };
        for (start, end) in [(low, end_first), (start_second, high)] {
            generate_starburst_room(
                game_data, player, rng, messages, event_bus, game_state, c, start.y, start.x,
                end.y, end.x, light, feat, false,
            );
        }
        if floor {
            for y in (y1 + end_first.y) / 2..=(start_second.y + y2) / 2 {
                for x in (x1 + end_first.x) / 2..=(start_second.x + x2) / 2 {
                    square_set_feat(
                        game_data,
                        player,
                        rng,
                        messages,
                        event_bus,
                        game_state,
                        c,
                        Loc { x, y },
                        feat,
                    );
                }
            }
        } else {
            let (start, end) = if height > width {
                (
                    Loc {
                        x: x1,
                        y: y1 + (height - width) / 2,
                    },
                    Loc { x: x2, y: y1 },
                )
            } else {
                let half_gap = (width - height) / 2;
                (
                    Loc {
                        x: x1 + half_gap,
                        y: y1,
                    },
                    Loc {
                        x: x1 + 2 * half_gap,
                        y: y2,
                    },
                )
            };
            generate_starburst_room(
                game_data, player, rng, messages, event_bus, game_state, c, start.y, start.x,
                end.y, end.x, light, feat, false,
            );
        }
        return true;
    }

    let scale = if width.max(height) > 44 {
        10 * width.max(height) / 44
    } else {
        10
    };
    let center = Loc {
        x: x1 + width / 2,
        y: y1 + height / 2,
    };
    let smooth = feat_is_smooth(game_data, feat);
    let passable = feat_is_passable(game_data, feat);
    let bright = feat_is_bright(game_data, feat);
    let arcs = starburst_arcs(rng, width, height, smooth, special_ok);

    for y in y1 + 1..y2 {
        for x in x1 + 1..x2 {
            let grid = Loc { x, y };
            let chunk = game_state.chunk(c).expect("a generation chunk");
            if square_isvault(chunk, grid)
                || square_monster(chunk, grid).is_some()
                || square_object(chunk, grid).is_some()
            {
                continue;
            }

            let distance = distance(center, grid);
            if distance >= 21 * scale / 10 {
                continue;
            }
            let ny = 20 + 10 * (y - center.y) / scale;
            let nx = 20 + 10 * (x - center.x) / scale;
            let Some(angle) = ANGLE_TO_GRID
                .get(ny as usize)
                .and_then(|row| row.get(nx as usize))
            else {
                continue;
            };
            let &(_, reach) = arcs
                .iter()
                .rev()
                .find(|&&(start, _)| start <= i32::from(*angle))
                .expect("the first arc starts at zero");
            if reach < distance {
                continue;
            }

            if floor || !passable {
                square_set_feat(
                    game_data, player, rng, messages, event_bus, game_state, c, grid, feat,
                );
                let chunk = game_state.chunk_mut(c).expect("a generation chunk");
                let info = &mut chunk.squares[y as usize][x as usize].info;
                if floor {
                    flag_on(info, SQUARE_SIZE, SQUARE_ROOM);
                } else {
                    flag_off(info, SQUARE_SIZE, SQUARE_ROOM);
                }
                if light {
                    flag_on(info, SQUARE_SIZE, SQUARE_GLOW);
                } else if !bright {
                    flag_off(info, SQUARE_SIZE, SQUARE_GLOW);
                }
            } else {
                if square_isfloor(game_data, chunk, grid)
                    && (smooth || rng.randint1(reach + 5) >= distance + 5)
                {
                    square_set_feat(
                        game_data, player, rng, messages, event_bus, game_state, c, grid, feat,
                    );
                }
                if light {
                    let chunk = game_state.chunk_mut(c).expect("a generation chunk");
                    flag_on(
                        &mut chunk.squares[y as usize][x as usize].info,
                        SQUARE_SIZE,
                        SQUARE_GLOW,
                    );
                }
            }
        }
    }

    if floor || feat == FEAT_GRANITE {
        for y in y1 + 1..y2 {
            for x in x1 + 1..x2 {
                let grid = Loc { x, y };
                let chunk = game_state.chunk(c).expect("a generation chunk");
                if !square_isfloor(game_data, chunk, grid) {
                    continue;
                }
                for delta in &DDGRID_DDD[..8] {
                    let adjacent = Loc {
                        x: x + delta.x,
                        y: y + delta.y,
                    };
                    let chunk = game_state.chunk_mut(c).expect("a generation chunk");
                    let square = &mut chunk.squares[adjacent.y as usize][adjacent.x as usize];
                    flag_on(&mut square.info, SQUARE_SIZE, SQUARE_ROOM);
                    flag_on(&mut square.info, SQUARE_SIZE, SQUARE_NO_STAIRS);
                    if light {
                        flag_on(&mut square.info, SQUARE_SIZE, SQUARE_GLOW);
                    }
                    if i32::from(square.feat) == FEAT_GRANITE {
                        set_marked_granite(
                            game_data,
                            player,
                            rng,
                            messages,
                            event_bus,
                            game_state,
                            c,
                            adjacent,
                            SQUARE_WALL_OUTER,
                        );
                    }
                }
            }
        }
    }
    true
}

// Plan the start angle and reach of each arc before scanning any grids.
fn starburst_arcs(
    rng: &mut Rng,
    width: i32,
    height: i32,
    smooth: bool,
    special_ok: bool,
) -> Vec<(i32, i32)> {
    let cloverleaf = special_ok && height > 10 && rng.randint0(20) == 0;
    let count = if cloverleaf {
        12
    } else {
        (11 + height * width / 80 - rng.randint0(7)).clamp(8, 45)
    };
    let mut next_angle = 0;
    let mut arcs = Vec::with_capacity(count as usize);
    let mut previous = 0;
    for index in 0..count {
        let start = next_angle;
        next_angle += (180 + rng.randint0(count)) / count;
        next_angle = next_angle.clamp(
            180 * (index + 1) / count,
            (180 + count) * (index + 1) / count,
        );
        let middle = next_angle + start;
        let mut reach = match middle {
            46..=134 | 226..=314 => height / 4 + rng.randint0((height + 3) / 4),
            ..=44 | 136..=224 | 316.. => width / 4 + rng.randint0((width + 3) / 4),
            _ if cloverleaf || index == 0 => 0,
            _ => previous + 3 - rng.randint0(7),
        };

        if !cloverleaf && index != 0 && index != count - 1 {
            if smooth {
                // Both pinned smooth-terrain tests are upper bounds.
                reach = reach.min(previous + 2).min(previous - 2);
            } else {
                reach = reach
                    .min(3 * (previous + 1) / 2)
                    .max(2 * (previous - 1) / 3);
            }
        }
        if index == count - 1 {
            let (_, first) = arcs[0];
            let difference: i32 = reach - first;
            if difference.abs() > 3 {
                reach -= difference.signum() * rng.randint0(difference.abs());
            }
        }
        arcs.push((start, reach));
        previous = reach;
    }
    arcs
}

#[test]
fn starburst_rooms_match_pinned_c_tiles_and_rng() {
    use crate::base::rand::rand_state_init;
    use crate::cave::cave_new;
    use crate::list::square_flags::SQUARE_VAULT;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_LAVA, FEAT_MAX, FEAT_PASS_RUBBLE, FEAT_PERM};
    use crate::list::terrain_flags::{TF_BRIGHT, TF_FLOOR, TF_PASSABLE, TF_SMOOTH};
    use crate::player::types::Player;
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::misc::{MonsterRaceId, ObjectId};
    use crate::types::state::{EventBus, GameData, Messages};

    let mut data = GameData {
        features: vec![Feature::default(); FEAT_MAX as usize],
        ..GameData::default()
    };
    data.constants.level_monster_max = 2;
    for feat in [FEAT_FLOOR, FEAT_LAVA, FEAT_PASS_RUBBLE] {
        flag_on(
            &mut data.features[feat as usize].flags,
            TF_SIZE,
            TF_PASSABLE,
        );
    }
    flag_on(
        &mut data.features[FEAT_FLOOR as usize].flags,
        TF_SIZE,
        TF_FLOOR,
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
    let fixture = include_str!("../../../parity/tests/fixtures/starburst-terrain.tsv");

    for (case, line) in fixture.lines().skip(1).enumerate() {
        let fields: Vec<_> = line.split('\t').collect();
        let number = |column: usize| fields[column].parse::<i32>().unwrap();
        let (width, height) = (number(2), number(3));
        let feat = number(8);
        let mut state = GameState::default();
        let id = cave_new(&data, &mut state, height, width).unwrap();
        let chunk = state.chunk_mut(id).unwrap();
        for y in 0..height {
            for x in 0..width {
                let edge = x == 0 || y == 0 || x == width - 1 || y == height - 1;
                let terrain = if edge {
                    FEAT_PERM
                } else if (x + 2 * y) % 17 == 0 {
                    FEAT_GRANITE
                } else {
                    number(12)
                };
                let square = &mut chunk.squares[y as usize][x as usize];
                square.feat = terrain as u8;
                chunk.feat_count[terrain as usize] += 1;
                if (x + y) % 7 == 0 {
                    flag_on(&mut square.info, SQUARE_SIZE, SQUARE_GLOW);
                }
            }
        }
        let (x, y) = (width as usize / 2, height as usize / 2);
        flag_on(&mut chunk.squares[y][x].info, SQUARE_SIZE, SQUARE_VAULT);
        chunk.squares[y][x + 1].obj = Some(ObjectId(1));
        chunk.squares[y][x - 1].mon = 1;
        chunk.monsters[1].as_mut().unwrap().race = Some(MonsterRaceId(1));
        let smooth = number(11) != 0;
        if smooth {
            flag_on(&mut data.features[feat as usize].flags, TF_SIZE, TF_SMOOTH);
        }

        let seed = fields[0].parse().unwrap();
        rng.rand_quick = number(1) != 0;
        if rng.rand_quick {
            rng.rand_value = seed;
        } else {
            rand_state_init(&mut rng, seed);
        }
        let result = generate_starburst_room(
            &mut data,
            &mut player,
            &mut rng,
            &mut messages,
            &mut events,
            &mut state,
            id,
            number(4),
            number(5),
            number(6),
            number(7),
            number(9) != 0,
            feat,
            number(10) != 0,
        );
        assert_eq!(result, number(13) != 0, "case {case}: result");
        assert_eq!(
            rng.randint0(100000),
            number(14),
            "case {case}: next RNG draw"
        );
        if smooth {
            flag_off(&mut data.features[feat as usize].flags, TF_SIZE, TF_SMOOTH);
        }

        let chunk = state.chunk(id).unwrap();
        let mut cells = chunk.squares.iter().flatten().enumerate();
        let mut totals = vec![0; chunk.feat_count.len()];
        for run in fields[15].split(',') {
            let mut fields = run.split(':');
            let count = fields.next().unwrap().parse::<i32>().unwrap();
            let terrain = fields.next().unwrap().parse::<u8>().unwrap();
            let hex = fields.next().unwrap();
            let flags: [u8; SQUARE_SIZE] = std::array::from_fn(|byte| {
                u8::from_str_radix(&hex[2 * byte..2 * byte + 2], 16).unwrap()
            });
            for _ in 0..count {
                let (index, square) = cells.next().expect("a tile for every oracle tile");
                assert_eq!(
                    (square.feat, square.info),
                    (terrain, flags),
                    "case {case}, grid ({}, {})",
                    index % width as usize,
                    index / width as usize,
                );
            }
            totals[terrain as usize] += count;
        }
        assert!(cells.next().is_none(), "case {case}: extra tiles");
        assert_eq!(chunk.feat_count, totals, "case {case}: terrain counts");
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Chooses a vault of a particular kind at random.
/// \param depth the current depth, for vault boun checking
/// \param typ vault type
/// \return a pointer to the vault template
/// Port of `src/gen-room.c:random_vault:76-90`.
pub fn random_vault<'a>(
    game_data: &'a crate::types::state::GameData,
    rng: &'a mut crate::types::state::Rng,
    depth: i32,
    typ: Option<&'a std::ffi::CStr>,
) -> Option<&'a mut crate::types::misc::Vault> {
    todo!()
}
/// Hook for picking monsters appropriate to a nest/pit or region.
/// \param race the race being tested for inclusion
/// \return the race is acceptable
/// Requires dun->pit_type to be set.
/// Port of `src/gen-room.c:mon_pit_hook:901-954`.
pub fn mon_pit_hook(
    dun: &crate::types::state::Dun,
    race: Option<&mut crate::mon::types::MonsterRace>,
) -> bool {
    todo!()
}
/// Pick a type of monster for pits (or other purposes), based on the level.
///
/// We scan through all pit profiles, and for each one generate a random depth
/// using a normal distribution, with the mean given in pit.txt, and a
/// standard deviation of 10. Then we pick the profile that gave us a depth that
/// is closest to the player's actual depth.
///
/// Sets dun->pit_type, which is required for mon_pit_hook.
/// \param depth is the pit profile depth to aim for in selection
/// \param type is 1 for pits, 2 for nests, 0 for any profile
/// Port of `src/gen-room.c:set_pit_type:968-994`.
pub fn set_pit_type(
    game_data: &mut crate::types::state::GameData,
    dun: &mut crate::types::state::Dun,
    rng: &mut crate::types::state::Rng,
    depth: i32,
    r#type: i32,
) {
    todo!()
}
/// Build a vault from its string representation.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param v pointer to the vault template
/// \return success
/// Port of `src/gen-room.c:build_vault:1370-1709`.
pub fn build_vault(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    v: Option<&mut crate::types::misc::Vault>,
) -> bool {
    todo!()
}
/// Build a staircase to connect with a previous staircase on the level one up
/// or (occasionally) one down
/// Port of `src/gen-room.c:build_staircase:1887-1956`.
pub fn build_staircase(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a circular room (interior radius 4-7).
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_circular:1965-2013`.
pub fn build_circular(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Builds a normal rectangular room.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_simple:2023-2124`.
pub fn build_simple(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Builds an overlapping rectangular room.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_overlap:2134-2201`.
pub fn build_overlap(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Builds a cross-shaped room.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
///
/// Room "a" runs north/south, and Room "b" runs east/east
/// So a "central pillar" would run from x1a,y1b to x2a,y2b.
///
/// Note that currently, the "center" is always 3x3, but I think that the code
/// below will work for 5x5 (and perhaps even for unsymetric values like 4x3 or
/// 5x3 or 3x4 or 3x5).
/// Port of `src/gen-room.c:build_crossed:2218-2377`.
pub fn build_crossed(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a large room with an inner room.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
///
/// Possible sub-types:
/// 1 - An inner room
/// 2 - An inner room with a small inner room
/// 3 - An inner room with a pillar or pillars
/// 4 - An inner room with a checkerboard
/// 5 - An inner room with four compartments
/// Port of `src/gen-room.c:build_large:2394-2621`.
pub fn build_large(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk_list: &mut crate::types::state::ChunkList,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a monster nest
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
///
/// A monster nest consists of a rectangular moat around a room containing
/// monsters of a given type.
///
/// The monsters are chosen from a set of 64 randomly selected monster races,
/// to allow the nest creation to fail instead of having "holes".
///
/// Note the use of the "get_mon_num_prep()" function to prepare the
/// "monster allocation table" in such a way as to optimize the selection
/// of "appropriate" non-unique monsters for the nest.
///
/// The available monster nests are specified in edit/pit.txt.
///
/// Note that get_mon_num() function can fail, in which case the nest will be
/// empty, and will not affect the level rating.
///
/// Monster nests will never contain unique monsters.
/// Port of `src/gen-room.c:build_nest:2648-2743`.
pub fn build_nest(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a monster pit
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
///
/// Monster pits are laid-out similarly to monster nests.
///
/// The available monster pits are specified in edit/pit.txt.
///
/// The inside room in a monster pit appears as shown below, where the
/// actual monsters in each location depend on the type of the pit
///
/// #############
/// #11000000011#
/// #01234543210#
/// #01236763210#
/// #01234543210#
/// #11000000011#
/// #############
///
/// Note that the monsters in the pit are chosen by using get_mon_num() to
/// request 16 "appropriate" monsters, sorting them by level, and using the
/// "even" entries in this sorted list for the contents of the pit.
///
/// Note the use of get_mon_num_prep() to prepare the monster allocation
/// table in such a way as to optimize the selection of appropriate non-unique
/// monsters for the pit.
///
/// The get_mon_num() function can fail, in which case the pit will be empty,
/// and will not effect the level rating.
///
/// Like monster nests, monster pits will never contain unique monsters.
/// Port of `src/gen-room.c:build_pit:2780-2970`.
pub fn build_pit(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a template room
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating template room rating to select
/// \return success
/// Port of `src/gen-room.c:build_template:2979-2983`.
pub fn build_template(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk_list: &mut crate::types::state::ChunkList,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build an interesting room.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_interesting:2995-2998`.
pub fn build_interesting(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a lesser vault.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_lesser_vault:3008-3011`.
pub fn build_lesser_vault(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a lesser new-style vault.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_lesser_new_vault:3021-3024`.
pub fn build_lesser_new_vault(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a medium vault.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_medium_vault:3034-3037`.
pub fn build_medium_vault(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a medium new-style vault.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_medium_new_vault:3047-3050`.
pub fn build_medium_new_vault(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a greater vault.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_greater_vault:3119-3122`.
pub fn build_greater_vault(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Build a greater new-style vault.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_greater_new_vault:3132-3135`.
pub fn build_greater_new_vault(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Moria room (from Oangband).  Uses the "starburst room" code.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
/// Port of `src/gen-room.c:build_moria:3145-3217`.
pub fn build_moria(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Rooms of chambers
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
///
/// Build a room, varying in size between 22x22 and 44x66, consisting of
/// many smaller, irregularly placed, chambers all connected by doors or
/// short tunnels. -LM-
///
/// Plop down an area-dependent number of magma-filled chambers, and remove
/// blind doors and tiny rooms.
///
/// Hollow out a chamber near the center, connect it to new chambers, and
/// hollow them out in turn.  Continue in this fashion until there are no
/// remaining chambers within two squares of any cleared chamber.
///
/// Clean up doors.  Neaten up the wall types.  Turn floor grids into rooms,
/// illuminate if requested.
///
/// Fill the room with up to 35 (sometimes up to 50) monsters of a creature
/// race or type that offers a challenge at the character's depth.  This is
/// similar to monster pits, except that we choose among a wider range of
/// monsters.
/// Port of `src/gen-room.c:build_room_of_chambers:3246-3525`.
pub fn build_room_of_chambers(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// A single starburst-shaped room of extreme size, usually dotted or
/// even divided with irregularly-shaped fields of rubble. No special
/// monsters.  Appears deeper than level 40.
/// \param c the chunk the room is being built in
/// \param centre the room centre; out of chunk centre invokes find_space()
/// \param rating is not used for this room type
/// \return success
///
/// These are the largest, most difficult to position, and thus highest-
/// priority rooms in the dungeon.  They should be rare, so as not to
/// interfere with greater vaults.
/// Port of `src/gen-room.c:build_huge:3540-3613`.
pub fn build_huge(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    centre: crate::types::misc::Loc,
    rating: i32,
) -> bool {
    todo!()
}
/// Attempt to build a room of the given type at the given block
///
/// \param c the chunk the room is being built in
/// \param by0 block co-ordinates of the top left block
/// \param bx0 block co-ordinates of the top left block
/// \param profile the profile of the rooom we're trying to build
/// \param finds_own_space whether we are allowing the room to place itself
/// \return success
///
/// Note that this code assumes that profile height and width are the maximum
/// possible grid sizes, and then allocates a number of blocks that will always
/// contain them.
///
/// Note that we restrict the number of pits/nests to reduce
/// the chance of overflowing the monster list during level creation.
/// Port of `src/gen-room.c:room_build:3632-3701`.
pub fn room_build(
    game_data: &crate::types::state::GameData,
    dun: &mut crate::types::state::Dun,
    event_bus: &mut crate::types::state::EventBus,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    by0: i32,
    bx0: i32,
    profile: crate::types::misc::RoomProfile,
    finds_own_space: bool,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
