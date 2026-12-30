#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::types::{loc, loc_diff};
use crate::cave::square::{
    square_canputitem, square_in_bounds, square_in_bounds_fully, square_isempty,
};
use crate::mon::types::Monster;
use crate::obj::make::{make_gold, make_object};
use crate::obj::pile::floor_carry;
use crate::obj::types::{DetachedObject, Object};
use crate::obj::util::{convert_depth_to_origin, mark_artifact_created};
use crate::player::types::{ChunkId, Player};
use crate::types::cave::Chunk;
use crate::types::misc::Loc;
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng};

/// Convert a location into a row-major index for the given width.
/// Port of `src/gen-util.c:grid_to_i:115-118`.
pub fn grid_to_i(grid: Loc, w: i32) -> i32 {
    grid.y * w + grid.x
}

/// Recover a location from a row-major index for the given width.
/// Port of `src/gen-util.c:i_to_grid:126-130`.
pub fn i_to_grid(i: i32, w: i32, grid: Option<&mut Loc>) {
    if let Some(grid) = grid {
        *grid = Loc { x: i % w, y: i / w };
    }
}

#[test]
fn grid_indices_round_trip_on_rectangular_grids() {
    for (width, height) in [(7, 3), (2, 5), (1, 4)] {
        for i in 0..width * height {
            let mut grid = Loc::default();
            i_to_grid(i, width, Some(&mut grid));
            assert!((0..width).contains(&grid.x));
            assert!((0..height).contains(&grid.y));
            assert_eq!(grid_to_i(grid, width), i);
        }
    }
    assert_eq!(grid_to_i(Loc { x: 3, y: 2 }, 7), 17);
}

/// Start a search over an inclusive rectangle in row-major order.
/// The first five slots store the count, width, origin and next index.
/// Port of `src/gen-util.c:cave_find_init:158-179`.
pub fn cave_find_init(top_left: Loc, bottom_right: Loc) -> Vec<i32> {
    let diff = loc_diff(bottom_right, top_left);
    let width = diff.x + 1;
    let count = if diff.x < 0 || diff.y < 0 {
        0
    } else {
        width * (diff.y + 1)
    };
    let mut state = Vec::with_capacity(5 + count as usize);
    state.extend([count, width, top_left.x, top_left.y, 0]);
    state.extend(0..count);
    state
}

/// Rewind a search, retaining the current permutation of the candidates.
/// Port of `src/gen-util.c:cave_find_reset:187-191`.
pub fn cave_find_reset(state: &mut [i32]) {
    state[4] = 0;
}

/// Draw the next grid without replacement.
/// Port of `src/gen-util.c:cave_find_get_grid:202-227`.
pub fn cave_find_get_grid(rng: &mut Rng, grid: Option<&mut Loc>, state: &mut [i32]) -> bool {
    let next = state[4];
    assert!(next >= 0);
    let remaining = state[0] - next;
    if remaining <= 0 {
        return false;
    }

    let chosen = next + rng.randint0(remaining);
    let index = state[5 + chosen as usize];
    state.swap(5 + next as usize, 5 + chosen as usize);
    if let Some(grid) = grid {
        grid.x = state[2] + index % state[1];
        grid.y = state[3] + index / state[1];
    }
    state[4] += 1;
    true
}

/// Search the entire rectangle until the predicate succeeds or candidates run out.
/// Port of `src/gen-util.c:cave_find_in_range:240-252`.
pub fn cave_find_in_range(
    rng: &mut Rng,
    c: &Chunk<Object, Monster>,
    mut grid: Option<&mut Loc>,
    top_left: Loc,
    bottom_right: Loc,
    pred: &impl Fn(&Chunk<Object, Monster>, Loc) -> bool,
) -> bool {
    let mut state = cave_find_init(top_left, bottom_right);
    let mut candidate = Loc::default();
    while cave_find_get_grid(rng, Some(&mut candidate), &mut state) {
        if let Some(grid) = grid.as_deref_mut() {
            *grid = candidate;
        }
        if pred(c, candidate) {
            return true;
        }
    }
    false
}

