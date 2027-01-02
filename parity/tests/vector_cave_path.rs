//! Rust producers compared through the frozen six-file cave directory.

mod common;

use std::fs;

use angband::base::types::loc_sum;
use angband::cave::square::{
    square, square_forget, square_in_bounds_fully, square_isdamaging, square_isdtrap,
    square_isfloor, square_ispassable, square_isplayertrap, square_issecretdoor, square_iswebbed,
    square_know_pile, square_memorize, square_object, square_set_mon,
};
use angband::cave::view::update_view;
use angband::cave::{DDGRID, DDGRID_DDD};
use angband::game::cmd::core::{
    cmdq_flush, cmdq_peek, cmdq_push_copy, CommandArgumentValue, QueuedCommand,
};
use angband::player::path::{
    find_path, path_nearest_known, path_nearest_unknown, pfdistances_to_turncount,
    prepare_pfdistances, run_step, RunContext, RunState,
};
use angband::types::cave::{DIR_E, DIR_N, DIR_NW};
use angband::types::cmd::CmdCode;
use angband::types::misc::Loc;
use angband::types::state::{CommandQueue, Log};
use angband_parity::check::{Check, CheckOutcome, Repository};
use angband_parity::json::JsonValue;
use common::cave::{Fixture, HEIGHT, PAIRS, WIDTH};
use common::cave_capture::{
    boolean, capture_cave, capture_distance, capture_scatter, capture_walk, grid_json, number,
    object, place_player, text, vector_value,
};
use common::{repository_root, TempDir};

struct Silence;
impl Log for Silence {}

fn memorize_fixture(fixture: &mut Fixture) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            square_memorize(
                &mut fixture.state,
                &fixture.player,
                fixture.actual,
                Loc { x, y },
            );
        }
    }
}

fn run_context<'a>(fixture: &'a mut Fixture, queue: &'a mut CommandQueue) -> RunContext<'a> {
    RunContext {
        game_data: &mut fixture.data,
        game_state: &mut fixture.state,
        player: &mut fixture.player,
        rng: &mut fixture.rng,
        messages: &mut fixture.messages,
        command_queue: queue,
        event_bus: &mut fixture.event_bus,
    }
}

/// Movement in the oracle's empty run-east corridor. Check the preconditions
/// under which move_player only moves, updates the view and queues autopickup.
fn move_on_fixture_floor(context: &mut RunContext<'_>, dir: i32, _disarm: bool) {
    let actual = context.game_state.cave.unwrap();
    let cave = context.game_state.chunk_mut(actual).unwrap();
    let from = context.player.grid;
    let to = loc_sum(from, DDGRID[dir as usize]);
    assert!(square_in_bounds_fully(cave, to));
    assert!(square_isfloor(context.game_data, cave, to));
    assert!(square_ispassable(context.game_data, cave, to));
    assert!(!square_isdamaging(context.game_data, cave, to));
    assert_eq!(square_isdtrap(cave, from), square_isdtrap(cave, to));
    for grid in [from, to] {
        assert!(!square_isplayertrap(cave, grid));
        assert!(!square_iswebbed(context.game_data, cave, grid));
    }
    for adjacent in DDGRID_DDD {
        let grid = loc_sum(to, adjacent);
        assert!(square_object(cave, grid).is_none());
        assert!(!square_issecretdoor(context.game_data, cave, grid));
    }
    assert_eq!(square(cave, from).unwrap().mon, -1);
    assert_eq!(square(cave, to).unwrap().mon, 0);
    square_set_mon(cave, from, 0);
    square_set_mon(cave, to, -1);
    context.player.grid = to;

    square_know_pile(
        context.game_data,
        context.game_state,
        context.player,
        context.rng,
        context.messages,
        context.event_bus,
        actual,
        to,
        None,
    );
    update_view(
        context.game_data,
        context.game_state,
        context.rng,
        context.messages,
        context.event_bus,
        actual,
        context.player,
    );
    assert_eq!(
        cmdq_push_copy(
            context.command_queue,
            QueuedCommand {
                code: CmdCode::CMD_AUTOPICKUP,
                background_command: 2,
                ..QueuedCommand::default()
            },
        ),
        0
    );
    context.player.upkeep.running_firststep = false;
}

