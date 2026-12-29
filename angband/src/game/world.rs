#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::types::loc_sum;
use crate::cave::square::{square_in_bounds, square_isnoflow};
use crate::cave::DDGRID_DDD;
use crate::list::player_timed::TMD_COVERTRACKS;
use crate::mon::types::Monster;
use crate::obj::types::Object;
use crate::player::types::Player;
use crate::types::cave::Chunk;
use crate::types::misc::Loc;
use crate::types::state::{GameData, Log};
use std::collections::VecDeque;

// Energy per 100 movement energy units, in groups of ten speeds (game-world.c:68-90).
#[rustfmt::skip]
pub(crate) const EXTRACT_ENERGY: [u8; 200] = [
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     2,  2,  2,  2,  2,  2,  2,  2,  2,  2,
     2,  2,  2,  2,  2,  2,  2,  3,  3,  3,
     3,  3,  3,  3,  3,  4,  4,  4,  4,  4,
     5,  5,  5,  5,  6,  6,  7,  7,  8,  9,
    10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
    20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
    30, 31, 32, 33, 34, 35, 36, 36, 37, 37,
    38, 38, 39, 39, 40, 40, 40, 41, 41, 41,
    42, 42, 42, 43, 43, 43, 44, 44, 44, 44,
    45, 45, 45, 45, 45, 46, 46, 46, 46, 46,
    47, 47, 47, 47, 47, 48, 48, 48, 48, 48,
    49, 49, 49, 49, 49, 49, 49, 49, 49, 49,
    49, 49, 49, 49, 49, 49, 49, 49, 49, 49,
];

/// Return the amount of energy gained in a turn for a speed index in `0..200`.
/// Port of `src/game-world.c:turn_energy:136-139`.
pub fn turn_energy(game_data: &crate::types::state::GameData, speed: i32) -> i32 {
    i32::from(EXTRACT_ENERGY[speed as usize]) * i32::from(game_data.constants.move_energy) / 100
}

/// Check the first half of the configured day against the game clock.
/// Port of `src/game-world.c:is_daytime:125-131`.
pub fn is_daytime(
    game_data: &crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
) -> bool {
    let cycle = 10 * i64::from(game_data.constants.day_length);
    cycle != 0 && i64::from(game_state.turn) % cycle < cycle / 2
}

/// Play an ambient sound dependent on dungeon level, and day or night in town
/// Port of `src/game-world.c:play_ambient_sound:257-275`.
pub fn play_ambient_sound(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
) {
    use crate::game::message::sound;
    use crate::list::message::{
        MSG_AMBIENT_DAY, MSG_AMBIENT_DNG1, MSG_AMBIENT_DNG2, MSG_AMBIENT_DNG3, MSG_AMBIENT_DNG4,
        MSG_AMBIENT_DNG5, MSG_AMBIENT_NITE,
    };

    let message = match player.depth {
        0 if is_daytime(game_data, game_state) => MSG_AMBIENT_DAY,
        0 => MSG_AMBIENT_NITE,
        ..=20 => MSG_AMBIENT_DNG1,
        21..=40 => MSG_AMBIENT_DNG2,
        41..=60 => MSG_AMBIENT_DNG3,
        61..=80 => MSG_AMBIENT_DNG4,
        _ => MSG_AMBIENT_DNG5,
    };
    sound(player, event_bus, message);
}