/// Search the chunk for a grid satisfying the predicate.
/// Port of `src/gen-util.c:cave_find:262-267`.
pub fn cave_find(
    rng: &mut Rng,
    c: &Chunk<Object, Monster>,
    grid: Option<&mut Loc>,
    pred: &impl Fn(&Chunk<Object, Monster>, Loc) -> bool,
) -> bool {
    cave_find_in_range(
        rng,
        c,
        grid,
        loc(0, 0),
        loc(c.width - 1, c.height - 1),
        pred,
    )
}

/// Find an empty floor anywhere in the chunk.
/// Port of `src/gen-util.c:find_empty:276-279`.
pub fn find_empty(
    game_data: &GameData,
    rng: &mut Rng,
    c: &Chunk<Object, Monster>,
    grid: Option<&mut Loc>,
) -> bool {
    cave_find(rng, c, grid, &|c, grid| square_isempty(game_data, c, grid))
}

/// Find an empty floor in an inclusive rectangle inside the chunk.
/// Port of `src/gen-util.c:find_empty_range:290-295`.
pub fn find_empty_range(
    game_data: &GameData,
    rng: &mut Rng,
    c: &Chunk<Object, Monster>,
    grid: Option<&mut Loc>,
    top_left: Loc,
    bottom_right: Loc,
) -> bool {
    cave_find_in_range(rng, c, grid, top_left, bottom_right, &|c, grid| {
        square_isempty(game_data, c, grid)
    })
}

/// Draw within the requested offsets and accept only interior grids.
/// Port of `src/gen-util.c:find_nearby_grid:307-314`.
pub fn find_nearby_grid(
    rng: &mut Rng,
    c: &Chunk<Object, Monster>,
    grid: Option<&mut Loc>,
    centre: Loc,
    yd: i32,
    xd: i32,
) -> bool {
    cave_find_in_range(
        rng,
        c,
        grid,
        loc(centre.x - xd, centre.y - yd),
        loc(centre.x + xd, centre.y + yd),
        &square_in_bounds_fully,
    )
}