/// Replay `engine/frontend/vec_cave.c:capture_path` on a fresh fixture.
fn capture_path(fixture: &mut Fixture) -> JsonValue {
    memorize_fixture(fixture);
    let mut cases = Vec::new();
    for (name, from, to) in PAIRS {
        let mut steps = Vec::new();
        let count = find_path(
            &fixture.data,
            &fixture.state,
            &mut Silence,
            &mut fixture.player,
            from,
            to,
            Some(&mut steps),
        );
        let costs = prepare_pfdistances(
            &fixture.data,
            &fixture.state,
            &mut Silence,
            &mut fixture.player,
            from,
            true,
            false,
        );
        let turns = costs
            .as_ref()
            .and_then(|costs| pfdistances_to_turncount(costs, to))
            .unwrap_or(-1);
        cases.push(object(vec![
            ("name", text(name)),
            ("from", grid_json(from)),
            ("to", grid_json(to)),
            ("turns", number(i64::from(turns))),
            ("step_count", number(i64::from(count))),
            (
                "steps",
                JsonValue::Array(
                    steps
                        .into_iter()
                        .map(|dir| number(i64::from(dir)))
                        .collect(),
                ),
            ),
        ]));
    }

    let from = Loc { x: 1, y: 6 };
    place_player(fixture, from);
    update_view(
        &mut fixture.data,
        &mut fixture.state,
        &mut fixture.rng,
        &mut fixture.messages,
        &mut fixture.event_bus,
        fixture.actual,
        &mut fixture.player,
    );
    let mut run = RunState::default();
    let mut command_queue = CommandQueue::default();
    let mut steps = Vec::new();
    for i in 0..10 {
        let direction = if i == 0 { DIR_E } else { 0 };
        let mut context = run_context(fixture, &mut command_queue);
        run_step(
            &mut context,
            &mut run,
            direction,
            &mut move_on_fixture_floor,
        );
        let player = &context.player;
        if player.upkeep.running != 0 {
            let continuation = cmdq_peek(context.command_queue);
            assert_eq!(continuation.code, CmdCode::CMD_RUN);
            assert_eq!(continuation.background_command, 0);
            let dir = continuation.args[0].as_ref().unwrap();
            assert_eq!(dir.name.as_c_str(), c"direction");
            assert_eq!(dir.value, CommandArgumentValue::Direction(0));
        }
        cmdq_flush(context.command_queue);
        steps.push(object(vec![
            ("direction", number(i64::from(direction))),
            ("grid", grid_json(player.grid)),
            ("running", number(i64::from(player.upkeep.running))),
            ("energy", number(i64::from(player.upkeep.energy_use))),
        ]));
        if player.upkeep.running == 0 {
            break;
        }
    }
    cases.push(object(vec![
        ("name", text("run-east")),
        ("from", grid_json(from)),
        ("steps", JsonValue::Array(steps)),
    ]));

    vector_value(
        "path",
        vec![
            ("only_known_cost", boolean(true)),
            ("forbid_traps_cost", boolean(false)),
        ],
        cases,
    )
}

#[test]
fn all_six_cave_vectors_match_the_frozen_directory() {
    let candidate = TempDir::new("cave-candidate");
    let write = |name, value: JsonValue| {
        fs::write(
            candidate.path().join(format!("vec-{name}.json")),
            value.to_compact_string(),
        )
        .unwrap();
    };
    write("cave", capture_cave(&mut Fixture::new()));
    write("distance", capture_distance(&mut Fixture::new()));
    write("mapinfo", capture_walk(&mut Fixture::new(), true));
    write("path", capture_path(&mut Fixture::new()));
    write("scatter", capture_scatter(&mut Fixture::new()));
    write("view", capture_walk(&mut Fixture::new(), false));

    let result = Repository::new(repository_root())
        .check(&Check::Cave, Some(candidate.path()))
        .unwrap();
    assert!(matches!(result, CheckOutcome::Match(_)), "{result}");
}