#[test]
fn level_entry_emits_the_pinned_ambient_sound() {
    use crate::game::event::event_add_handler;
    use crate::list::options::OPT_USE_SOUND;
    use crate::player::types::Player;
    use crate::types::event::{GameEventData, EVENT_SOUND};
    use crate::types::state::{EventBus, GameData, GameState};
    use std::cell::Cell;

    thread_local! {
        static SOUND: Cell<Option<i32>> = const { Cell::new(None) };
    }

    let mut data = GameData::default();
    data.constants.day_length = 100;
    let mut state = GameState::default();
    let mut player = Player::default();
    player.opts.opt[OPT_USE_SOUND as usize] = true;
    let mut bus = EventBus::default();
    event_add_handler(
        &mut bus,
        EVENT_SOUND,
        |_, data, _| {
            let Some(GameEventData::Message(message)) = data else {
                panic!("expected a sound message");
            };
            assert!(message.msg.is_none());
            assert_eq!(SOUND.replace(Some(message.r#type)), None);
        },
        None,
    );

    // Depth, turn, and message from game-world.c and list-message.h at the pin.
    for (depth, turn, message) in [
        (0, 0, 131),
        (0, 499, 131),
        (0, 500, 132),
        (0, 999, 132),
        (0, 1000, 131),
        (1, 500, 133),
        (20, 0, 133),
        (21, 0, 134),
        (40, 0, 134),
        (41, 0, 135),
        (60, 0, 135),
        (61, 0, 136),
        (80, 0, 136),
        (81, 0, 137),
    ] {
        player.depth = depth;
        state.turn = turn;
        play_ambient_sound(&data, &mut player, &mut bus, &state);
        assert_eq!(SOUND.take(), Some(message), "depth {depth}, turn {turn}");
    }

    player.opts.opt[OPT_USE_SOUND as usize] = false;
    play_ambient_sound(&data, &mut player, &mut bus, &state);
    assert_eq!(SOUND.take(), None);
}

/// Recompute the noise monsters can follow, and store its origin and falloff.
/// Port of `src/game-world.c:make_noise:1173-1238`.
pub fn make_noise(
    game_data: &GameData,
    chunk: &mut Chunk<Object, Monster>,
    _log: &mut dyn Log,
    player: Option<&mut Player>,
    origin: Option<&Loc>,
    falloff: Option<&u16>,
) {
    let player = player.expect("noise has a source player");
    let source = origin.copied().unwrap_or(player.grid);
    let increment = falloff.copied().unwrap_or_else(|| {
        if player.timed[TMD_COVERTRACKS as usize] != 0 {
            4
        } else {
            1
        }
    });
    player.noise_grid = source;
    player.noise_falloff = increment;
    forget_noise(chunk);
    chunk.noise.grids[source.y as usize][source.x as usize] = 0;

    let mut pending = VecDeque::from([source]);
    while let Some(next) = pending.pop_front() {
        let noise = chunk.noise.grids[next.y as usize][next.x as usize].wrapping_add(increment);
        if i32::from(noise) >= game_data.constants.max_hearing {
            continue;
        }
        for offset in &DDGRID_DDD[..8] {
            let grid = loc_sum(next, *offset);
            if !square_in_bounds(chunk, grid) || square_isnoflow(game_data, chunk, grid) {
                continue;
            }
            let cell = &mut chunk.noise.grids[grid.y as usize][grid.x as usize];
            if *cell == 0 && grid != player.grid {
                *cell = noise;
                pending.push_back(grid);
            }
        }
    }
}

/// Clear the previous noise in the interior of the chunk.
/// Port of `src/game-world.c:forget_noise:1244-1253`.
pub fn forget_noise(chunk: &mut Chunk<Object, Monster>) {
    for y in 1..chunk.height - 1 {
        for x in 1..chunk.width - 1 {
            chunk.noise.grids[y as usize][x as usize] = 0;
        }
    }
}

#[test]
fn player_noise_matches_pinned_c_heatmaps() {
    use crate::base::bitflag::flag_on;
    use crate::base::types::loc;
    use crate::cave::cave_new;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_GRANITE, FEAT_MAX, FEAT_PERM};
    use crate::list::terrain_flags::TF_NO_FLOW;
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::state::GameState;
    use std::fmt::Write;

    struct TestLog;
    impl Log for TestLog {}

    let mut data = GameData {
        features: vec![Feature::default(); FEAT_MAX as usize],
        ..GameData::default()
    };
    for feature in [FEAT_GRANITE, FEAT_PERM] {
        flag_on(
            &mut data.features[feature as usize].flags,
            TF_SIZE,
            TF_NO_FLOW,
        );
    }
    let mut game = GameState::default();
    let id = cave_new(&data, &mut game, 7, 9).unwrap();
    let chunk = game.chunk_mut(id).unwrap();
    for y in 0..7 {
        for x in 0..9 {
            let edge = y == 0 || y == 6 || x == 0 || x == 8;
            let feature = if edge {
                FEAT_PERM
            } else if x == 4 && y != 5 {
                FEAT_GRANITE
            } else {
                FEAT_FLOOR
            };
            chunk.squares[y][x].feat = feature as u8;
            chunk.noise.grids[y][x] = if edge { 77 } else { 88 };
        }
    }
    let mut player = Player {
        grid: loc(2, 1),
        timed: vec![0; crate::list::player_timed::TMD_MAX as usize],
        ..Player::default()
    };
    let mut log = TestLog;
    let mut output = String::from("step\tx\ty\tnoise\tsource_x\tsource_y\tfalloff\n");
    data.constants.max_hearing = 20;
    for step in 0..5 {
        match step {
            0 => make_noise(&data, chunk, &mut log, Some(&mut player), None, None),
            1 => {
                player.timed[TMD_COVERTRACKS as usize] = 50;
                make_noise(&data, chunk, &mut log, Some(&mut player), None, None);
            }
            2 | 3 => {
                if step == 3 {
                    data.constants.max_hearing = 2;
                }
                make_noise(
                    &data,
                    chunk,
                    &mut log,
                    Some(&mut player),
                    Some(&loc(6, 2)),
                    Some(&2),
                );
            }
            4 => forget_noise(chunk),
            _ => unreachable!(),
        }
        for (y, row) in chunk.noise.grids.iter().enumerate() {
            for (x, noise) in row.iter().enumerate() {
                writeln!(
                    output,
                    "{step}\t{x}\t{y}\t{noise}\t{}\t{}\t{}",
                    player.noise_grid.x, player.noise_grid.y, player.noise_falloff
                )
                .unwrap();
            }
        }
    }
    let expected = include_str!("../../../parity/tests/fixtures/player-noise.tsv");
    assert_eq!(output.lines().count(), expected.lines().count());
    for (actual, expected) in output.lines().zip(expected.lines()) {
        assert_eq!(actual, expected);
    }
}

/// Housekeeping on arriving on a new level
/// Port of `src/game-world.c:on_new_level:932-988`.
pub fn on_new_level(
    game_data: &mut GameData,
    game_state: &mut crate::types::state::GameState,
    player: &mut Player,
    target: &mut crate::types::target::Target,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    display: &crate::player::calcs::PlayerDisplay<'_>,
    confirm_drop: &mut crate::obj::ignore::ConfirmDrop<'_>,
) {
    use crate::game::cmd::cave::display_feeling;
    use crate::game::event::event_signal;
    use crate::player::calcs::{
        health_track, notice_stuff, redraw_stuff, update_stuff, PN_COMBINE, PU_BONUS, PU_HP,
        PU_INVEN, PU_SPELLS,
    };
    use crate::player::util::{disturb, search};
    use crate::rules::target::target_set_monster;
    use crate::types::event::{EVENT_MESSAGE_FLUSH, EVENT_NEW_LEVEL_DISPLAY, EVENT_REFRESH};

    if !player.upkeep.arena_level {
        let cave_id = game_state.cave.expect("a prepared level");
        play_ambient_sound(game_data, player, event_bus, game_state);
        target_set_monster(game_data, player, game_state, cave_id, target, None);
        health_track(&mut player.upkeep, None);
    }

    disturb(command_queue, event_bus, game_state, Some(player));
    player.max_lev = player.max_lev.max(player.lev);
    if player.max_depth < player.depth {
        player.max_depth = player.depth;
        player.recall_depth = player.depth;
    }

    event_signal(event_bus, EVENT_MESSAGE_FLUSH);
    event_signal(event_bus, EVENT_NEW_LEVEL_DISPLAY);
    player.upkeep.update |= PU_BONUS | PU_HP | PU_SPELLS | PU_INVEN;
    player.upkeep.notice |= PN_COMBINE;
    notice_stuff(
        game_data,
        game_state,
        messages,
        command_queue,
        event_bus,
        player,
        confirm_drop,
    );
    update_stuff(
        game_data,
        game_state,
        rng,
        messages,
        command_queue,
        event_bus,
        display,
        player,
    );
    redraw_stuff(event_bus, display, player);
    event_signal(event_bus, EVENT_REFRESH);

    if player.upkeep.arena_level {
        return;
    }
    if player.depth != 0 {
        let cave_id = game_state.cave.expect("a prepared level");
        display_feeling(
            game_data,
            player,
            cave_id,
            messages,
            command_queue,
            event_bus,
            game_state,
            false,
        );
    }
    search(
        game_data,
        game_state,
        player,
        rng,
        messages,
        command_queue,
        event_bus,
    );
    player.energy = player.energy.max(game_data.constants.move_energy as i16);
}

/// Find a level by its depth
/// Port of `src/game-world.c:level_by_depth:110-120`.
pub fn level_by_depth(game_data: &GameData, depth: i32) -> Option<&crate::data::world::WorldLevel> {
    game_data.world.iter().find(|level| level.depth == depth)
}

// BEGIN GENERATED SIGNATURE STUBS

/// Find a level by its name
/// Port of `src/game-world.c:level_by_name:95-105`.
pub fn level_by_name<'a>(
    game_state: &'a crate::types::state::GameState,
    name: Option<&'a std::ffi::CStr>,
) -> Option<&'a mut crate::types::state::OpaqueLevel> {
    todo!()
}
/// Handle things that need updating once every 10 game turns
/// Port of `src/game-world.c:process_world:457-763`.
pub fn process_world(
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
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
/// Process player commands from the command queue, finishing when there is a
/// command using energy (any regular game command), or we run out of commands
/// and need another from the user, or the character changes level or dies, or
/// the game is stopped.
///
/// Notice the annoying code to handle "pack overflow", which
/// must come first just in case somebody manages to corrupt
/// the savefiles by clever use of menu commands or something. (Can go? NRM)
///
/// Notice the annoying code to handle "monster memory" changes,
/// which allows us to avoid having to update the window flags
/// every time we change any internal monster memory field, and
/// also reduces the number of times that the recall window must
/// be redrawn.
/// Port of `src/game-world.c:process_player:863-927`.
pub fn process_player(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// The main game loop.
///
/// This function will run until the player needs to enter a command, or closes
/// the game, or the character dies.
/// Port of `src/game-world.c:run_game_loop:1016-1144`.
pub fn run_game_loop(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &mut crate::types::state::ChunkList,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Fast-forward player caused scent for a cave restored from the chunk list.
/// Port of `src/game-world.c:age_scent:1259-1288`.
pub fn age_scent(
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