#[test]
fn town_grid_search_matches_the_pinned_c_order() {
    use crate::base::bitflag::flag_on;
    use crate::base::rand::rand_state_init;
    use crate::cave::cave_new;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_GRANITE, FEAT_MAX};
    use crate::list::terrain_flags::TF_FLOOR;
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::state::GameState;
    use crate::types::trap::TrapKind;
    use std::fmt::Write;

    let mut data = GameData {
        features: vec![Feature::default(); FEAT_MAX as usize],
        ..GameData::default()
    };
    flag_on(
        &mut data.features[FEAT_FLOOR as usize].flags,
        TF_SIZE,
        TF_FLOOR,
    );
    data.traps.records = vec![
        TrapKind::default(),
        TrapKind {
            name: Some(c"web".into()),
            desc: Some(c"web".into()),
            tidx: 1,
            ..TrapKind::default()
        },
    ];
    data.constants.trap_max = 2;
    let mut game = GameState::default();
    let id = cave_new(&data, &mut game, 5, 6).unwrap();
    let chunk = game.chunk_mut(id).unwrap();
    for row in &mut chunk.squares {
        for square in row {
            square.feat = FEAT_GRANITE as u8;
        }
    }
    chunk.squares[3][2].feat = FEAT_FLOOR as u8;
    chunk.squares[3][3].feat = FEAT_FLOOR as u8;
    chunk.squares[3][3].mon = 1;

    let mut output = String::from("seed\tcase\tstep\tfound\tx\ty\tnext_draw\n");
    let target =
        |c: &Chunk<Object, Monster>, grid| square_in_bounds_fully(c, grid) && grid == loc(2, 3);
    let mut rng = Rng::default();
    for seed in [1, 2, 17, 99, u32::MAX] {
        rand_state_init(&mut rng, seed);
        rng.rand_quick = false;
        let mut emit = |name, step, found, grid: Loc, rng: &mut Rng| {
            writeln!(
                output,
                "{seed}\t{name}\t{step}\t{}\t{}\t{}\t{}",
                i32::from(found),
                grid.x,
                grid.y,
                rng.randint0(10000)
            )
            .unwrap();
        };
        let mut state = cave_find_init(loc(-1, 1), loc(2, 3));
        for step in 0..16 {
            if step == 3 {
                cave_find_reset(&mut state);
            }
            let mut grid = loc(99, 99);
            let found = cave_find_get_grid(&mut rng, Some(&mut grid), &mut state);
            emit("walk-reset", step, found, grid, &mut rng);
        }
        let mut state = cave_find_init(loc(1, 2), loc(1, 2));
        let mut grid = loc(99, 99);
        let found = cave_find_get_grid(&mut rng, Some(&mut grid), &mut state);
        emit("single", 0, found, grid, &mut rng);

        for name in [
            "reversed",
            "range-target",
            "whole-target",
            "whole-empty",
            "range-full",
            "range-empty",
            "near-corner",
            "near-outside",
        ] {
            let mut grid = loc(99, 99);
            let out = Some(&mut grid);
            let found = match name {
                "reversed" => {
                    cave_find_in_range(&mut rng, chunk, out, loc(3, 2), loc(2, 3), &target)
                }
                "range-target" => {
                    cave_find_in_range(&mut rng, chunk, out, loc(-1, -2), loc(2, 3), &target)
                }
                "whole-target" => cave_find(&mut rng, chunk, out, &target),
                "whole-empty" => find_empty(&data, &mut rng, chunk, out),
                "range-full" => find_empty_range(&data, &mut rng, chunk, out, loc(3, 2), loc(5, 4)),
                "range-empty" => {
                    find_empty_range(&data, &mut rng, chunk, out, loc(1, 2), loc(4, 4))
                }
                "near-corner" => find_nearby_grid(&mut rng, chunk, out, loc(0, 0), 2, 3),
                "near-outside" => find_nearby_grid(&mut rng, chunk, out, loc(-2, -2), 1, 1),
                _ => unreachable!(),
            };
            emit(name, 0, found, grid, &mut rng);
        }
    }
    let expected = include_str!("../../../parity/tests/fixtures/town-grid-search.tsv");
    assert_eq!(output.lines().count(), expected.lines().count());
    for (actual, expected) in output.lines().zip(expected.lines()) {
        assert_eq!(actual, expected);
    }
}

/// Place a closed (and possibly locked) door at a given location.
/// \param c current chunk
/// \param grid location
/// Rust ownership signature.
/// Port of `src/gen-util.c:place_closed_door:577-582`.
pub fn place_closed_door(
    game_data: &mut GameData,
    player: &mut crate::player::types::Player,
    rng: &mut Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    c: crate::player::types::ChunkId,
    grid: Loc,
) {
    use crate::cave::square::square_set_feat;
    use crate::cave::trap::square_set_door_lock;
    use crate::list::terrain::FEAT_CLOSED;

    square_set_feat(
        game_data,
        player,
        rng,
        messages,
        event_bus,
        game_state,
        c,
        grid,
        FEAT_CLOSED,
    );
    if rng.one_in_(4) {
        let power = rng.randint1(7);
        square_set_door_lock(
            game_data, player, rng, messages, event_bus, game_state, c, grid, power,
        );
    }
}

/// Mark artifacts in a failed chunk as not created
/// Rust ownership signature.
/// Port of `src/gen-util.c:uncreate_artifacts:924-941`.
pub fn uncreate_artifacts(
    game_data: &GameData,
    artifact_upkeep: &mut [crate::obj::types::ArtifactUpkeep],
    c: &Chunk<Object, Monster>,
) {
    use crate::obj::util::mark_artifact_created;
    use crate::types::slots::follow_links;

    for square in c.squares.iter().flatten() {
        let pile = follow_links(square.obj, |id| c.object(id), |object| object.next);
        for artifact in pile.flatten().filter_map(|object| object.artifact) {
            mark_artifact_created(
                artifact_upkeep,
                game_data.artifacts.records.get(artifact.0 as usize),
                false,
            );
        }
    }
}