#[test]
fn nearest_paths_keep_the_first_equal_cost_grid_and_find_an_unknown_frontier() {
    let mut fixture = Fixture::new();
    memorize_fixture(&mut fixture);
    let from = Loc { x: 6, y: 2 };
    let left = Loc { x: 5, y: 1 };
    let right = Loc { x: 7, y: 1 };
    let mut dest = from;
    let mut steps = Vec::new();
    assert_eq!(
        path_nearest_known(
            &fixture.data,
            &fixture.state,
            &mut Silence,
            &mut fixture.player,
            from,
            &|_, grid| grid == left || grid == right,
            Some(&mut dest),
            Some(&mut steps),
        ),
        1
    );
    assert_eq!(dest, left);
    assert_eq!(steps, [DIR_NW as i16]);

    square_forget(&mut fixture.state, &fixture.player, fixture.actual, right);
    assert_eq!(
        path_nearest_unknown(
            &fixture.data,
            &fixture.state,
            &mut Silence,
            &mut fixture.player,
            from,
            Some(&mut dest),
            Some(&mut steps),
        ),
        1
    );
    assert_eq!(dest, Loc { x: 6, y: 1 });
    assert_eq!(steps, [DIR_N as i16]);
}

#[test]
fn following_a_path_queues_background_running_and_replans_at_a_known_door() {
    let mut fixture = Fixture::new();
    memorize_fixture(&mut fixture);
    let mut queue = CommandQueue::default();
    let mut run = RunState::default();

    place_player(&mut fixture, Loc { x: 1, y: 6 });
    fixture.player.upkeep.running = 4;
    fixture.player.upkeep.step_count = 1;
    fixture.player.upkeep.steps = vec![DIR_E as i16];
    let mut context = run_context(&mut fixture, &mut queue);
    run_step(&mut context, &mut run, 0, &mut move_on_fixture_floor);
    assert_eq!(context.player.grid, Loc { x: 2, y: 6 });
    assert_eq!(context.player.upkeep.step_count, 0);
    assert_eq!(context.player.upkeep.running, 3);
    let continuation = cmdq_peek(context.command_queue);
    assert_eq!(continuation.code, CmdCode::CMD_RUN);
    assert_eq!(continuation.background_command, 1);
    assert_eq!(
        continuation.args[0].as_ref().unwrap().value,
        CommandArgumentValue::Direction(0)
    );
    run_step(&mut context, &mut run, 0, &mut |_, _, _| {
        panic!("the path is finished")
    });
    assert_eq!(context.player.upkeep.running, 0);
    assert!(context.player.upkeep.steps.is_empty());

    place_player(&mut fixture, Loc { x: 3, y: 2 });
    let target = Loc { x: 6, y: 2 };
    fixture.player.upkeep.running = 4;
    fixture.player.upkeep.step_count = 3;
    fixture.player.upkeep.steps = vec![DIR_E as i16; 3];
    fixture.player.upkeep.path_dest = target;
    let mut context = run_context(&mut fixture, &mut queue);
    run_step(&mut context, &mut run, 0, &mut |_, _, _| {
        panic!("the door must be opened first")
    });
    assert_eq!(context.player.upkeep.running, 0);
    assert_eq!(context.player.grid, Loc { x: 3, y: 2 });
    let continuation = cmdq_peek(context.command_queue);
    assert_eq!(continuation.code, CmdCode::CMD_PATHFIND);
    assert_eq!(continuation.background_command, 0);
    let point = continuation.args[0].as_ref().unwrap();
    assert_eq!(point.name.as_c_str(), c"point");
    assert_eq!(point.value, CommandArgumentValue::Point(target));
}

#[test]
fn the_rubble_turn_cost_uses_the_players_digging_and_movement_rates() {
    let mut fixture = Fixture::new();
    memorize_fixture(&mut fixture);
    let from = Loc { x: 10, y: 4 };
    let rubble = Loc { x: 11, y: 4 };
    for (skill, extra_moves, turns) in [
        (0, 0, None),
        (50, 0, Some(5)),
        (50, 1, Some(9)),
        (200, 0, Some(2)),
    ] {
        fixture.player.state.skills[angband::player::types::SKILL_DIGGING] = skill;
        fixture.player.state.num_moves = extra_moves;
        let distances = prepare_pfdistances(
            &fixture.data,
            &fixture.state,
            &mut Silence,
            &mut fixture.player,
            from,
            true,
            false,
        )
        .unwrap();
        assert_eq!(pfdistances_to_turncount(&distances, rubble), turns);
    }
}