/// Place a random object at a given location.
/// Rust ownership signature.
/// Port of `src/gen-util.c:place_object:488-531`.
pub fn place_object(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    level: i32,
    good: bool,
    great: bool,
    origin: u8,
    tval: i32,
) {
    let Some(chunk) = game_state.chunk(c) else {
        return;
    };
    if !square_in_bounds(chunk, grid) || !square_canputitem(game_data, chunk, grid) {
        return;
    }
    let origin_depth = convert_depth_to_origin(chunk.depth);

    let mut rating = 0;
    let Some(mut object) = make_object(
        game_data,
        player,
        rng,
        messages,
        event_bus,
        game_state,
        Some(c),
        level,
        good,
        great,
        false,
        Some(&mut rating),
        tval,
    ) else {
        return;
    };
    object.origin = origin;
    object.origin_depth = origin_depth;
    let artifact = object.artifact;
    let mut drop = Some(DetachedObject {
        real: object,
        known: None,
    });
    let mut note = true;
    if !floor_carry(
        game_data,
        game_state,
        player,
        rng,
        messages,
        event_bus,
        c,
        grid,
        &mut drop,
        Some(&mut note),
    ) {
        if let Some(artifact) = artifact {
            mark_artifact_created(
                &mut game_state.artifact_upkeep,
                game_data.artifacts.records.get(artifact.0 as usize),
                false,
            );
        }
        return;
    }

    let chunk = game_state.chunk_mut(c).expect("the floor chunk");
    chunk.good_item |= artifact.is_some();
    let rating = rating.clamp(-2_500_000, 2_500_000) / 100;
    chunk.obj_rating = chunk.obj_rating.saturating_add((rating * rating) as u32);
}

/// Place a random amount of gold at a given location.
/// Rust ownership signature.
/// Port of `src/gen-util.c:place_gold:541-558`.
pub fn place_gold(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    c: ChunkId,
    grid: Loc,
    level: i32,
    origin: u8,
) {
    let Some(chunk) = game_state.chunk(c) else {
        return;
    };
    if !square_in_bounds(chunk, grid) || !square_canputitem(game_data, chunk, grid) {
        return;
    }

    let mut money = make_gold(
        game_data,
        player,
        rng,
        messages,
        event_bus,
        level,
        Some(c"any"),
    );
    money.origin = origin;
    money.origin_depth = convert_depth_to_origin(level);
    let mut drop = Some(DetachedObject {
        real: money,
        known: None,
    });
    let mut note = true;
    floor_carry(
        game_data,
        game_state,
        player,
        rng,
        messages,
        event_bus,
        c,
        grid,
        &mut drop,
        Some(&mut note),
    );
}

// BEGIN GENERATED SIGNATURE STUBS

/// Shuffle an array using Knuth's shuffle.
/// \param arr array
/// \param n number of shuffle moves
/// Port of `src/gen-util.c:shuffle:137-146`.
pub fn shuffle(rng: &mut crate::types::state::Rng, arr: &mut [i32], n: i32) {
    todo!()
}
/// Given two points, pick a valid cardinal direction from one to the other.
/// \param offset found offset direction from grid 1 to grid2
/// \param grid1 starting grid
/// \param grid2 target grid
/// Port of `src/gen-util.c:correct_dir:323-337`.
pub fn correct_dir(
    rng: &mut crate::types::state::Rng,
    offset: Option<&mut crate::types::misc::Loc>,
    grid1: crate::types::misc::Loc,
    grid2: crate::types::misc::Loc,
) {
    todo!()
}
/// Pick a random cardinal direction.
/// \param offset direction offset
/// Port of `src/gen-util.c:rand_dir:344-349`.
pub fn rand_dir(rng: &mut crate::types::state::Rng, offset: Option<&mut crate::types::misc::Loc>) {
    todo!()
}
/// Place the player at a random starting location.
/// \param c current chunk
/// \param p the player
/// \return true on success or false on failure
/// Port of `src/gen-util.c:new_player_spot:412-442`.
pub fn new_player_spot(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    p: Option<&mut crate::player::types::Player>,
) -> bool {
    todo!()
}
/// Place random stairs at a given location.
///
/// \param c current chunk
/// \param grid location
/// \param quest is whether or not this is a quest level.
/// \param forced_descent is whether or not going up is forbidden.
///
/// Assumes the chunk will not be used for a persistent level.
/// Port of `src/gen-util.c:place_random_stairs:466-475`.
pub fn place_random_stairs(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk_list: &mut crate::types::state::ChunkList,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    quest: bool,
    forced_descent: bool,
) {
    todo!()
}
/// Place a secret door at a given location.
/// \param c current chunk
/// \param grid location
/// Port of `src/gen-util.c:place_secret_door:566-569`.
pub fn place_secret_door(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Place a random door at a given location.
/// \param c current chunk
/// \param grid location
///
/// The door generated could be closed (and possibly locked), open, or broken.
/// Port of `src/gen-util.c:place_random_door:592-602`.
pub fn place_random_door(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Place some staircases near walls.
/// \param c the current chunk
/// \param feat the stair terrain type
/// \param num number of staircases to place
/// \param minsep If greater than zero, the stairs must be more than minsep
/// grids in x or y from other staircases.  sepany controls which types of
/// staircases are considered when enforcing the separation constraint.
/// \param sepany If true, the minimum separation contraint applies to any
/// type of staircase.  Otherwise, the minimum separation contraint only applies
/// to staircases of the same type.
/// \param avoid_list If not NULL and minsep is greater than zero, also avoid
/// the locations in avoid_list which have staircases of the opposite type.
/// \param quest is whether or not this is a quest level.
/// \param forced_descent is whether or not going up is forbidden.
/// Port of `src/gen-util.c:alloc_stairs:620-732`.
pub fn alloc_stairs(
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
    feat: i32,
    num: i32,
    minsep: i32,
    sepany: bool,
    avoid_list: Option<&crate::types::cave::Connector>,
    quest: bool,
    forced_descent: bool,
) {
    todo!()
}
/// Allocates 'num' random entities in the dungeon.
/// \param c the current chunk
/// \param set where the entity is placed (corridor, room or either)
/// \param typ what is placed (rubble, trap, gold, item)
/// \param num number to place
/// \param depth generation depth
/// \param origin item origin (if appropriate)
/// \return the number of entities that were not allocated.
///
/// See alloc_object() for more information.
/// Port of `src/gen-util.c:alloc_objects:747-756`.
pub fn alloc_objects(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    set: i32,
    typ: i32,
    num: i32,
    depth: i32,
    origin: u8,
) -> i32 {
    todo!()
}
/// Allocates a single random object in the dungeon.
/// \param c the current chunk
/// \param set where the entity is placed (corridor, room or either)
/// \param typ what is placed (rubble, trap, gold, item)
/// \param depth generation depth
/// \param origin item origin (if appropriate)
///
/// 'set' controls where the object is placed (corridor, room, either).
/// 'typ' conrols the kind of object (rubble, trap, gold, item).
/// Port of `src/gen-util.c:alloc_object:770-812`.
pub fn alloc_object(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    set: i32,
    typ: i32,
    depth: i32,
    origin: u8,
) -> bool {
    todo!()
}
/// Create up to 'num' objects near the given coordinates in a vault.
/// \param c the current chunk
/// \param grid location
/// \param depth generation depth
/// \param num number of objects
/// Port of `src/gen-util.c:vault_objects:821-847`.
pub fn vault_objects(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    depth: i32,
    num: i32,
) {
    todo!()
}
/// Place 'num' traps near a location, with a given displacement.
/// \param c the current chunk
/// \param grid location to place the trap near
/// \param yd how far afield to look for a place
/// \param xd how far afield to look for a place
/// \param num number of traps to place
/// Port of `src/gen-util.c:vault_traps:880-885`.
pub fn vault_traps(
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
    grid: crate::types::misc::Loc,
    yd: i32,
    xd: i32,
    num: i32,
) {
    todo!()
}
/// Place 'num' sleeping monsters near the location.
/// \param c the current chunk
/// \param grid location to place the monsters near
/// \param depth generation depth
/// \param num number of monsters to place
/// Port of `src/gen-util.c:vault_monsters:895-919`.
pub fn vault_monsters(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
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
    grid: crate::types::misc::Loc,
    depth: i32,
    num: i32,
) {
    todo!()
}
/// Dump the given level for post-mortem analysis; handle all I/O.
/// \param basefilename Is the base name (no directory or extension) for the
/// file to use.  If NULL, "dumpedlevel" will be used.
/// \param title Is the label to use within the file.  If NULL, "Dumped Level"
/// will be used.
/// \param c Is the chunk to dump.
/// Port of `src/gen-util.c:dump_level_simple:951-967`.
pub fn dump_level_simple(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    basefilename: Option<&std::ffi::CStr>,
    title: Option<&std::ffi::CStr>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
/// Dump the given level to a file for post-mortem analysis.
/// \param fo Is the file handle to use.  Must be capable of sequential writes
/// in text format.  The level is dumped starting at the current offset in the
/// file.
/// \param title Is the title to use for the contents.
/// \param c Is the chunk to dump.
/// \param dist If not NULL, must act like a two dimensional C array with the
/// first dimension being at least c->height elements and the second being at
/// least c->width elements.  For a location (x,y) in the level, if dist[y][x]
/// is negative, the contents will be rendered differently.
///
/// The current output format is HTML since a typical browser will happily
/// display the content in a scrollable area without wrapping lines.  This
/// function is a convenience to replace a set of calls to dump_level_header(),
/// dump_level_body(), and dump_level_footer().
/// Port of `src/gen-util.c:dump_level:987-992`.
pub fn dump_level(
    game_data: &mut crate::types::state::GameData,
    fo: Option<&mut crate::base::file::AngFile>,
    title: Option<&std::ffi::CStr>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    dist: Option<&mut [&mut [i32]]>,
) {
    todo!()
}
/// Write the introductory material for the dump of one or move levels.
/// \param fo Is the file handle to use.  Must be capable of sequential writes
/// in text format.  Writes start at the current offset in the file.
/// \param title Is the title to use for the contents of the file.
///
/// The current format uses HTML.  This should be called once per dump (or
/// take other measures to overwrite a previous call).
/// Port of `src/gen-util.c:dump_level_header:1038-1048`.
pub fn dump_level_header(
    fo: Option<&mut crate::base::file::AngFile>,
    title: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Dump the given level to a file.
/// \param fo Is the file handle to use.  Must be capable of sequential writes
/// in text format.  The level is dumped starting at the current offset in the
/// file.
/// \param title Is the title to use for the level.
/// \param c Is the chunk to dump.
/// \param dist If not NULL, must act like a two dimensional C array with the
/// first dimension being at least c->height elements and the second being at
/// least c->width elements.  For a location (x,y) in the level, if dist[y][x]
/// is negative, the contents will be rendered differently.
///
/// The current output format is HTML.  You can dump more than one level to
/// the same file by calling dump_level_header() once for the file, followed
/// by calling dump_level_body() for each level of interest, then calling
/// dump_level_footer() once to finish things off before you close the file
/// with file_close().
/// Port of `src/gen-util.c:dump_level_body:1069-1130`.
pub fn dump_level_body(
    game_data: &mut crate::types::state::GameData,
    fo: Option<&mut crate::base::file::AngFile>,
    title: Option<&std::ffi::CStr>,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    dist: Option<&mut [&mut [i32]]>,
) {
    todo!()
}
/// Write the concluding material for the dump of one or more levels.
/// \param fo Is the file handle to use.  Must be capable of sequential writes
/// in text format.  Writes start at the current offset in the file.
/// Port of `src/gen-util.c:dump_level_footer:1138-1141`.
pub fn dump_level_footer(fo: Option<&mut crate::base::file::AngFile>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
